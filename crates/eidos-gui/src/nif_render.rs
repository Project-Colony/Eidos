//! Bounded static NIF preview; input is the bundled helper's versioned JSON.
use crate::{t, tf};
use serde::{
    de::{self, SeqAccess, Visitor},
    Deserialize, Deserializer,
};
use std::{
    collections::{HashMap, HashSet},
    fmt,
    marker::PhantomData,
    sync::atomic::{AtomicBool, Ordering},
};

pub(crate) const WIDTH: u32 = 640;
pub(crate) const HEIGHT: u32 = 420;
pub(crate) const MAX_TEXTURE_SIDE: u32 = 4096;
pub(crate) const MAX_TEXTURE_BYTES: usize = 64 * 1024 * 1024;
const MAX_JSON: usize = 64 * 1024 * 1024;
const MAX_VERTICES: usize = 250_000;
const MAX_TRIANGLES: usize = 500_000;
const MAX_MESHES: usize = 1024;
const MAX_PIXEL_WORK: usize = 32_000_000;
const BACKGROUND: [u8; 4] = [24, 27, 34, 255];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Bounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Material {
    pub shader: String,
    /// Fallout 4 BGSM/BGEM path named by the shader, else empty. The default
    /// lets a protocol 1 helper reach the version check below.
    #[serde(default)]
    pub file: String,
    #[serde(deserialize_with = "limited::<_, _, 16>")]
    pub textures: Vec<String>,
    pub alpha: f32,
    pub double_sided: bool,
    pub alpha_flags: u16,
    pub alpha_threshold: u8,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mesh {
    pub block: u32,
    pub name: String,
    pub block_type: String,
    #[serde(deserialize_with = "limited::<_, _, MAX_VERTICES>")]
    positions: Vec<[f64; 3]>,
    #[serde(deserialize_with = "limited::<_, _, MAX_VERTICES>")]
    normals: Vec<[f64; 3]>,
    #[serde(deserialize_with = "limited::<_, _, MAX_VERTICES>")]
    uvs: Vec<[f64; 2]>,
    /// Per-vertex alpha (Fallout 3 and New Vegas), else empty. The default
    /// lets a protocol 1 helper reach the version check.
    #[serde(default, deserialize_with = "limited::<_, _, MAX_VERTICES>")]
    alphas: Vec<f32>,
    #[serde(deserialize_with = "limited::<_, _, MAX_TRIANGLES>")]
    triangles: Vec<[u32; 3]>,
    pub material: Material,
    #[serde(skip)]
    diffuse_key: Option<String>,
    #[serde(skip)]
    material_key: Option<String>,
    #[serde(skip)]
    palette: Option<(String, f32)>,
}
impl Mesh {
    /// Normalized slot 0 path, set by `parse` when the path is usable.
    pub(crate) fn diffuse_key(&self) -> Option<&str> {
        self.diffuse_key.as_deref()
    }
    /// Replaces the slot 0 key with a material file's diffuse texture.
    pub(crate) fn set_diffuse_key(&mut self, key: String) {
        self.diffuse_key = Some(key);
    }
    /// Normalized `materials/...` key of `material.file`, set by `parse`.
    pub(crate) fn material_key(&self) -> Option<&str> {
        self.material_key.as_deref()
    }
    /// Normalized gradient key and palette scale of a Fallout 4 BGSM with
    /// GrayscaleToPaletteColor, set from the material file.
    pub(crate) fn palette(&self) -> Option<(&str, f32)> {
        self.palette
            .as_ref()
            .map(|(key, scale)| (key.as_str(), *scale))
    }
    pub(crate) fn set_palette(&mut self, key: String, scale: f32) {
        self.palette = Some((key, scale));
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scene {
    version: u32,
    nif_version: String,
    user_version: u32,
    stream_version: u32,
    pub bounds: Option<Bounds>,
    #[serde(deserialize_with = "meshes")]
    pub meshes: Vec<Mesh>,
    #[serde(deserialize_with = "limited::<_, _, 20000>")]
    pub warnings: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct View {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    /// Offset of the model right and up, in bounding radii.
    pub pan: [f32; 2],
    pub wireframe: bool,
}
impl View {
    /// Frame pixels per bounding radius.
    fn scale(self) -> f32 {
        HEIGHT as f32 * 0.425 * self.zoom.clamp(0.1, 10.0)
    }
    /// Moves the model by that many frame pixels, right and down.
    pub(crate) fn moved(self, right: f32, down: f32) -> Self {
        let scale = self.scale();
        let [x, y] = self.pan;
        Self {
            // Far enough to bring any edge to the middle, not to lose the model.
            pan: [x + right / scale, y - down / scale].map(|v| v.clamp(-1.5, 1.5)),
            ..self
        }
    }
}
impl Default for View {
    fn default() -> Self {
        Self {
            yaw: 0.5,
            pitch: 0.45,
            zoom: 1.0,
            pan: [0.0; 2],
            wireframe: false,
        }
    }
}

#[derive(Debug)]
pub(crate) struct Texture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
#[derive(Debug)]
pub(crate) struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

// ponytail: bounded serde sequences reuse the existing JSON parser; no second parser.
fn limited<'de, D, T, const MAX: usize>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Items<T, const MAX: usize>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>, const MAX: usize> Visitor<'de> for Items<T, MAX> {
        type Value = Vec<T>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "at most {MAX} items")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut out = Vec::new();
            while let Some(item) = seq.next_element()? {
                if out.len() == MAX {
                    return Err(de::Error::custom(t("nif_sequence_limit")));
                }
                out.push(item);
            }
            Ok(out)
        }
    }
    deserializer.deserialize_seq(Items::<T, MAX>(PhantomData))
}

fn meshes<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Mesh>, D::Error> {
    struct Meshes;
    impl<'de> Visitor<'de> for Meshes {
        type Value = Vec<Mesh>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("bounded static meshes")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let (mut vertices, mut triangles) = (0, 0);
            let mut out = Vec::new();
            while let Some(mesh) = seq.next_element::<Mesh>()? {
                // Reject mismatched arrays before retaining another mesh, so
                // malformed normals/UVs cannot bypass the aggregate vertex cap.
                if mesh.positions.is_empty()
                    || mesh.normals.len() != mesh.positions.len()
                    || (!mesh.uvs.is_empty() && mesh.uvs.len() != mesh.positions.len())
                    || (!mesh.alphas.is_empty() && mesh.alphas.len() != mesh.positions.len())
                {
                    return Err(de::Error::custom(t("nif_inconsistent_counts")));
                }
                vertices += mesh.positions.len();
                triangles += mesh.triangles.len();
                if out.len() == MAX_MESHES || vertices > MAX_VERTICES || triangles > MAX_TRIANGLES {
                    return Err(de::Error::custom(t("nif_scene_limit")));
                }
                out.push(mesh);
            }
            Ok(out)
        }
    }
    deserializer.deserialize_seq(Meshes)
}

pub(crate) fn normalize_texture_path(path: &str) -> Result<String, String> {
    normalize_data_path(path, "textures")
}

/// Archive map key of a file under `Data/<root>`, rooted the way OpenMW,
/// BodySlide and fo76utils do it: a path naming a `root` folder is cut to it
/// (`Data\Textures\a.dds`, absolute exporter paths), any other relative path
/// gets `root/` in front. The key is only looked up in the archive map; the
/// file that opens is the provider's own path, so a cut absolute path reads
/// nothing outside Data.
pub(crate) fn normalize_data_path(path: &str, root: &str) -> Result<String, String> {
    if path.is_empty() || path.len() > 4096 || path.chars().any(char::is_control) {
        return Err(t("nif_bad_texture_path").into());
    }
    let path = path.replace('\\', "/").to_ascii_lowercase();
    let mut parts: Vec<&str> = path
        .split('/')
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    match parts.iter().position(|p| *p == root) {
        Some(first) => drop(parts.drain(..first)),
        // Tested on the full string: dropping empty parts hides the slash.
        None if path.starts_with('/') => return Err(t("nif_texture_path_relative").into()),
        None => parts.insert(0, root),
    }
    if parts.contains(&"..") {
        return Err(t("nif_texture_path_relative").into());
    }
    if parts.iter().any(|p| p.contains(':')) {
        return Err(t("nif_bad_texture_path").into());
    }
    if parts.len() < 2 {
        return Err(t("nif_empty_texture_path").into());
    }
    let mut key = parts.join("/");
    // Engines load the .dds of a .tga or .bmp name, and only DDS is decoded here.
    if root == "textures" {
        if let Some(dot) = key
            .rfind('.')
            .filter(|&dot| dot > key.rfind('/').unwrap_or(0))
        {
            key.replace_range(dot.., ".dds");
        }
    }
    // Keeps the result idempotent: the root and the extension can add bytes.
    if key.len() > 4096 {
        return Err(t("nif_bad_texture_path").into());
    }
    Ok(key)
}

fn finite(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite() && v.abs() <= 1e9)
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

pub(crate) fn parse(bytes: &[u8]) -> Result<Scene, String> {
    if bytes.len() > MAX_JSON {
        return Err(t("nif_json_too_big").into());
    }
    let mut scene: Scene =
        serde_json::from_slice(bytes).map_err(|e| tf("nif_bad_json", &[("error", &e)]))?;
    if scene.version != 2 {
        return Err(t("nif_helper_mismatch").into());
    }
    // Oblivion, Fallout 3 and New Vegas, Skyrim LE and SE, Fallout 4.
    if !matches!(
        (
            scene.nif_version.as_str(),
            scene.user_version,
            scene.stream_version
        ),
        ("20.0.0.4", 10 | 11, 11)
            | ("20.0.0.5", 11, 11)
            | ("20.2.0.7", 11, 14..=34)
            | ("20.2.0.7", 12, 83 | 100 | 130)
    ) {
        return Err(t("nif_unsupported_version").into());
    }
    if scene.warnings.iter().any(|s| s.len() > 4096) {
        return Err(t("nif_warning_too_long").into());
    }
    let mut actual = Bounds {
        min: [f64::INFINITY; 3],
        max: [f64::NEG_INFINITY; 3],
    };
    let mut vertex_count = 0;
    let mut blocks = HashSet::new();
    for mesh in &mut scene.meshes {
        if mesh.block >= 20000
            || !blocks.insert(mesh.block)
            || mesh.name.len() > 4096
            || mesh.block_type.len() > 128
            || mesh.material.shader.len() > 128
            // Same shape types as the helper's supported set (eidos-nif-preview/main.cpp).
            || ![
                "NiTriShape",
                "NiTriStrips",
                "BSTriShape",
                "BSSegmentedTriShape",
                "BSSubIndexTriShape",
                "BSMeshLODTriShape",
            ]
            .contains(&mesh.block_type.as_str())
        {
            return Err(t("nif_unsupported_block").into());
        }
        if mesh.positions.is_empty()
            || mesh.normals.len() != mesh.positions.len()
            || (!mesh.uvs.is_empty() && mesh.uvs.len() != mesh.positions.len())
            || (!mesh.alphas.is_empty() && mesh.alphas.len() != mesh.positions.len())
        {
            return Err(t("nif_inconsistent_counts").into());
        }
        if !mesh.material.alpha.is_finite()
            || mesh.alphas.iter().any(|a| !(0.0..=1.0).contains(a))
            // nif.xml: lighting shader alpha 0..128; pixels clamp the product.
            || !(0.0..=128.0).contains(&mesh.material.alpha)
            || mesh.material.textures.iter().any(|s| s.len() > 4096)
            || mesh.material.file.len() > 4096
        {
            return Err(t("nif_bad_material").into());
        }
        vertex_count += mesh.positions.len();
        for p in &mesh.positions {
            if !finite(p) {
                return Err(t("nif_bad_position").into());
            }
            for (axis, value) in p.iter().enumerate() {
                actual.min[axis] = actual.min[axis].min(*value);
                actual.max[axis] = actual.max[axis].max(*value);
            }
        }
        if mesh
            .normals
            .iter()
            .any(|n| !finite(n) || dot(*n, *n) < 1e-20)
            || mesh.uvs.iter().any(|uv| !finite(uv))
        {
            return Err(t("nif_bad_normal_uv").into());
        }
        if mesh
            .triangles
            .iter()
            .flatten()
            .any(|&i| i as usize >= mesh.positions.len())
        {
            return Err(t("nif_triangle_range").into());
        }
        if let Some(path) = mesh.material.textures.first().filter(|s| !s.is_empty()) {
            match normalize_texture_path(path) {
                Ok(key) => mesh.diffuse_key = Some(key),
                Err(e) => scene.warnings.push(tf(
                    "nif_block_texture_omitted",
                    &[("block", &mesh.block), ("error", &e)],
                )),
            }
            if mesh.uvs.is_empty() {
                scene
                    .warnings
                    .push(tf("nif_block_no_uvs", &[("block", &mesh.block)]));
            }
        }
        if !mesh.material.file.is_empty() {
            match normalize_data_path(&mesh.material.file, "materials") {
                Ok(key) => mesh.material_key = Some(key),
                Err(_) => scene
                    .warnings
                    .push(tf("nif_block_material_omitted", &[("block", &mesh.block)])),
            }
        }
        let flags = mesh.material.alpha_flags;
        if mesh.material.alpha < 1.0 && flags & 1 == 0 {
            scene
                .warnings
                .push(tf("nif_block_opacity", &[("block", &mesh.block)]));
        }
        if flags & 1 != 0 && blend_function(flags).is_none() {
            scene
                .warnings
                .push(tf("nif_block_blend", &[("block", &mesh.block)]));
        }
        if flags & 0xa000 != 0 {
            scene
                .warnings
                .push(tf("nif_block_alpha_sorter", &[("block", &mesh.block)]));
        }
    }
    match (&scene.bounds, vertex_count) {
        (None, 0) => {}
        (Some(bounds), n) if n > 0 && finite(&bounds.min) && finite(&bounds.max) => {
            for axis in 0..3 {
                if bounds.min[axis] != actual.min[axis] || bounds.max[axis] != actual.max[axis] {
                    return Err(t("nif_bounds_mismatch").into());
                }
            }
            scene.bounds = Some(actual);
        }
        _ => return Err(t("nif_bounds_missing").into()),
    }
    scene.warnings.push(t("nif_preview_note").into());
    Ok(scene)
}

#[derive(Clone, Copy)]
struct Vertex {
    screen: [f32; 3],
    uv: [f64; 2],
    light: f32,
    alpha: f32,
}
struct Triangle {
    mesh: usize,
    indices: [u32; 3],
    bbox: [u16; 4],
    area: f64,
    depth: f32,
    order: u32,
}

fn cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err(t("nif_render_cancelled").into())
    } else {
        Ok(())
    }
}
fn edge(a: [f32; 3], b: [f32; 3], p: [f32; 3]) -> f64 {
    let (ax, ay, bx, by) = (a[0] as f64, a[1] as f64, b[0] as f64, b[1] as f64);
    // Reversing an edge negates the same coefficients, so neighboring faces
    // cannot both include a shared pixel through independent rounding.
    (ay - by) * p[0] as f64 + (bx - ax) * p[1] as f64 + (ax * by - ay * bx)
}
fn top_left(a: [f32; 3], b: [f32; 3]) -> bool {
    b[1] < a[1] || (b[1] == a[1] && b[0] > a[0])
}
fn blends(material: &Material) -> bool {
    material.alpha_flags & 1 != 0 || material.alpha < 1.0
}
fn alpha_blend(source: f32, alpha: f32, dest: f32) -> f32 {
    source * alpha + dest * (1.0 - alpha)
}
// Source and destination factors of NiAlphaProperty flags, by nif.xml
// AlphaFunction code (ONE 0, ZERO 1, SRC_COLOR 2, DEST_COLOR 4, SRC_ALPHA 6,
// INV_SRC_ALPHA 7). Other pairs fall back to alpha_blend with nif_block_blend.
pub(crate) fn blend_function(flags: u16) -> Option<fn(f32, f32, f32) -> f32> {
    let function: fn(f32, f32, f32) -> f32 = match ((flags >> 1) & 15, (flags >> 5) & 15) {
        (6, 7) => alpha_blend,
        (6, 0) => |source, alpha, dest| dest + source * alpha,
        (0, 0) => |source, _, dest| dest + source,
        (1, 2) | (4, 1) => |source, _, dest| dest * source / 255.0,
        _ => return None,
    };
    Some(function)
}

// NiAlphaProperty bit layout/test enums: niftools/nifxml AlphaFlags/TestFunction.
fn alpha_passes(material: &Material, alpha: u8) -> bool {
    if material.alpha_flags & 0x200 == 0 {
        return true;
    }
    let threshold = material.alpha_threshold;
    match (material.alpha_flags >> 10) & 7 {
        0 => true,
        1 => alpha < threshold,
        2 => alpha == threshold,
        3 => alpha <= threshold,
        4 => alpha > threshold,
        5 => alpha != threshold,
        6 => alpha >= threshold,
        _ => false,
    }
}

fn validate_textures(textures: &HashMap<String, Texture>) -> Result<(), String> {
    if textures.len() > MAX_MESHES {
        return Err(t("nif_texture_count").into());
    }
    let mut total = 0;
    for (key, texture) in textures {
        if normalize_texture_path(key)? != *key {
            return Err(t("nif_texture_keys").into());
        }
        if texture.width == 0
            || texture.height == 0
            || texture.width > MAX_TEXTURE_SIDE
            || texture.height > MAX_TEXTURE_SIDE
        {
            return Err(t("nif_texture_dimensions").into());
        }
        let bytes = texture.width as usize * texture.height as usize * 4;
        if texture.rgba.len() != bytes {
            return Err(t("nif_texture_rgba").into());
        }
        if bytes > MAX_TEXTURE_BYTES - total {
            return Err(t("nif_textures_total").into());
        }
        total += bytes;
    }
    Ok(())
}

fn sample(texture: &Texture, uv: [f64; 2]) -> [u8; 4] {
    // ponytail: nearest repeated sampling; add filtering only if preview quality needs it.
    let x = (uv[0].rem_euclid(1.0) * texture.width as f64) as usize;
    let y = (uv[1].rem_euclid(1.0) * texture.height as f64) as usize;
    let i = (y.min(texture.height as usize - 1) * texture.width as usize
        + x.min(texture.width as usize - 1))
        * 4;
    [
        texture.rgba[i],
        texture.rgba[i + 1],
        texture.rgba[i + 2],
        texture.rgba[i + 3],
    ]
}

/// Greyscale-to-palette colour (Fallout 4 BGSM, as NifSkope's fo4_default.frag):
/// the texel's green picks the gradient column, the palette scale its row. Both
/// clamp to the edge, where `sample` would wrap scale 1.0 to row 0. The texel
/// alpha is kept, so the alpha test and blending do not change.
// shortcut: vertex colour R row offset (NifSkope: scale - (1 - R)) is not in the
// protocol, taken as 1; 607 shapes in 416 files have mean R < 0.9.
fn palette_color(gradient: &Texture, scale: f32, texel: [u8; 4]) -> [u8; 4] {
    let at = |t: f32, n: u32| ((t.clamp(0.0, 1.0) * n as f32) as usize).min(n as usize - 1);
    let i = (at(scale, gradient.height) * gradient.width as usize
        + at(texel[1] as f32 / 255.0, gradient.width))
        * 4;
    [
        gradient.rgba[i],
        gradient.rgba[i + 1],
        gradient.rgba[i + 2],
        texel[3],
    ]
}

pub(crate) fn render(
    scene: &Scene,
    view: View,
    textures: &HashMap<String, Texture>,
    cancel: &AtomicBool,
) -> Result<Frame, String> {
    cancelled(cancel)?;
    let [pan_x, pan_y] = view.pan;
    if ![view.yaw, view.pitch, view.zoom, pan_x, pan_y]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(t("nif_camera_finite").into());
    }
    validate_textures(textures)?;
    let bounds = scene.bounds.as_ref().ok_or(t("nif_no_geometry"))?;
    if scene.meshes.iter().all(|m| m.triangles.is_empty()) {
        return Err(t("nif_no_triangles").into());
    }
    let center = std::array::from_fn::<_, 3, _>(|i| (bounds.min[i] + bounds.max[i]) * 0.5);
    let extent = std::array::from_fn::<_, 3, _>(|i| (bounds.max[i] - bounds.min[i]) * 0.5);
    let radius = dot(extent, extent).sqrt();
    let radius = if radius > 0.0 { radius } else { 1.0 };
    let yaw = view.yaw.rem_euclid(std::f32::consts::TAU) as f64;
    let pitch = view
        .pitch
        .clamp(-std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2) as f64;
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let right = [cy, sy, 0.0];
    let up = [-sp * sy, sp * cy, cp];
    let front = [cp * sy, -cp * cy, sp];
    let scale = view.scale() as f64;
    let middle = [
        WIDTH as f64 * 0.5 + pan_x as f64 * scale,
        HEIGHT as f64 * 0.5 - pan_y as f64 * scale,
    ];
    let mut vertices = Vec::with_capacity(scene.meshes.len());
    for mesh in &scene.meshes {
        let mut projected = Vec::with_capacity(mesh.positions.len());
        for (i, p) in mesh.positions.iter().enumerate() {
            if i % 1024 == 0 {
                cancelled(cancel)?;
            }
            let p = std::array::from_fn(|a| (p[a] - center[a]) / radius);
            let normal = mesh.normals[i];
            let cosine = dot(normal, front) / dot(normal, normal).sqrt();
            let light = 0.3
                + 0.7
                    * if mesh.material.double_sided {
                        cosine.abs()
                    } else {
                        cosine.max(0.0)
                    };
            projected.push(Vertex {
                screen: [
                    (middle[0] + dot(p, right) * scale) as f32,
                    (middle[1] - dot(p, up) * scale) as f32,
                    dot(p, front) as f32,
                ],
                uv: mesh.uvs.get(i).copied().unwrap_or_default(),
                light: light as f32,
                alpha: mesh.alphas.get(i).copied().unwrap_or(1.0),
            });
        }
        vertices.push(projected);
    }
    let (mut opaque, mut transparent) = (Vec::new(), Vec::new());
    let (mut work, mut order) = (0usize, 0u32);
    for (mi, mesh) in scene.meshes.iter().enumerate() {
        for ids in &mesh.triangles {
            if order % 256 == 0 {
                cancelled(cancel)?;
            }
            order += 1;
            let mut ids = *ids;
            let mut p = ids.map(|i| vertices[mi][i as usize].screen);
            let mut area = edge(p[0], p[1], p[2]);
            if area.abs() < 1e-6 || (area > 0.0 && !mesh.material.double_sided) {
                continue;
            }
            if area < 0.0 {
                ids.swap(1, 2);
                p.swap(1, 2);
                area = -area;
            }
            let xmin = p
                .iter()
                .map(|v| v[0])
                .fold(f32::INFINITY, f32::min)
                .floor()
                .clamp(0.0, WIDTH as f32) as u16;
            let xmax = p
                .iter()
                .map(|v| v[0])
                .fold(f32::NEG_INFINITY, f32::max)
                .ceil()
                .clamp(0.0, WIDTH as f32) as u16;
            let ymin = p
                .iter()
                .map(|v| v[1])
                .fold(f32::INFINITY, f32::min)
                .floor()
                .clamp(0.0, HEIGHT as f32) as u16;
            let ymax = p
                .iter()
                .map(|v| v[1])
                .fold(f32::NEG_INFINITY, f32::max)
                .ceil()
                .clamp(0.0, HEIGHT as f32) as u16;
            if xmin == xmax || ymin == ymax {
                continue;
            }
            // ponytail: cap bounding-box work before rasterizing, not elapsed time.
            let pixels = (xmax - xmin) as usize * (ymax - ymin) as usize;
            if pixels > MAX_PIXEL_WORK - work {
                return Err(t("nif_pixel_limit").into());
            }
            work += pixels;
            let triangle = Triangle {
                mesh: mi,
                indices: ids,
                bbox: [xmin, xmax, ymin, ymax],
                area,
                depth: (p[0][2] + p[1][2] + p[2][2]) / 3.0,
                order,
            };
            if blends(&mesh.material) {
                transparent.push(triangle);
            } else {
                opaque.push(triangle);
            }
        }
    }
    // ponytail: triangle-center sorting is bounded at 500k triangles; intersecting
    // transparent surfaces need a different transparency algorithm for exactness.
    transparent.sort_unstable_by(|a, b| a.depth.total_cmp(&b.depth).then(a.order.cmp(&b.order)));
    cancelled(cancel)?;
    let mut frame = Frame {
        width: WIDTH,
        height: HEIGHT,
        rgba: vec![0; WIDTH as usize * HEIGHT as usize * 4],
    };
    for pixel in frame.rgba.as_chunks_mut::<4>().0 {
        pixel.copy_from_slice(&BACKGROUND);
    }
    let mut depth = vec![f32::NEG_INFINITY; WIDTH as usize * HEIGHT as usize];
    for triangle in opaque.iter().chain(&transparent) {
        let mesh = &scene.meshes[triangle.mesh];
        let material = &mesh.material;
        let translucent = blends(material);
        // Wireframe lines keep alpha blending so a multiply card does not hide them.
        let composite = blend_function(material.alpha_flags)
            .filter(|_| material.alpha_flags & 1 != 0 && !view.wireframe)
            .unwrap_or(alpha_blend);
        let texture = mesh
            .diffuse_key
            .as_ref()
            .and_then(|k| textures.get(k))
            .filter(|_| !mesh.uvs.is_empty());
        let palette = mesh
            .palette
            .as_ref()
            .and_then(|(key, scale)| Some((textures.get(key)?, *scale)));
        let v = triangle
            .indices
            .map(|i| vertices[triangle.mesh][i as usize]);
        let p = v.map(|v| v.screen);
        let inclusive = [
            top_left(p[1], p[2]),
            top_left(p[2], p[0]),
            top_left(p[0], p[1]),
        ];
        let edge_length = [
            ((p[1][0] - p[2][0]).powi(2) + (p[1][1] - p[2][1]).powi(2)).sqrt(),
            ((p[2][0] - p[0][0]).powi(2) + (p[2][1] - p[0][1]).powi(2)).sqrt(),
            ((p[0][0] - p[1][0]).powi(2) + (p[0][1] - p[1][1]).powi(2)).sqrt(),
        ];
        for y in triangle.bbox[2] as usize..triangle.bbox[3] as usize {
            cancelled(cancel)?;
            for x in triangle.bbox[0] as usize..triangle.bbox[1] as usize {
                let point = [x as f32 + 0.5, y as f32 + 0.5, 0.0];
                let e = [
                    edge(p[1], p[2], point),
                    edge(p[2], p[0], point),
                    edge(p[0], p[1], point),
                ];
                if e.iter()
                    .zip(inclusive)
                    .any(|(&value, include)| value < 0.0 || (value == 0.0 && !include))
                {
                    continue;
                }
                let w = e.map(|e| e / triangle.area);
                let z = (0..3).map(|i| w[i] * p[i][2] as f64).sum::<f64>() as f32;
                let index = y * WIDTH as usize + x;
                if z <= depth[index] {
                    continue;
                }
                let uv = std::array::from_fn(|axis| (0..3).map(|i| w[i] * v[i].uv[axis]).sum());
                let color = texture.map_or([160, 168, 180, 255], |texture| {
                    let texel = sample(texture, uv);
                    palette.map_or(texel, |(gradient, scale)| {
                        palette_color(gradient, scale, texel)
                    })
                });
                let vertex_alpha = (0..3).map(|i| w[i] * v[i].alpha as f64).sum::<f64>() as f32;
                let alpha =
                    (color[3] as f32 / 255.0 * material.alpha * vertex_alpha).clamp(0.0, 1.0);
                if !alpha_passes(material, (alpha * 255.0).round() as u8)
                    || (translucent && alpha == 0.0)
                {
                    continue;
                }
                let boundary = e
                    .iter()
                    .zip(edge_length)
                    .any(|(&distance, length)| distance <= length as f64 * 0.85);
                if view.wireframe && translucent && !boundary {
                    continue;
                }
                let light = (0..3)
                    .map(|i| w[i] * v[i].light as f64)
                    .sum::<f64>()
                    .clamp(0.0, 1.0) as f32;
                for channel in 0..3 {
                    let source = if view.wireframe {
                        if boundary {
                            [220, 230, 245][channel] as f32
                        } else {
                            BACKGROUND[channel] as f32
                        }
                    } else {
                        color[channel] as f32 * light
                    };
                    let dest = &mut frame.rgba[index * 4 + channel];
                    *dest = (if translucent {
                        composite(source, alpha, *dest as f32)
                    } else {
                        source
                    })
                    .round()
                    .clamp(0.0, 255.0) as u8;
                }
                if !translucent {
                    depth[index] = z;
                }
            }
        }
    }
    cancelled(cancel)?;
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn mesh(z: f64, texture: &str, alpha: f32) -> Value {
        json!({"block": 4, "name":"Triangle", "block_type":"NiTriShape",
            "positions":[[-1.0,-1.0,z],[1.0,-1.0,z],[0.0,1.0,z]],
            "normals":[[0,0,1],[0,0,1],[0,0,1]], "uvs":[[0,0],[0,0],[0,0]], "triangles":[[0,1,2]],
            "material":{"shader":"BSLightingShaderProperty", "file":"", "textures":[texture], "alpha":alpha,
            "double_sided":false, "alpha_flags":if alpha < 1.0 {237} else {0}, "alpha_threshold":127}})
    }
    fn source(mut meshes: Vec<Value>) -> Value {
        for (i, mesh) in meshes.iter_mut().enumerate() {
            mesh["block"] = json!(i);
        }
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for mesh in &meshes {
            for p in mesh["positions"].as_array().unwrap() {
                for axis in 0..3 {
                    let v = p[axis].as_f64().unwrap();
                    min[axis] = min[axis].min(v);
                    max[axis] = max[axis].max(v);
                }
            }
        }
        json!({"version":2,"nif_version":"20.2.0.7","user_version":12,"stream_version":83,
            "bounds": if meshes.is_empty() { Value::Null } else { json!({"min":min,"max":max}) }, "meshes":meshes,"warnings":[]})
    }
    fn scene(meshes: Vec<Value>) -> Scene {
        parse(&serde_json::to_vec(&source(meshes)).unwrap()).unwrap()
    }
    fn top() -> View {
        View {
            yaw: 0.0,
            pitch: std::f32::consts::FRAC_PI_2,
            ..View::default()
        }
    }
    fn textures(colors: &[(&str, [u8; 4])]) -> HashMap<String, Texture> {
        colors
            .iter()
            .map(|(key, rgba)| {
                (
                    normalize_texture_path(key).unwrap(),
                    Texture {
                        width: 1,
                        height: 1,
                        rgba: rgba.to_vec(),
                    },
                )
            })
            .collect()
    }
    fn pixel(frame: &Frame, x: usize, y: usize) -> [u8; 4] {
        frame.rgba[(y * WIDTH as usize + x) * 4..][..4]
            .try_into()
            .unwrap()
    }

    #[test]
    fn opaque_center_and_background_match_hand_derived_pixels() {
        let scene = scene(vec![mesh(0.0, "blue.dds", 1.0)]);
        let frame = render(
            &scene,
            top(),
            &textures(&[("blue.dds", [0, 0, 255, 255])]),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!((frame.width, frame.height), (640, 420));
        assert_eq!(pixel(&frame, 320, 210), [0, 0, 255, 255]);
        assert_eq!(pixel(&frame, 0, 0), BACKGROUND);
    }

    #[test]
    fn panning_moves_the_model_by_frame_pixels_at_any_zoom() {
        let scene = scene(vec![mesh(0.0, "blue.dds", 1.0)]);
        let draw = |view| {
            let textures = textures(&[("blue.dds", [0, 0, 255, 255])]);
            render(&scene, view, &textures, &AtomicBool::new(false)).unwrap()
        };
        for zoom in [0.5, 1.0] {
            let view = View { zoom, ..top() };
            let (still, moved) = (draw(view), draw(view.moved(40.0, 25.0)));
            for (x, y) in [(320, 210), (300, 200), (340, 215)] {
                assert_eq!(pixel(&moved, x + 40, y + 25), pixel(&still, x, y));
            }
        }
        // Never so far that the model cannot be brought back.
        assert_eq!(top().moved(1e9, 1e9).pan, [1.5, -1.5]);
        let bad = View {
            pan: [f32::NAN, 0.0],
            ..top()
        };
        assert!(render(&scene, bad, &HashMap::new(), &AtomicBool::new(false)).is_err());
    }

    #[test]
    fn malformed_indices_bounds_and_versions_are_rejected() {
        let input = source(vec![mesh(0.0, "", 1.0)]);
        for (nif, user, stream) in [
            ("20.0.0.4", 10, 11),
            ("20.0.0.4", 11, 11),
            ("20.0.0.5", 11, 11),
            ("20.2.0.7", 11, 14),
            ("20.2.0.7", 11, 34),
            ("20.2.0.7", 12, 83),
            ("20.2.0.7", 12, 100),
            ("20.2.0.7", 12, 130),
        ] {
            let mut good = input.clone();
            good["nif_version"] = json!(nif);
            good["user_version"] = json!(user);
            good["stream_version"] = json!(stream);
            assert!(parse(&serde_json::to_vec(&good).unwrap()).is_ok());
        }
        for (field, value) in [
            ("version", json!(3)),
            ("nif_version", json!("4.0.0.2")),
            ("user_version", json!(13)),
            ("stream_version", json!(131)),
            ("bounds", json!({"min":[0,0,0],"max":[1,1,1]})),
        ] {
            let mut bad = input.clone();
            bad[field] = value;
            assert!(parse(&serde_json::to_vec(&bad).unwrap()).is_err());
        }
        // A protocol 1 helper has no material file and no alphas; it must get
        // the mismatch message instead of a JSON error.
        let mut old = input.clone();
        old["version"] = json!(1);
        old["meshes"][0]["material"]
            .as_object_mut()
            .unwrap()
            .remove("file");
        assert_eq!(
            parse(&serde_json::to_vec(&old).unwrap()).unwrap_err(),
            t("nif_helper_mismatch")
        );
        let mut long = input.clone();
        long["meshes"][0]["material"]["file"] = json!("m".repeat(4097));
        assert!(parse(&serde_json::to_vec(&long).unwrap()).is_err());
        // A material path that cannot be keyed is a warning, not a failure.
        let mut drive = input.clone();
        drive["meshes"][0]["material"]["file"] = json!("C:\\Armor\\a.bgsm");
        let scene = parse(&serde_json::to_vec(&drive).unwrap()).unwrap();
        assert_eq!(scene.meshes[0].material_key(), None);
        assert!(scene
            .warnings
            .contains(&tf("nif_block_material_omitted", &[("block", &0)])));
        let mut bad = input;
        bad["meshes"][0]["triangles"] = json!([[0, 1, 9]]);
        assert!(parse(&serde_json::to_vec(&bad).unwrap()).is_err());
    }

    #[test]
    fn native_fixtures_preserve_world_geometry_and_texture_slots() {
        // Every game names the diffuse texture in slot 0; Oblivion has no
        // normal map slot.
        for (json, kind, normal_slot) in [
            (
                include_bytes!("../tests/fixtures/nif_render_le.json").as_slice(),
                "NiTriShape",
                true,
            ),
            (
                include_bytes!("../tests/fixtures/nif_render_sse.json").as_slice(),
                "BSTriShape",
                true,
            ),
            (
                include_bytes!("../tests/fixtures/nif_render_fo3.json").as_slice(),
                "NiTriShape",
                true,
            ),
            (
                include_bytes!("../tests/fixtures/nif_render_fo4.json").as_slice(),
                "BSSubIndexTriShape",
                true,
            ),
            (
                include_bytes!("../tests/fixtures/nif_render_ob.json").as_slice(),
                "NiTriShape",
                false,
            ),
        ] {
            let scene = parse(json).unwrap();
            assert_eq!(scene.meshes.len(), 1);
            let mesh = &scene.meshes[0];
            assert_eq!(mesh.block_type, kind);
            assert_eq!(
                mesh.positions,
                [[10.0, 22.0, 30.0], [10.0, 24.0, 30.0], [8.0, 22.0, 30.0]]
            );
            assert_eq!(mesh.triangles, [[0, 1, 2]]);
            assert!(mesh.alphas.is_empty());
            assert_eq!(mesh.material.textures.len() > 1, normal_slot);
            if normal_slot {
                assert_eq!(mesh.material.textures[1], "textures\\synthetic\\normal.dds");
            }
            assert_eq!(
                mesh.diffuse_key.as_deref(),
                Some("textures/synthetic/diffuse.dds")
            );
            // Only Fallout 4 names a BGSM; the helper leaves `file` empty elsewhere.
            assert_eq!(
                mesh.material_key(),
                (kind == "BSSubIndexTriShape").then_some("materials/synthetic/triangle.bgsm")
            );
            let frame = render(&scene, top(), &HashMap::new(), &AtomicBool::new(false)).unwrap();
            assert!(frame
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| *p != BACKGROUND));
        }
    }

    #[test]
    fn opaque_occlusion_and_transparent_sorting_match_independent_colors() {
        let maps = textures(&[("red", [255, 0, 0, 255]), ("blue", [0, 0, 255, 255])]);
        for reversed in [false, true] {
            let mut meshes = vec![mesh(0.4, "red", 1.0), mesh(-0.4, "blue", 1.0)];
            if reversed {
                meshes.reverse();
            }
            let frame = render(&scene(meshes), top(), &maps, &AtomicBool::new(false)).unwrap();
            assert_eq!(pixel(&frame, 320, 210), [255, 0, 0, 255]);
            let mut meshes = vec![mesh(0.4, "red", 0.5), mesh(-0.4, "blue", 0.5)];
            if reversed {
                meshes.reverse();
            }
            let frame = render(&scene(meshes), top(), &maps, &AtomicBool::new(false)).unwrap();
            // Blue over [24,27,34], then red, each at one-half opacity.
            assert_eq!(pixel(&frame, 320, 210), [134, 7, 73, 255]);
        }
        let frame = render(
            &scene(vec![mesh(0.4, "red", 1.0), mesh(-0.4, "blue", 0.5)]),
            top(),
            &maps,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(pixel(&frame, 320, 210), [255, 0, 0, 255]);
    }

    #[test]
    fn alpha_test_wrap_and_shared_edges_have_golden_pixels() {
        let expectations = [
            [true, true, true],
            [true, false, false],
            [false, true, false],
            [true, true, false],
            [false, false, true],
            [true, false, true],
            [false, true, true],
            [false, false, false],
        ];
        for (mode, expected) in expectations.iter().enumerate() {
            for (alpha, passes) in [64, 127, 128].into_iter().zip(expected) {
                let mut triangle = mesh(0.0, "blue", 1.0);
                triangle["material"]["alpha_flags"] = json!(512 | (mode << 10));
                let frame = render(
                    &scene(vec![triangle]),
                    top(),
                    &textures(&[("blue", [0, 0, 255, alpha])]),
                    &AtomicBool::new(false),
                )
                .unwrap();
                assert_eq!(
                    pixel(&frame, 320, 210),
                    if *passes {
                        [0, 0, 255, 255]
                    } else {
                        BACKGROUND
                    }
                );
            }
        }
        let mut triangle = mesh(0.0, "tiles", 1.0);
        triangle["uvs"] = json!([[-0.25, 1.25], [-0.25, 1.25], [-0.25, 1.25]]);
        let tiles = HashMap::from([(
            "textures/tiles".into(),
            Texture {
                width: 2,
                height: 2,
                rgba: vec![
                    255, 0, 0, 255, 0, 255, 0, 64, 0, 0, 255, 255, 255, 255, 255, 255,
                ],
            },
        )]);
        let frame = render(
            &scene(vec![triangle.clone()]),
            top(),
            &tiles,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(
            pixel(&frame, 320, 210),
            [0, 255, 0, 255],
            "opaque material ignores texture alpha without flags"
        );
        triangle["material"]["alpha_flags"] = json!(4608); // test enabled, greater
        let frame = render(
            &scene(vec![triangle.clone()]),
            top(),
            &tiles,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(pixel(&frame, 320, 210), BACKGROUND);
        triangle["material"]["alpha_threshold"] = json!(42);
        let frame = render(
            &scene(vec![triangle]),
            top(),
            &tiles,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(pixel(&frame, 320, 210), [0, 255, 0, 255]);
        let mut quad = mesh(0.0, "red", 0.5);
        quad["positions"] = json!([[-1, -1, 0], [1, -1, 0], [1, 1, 0], [-1, 1, 0]]);
        quad["normals"] = json!([[0, 0, 1], [0, 0, 1], [0, 0, 1], [0, 0, 1]]);
        quad["uvs"] = json!([]);
        quad["triangles"] = json!([[0, 1, 2], [0, 2, 3]]);
        // Missing UVs intentionally use neutral [160,168,180]. The shared
        // diagonal receives one blend, not two and not a crack.
        let frame = render(
            &scene(vec![quad]),
            top(),
            &HashMap::new(),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(pixel(&frame, 320, 209), [92, 98, 107, 255]);
    }

    #[test]
    fn vertex_alpha_scales_blended_pixels_and_is_validated() {
        // Untextured and blended, like a Fallout 3 shadow card.
        let card = |alphas: Option<Value>, alpha: f32| {
            let mut card = mesh(0.0, "", alpha);
            card["material"]["alpha_flags"] = json!(237);
            if let Some(alphas) = alphas {
                card["alphas"] = alphas;
            }
            card
        };
        let draw = |mesh: Value| {
            render(
                &scene(vec![mesh]),
                top(),
                &HashMap::new(),
                &AtomicBool::new(false),
            )
            .unwrap()
        };
        let plain = draw(card(None, 1.0));
        assert_eq!(pixel(&plain, 320, 210), [160, 168, 180, 255]);
        assert_eq!(draw(card(Some(json!([1, 1, 1])), 1.0)).rgba, plain.rgba);
        assert_eq!(
            pixel(&draw(card(Some(json!([0, 0, 0])), 1.0)), 320, 210),
            BACKGROUND
        );
        // Vertex alpha 0.5 blends like material alpha 0.5.
        assert_eq!(
            draw(card(Some(json!([0.5, 0.5, 0.5])), 1.0)).rgba,
            draw(card(None, 0.5)).rgba
        );
        let reject = |alphas: Value| {
            parse(&serde_json::to_vec(&source(vec![card(Some(alphas), 1.0)])).unwrap()).unwrap_err()
        };
        assert!(reject(json!([1, 1])).contains(t("nif_inconsistent_counts")));
        assert_eq!(reject(json!([1, 1.5, 1])), t("nif_bad_material"));
        assert_eq!(reject(json!([1, -0.5, 1])), t("nif_bad_material"));
        // A protocol 1 helper prints no alphas and gets the mismatch message.
        let mut old = source(vec![card(None, 1.0)]);
        old["version"] = json!(1);
        assert_eq!(
            parse(&serde_json::to_vec(&old).unwrap()).unwrap_err(),
            t("nif_helper_mismatch")
        );
    }

    #[test]
    fn material_alpha_above_one_scales_texture_alpha_before_the_clamp() {
        let draw = |alpha: f32| {
            let mut card = mesh(0.0, "decal", alpha);
            card["material"]["alpha_flags"] = json!(237);
            let maps = textures(&[("decal", [200, 100, 50, 64])]);
            let frame = render(&scene(vec![card]), top(), &maps, &AtomicBool::new(false)).unwrap();
            pixel(&frame, 320, 210)
        };
        // 64 / 255 * 3.5 = 0.878: source * 0.878 + BACKGROUND * 0.122.
        assert_eq!(draw(3.5), [179, 91, 48, 255]);
        assert_ne!(draw(1.0), draw(3.5));
        // The product is clamped to 1, so 128 draws the texel opaque.
        assert_eq!(draw(128.0), [200, 100, 50, 255]);
    }

    #[test]
    fn palette_gradient_colors_the_texel_by_its_green_and_the_scale() {
        // Columns follow the texel's green, rows the scale. The gradient is 2
        // wide and 3 tall so a width/height swap reads another texel: row 0
        // blue, green; row 1 yellow, cyan; row 2 black, red.
        let draw = |texel: [u8; 4], flags: u16, scale: Option<f32>, gradient: bool| {
            let mut card = mesh(0.0, "remap", 1.0);
            card["material"]["alpha_flags"] = json!(flags);
            let mut scene = scene(vec![card]);
            if let Some(scale) = scale {
                scene.meshes[0].set_palette("textures/grad.dds".into(), scale);
            }
            let mut maps = textures(&[("remap", texel)]);
            if gradient {
                let rgba = [
                    [0, 0, 255, 255],
                    [0, 255, 0, 255],
                    [255, 255, 0, 255],
                    [0, 255, 255, 255],
                    [0, 0, 0, 255],
                    [255, 0, 0, 255],
                ];
                maps.insert(
                    "textures/grad.dds".into(),
                    Texture {
                        width: 2,
                        height: 3,
                        rgba: rgba.concat(),
                    },
                );
            }
            let frame = render(&scene, top(), &maps, &AtomicBool::new(false)).unwrap();
            pixel(&frame, 320, 210)
        };
        let remap = [200, 255, 40, 255];
        // Scale 1.0 reads the last row; wrapping would read row 0 (green).
        assert_eq!(draw(remap, 0, Some(1.0), true), [255, 0, 0, 255]);
        assert_eq!(draw(remap, 0, Some(1.5), true), [255, 0, 0, 255]);
        assert_eq!(draw(remap, 0, Some(0.25), true), [0, 255, 0, 255]);
        assert_eq!(draw(remap, 0, Some(0.5), true), [0, 255, 255, 255]);
        assert_eq!(
            draw([200, 0, 40, 255], 0, Some(0.5), true),
            [255, 255, 0, 255]
        );
        assert_eq!(draw(remap, 0, Some(-1.0), true), [0, 255, 0, 255]);
        assert_eq!(draw([200, 0, 40, 255], 0, Some(1.0), true), [0, 0, 0, 255]);
        // Green 127 / 255 falls in column 0, 128 / 255 in column 1.
        assert_eq!(draw([0, 127, 0, 255], 0, Some(0.0), true), [0, 0, 255, 255]);
        assert_eq!(draw([0, 128, 0, 255], 0, Some(0.0), true), [0, 255, 0, 255]);
        // The texel alpha still decides the test (greater than 127).
        let test = 0x200 | 4 << 10;
        assert_eq!(draw([200, 255, 40, 0], test, Some(1.0), true), BACKGROUND);
        assert_eq!(
            draw([200, 255, 40, 200], test, Some(1.0), true),
            [255, 0, 0, 255]
        );
        // A missing gradient or no palette keeps the remap colour.
        assert_eq!(draw(remap, 0, Some(1.0), false), remap);
        assert_eq!(draw(remap, 0, None, true), remap);
    }

    #[test]
    fn additive_and_multiply_blend_factors_composite_like_the_engine() {
        let maps = textures(&[
            ("white", [255, 255, 255, 255]),
            ("black", [0, 0, 0, 255]),
            ("half", [255, 255, 255, 128]),
            ("grey", [100, 100, 100, 128]),
            ("tint", [128, 64, 255, 128]),
        ]);
        let card = |z: f64, texture: &str, flags: u16| {
            let mut card = mesh(z, texture, 1.0);
            card["material"]["alpha_flags"] = json!(flags);
            card
        };
        let draw = |meshes: Vec<Value>| {
            let frame = render(&scene(meshes), top(), &maps, &AtomicBool::new(false)).unwrap();
            pixel(&frame, 320, 210)
        };
        // SRC_ALPHA/ONE (4109 on vanilla glows) adds source times alpha.
        assert_eq!(draw(vec![card(0.0, "black", 4109)]), BACKGROUND);
        assert_eq!(draw(vec![card(0.0, "half", 4109)]), [152, 155, 162, 255]);
        // ONE/ONE adds the source whatever its alpha.
        assert_eq!(draw(vec![card(0.0, "grey", 1)]), [124, 127, 134, 255]);
        // ZERO/SRC_COLOR and DEST_COLOR/ZERO multiply what lies behind by the
        // source color; alpha plays no part.
        for flags in [67, 41] {
            assert_eq!(
                draw(vec![card(-0.4, "white", 0), card(0.4, "tint", flags)]),
                [128, 64, 255, 255]
            );
            // Untextured: the background times [160,168,180]/255.
            assert_eq!(draw(vec![card(0.0, "", flags)]), [15, 18, 24, 255]);
        }
        // Wireframe lines of a multiply card stay alpha blended, so visible.
        let wire = |flags: u16| {
            let view = View {
                wireframe: true,
                ..top()
            };
            let scene = scene(vec![card(0.0, "tint", flags)]);
            render(&scene, view, &maps, &AtomicBool::new(false))
                .unwrap()
                .rgba
        };
        assert_eq!(wire(67), wire(237));
        // Factors without the blend bit are ignored: material alpha 0.5 blends.
        let faded = |flags: u16| {
            let mut card = mesh(0.0, "white", 0.5);
            card["material"]["alpha_flags"] = json!(flags);
            draw(vec![card])
        };
        assert_eq!(faded(12), faded(0));
        // Only factor pairs drawn approximately are reported.
        let warned = |flags: u16| {
            scene(vec![card(0.0, "", flags)])
                .warnings
                .contains(&tf("nif_block_blend", &[("block", &0)]))
        };
        for flags in [237, 4109, 1, 67, 41, 0, 512] {
            assert!(!warned(flags), "{flags}");
        }
        // SRC_COLOR/ONE and SRC_ALPHA/DEST_ALPHA keep alpha blending.
        for flags in [5, 269] {
            assert!(warned(flags), "{flags}");
            assert_eq!(
                draw(vec![card(0.0, "half", flags)]),
                draw(vec![card(0.0, "half", 237)])
            );
        }
    }

    #[test]
    fn orbit_zoom_wireframe_backfaces_and_degenerates_are_bounded() {
        let basic = scene(vec![mesh(0.0, "", 1.0)]);
        let maps = HashMap::new();
        let cancel = AtomicBool::new(false);
        let solid = render(&basic, top(), &maps, &cancel).unwrap();
        let count = |f: &Frame| {
            f.rgba
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| **p != BACKGROUND)
                .count()
        };
        assert_eq!(pixel(&solid, 320, 210), [160, 168, 180, 255]);
        let mut tiny = mesh(0.0, "", 1.0);
        tiny["positions"] = json!([[-1e-15, -1e-15, 0], [1e-15, -1e-15, 0], [0, 1e-15, 0]]);
        assert_eq!(
            render(&scene(vec![tiny]), top(), &maps, &cancel)
                .unwrap()
                .rgba,
            solid.rgba
        );
        let zoom = render(&basic, View { zoom: 2.0, ..top() }, &maps, &cancel).unwrap();
        assert!(count(&zoom) > count(&solid) * 2);
        let orbit = render(
            &basic,
            View {
                yaw: 1.2,
                pitch: 0.45,
                ..top()
            },
            &maps,
            &cancel,
        )
        .unwrap();
        assert_ne!(orbit.rgba, solid.rgba);
        let wire = render(
            &basic,
            View {
                wireframe: true,
                ..top()
            },
            &maps,
            &cancel,
        )
        .unwrap();
        assert_eq!(pixel(&wire, 320, 210), BACKGROUND);
        assert!(count(&wire) > 100 && count(&wire) < count(&solid) / 8);
        let mut reversed = mesh(0.0, "", 1.0);
        reversed["triangles"] = json!([[0, 2, 1]]);
        let back = render(&scene(vec![reversed.clone()]), top(), &maps, &cancel).unwrap();
        assert_eq!(count(&back), 0);
        reversed["material"]["double_sided"] = json!(true);
        let two_sided = render(&scene(vec![reversed]), top(), &maps, &cancel).unwrap();
        assert_eq!(two_sided.rgba, solid.rgba);
        let mut flat = mesh(0.0, "", 1.0);
        flat["positions"] = json!([[0, 0, 0], [0, 0, 0], [0, 0, 0]]);
        assert_eq!(
            count(&render(&scene(vec![flat]), top(), &maps, &cancel).unwrap()),
            0
        );
        assert!(render(
            &basic,
            View {
                zoom: f32::NAN,
                ..top()
            },
            &maps,
            &cancel
        )
        .is_err());
        assert_eq!(
            render(
                &basic,
                View {
                    zoom: 100.0,
                    ..top()
                },
                &maps,
                &cancel
            )
            .unwrap()
            .rgba,
            render(
                &basic,
                View {
                    zoom: 10.0,
                    ..top()
                },
                &maps,
                &cancel
            )
            .unwrap()
            .rgba
        );
    }

    #[test]
    fn malformed_layout_numbers_paths_and_allocation_limits_are_rejected() {
        let input = source(vec![mesh(0.0, "", 1.0)]);
        for (field, value) in [
            ("normals", json!([])),
            ("normals", json!([[0, 0, 0], [0, 0, 1], [0, 0, 1]])),
            ("uvs", json!([[0, 0]])),
            ("positions", json!([[1e10, 0, 0], [0, 0, 0], [1, 1, 0]])),
        ] {
            let mut bad = input.clone();
            bad["meshes"][0][field] = value;
            assert!(parse(&serde_json::to_vec(&bad).unwrap()).is_err());
        }
        // nif.xml allows lighting shader alpha up to 128.
        for (alpha, accepted) in [(-0.1, false), (3.5, true), (128.0, true), (128.5, false)] {
            let mut material = input.clone();
            material["meshes"][0]["material"]["alpha"] = json!(alpha);
            assert_eq!(
                parse(&serde_json::to_vec(&material).unwrap()).is_ok(),
                accepted,
                "{alpha}"
            );
        }
        let mut bad = input;
        bad["meshes"][0]["material"]["textures"] = json!(["../outside.dds"]);
        let scene = parse(&serde_json::to_vec(&bad).unwrap()).unwrap();
        assert!(scene.meshes[0].diffuse_key.is_none());
        assert!(scene.warnings.iter().any(|s| s.contains("omitted")));
        let long = "a".repeat(4096 - "textures/".len());
        for (path, root, key) in [
            ("Textures\\A/./B.DDS", "textures", "textures/a/b.dds"),
            (
                "synthetic\\diffuse.dds",
                "textures",
                "textures/synthetic/diffuse.dds",
            ),
            ("Data\\Textures\\a.dds", "textures", "textures/a.dds"),
            (
                "C:\\Games\\Oblivion\\Data\\Textures\\A.dds",
                "textures",
                "textures/a.dds",
            ),
            ("\\textures\\a.dds", "textures", "textures/a.dds"),
            ("..\\Textures\\a.dds", "textures", "textures/a.dds"),
            (
                "textures/x/textures/a.dds",
                "textures",
                "textures/x/textures/a.dds",
            ),
            (
                "Clutter\\Bucket.TGA",
                "textures",
                "textures/clutter/bucket.dds",
            ),
            ("a.bmp", "textures", "textures/a.dds"),
            ("dir.v2/a", "textures", "textures/dir.v2/a"),
            (&long, "textures", &format!("textures/{long}")),
            (
                "Materials\\Armor\\A.BGSM",
                "materials",
                "materials/armor/a.bgsm",
            ),
            ("armor\\a.bgsm", "materials", "materials/armor/a.bgsm"),
            (
                "D:\\Data\\Materials\\a.bgem",
                "materials",
                "materials/a.bgem",
            ),
            ("a.TGA", "materials", "materials/a.tga"),
        ] {
            assert_eq!(normalize_data_path(path, root).unwrap(), key, "{path}");
            assert_eq!(normalize_data_path(key, root).unwrap(), key, "{key}");
        }
        for path in [
            "/a.dds",
            "C:\\a.dds",
            "..\\a.dds",
            "a\n.dds",
            "",
            "textures/../a.dds",
            "Data\\Textures\\",
            ".",
            "/",
            &format!("{long}a"),
        ] {
            assert!(normalize_texture_path(path).is_err(), "{path:?}");
        }
        assert!(normalize_data_path("/a.bgsm", "materials").is_err());
        assert!(parse(&vec![b' '; MAX_JSON + 1])
            .unwrap_err()
            .contains("64 MiB"));
        let huge = format!(
            "{{\"positions\":[{}]}}",
            vec!["[0,0,0]"; MAX_VERTICES + 1].join(",")
        );
        assert!(serde_json::from_str::<Mesh>(&huge)
            .unwrap_err()
            .to_string()
            .contains("limit"));
        let mut huge = source(vec![mesh(0.0, "", 1.0)]);
        huge["meshes"][0]["triangles"] = json!(vec![[0, 1, 2]; MAX_TRIANGLES + 1]);
        assert!(parse(&serde_json::to_vec(&huge).unwrap()).is_err());
        let too_many = source((0..=MAX_MESHES).map(|_| mesh(0.0, "", 1.0)).collect());
        assert!(parse(&serde_json::to_vec(&too_many).unwrap())
            .unwrap_err()
            .contains("count limit"));
    }

    #[test]
    fn cancellation_texture_limits_and_total_raster_budget_fail_without_partial_frame() {
        let basic = scene(vec![mesh(0.0, "", 1.0)]);
        assert!(
            render(&basic, top(), &HashMap::new(), &AtomicBool::new(true))
                .unwrap_err()
                .contains("cancelled")
        );
        for (texture, error) in [
            (
                Texture {
                    width: 4097,
                    height: 1,
                    rgba: vec![],
                },
                "nif_texture_dimensions",
            ),
            (
                Texture {
                    width: 1,
                    height: 1,
                    rgba: vec![0; 3],
                },
                "nif_texture_rgba",
            ),
        ] {
            assert_eq!(
                render(
                    &basic,
                    top(),
                    &HashMap::from([("textures/texture.dds".into(), texture)]),
                    &AtomicBool::new(false)
                )
                .unwrap_err(),
                t(error)
            );
        }
        let large = HashMap::from([
            (
                "textures/a.dds".into(),
                Texture {
                    width: 4096,
                    height: 2049,
                    rgba: vec![0; 4096 * 2049 * 4],
                },
            ),
            (
                "textures/b.dds".into(),
                Texture {
                    width: 4096,
                    height: 2049,
                    rgba: vec![0; 4096 * 2049 * 4],
                },
            ),
        ]);
        assert!(render(&basic, top(), &large, &AtomicBool::new(false))
            .unwrap_err()
            .contains("64 MiB"));
        let too_many = (0..=MAX_MESHES)
            .map(|i| {
                (
                    format!("textures/texture{i}.dds"),
                    Texture {
                        width: 1,
                        height: 1,
                        rgba: vec![0; 4],
                    },
                )
            })
            .collect();
        assert!(render(&basic, top(), &too_many, &AtomicBool::new(false))
            .unwrap_err()
            .contains("texture count"));
        let mut expensive = mesh(0.0, "", 1.0);
        expensive["triangles"] = json!(vec![[0, 1, 2]; 2000]);
        assert!(render(
            &scene(vec![expensive]),
            top(),
            &HashMap::new(),
            &AtomicBool::new(false)
        )
        .unwrap_err()
        .contains("pixel work limit"));
        let empty = parse(&serde_json::to_vec(&source(vec![])).unwrap()).unwrap();
        assert!(
            render(&empty, top(), &HashMap::new(), &AtomicBool::new(false))
                .unwrap_err()
                .contains("No static")
        );
    }
}
