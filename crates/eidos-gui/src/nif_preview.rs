//! Bundled NIF parsing and current-provider texture loading for static previews.
use crate::{
    archive_conflicts::ProviderSource, dds_preview, nif_render, t, tf, App, Message, Preview,
};
use eidos_conflicts::ArchiveIdentity;
use iced::{widget::image::Handle, Task};
use std::{
    collections::{HashMap, HashSet},
    io::Read,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

pub(crate) const MAX_MODEL_BYTES: usize = 64 * 1024 * 1024;
const MAX_TEXTURE_BYTES: usize = 64 * 1024 * 1024;
const MAX_TEXTURE_INPUT: usize = 256 * 1024 * 1024;
const MAX_MATERIAL_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub(crate) struct Model {
    pub scene: Arc<nif_render::Scene>,
    pub textures: Arc<HashMap<String, nif_render::Texture>>,
    pub view: nif_render::View,
    pub image: Option<Result<Handle, String>>,
    pub warnings: Arc<str>,
    dependencies: Vec<(PathBuf, ArchiveIdentity)>,
    /// Fallout 4 material files were read; the next phase loads textures.
    materials_read: bool,
}

fn warning_text<'a>(warnings: impl IntoIterator<Item = &'a String>) -> Arc<str> {
    // A valid static mesh can carry thousands of unsupported blocks. Keep the
    // full parser diagnostics in Scene, but bound text layout and share it when
    // a slider clones the preview.
    let mut text = String::new();
    let mut omitted = 0;
    for (index, warning) in warnings.into_iter().enumerate() {
        if index >= 64 {
            omitted += 1;
            continue;
        }
        if !text.is_empty() {
            text.push('\n');
        }
        let mut chars = warning.chars();
        text.extend(chars.by_ref().take(1024));
        if chars.next().is_some() {
            text.push('…');
        }
    }
    if omitted > 0 {
        text.push('\n');
        text.push_str(&tf("nif_more_warnings", &[("n", &omitted)]));
    }
    text.into()
}

fn helper() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            let path = exe.parent()?.join("eidos-nif-preview");
            path.is_file().then_some(path)
        })
        .or_else(|| eidos_addons::which(Path::new("eidos-nif-preview")))
}

fn parse_with_helper(
    bytes: &[u8],
    helper: &Path,
    cancel: &AtomicBool,
) -> Result<nif_render::Scene, String> {
    if bytes.len() > MAX_MODEL_BYTES {
        return Err(t("nif_model_too_big").into());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(t("preview_cancelled").into());
    }
    let workspace = tempfile::tempdir().map_err(|e| e.to_string())?;
    let input = workspace.path().join("model.nif");
    std::fs::write(&input, bytes).map_err(|e| e.to_string())?;
    let output = eidos_addons::capture_command(
        std::process::Command::new(helper).arg(input),
        Duration::from_secs(15),
        cancel,
        MAX_MODEL_BYTES,
    )?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr)
            .trim()
            .chars()
            .take(2048)
            .collect::<String>();
        return Err(tf(
            "nif_helper_failed",
            &[("status", &output.status), ("error", &stderr)],
        ));
    }
    nif_render::parse(&output.stdout)
}

pub(crate) fn from_bytes(path: &Path, bytes: &[u8], cancel: &AtomicBool) -> Preview {
    let scene = helper()
        .ok_or_else(|| t("nif_helper_missing").to_string())
        .and_then(|helper| parse_with_helper(bytes, &helper, cancel));
    match scene {
        Ok(scene) => {
            let warnings = warning_text(&scene.warnings);
            Preview::Nif {
                path: path.into(),
                provenance: None,
                model: Model {
                    scene: Arc::new(scene),
                    textures: Arc::new(HashMap::new()),
                    view: Default::default(),
                    image: None,
                    warnings,
                    dependencies: Vec::new(),
                    materials_read: false,
                },
            }
        }
        Err(error) => crate::file_preview::unsupported(path, error),
    }
}

fn model(preview: &Preview) -> Option<&Model> {
    match preview {
        Preview::Nif { model, .. } => Some(model),
        Preview::Archive { content, .. } => model(content),
        _ => None,
    }
}
fn model_mut(preview: &mut Preview) -> Option<&mut Model> {
    match preview {
        Preview::Nif { model, .. } => Some(model),
        Preview::Archive { content, .. } => model_mut(content),
        _ => None,
    }
}

/// The view the controls show: the last one asked for, drawn or not.
pub(crate) fn shown_view(preview: &Preview) -> Option<nif_render::View> {
    model(preview).map(|model| model.view)
}

pub(crate) fn requested_view(preview: &mut Preview, view: nif_render::View) {
    if let Some(model) = model_mut(preview) {
        model.view = view;
    }
}

pub(crate) fn dependencies_current(preview: &Preview) -> bool {
    model(preview).is_none_or(|model| {
        model.dependencies.iter().all(|(path, expected)| {
            eidos_conflicts::archive_identity(path).is_ok_and(|current| current == *expected)
        })
    })
}

/// After parsing reveals the texture names, copy only their selected providers.
/// The complete archive member map stays on the GUI instead of being cloned.
pub(crate) fn prepare_textures(app: &App, id: u64, preview: &Preview) -> Option<Task<Message>> {
    let model = model(preview).filter(|m| m.image.is_none())?;
    if !crate::file_preview::is_current(app, id, preview) {
        return None;
    }
    let cancel = crate::file_preview::pending_cancel(app, id)?;
    let phase = next_phase(app, model);
    let mut preview = preview.clone();
    Some(Task::perform(
        crate::background_work::run(move || {
            phase(
                model_mut(&mut preview).expect("parsed NIF preview"),
                &cancel,
            );
            preview
        }),
        move |preview| Message::PreviewReady(id, preview),
    ))
}

type Phase = Box<dyn FnOnce(&mut Model, &AtomicBool) + Send>;

/// Worker half of the next phase. Fallout 4 material files come first because
/// they decide the diffuse keys; each phase ends in `PreviewReady`, which calls
/// `prepare_textures` again until the image is rendered.
fn next_phase(app: &App, model: &Model) -> Phase {
    if !model.materials_read
        && model
            .scene
            .meshes
            .iter()
            .any(|m| m.material_key().is_some())
    {
        let (requests, warnings) = material_requests(app, model);
        return Box::new(move |model, cancel| apply_materials(model, requests, warnings, cancel));
    }
    let (requests, warnings) = texture_requests(app, model);
    Box::new(move |model, cancel| load_textures(model, requests, warnings, cancel))
}

fn load_textures(
    model: &mut Model,
    requests: Vec<(String, ProviderSource)>,
    mut warnings: Vec<String>,
    cancel: &AtomicBool,
) {
    let mut textures = HashMap::new();
    let (mut input_bytes, mut decoded_bytes) = (0usize, 0usize);
    for (key, source) in requests {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let result = read_texture(&source, &mut input_bytes, &mut decoded_bytes);
        match result {
            Ok((texture, dependency)) => {
                model.dependencies.push(dependency);
                textures.insert(key, texture);
            }
            Err(error) => warnings.push(format!("{key}: {error}")),
        }
    }
    model.textures = Arc::new(textures);
    model.warnings = warning_text(model.scene.warnings.iter().chain(warnings.iter()));
    render(model, cancel);
}

/// Reads each BGSM/BGEM file and applies it to the meshes that name it. A
/// missing or unreadable material keeps the NIF slot 0 key and alpha settings.
// shortcut: BGSM UV offset/scale, the material alpha of textured shapes and the
// later texture slots other than the palette gradient are not applied; upgrade if
// real files show wrong tiling.
fn apply_materials(
    model: &mut Model,
    requests: Vec<(String, ProviderSource)>,
    mut warnings: Vec<String>,
    cancel: &AtomicBool,
) {
    let mut materials = HashMap::new();
    for (key, source) in requests {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let result = read_source(&source, MAX_MATERIAL_BYTES).and_then(|(bytes, dependency)| {
            // Recorded even for a bad file, so fixing it invalidates this preview.
            model.dependencies.push(dependency);
            let mut material = read_material(&bytes)?;
            material.diffuse = material
                .diffuse
                .map(|path| nif_render::normalize_texture_path(&path))
                .transpose()?;
            // A bad gradient path costs only the palette.
            material.palette = material.palette.take().and_then(|(path, scale)| {
                nif_render::normalize_texture_path(&path)
                    .map_err(|error| warnings.push(format!("{key}: {error}")))
                    .ok()
                    .map(|gradient| (gradient, scale))
            });
            Ok(material)
        });
        match result {
            Ok(material) => {
                materials.insert(key, material);
            }
            Err(error) => warnings.push(format!("{key}: {error}")),
        }
    }
    // The UI may still hold the other Arc, so this copies the scene: about 22 MB at
    // the 250k vertex and 500k triangle caps, once per Fallout 4 preview.
    let scene = Arc::make_mut(&mut model.scene);
    for mesh in &mut scene.meshes {
        if let Some(material) = mesh.material_key().and_then(|key| materials.get(key)) {
            apply_material(mesh, material, &mut warnings);
        }
    }
    scene.warnings.extend(warnings);
    model.materials_read = true;
}

/// What the preview takes from a Fallout 4 BGSM/BGEM file.
#[derive(Debug, PartialEq)]
struct MaterialFile {
    /// First texture path (BGSM diffuse, BGEM base); `None` when empty.
    diffuse: Option<String>,
    two_sided: bool,
    /// NiAlphaProperty bits 0..=8 (blend on and factors) when the material blends.
    blend: Option<u16>,
    /// Alpha test reference when the material tests.
    test: Option<u8>,
    alpha: f32,
    /// Gradient path and palette scale of a BGSM with GrayscaleToPaletteColor.
    palette: Option<(String, f32)>,
}

/// Fallout 4 material, version 1 or 2. Fixed fields fill bytes 0..63; the
/// strings follow as a u32 length that counts the trailing NUL, then the bytes.
/// An empty first string is legal (BGEM effects drawn from a palette).
fn read_material(bytes: &[u8]) -> Result<MaterialFile, String> {
    let bad = || t("nif_material_bad").to_string();
    let u32_at = |at: usize| {
        bytes
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    if !matches!(bytes.get(..4), Some(b"BGSM" | b"BGEM")) || !matches!(u32_at(4), Some(1 | 2)) {
        return Err(bad());
    }
    // No allocation from the length: the slice must already be in the file.
    let length = u32_at(63).ok_or_else(bad)? as usize;
    let text = bytes[67..].get(..length).ok_or_else(bad)?;
    let text = text.split(|&b| b == 0).next().unwrap_or_default();
    let text = std::str::from_utf8(text).map_err(|_| t("nif_material_encoding").to_string())?;
    // The u32 at 63 was read, so bytes 28..=48 exist. Byte 28 is the alpha; 32..=42
    // are blend on, source and destination factors (nif.xml AlphaFunction, as
    // OpenMW, NifSkope and Material-Editor read them), test reference, test on.
    // Factors are checked only when used: a stray value in a blend-off file must not
    // cost the material its diffuse.
    let blend = if bytes[32] != 0 {
        let (source, dest) = (u32_at(33).ok_or_else(bad)?, u32_at(37).ok_or_else(bad)?);
        if source > 10 || dest > 10 {
            return Err(bad());
        }
        Some(1 | (source as u16) << 1 | (dest as u16) << 5)
    } else {
        None
    };
    Ok(MaterialFile {
        diffuse: (!text.is_empty()).then(|| text.to_owned()),
        // Byte 48 is the two-sided flag of the common BGSM/BGEM prefix.
        two_sided: bytes[48] != 0,
        blend,
        test: (bytes[42] != 0).then_some(bytes[41]),
        alpha: f32::from_bits(u32_at(28).ok_or_else(bad)?),
        // Byte 62 is GrayscaleToPaletteColor. BGEM files order their strings
        // differently, so only BGSM palettes are read.
        palette: if bytes[..4] == *b"BGSM" && bytes[62] != 0 {
            read_palette(bytes)
        } else {
            None
        },
    })
}

/// Gradient path (the 4th string, after diffuse, normal and smooth/spec) and
/// palette scale of a BGSM. Any failure gives `None`, which costs only the palette.
// shortcut: scale read from the v1/v2 tail (GrayscaleToPaletteScale, then one bool;
// forward walk equals tail in 8911/8911 vanilla BGSM); walk the layout if padded
// files show up.
fn read_palette(bytes: &[u8]) -> Option<(String, f32)> {
    // Same rule as the first string: the bytes must already be in the file.
    let (mut at, mut text) = (63usize, &[][..]);
    for _ in 0..4 {
        let start = at.checked_add(4)?;
        let length = u32::from_le_bytes(bytes.get(at..start)?.try_into().ok()?);
        at = start.checked_add(length as usize)?;
        text = bytes.get(start..at)?;
    }
    let path = text.split(|&b| b == 0).next()?;
    let path = std::str::from_utf8(path)
        .ok()
        .filter(|path| !path.is_empty())?;
    let tail = bytes.len().checked_sub(5).filter(|&tail| tail >= at)?;
    let scale = f32::from_le_bytes(bytes[tail..tail + 4].try_into().ok()?);
    scale.is_finite().then(|| (path.to_owned(), scale))
}

/// Applies a material to one mesh that names it. It only adds: the material can
/// turn two-sided drawing, the alpha test and blending on, never off. Its test
/// turns the test on, replacing the NIF function and threshold.
fn apply_material(
    mesh: &mut nif_render::Mesh,
    material: &MaterialFile,
    warnings: &mut Vec<String>,
) {
    if let Some(diffuse) = &material.diffuse {
        mesh.set_diffuse_key(diffuse.clone());
    }
    if let Some((gradient, scale)) = &material.palette {
        mesh.set_palette(gradient.clone(), *scale);
    }
    let (block, untextured) = (mesh.block, mesh.diffuse_key().is_none());
    let nif = &mut mesh.material;
    // The preview never hides faces the NIF shows.
    nif.double_sided |= material.two_sided;
    if let Some(reference) = material.test {
        // Material test is GREATER with its own reference (OpenMW, NifSkope); CK SCOL
        // copies store the same reference with function ALWAYS.
        nif.alpha_flags = (nif.alpha_flags & !(7 << 10)) | 0x200 | 4 << 10;
        nif.alpha_threshold = reference;
    }
    // A NIF that already blends keeps its factors. The factors are always written:
    // flags 0 read as ONE/ONE, which would draw additive.
    if let Some(blend) = material.blend.filter(|_| nif.alpha_flags & 1 == 0) {
        nif.alpha_flags = (nif.alpha_flags & !0x1FF) | blend;
        if nif_render::blend_function(nif.alpha_flags).is_none() {
            warnings.push(tf("nif_block_blend", &[("block", &block)]));
        }
    }
    // Untextured blended cards (BGEM glass) take the material alpha; the helper
    // reports 1 for effect shaders. Textured shapes keep the NIF alpha.
    if untextured && nif.alpha_flags & 1 != 0 && material.alpha.is_finite() {
        nif.alpha = material.alpha.clamp(0.0, 1.0);
    }
}

fn texture_requests(app: &App, model: &Model) -> (Vec<(String, ProviderSource)>, Vec<String>) {
    // `parse` already warned about a slot 0 path it could not key. Gradients come
    // after every diffuse texture, which keeps priority under the 64-file cap.
    let meshes = &model.scene.meshes;
    let keys = meshes.iter().filter_map(|m| m.diffuse_key()).chain(
        meshes
            .iter()
            .filter_map(|m| m.palette().map(|(gradient, _)| gradient)),
    );
    provider_requests(app, keys, t("nif_texture_missing"), t("nif_texture_cap"))
}

fn material_requests(app: &App, model: &Model) -> (Vec<(String, ProviderSource)>, Vec<String>) {
    let keys = model.scene.meshes.iter().filter_map(|m| m.material_key());
    provider_requests(app, keys, t("nif_material_missing"), t("nif_material_cap"))
}

fn provider_requests<'a>(
    app: &App,
    keys: impl IntoIterator<Item = &'a str>,
    missing: &'static str,
    cap: &'static str,
) -> (Vec<(String, ProviderSource)>, Vec<String>) {
    let mut requests = Vec::new();
    let mut warnings = Vec::new();
    let mut seen = HashSet::new();
    let map = app
        .conflicts
        .as_ref()
        .filter(|_| app.archive_completed_epoch == Some(app.archive_epoch.get()));
    for key in keys {
        if !seen.insert(key) {
            continue;
        }
        // ponytail: 64 files of each kind per model; raise only with a measured
        // memory/latency budget. Missing textures retain neutral shading.
        if seen.len() > 64 {
            warnings.push(cap.into());
            break;
        }
        let source = map.ok_or(t("nif_providers_unavailable")).and_then(|map| {
            let node = map.asset_files.get(key).ok_or(missing)?;
            if node.precedence_uncertain {
                warnings.push(tf("nif_provider_uncertain", &[("texture", &key)]));
            }
            crate::archive_conflicts::resolve_provider(app, &node.display_path, &node.winner)
                .map_err(|_| t("nif_provider_changed"))
        });
        match source {
            Ok(source) => requests.push((key.to_owned(), source)),
            Err(error) => warnings.push(format!("{key}: {error}")),
        }
    }
    (requests, warnings)
}

fn read_texture(
    source: &ProviderSource,
    input_bytes: &mut usize,
    decoded_bytes: &mut usize,
) -> Result<(nif_render::Texture, (PathBuf, ArchiveIdentity)), String> {
    let remaining = MAX_TEXTURE_INPUT
        .saturating_sub(*input_bytes)
        .min(dds_preview::MAX_DDS_BYTES);
    if remaining == 0 {
        return Err(t("nif_textures_input_too_big").into());
    }
    let previous = *input_bytes;
    // Failed archive reads do not report partial bytes, so reserve their whole
    // attempted budget. Successful reads give the unused allowance back.
    *input_bytes += remaining;
    let (bytes, dependency) = read_source(source, remaining)?;
    *input_bytes = previous + bytes.len();
    let info = dds_preview::inspect(&bytes)?;
    if info.layers != 1 || info.faces != 1 {
        return Err(t("nif_texture_cube").into());
    }
    // Aim at 1024 px. The 640x420 frame draws the model about 357 px across at zoom
    // 1 with nearest sampling, so a 4K mip 0 lands ~11 texels on each pixel and
    // fills the whole 64 MiB budget alone, leaving every later mesh grey. At 1024 a
    // texture is 4 MiB, 16 fit, and texels reach 1:1 near zoom 3.5. The 4096 refusal
    // only fires when no smaller mip exists, exactly as before, so no texture that
    // used to load is refused now.
    let selection = dds_preview::Selection {
        mip: dds_preview::fit_mip(&info, 1024),
        ..Default::default()
    };
    if (info.width >> selection.mip).max(info.height >> selection.mip) > 4096 {
        return Err(t("nif_texture_too_large").into());
    }
    let required = (info.width >> selection.mip).max(1) as usize
        * (info.height >> selection.mip).max(1) as usize
        * 4;
    if required > MAX_TEXTURE_BYTES.saturating_sub(*decoded_bytes) {
        return Err(t("nif_textures_decoded_too_big").into());
    }
    let decoded = dds_preview::decode(&bytes, selection)?;
    *decoded_bytes += decoded.rgba.len();
    Ok((
        nif_render::Texture {
            width: decoded.width,
            height: decoded.height,
            rgba: decoded.rgba,
        },
        dependency,
    ))
}

/// At most `limit` bytes of one selected provider. Loose files are opened
/// without following links and must be regular; the source identity must not
/// change during the read.
fn read_source(
    source: &ProviderSource,
    limit: usize,
) -> Result<(Vec<u8>, (PathBuf, ArchiveIdentity)), String> {
    let (path, identity, bytes) = match source {
        ProviderSource::Archive(source) => {
            let bytes = eidos_conflicts::read_archive_member_checked(
                &source.path,
                &source.member,
                limit as u64,
                Some(&source.identity),
            )
            .map_err(|e| e.to_string())?;
            (source.path.clone(), source.identity.clone(), bytes)
        }
        ProviderSource::Loose(path) => {
            use std::os::unix::fs::OpenOptionsExt;
            let identity = eidos_conflicts::archive_identity(path).map_err(|e| e.to_string())?;
            let file = std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .open(path)
                .map_err(|e| e.to_string())?;
            if !file.metadata().map_err(|e| e.to_string())?.is_file() {
                return Err(t("nif_texture_not_regular").into());
            }
            let mut bytes = Vec::new();
            file.take(limit as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            if bytes.len() > limit {
                return Err(t("nif_texture_input_limit").into());
            }
            (path.clone(), identity, bytes)
        }
    };
    if eidos_conflicts::archive_identity(&path).ok().as_ref() != Some(&identity) {
        return Err(t("nif_texture_source_changed").into());
    }
    Ok((bytes, (path, identity)))
}

fn render(model: &mut Model, cancel: &AtomicBool) {
    model.image = Some(
        nif_render::render(&model.scene, model.view, &model.textures, cancel)
            .map(|frame| Handle::from_rgba(frame.width, frame.height, frame.rgba)),
    );
}

pub(crate) fn change_view(
    mut preview: Preview,
    view: nif_render::View,
    cancel: &AtomicBool,
) -> Preview {
    if !dependencies_current(&preview) {
        return crate::file_preview::unsupported(preview.path(), t("nif_textures_changed"));
    }
    if let Some(model) = model_mut(&mut preview) {
        model.view = view;
        render(model, cancel);
    }
    preview
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn fixture_model() -> Model {
        Model {
            scene: Arc::new(
                nif_render::parse(include_bytes!("../tests/fixtures/nif_render_sse.json")).unwrap(),
            ),
            textures: Arc::new(HashMap::new()),
            view: Default::default(),
            image: None,
            warnings: Arc::from(""),
            dependencies: Vec::new(),
            materials_read: false,
        }
    }

    #[test]
    fn warning_heavy_models_bound_display_text_and_share_it_between_views() {
        let warnings: Vec<_> = (0..19_000)
            .map(|i| format!("{i}: {}", "é".repeat(1100)))
            .collect();
        let mut model = fixture_model();
        model.warnings = warning_text(&warnings);
        assert_eq!(model.warnings.lines().count(), 65);
        assert!(model
            .warnings
            .ends_with("18936 additional warnings are not displayed."));
        assert!(model.warnings.chars().count() < 66 * 1025);
        assert!(Arc::ptr_eq(&model.warnings, &model.clone().warnings));
    }

    fn dds(color: [u8; 4]) -> Vec<u8> {
        let mut bytes = vec![0; 152];
        bytes[..4].copy_from_slice(b"DDS ");
        for (at, value) in [
            (4, 124u32),
            (8, 0x21007),
            (12, 1),
            (16, 1),
            (28, 1),
            (76, 32),
            (80, 4),
            (84, u32::from_le_bytes(*b"DX10")),
            (108, 0x401008),
            (128, 28),
            (132, 3),
            (140, 1),
        ] {
            bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes[148..].copy_from_slice(&color);
        bytes
    }

    fn archive(member: &str, bytes: &[u8]) -> Vec<u8> {
        let mut names = member.as_bytes().to_vec();
        names.push(0);
        let mut out = Vec::new();
        for word in [
            0x100u32,
            12 + names.len() as u32,
            1,
            bytes.len() as u32,
            0,
            0,
        ] {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out.extend(names);
        out.extend([0; 8]);
        out.extend(bytes);
        out
    }

    #[test]
    fn real_nif_helper_parses_every_native_fixture_and_rejects_invalid_input() {
        let helper = helper().expect(
            "Build crates/eidos-nif-preview and put its output directory on PATH before GUI tests",
        );
        let cancel = AtomicBool::new(false);
        for bytes in [
            include_bytes!("../../../crates/eidos-nif-preview/tests/fixtures/le-valid.nif")
                .as_slice(),
            include_bytes!("../../../crates/eidos-nif-preview/tests/fixtures/sse-valid.nif")
                .as_slice(),
            include_bytes!("../../../crates/eidos-nif-preview/tests/fixtures/fo3-valid.nif")
                .as_slice(),
            include_bytes!("../../../crates/eidos-nif-preview/tests/fixtures/fo4-valid.nif")
                .as_slice(),
            include_bytes!("../../../crates/eidos-nif-preview/tests/fixtures/ob-valid.nif")
                .as_slice(),
        ] {
            let scene = parse_with_helper(bytes, &helper, &cancel).unwrap();
            assert_eq!(scene.meshes.len(), 1);
            let image =
                nif_render::render(&scene, Default::default(), &HashMap::new(), &cancel).unwrap();
            assert!(image
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| *p != [24, 27, 34, 255]));
        }
        assert!(parse_with_helper(b"not a model", &helper, &cancel).is_err());
        assert!(
            parse_with_helper(b"unused", &helper, &AtomicBool::new(true))
                .unwrap_err()
                .contains("Cancelled")
        );
    }

    #[test]
    fn model_textures_use_current_loose_winners_then_checked_archive_members() {
        let member = "Textures/Synthetic/Diffuse.dds";
        let (mut app, root) =
            crate::test_support::data_app(&[(member, "placeholder")], &[(member, "placeholder")]);
        let loose = root.join("overwrite").join(member);
        let packed = root.join("mods/AAA/textures.bsa");
        std::fs::write(&loose, dds([0, 255, 0, 255])).unwrap();
        std::fs::remove_file(root.join("mods/AAA").join(member)).unwrap();
        std::fs::write(&packed, archive(member, &dds([255, 0, 0, 255]))).unwrap();
        let update_map = |app: &mut App| {
            let parts: Vec<_> = crate::conflict_layers(app)
                .unwrap()
                .into_iter()
                .map(|l| {
                    let files = eidos_conflicts::collect_files(&l.root);
                    (l, files)
                })
                .collect();
            app.conflicts = Some(eidos_conflicts::ConflictMap::build_with_archives_from(
                &parts,
                &[eidos_conflicts::ActiveArchive {
                    name: "textures.bsa".into(),
                    plugin: None,
                    order_uncertain: false,
                }],
            ));
            app.archive_sources.insert(
                packed.clone(),
                eidos_conflicts::archive_identity(&packed).unwrap(),
            );
            app.archive_completed_epoch = Some(app.archive_epoch.get());
        };
        update_map(&mut app);
        let mut model = fixture_model();
        let (requests, warnings) = texture_requests(&app, &model);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(requests.len(), 1);
        assert!(matches!(&requests[0].1, ProviderSource::Loose(path) if *path==loose));
        let (texture, dependency) = read_texture(&requests[0].1, &mut 0, &mut 0).unwrap();
        assert_eq!(texture.rgba, [0, 255, 0, 255]);
        model.dependencies.push(dependency);
        let preview = Preview::Nif {
            path: root.join("mesh.nif"),
            provenance: None,
            model,
        };
        assert!(dependencies_current(&preview));
        std::fs::remove_file(&loose).unwrap();
        assert!(!dependencies_current(&preview));
        assert!(matches!(
            change_view(preview, Default::default(), &AtomicBool::new(false)),
            Preview::Unsupported { .. }
        ));
        update_map(&mut app);
        let (requests, warnings) = texture_requests(&app, &fixture_model());
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(matches!(requests[0].1, ProviderSource::Archive(_)));
        let (texture, _) = read_texture(&requests[0].1, &mut 0, &mut 0).unwrap();
        assert_eq!(texture.rgba, [255, 0, 0, 255]);
        std::fs::write(&packed, b"changed archive").unwrap();
        assert!(read_texture(&requests[0].1, &mut 0, &mut 0).is_err());
        assert!(texture_requests(&app, &fixture_model()).0.is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn nif_controls_keep_original_source_and_view_provenance() {
        for archived in [false, true] {
            for replace_source in [false, true] {
                let (mut app, root) = crate::test_support::data_app(&[], &[]);
                let path = root.join(if archived { "models.bsa" } else { "mesh.nif" });
                std::fs::write(&path, b"source").unwrap();
                let _ = crate::file_preview::start(&mut app, path.clone(), None, None, None);
                let id = app.preview_pending.as_ref().unwrap().id;
                let content = Preview::Nif {
                    path: path.clone(),
                    provenance: None,
                    model: fixture_model(),
                };
                let preview = if archived {
                    Preview::Archive {
                        source: crate::archive_conflicts::MemberSource {
                            path: path.clone(),
                            member: "mesh.nif".into(),
                            identity: eidos_conflicts::archive_identity(&path).unwrap(),
                        },
                        content: Box::new(content),
                    }
                } else {
                    content
                };
                let _ = crate::file_preview::complete(&mut app, id, preview);
                let cached = app.preview.clone().unwrap();
                if replace_source {
                    std::fs::write(&path, b"replacement source").unwrap();
                } else {
                    crate::bump_views(&app);
                }
                let _ = crate::file_preview::start_nif(&mut app, path.clone(), Default::default());
                let id = app.preview_pending.as_ref().unwrap().id;
                let _ = crate::file_preview::complete(&mut app, id, cached);
                assert!(
                    app.preview.is_none(),
                    "stale NIF context; archived={archived}, replaced={replace_source}"
                );
                std::fs::remove_dir_all(root).unwrap();
            }
        }
    }

    /// A mouse drag asks for a view many times during one redraw. Restarting the
    /// redraw each time would show nothing until the mouse stops.
    #[test]
    fn a_view_asked_for_during_a_redraw_is_drawn_next() {
        let (mut app, root) = crate::test_support::data_app(&[], &[]);
        let path = root.join("mesh.nif");
        std::fs::write(&path, b"source").unwrap();
        let _ = crate::file_preview::start(&mut app, path.clone(), None, None, None);
        let pending = |app: &App| app.preview_pending.as_ref().map(|p| p.id);
        let model = fixture_model();
        let drawn = |yaw| {
            let mut model = model.clone();
            model.view.yaw = yaw;
            Preview::Nif {
                path: path.clone(),
                provenance: None,
                model,
            }
        };
        let id = pending(&app).unwrap();
        let _ = crate::file_preview::complete(&mut app, id, drawn(0.0));
        assert_eq!(pending(&app), None);

        let view = |yaw| nif_render::View {
            yaw,
            ..Default::default()
        };
        let _ = crate::file_preview::start_nif(&mut app, path.clone(), view(0.1));
        let first = pending(&app).unwrap();
        let cancel = crate::file_preview::pending_cancel(&app, first).unwrap();
        for yaw in [0.2, 0.3] {
            let _ = crate::file_preview::start_nif(&mut app, path.clone(), view(yaw));
        }
        assert_eq!(pending(&app), Some(first));
        assert!(!cancel.load(Ordering::Relaxed));

        // The first redraw is shown, then the last view asked for is drawn.
        let _ = crate::file_preview::complete(&mut app, first, drawn(0.1));
        let second = pending(&app).unwrap();
        assert_ne!(second, first);
        assert_eq!(shown_view(app.preview.as_ref().unwrap()), Some(view(0.3)));
        let _ = crate::file_preview::complete(&mut app, second, drawn(0.3));
        assert_eq!(pending(&app), None);

        // Another file still replaces a redraw at once.
        let _ = crate::file_preview::start_nif(&mut app, path.clone(), view(0.4));
        let cancel = crate::file_preview::pending_cancel(&app, pending(&app).unwrap()).unwrap();
        let _ = crate::file_preview::start(&mut app, root.join("other.nif"), None, None, None);
        assert!(cancel.load(Ordering::Relaxed));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn nif_texture_phase_and_late_replies_keep_the_original_request() {
        let (mut app, root) = crate::test_support::data_app(&[], &[]);
        let path = root.join("mesh.nif");
        std::fs::write(&path, b"source").unwrap();
        let _ = crate::file_preview::start(&mut app, path.clone(), None, None, None);
        let id = app.preview_pending.as_ref().unwrap().id;
        let cancel = crate::file_preview::pending_cancel(&app, id).unwrap();
        let preview = Preview::Nif {
            path: path.clone(),
            provenance: None,
            model: fixture_model(),
        };
        assert!(prepare_textures(&app, id, &preview).is_some());
        std::fs::write(&path, b"changed source").unwrap();
        assert!(prepare_textures(&app, id, &preview).is_none());

        let _ = crate::file_preview::start(&mut app, path.clone(), None, None, None);
        let next = app.preview_pending.as_ref().unwrap().id;
        assert!(cancel.load(Ordering::Relaxed));
        let _ = crate::file_preview::complete(&mut app, id, preview.clone());
        assert_eq!(app.preview_pending.as_ref().unwrap().id, next);
        app.preview_pending.take();
        app.preview = None;
        assert!(prepare_textures(&app, next, &preview).is_none());
        let _ = crate::file_preview::complete(&mut app, next, preview);
        assert!(app.preview.is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_4k_texture_with_mips_decodes_at_1024_and_leaves_budget_for_more() {
        // Before, mip 0 of a 4K texture took all 64 MiB and the next one was refused.
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("4k.dds");
        std::fs::write(&path, crate::dds_preview::tests::bc1_chain(4096, 4096)).unwrap();
        let mut input = 0;
        let mut pixels = 0;
        for _ in 0..2 {
            let (texture, _) = read_texture(
                &ProviderSource::Loose(path.clone()),
                &mut input,
                &mut pixels,
            )
            .unwrap();
            assert_eq!((texture.width, texture.height), (1024, 1024));
        }
        assert_eq!(pixels, 2 * 4 * 1024 * 1024);
    }

    #[test]
    fn failed_texture_reads_consume_their_attempted_budget() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("too-large.dds");
        std::fs::write(&path, [0; 32]).unwrap();
        let mut input = MAX_TEXTURE_INPUT - 16;
        let mut pixels = 0;
        assert!(read_texture(&ProviderSource::Loose(path), &mut input, &mut pixels).is_err());
        assert_eq!(
            input, MAX_TEXTURE_INPUT,
            "failed reads must not bypass the aggregate limit"
        );
        assert_eq!(pixels, 0);
    }

    /// Fallout 4 material: 63 fixed bytes (alpha 1 at byte 28, byte 48 is
    /// two-sided), the first string, then a second one the reader must not take.
    fn material(magic: &[u8; 4], version: u32, two_sided: bool, first: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0; 63];
        bytes[..4].copy_from_slice(magic);
        bytes[4..8].copy_from_slice(&version.to_le_bytes());
        bytes[28..32].copy_from_slice(&1f32.to_le_bytes());
        bytes[48] = two_sided.into();
        for text in [first, b"Synthetic\\Normal.dds".as_slice()] {
            bytes.extend((text.len() as u32 + 1).to_le_bytes());
            bytes.extend(text);
            bytes.push(0);
        }
        bytes
    }

    /// Writes the alpha (28), blend on and factors (32, 33, 37) and the alpha
    /// test (41 reference, 42 on) of a material.
    fn with_alpha(
        mut bytes: Vec<u8>,
        alpha: f32,
        blend: Option<(u32, u32)>,
        test: Option<u8>,
    ) -> Vec<u8> {
        bytes[28..32].copy_from_slice(&alpha.to_le_bytes());
        let (source, dest) = blend.unwrap_or((6, 7));
        bytes[32] = blend.is_some().into();
        bytes[33..37].copy_from_slice(&source.to_le_bytes());
        bytes[37..41].copy_from_slice(&dest.to_le_bytes());
        bytes[41] = test.unwrap_or(128);
        bytes[42] = test.is_some().into();
        bytes
    }

    fn file(diffuse: Option<&str>, two_sided: bool) -> MaterialFile {
        MaterialFile {
            diffuse: diffuse.map(Into::into),
            two_sided,
            blend: None,
            test: None,
            alpha: 1.0,
            palette: None,
        }
    }

    #[test]
    fn material_reader_takes_the_first_string_of_fallout_4_files_only() {
        let diffuse = b"Synthetic\\FromMaterial.dds";
        let name = "Synthetic\\FromMaterial.dds";
        let expected = file(Some(name), false);
        for (magic, version) in [(b"BGSM", 1), (b"BGSM", 2), (b"BGEM", 2)] {
            let bytes = material(magic, version, false, diffuse);
            assert_eq!(read_material(&bytes).as_ref(), Ok(&expected));
        }
        assert!(
            read_material(&material(b"BGSM", 2, true, diffuse))
                .unwrap()
                .two_sided
        );
        // An empty first string is legal (BGEM effects): no diffuse, no error.
        assert_eq!(
            read_material(&material(b"BGEM", 2, true, b"")),
            Ok(file(None, true))
        );
        let mut zero = material(b"BGEM", 2, false, diffuse);
        zero[63..67].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(read_material(&zero), Ok(file(None, false)));
        let cut = material(b"BGSM", 2, false, b"a.dds\0junk");
        assert_eq!(
            read_material(&cut).unwrap().diffuse.as_deref(),
            Some("a.dds")
        );

        // Alpha, blend factors (SRC_ALPHA 6, INV_SRC_ALPHA 7) and test reference.
        let alpha = |alpha, blend, test| {
            read_material(&with_alpha(
                material(b"BGSM", 2, false, diffuse),
                alpha,
                blend,
                test,
            ))
        };
        assert_eq!(
            alpha(0.68, Some((6, 7)), Some(128)),
            Ok(MaterialFile {
                blend: Some(237),
                test: Some(128),
                alpha: 0.68,
                ..file(Some(name), false)
            })
        );
        assert_eq!(alpha(1.0, Some((4, 1)), None).unwrap().blend, Some(41));
        assert_eq!(alpha(1.0, None, Some(0)).unwrap().test, Some(0));
        // Factors are checked only when the material blends.
        assert_eq!(
            alpha(1.0, Some((11, 7)), None),
            Err(t("nif_material_bad").to_string())
        );
        assert_eq!(
            alpha(1.0, Some((6, 11)), None),
            Err(t("nif_material_bad").to_string())
        );
        assert_eq!(alpha(1.0, Some((10, 10)), None).unwrap().blend, Some(341));
        let mut unused = with_alpha(material(b"BGSM", 2, false, diffuse), 1.0, None, None);
        unused[33..37].copy_from_slice(&11u32.to_le_bytes());
        assert_eq!(read_material(&unused), Ok(file(Some(name), false)));
        // A non-finite alpha is returned as stored; apply_material ignores it.
        assert!(alpha(f32::NAN, None, None).unwrap().alpha.is_nan());

        let bad = Err(t("nif_material_bad").to_string());
        for version in [0, 3, 20, 21] {
            assert_eq!(
                read_material(&material(b"BGSM", version, false, diffuse)),
                bad
            );
        }
        assert_eq!(read_material(&material(b"BGSX", 2, false, diffuse)), bad);
        assert_eq!(
            read_material(&material(b"BGSM", 2, false, b"\xff.dds")),
            Err(t("nif_material_encoding").to_string())
        );
        let mut huge = material(b"BGSM", 2, false, diffuse);
        huge[63..67].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(read_material(&huge), bad);
        let whole = material(b"BGSM", 2, false, diffuse);
        let end = 67 + diffuse.len() + 1;
        for len in 0..end {
            assert_eq!(read_material(&whole[..len]), bad, "{len} bytes");
        }
        assert_eq!(read_material(&whole[..end]), Ok(expected));
    }

    /// A BGSM or BGEM with GrayscaleToPaletteColor (byte 62): diffuse, normal,
    /// smooth/spec and `gradient`, then the palette scale and one bool.
    fn palette_material(magic: &[u8; 4], gradient: &[u8], scale: f32) -> Vec<u8> {
        let mut bytes = material(magic, 2, false, b"Synthetic\\FromMaterial.dds");
        bytes[62] = 1;
        for text in [b"Synthetic\\Specular.dds".as_slice(), gradient] {
            bytes.extend((text.len() as u32 + 1).to_le_bytes());
            bytes.extend(text);
            bytes.push(0);
        }
        bytes.extend(scale.to_le_bytes());
        bytes.push(0);
        bytes
    }

    #[test]
    fn material_reader_returns_the_bgsm_palette_and_drops_only_it_when_unusable() {
        let plain = file(Some("Synthetic\\FromMaterial.dds"), false);
        let read = |bytes: &[u8]| read_material(bytes).unwrap();
        let bytes = palette_material(b"BGSM", b"Synthetic\\Grad.dds", 0.25);
        let palette = |path: &str, scale| MaterialFile {
            palette: Some((path.into(), scale)),
            ..file(Some("Synthetic\\FromMaterial.dds"), false)
        };
        assert_eq!(read(&bytes), palette("Synthetic\\Grad.dds", 0.25));
        // The scale is returned as stored; the renderer clamps the row.
        let wide = palette_material(b"BGSM", b"Grad.dds\0junk", 1.5);
        assert_eq!(read(&wide), palette("Grad.dds", 1.5));
        // Byte 62 clear, a BGEM (other string order) or only two strings: no palette.
        let mut off = bytes.clone();
        off[62] = 0;
        assert_eq!(read(&off), plain);
        let bgem = palette_material(b"BGEM", b"Synthetic\\Grad.dds", 0.25);
        assert_eq!(read(&bgem).palette, None);
        let mut two = material(b"BGSM", 2, false, b"Synthetic\\FromMaterial.dds");
        two[62] = 1;
        assert_eq!(read(&two), plain);
        // A cut 3rd or 4th string or a tail shorter than 5 bytes keeps the diffuse.
        let third = 67 + 27 + 4 + 21;
        for len in third..bytes.len() {
            assert_eq!(read(&bytes[..len]), plain, "{len} bytes");
        }
        // Not finite, empty, not UTF-8 or longer than the file: no palette.
        for scale in [f32::NAN, f32::INFINITY] {
            assert_eq!(read(&palette_material(b"BGSM", b"Grad.dds", scale)), plain);
        }
        for gradient in [b"".as_slice(), b"\xff.dds"] {
            assert_eq!(read(&palette_material(b"BGSM", gradient, 0.25)), plain);
        }
        let mut huge = bytes.clone();
        let fourth = third + 4 + 23;
        huge[fourth..fourth + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(read(&huge), plain);
    }

    const BGSM: &str = "Materials/Synthetic/Triangle.bgsm";

    fn loose_map(app: &mut App) {
        let parts: Vec<_> = crate::conflict_layers(app)
            .unwrap()
            .into_iter()
            .map(|l| {
                let files = eidos_conflicts::collect_files(&l.root);
                (l, files)
            })
            .collect();
        app.conflicts = Some(eidos_conflicts::ConflictMap::build_with_archives_from(
            &parts,
            &[],
        ));
        app.archive_completed_epoch = Some(app.archive_epoch.get());
    }

    /// Loose material, its green diffuse and the red NIF slot 0 texture.
    fn fo4_app(material: &[u8]) -> (App, PathBuf) {
        let from_material = "Textures/Synthetic/FromMaterial.dds";
        let slot0 = "Textures/Synthetic/Diffuse.dds";
        let (mut app, root) =
            crate::test_support::data_app(&[(BGSM, ""), (from_material, ""), (slot0, "")], &[]);
        let mod_root = root.join("mods/AAA");
        std::fs::write(mod_root.join(BGSM), material).unwrap();
        std::fs::write(mod_root.join(from_material), dds([0, 255, 0, 255])).unwrap();
        std::fs::write(mod_root.join(slot0), dds([255, 0, 0, 255])).unwrap();
        loose_map(&mut app);
        (app, root)
    }

    fn fo4_model(double_sided: bool) -> Model {
        let json = include_str!("../tests/fixtures/nif_render_fo4.json").replace(
            "\"double_sided\":true",
            &format!("\"double_sided\":{double_sided}"),
        );
        Model {
            scene: Arc::new(nif_render::parse(json.as_bytes()).unwrap()),
            ..fixture_model()
        }
    }

    #[test]
    fn fo4_material_diffuse_replaces_the_nif_slot_and_falls_back_when_unusable() {
        let (mut app, root) = fo4_app(&material(b"BGSM", 2, true, b"Synthetic\\FromMaterial.dds"));
        let bgsm = root.join("mods/AAA").join(BGSM);
        let cancel = AtomicBool::new(false);
        let mut model = fo4_model(false);
        let (requests, warnings) = material_requests(&app, &model);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(matches!(&requests[..], [(key, ProviderSource::Loose(path))]
            if key == "materials/synthetic/triangle.bgsm" && *path == bgsm));
        next_phase(&app, &model)(&mut model, &cancel);
        assert!(model.materials_read && model.image.is_none());
        let mesh = &model.scene.meshes[0];
        assert_eq!(
            mesh.diffuse_key(),
            Some("textures/synthetic/frommaterial.dds")
        );
        assert!(mesh.material.double_sided);
        assert!(model.dependencies.iter().any(|(path, _)| *path == bgsm));
        assert!(!model
            .scene
            .warnings
            .iter()
            .any(|w| w.starts_with("materials/")));
        next_phase(&app, &model)(&mut model, &cancel);
        assert_eq!(
            model.textures["textures/synthetic/frommaterial.dds"].rgba,
            [0, 255, 0, 255]
        );
        assert!(model.image.as_ref().is_some_and(Result::is_ok));

        // Missing, not a material, and an empty first string: slot 0 stays.
        for (bytes, warning, two_sided) in [
            (None, Some(t("nif_material_missing")), false),
            (
                Some(b"BGSM not a material".to_vec()),
                Some(t("nif_material_bad")),
                false,
            ),
            (Some(material(b"BGEM", 2, true, b"")), None, true),
        ] {
            match bytes {
                Some(bytes) => std::fs::write(&bgsm, bytes),
                None => std::fs::remove_file(&bgsm),
            }
            .unwrap();
            loose_map(&mut app);
            let mut model = fo4_model(false);
            next_phase(&app, &model)(&mut model, &cancel);
            assert!(model.materials_read);
            let mesh = &model.scene.meshes[0];
            assert_eq!(mesh.diffuse_key(), Some("textures/synthetic/diffuse.dds"));
            assert_eq!(mesh.material.double_sided, two_sided);
            let found: Vec<_> = model
                .scene
                .warnings
                .iter()
                .filter(|w| w.starts_with("materials/"))
                .cloned()
                .collect();
            let expected: Vec<_> = warning
                .map(|w| format!("materials/synthetic/triangle.bgsm: {w}"))
                .into_iter()
                .collect();
            assert_eq!(found, expected);
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    /// The fo4 fixture with these alpha flags, alpha 1 and, without `slot0`, no
    /// NIF texture.
    fn fo4_scene(alpha_flags: u16, slot0: bool) -> nif_render::Scene {
        let mut json = include_str!("../tests/fixtures/nif_render_fo4.json")
            .replace("\"alpha\":0.5", "\"alpha\":1")
            .replace(
                "\"alpha_flags\":4845",
                &format!("\"alpha_flags\":{alpha_flags}"),
            );
        if !slot0 {
            json = json.replace("textures\\\\synthetic\\\\diffuse.dds", "");
        }
        let scene = nif_render::parse(json.as_bytes()).unwrap();
        let material = &scene.meshes[0].material;
        assert_eq!((material.alpha_flags, material.alpha), (alpha_flags, 1.0));
        assert_eq!(scene.meshes[0].diffuse_key().is_some(), slot0);
        scene
    }

    #[test]
    fn fo4_material_alpha_test_and_blend_are_only_added_to_the_nif_settings() {
        let apply = |flags: u16, slot0: bool, material: MaterialFile| {
            let mut mesh = fo4_scene(flags, slot0).meshes.remove(0);
            let mut warnings = Vec::new();
            apply_material(&mut mesh, &material, &mut warnings);
            (mesh.material, warnings)
        };
        let textured = |blend, test| MaterialFile {
            blend,
            test,
            alpha: 0.5,
            ..file(Some("textures/synthetic/frommaterial.dds"), false)
        };
        // Test greater with the material reference, blending with its factors.
        let (material, warnings) = apply(0, true, textured(Some(237), Some(128)));
        assert_eq!(
            (material.alpha_flags, material.alpha_threshold),
            (4845, 128)
        );
        // A textured shape keeps the NIF alpha.
        assert_eq!(material.alpha, 1.0);
        assert!(warnings.is_empty(), "{warnings:?}");
        // No material test or blend: the NIF flags and threshold stay.
        let (material, _) = apply(0, true, textured(None, None));
        assert_eq!((material.alpha_flags, material.alpha_threshold), (0, 42));
        // A NIF test with function ALWAYS (748, CK SCOL copies) becomes greater.
        let (material, _) = apply(748, true, textured(None, Some(90)));
        assert_eq!((material.alpha_flags, material.alpha_threshold), (4844, 90));
        // A NIF test with function LESS (1536) is replaced too.
        let (material, _) = apply(1536, true, textured(None, Some(90)));
        assert_eq!((material.alpha_flags, material.alpha_threshold), (4608, 90));
        // A NIF that blends keeps its factors: multiply (ZERO, SRC_COLOR) stays.
        let (material, _) = apply(67, true, textured(Some(41), None));
        assert_eq!(material.alpha_flags, 67);
        // The material never turns off a NIF test or blend.
        let (material, _) = apply(4845, true, textured(None, None));
        assert_eq!(material.alpha_flags, 4845);
        // Factors the renderer approximates get the same warning as NIF ones.
        let (material, warnings) = apply(0, true, textured(Some(101), None));
        assert_eq!(material.alpha_flags, 101);
        assert_eq!(warnings, [tf("nif_block_blend", &[("block", &3)])]);

        // Untextured blended cards take the material alpha, clamped to 0..1.
        let card = |alpha, blend| MaterialFile {
            blend,
            alpha,
            ..file(None, false)
        };
        for (flags, slot0, material, expected) in [
            (237, false, card(0.68, None), 0.68),
            (237, false, card(3.0, None), 1.0),
            (237, false, card(-1.0, None), 0.0),
            (237, false, card(f32::NAN, None), 1.0),
            (237, false, card(f32::INFINITY, None), 1.0),
            // The material's own blend counts.
            (0, false, card(0.6, Some(237)), 0.6),
            // Not blended, or textured by the NIF slot 0: the alpha stays.
            (0, false, card(0.5, None), 1.0),
            (237, true, card(0.5, None), 1.0),
            // Textured by the material: the NIF alpha stays.
            (
                237,
                false,
                MaterialFile {
                    alpha: 0.5,
                    ..file(Some("textures/synthetic/frommaterial.dds"), false)
                },
                1.0,
            ),
        ] {
            let (result, _) = apply(flags, slot0, material);
            assert_eq!(result.alpha, expected, "{flags} {slot0}");
        }
    }

    #[test]
    fn fo4_material_alpha_test_cuts_out_and_material_blend_shows_the_background() {
        let cancel = AtomicBool::new(false);
        // Texel alpha 10 of 255 on a NIF shape without alpha flags.
        let draw = |bytes: Vec<u8>| {
            let (app, root) = fo4_app(&bytes);
            std::fs::write(
                root.join("mods/AAA/Textures/Synthetic/FromMaterial.dds"),
                dds([0, 255, 0, 10]),
            )
            .unwrap();
            let mut model = Model {
                scene: Arc::new(fo4_scene(0, true)),
                ..fixture_model()
            };
            next_phase(&app, &model)(&mut model, &cancel);
            next_phase(&app, &model)(&mut model, &cancel);
            assert_eq!(model.textures.len(), 1);
            let frame =
                nif_render::render(&model.scene, Default::default(), &model.textures, &cancel)
                    .unwrap();
            std::fs::remove_dir_all(root).unwrap();
            frame
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| **p != [24, 27, 34, 255])
                .copied()
                .collect::<Vec<_>>()
        };
        let bgsm = |blend, test| {
            with_alpha(
                material(b"BGSM", 2, false, b"Synthetic\\FromMaterial.dds"),
                1.0,
                blend,
                test,
            )
        };
        // Alpha 10 is not greater than 128: every pixel is cut out.
        assert!(draw(bgsm(Some((6, 7)), Some(128))).is_empty());
        // Blending alone: green at 10/255 over the background, G at most 36.
        let blended = draw(bgsm(Some((6, 7)), None));
        assert!(!blended.is_empty() && blended.iter().all(|p| p[1] <= 36));
        // Without both the texel is opaque: G is at least 255 * 0.3 light.
        let opaque = draw(bgsm(None, None));
        assert!(!opaque.is_empty() && opaque.iter().all(|p| p[1] >= 76));
    }

    #[test]
    fn fo4_palette_material_colors_its_diffuse_through_the_gradient() {
        let cancel = AtomicBool::new(false);
        let grad = "textures/synthetic/grad.dds";
        // The material diffuse is green; the gradient file, when present, is blue.
        let draw = |gradient: &[u8], present: bool| {
            let (mut app, root) = fo4_app(&palette_material(b"BGSM", gradient, 0.25));
            let path = root.join("mods/AAA/Textures/Synthetic/Grad.dds");
            if present {
                std::fs::write(&path, dds([0, 0, 255, 255])).unwrap();
                loose_map(&mut app);
            }
            let mut model = Model {
                scene: Arc::new(fo4_scene(0, true)),
                ..fixture_model()
            };
            next_phase(&app, &model)(&mut model, &cancel);
            let keys: Vec<_> = texture_requests(&app, &model)
                .0
                .into_iter()
                .map(|(key, _)| key)
                .collect();
            next_phase(&app, &model)(&mut model, &cancel);
            let frame =
                nif_render::render(&model.scene, Default::default(), &model.textures, &cancel)
                    .unwrap();
            let drawn: Vec<_> = frame
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| **p != [24, 27, 34, 255])
                .copied()
                .collect();
            assert!(!drawn.is_empty());
            let read = model.dependencies.iter().any(|(p, _)| *p == path);
            std::fs::remove_dir_all(root).unwrap();
            (model, keys, drawn, read)
        };
        // An absolute exporter path is cut to its textures folder, like slot 0.
        let absolute = b"C:\\Projects\\Fallout4\\Build\\PC\\Data\\Textures\\Synthetic\\Grad.dds";
        let (model, keys, drawn, read) = draw(absolute, true);
        assert_eq!(model.scene.meshes[0].palette(), Some((grad, 0.25)));
        // Diffuse textures come first under the cap.
        assert_eq!(keys, ["textures/synthetic/frommaterial.dds", grad]);
        assert!(read && model.textures.contains_key(grad));
        assert!(drawn.iter().all(|p| p[0] == 0 && p[1] == 0 && p[2] >= 76));
        // A missing gradient keeps the remap colour with the texture warning.
        let (model, _, drawn, _) = draw(absolute, false);
        let missing = format!("{grad}: {}", t("nif_texture_missing"));
        assert!(model.warnings.contains(&missing), "{}", model.warnings);
        assert!(drawn.iter().all(|p| p[0] == 0 && p[1] >= 76 && p[2] == 0));
        // A gradient path that cannot be keyed costs only the palette.
        let (model, keys, drawn, _) = draw(b"..\\Grad.dds", true);
        assert_eq!(model.scene.meshes[0].palette(), None);
        assert_eq!(keys, ["textures/synthetic/frommaterial.dds"]);
        let bad = format!(
            "materials/synthetic/triangle.bgsm: {}",
            t("nif_texture_path_relative")
        );
        assert!(
            model.scene.warnings.contains(&bad),
            "{:?}",
            model.scene.warnings
        );
        assert!(drawn.iter().all(|p| p[0] == 0 && p[1] >= 76 && p[2] == 0));
    }

    #[test]
    fn fo4_material_phase_runs_first_and_a_changed_material_discards_the_preview() {
        let (mut app, root) = fo4_app(&material(b"BGSM", 2, false, b"Synthetic\\FromMaterial.dds"));
        let path = root.join("mesh.nif");
        std::fs::write(&path, b"source").unwrap();
        let bgsm = root.join("mods/AAA").join(BGSM);
        let cancel = AtomicBool::new(false);
        for change_material in [false, true] {
            let _ = crate::file_preview::start(&mut app, path.clone(), None, None, None);
            let id = app.preview_pending.as_ref().unwrap().id;
            let mut preview = Preview::Nif {
                path: path.clone(),
                provenance: None,
                model: fo4_model(true),
            };
            // Call 1 is the material phase: new diffuse key, no image yet.
            assert!(prepare_textures(&app, id, &preview).is_some());
            let model = model_mut(&mut preview).unwrap();
            next_phase(&app, model)(model, &cancel);
            assert!(model.materials_read && model.image.is_none() && model.textures.is_empty());
            assert_eq!(
                model.scene.meshes[0].diffuse_key(),
                Some("textures/synthetic/frommaterial.dds")
            );
            // A one-sided material does not cull a two-sided NIF shape.
            assert!(model.scene.meshes[0].material.double_sided);
            if change_material {
                std::fs::write(&bgsm, material(b"BGSM", 2, false, b"Other.dds")).unwrap();
                assert!(prepare_textures(&app, id, &preview).is_none());
                let _ = crate::file_preview::complete(&mut app, id, preview);
                assert!(app.preview.is_none());
                assert_eq!(app.status.as_deref(), Some(t("preview_discarded")));
                continue;
            }
            // Call 2 is the texture phase, which renders.
            assert!(prepare_textures(&app, id, &preview).is_some());
            let model = model_mut(&mut preview).unwrap();
            next_phase(&app, model)(model, &cancel);
            assert_eq!(model.textures.len(), 1);
            assert!(model.image.as_ref().is_some_and(Result::is_ok));
            // Call 3 has nothing left to do.
            assert!(prepare_textures(&app, id, &preview).is_none());
            let _ = crate::file_preview::complete(&mut app, id, preview);
            assert!(app.preview.is_some());
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}
