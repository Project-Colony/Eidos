//! Shared bounded byte previews for loose files, archives and trusted helpers.
use crate::update::collection_target as target;
use crate::{dds_preview, t, tf, App, CollectionTarget, Message};
use eidos_addons::protocol::{Operation, Outcome, Payload, Request};
use iced::{widget::image::Handle, Task};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};

/// Decoded content and its physical source for Reveal.
#[derive(Debug, Clone)]
pub(crate) enum Preview {
    Archive {
        source: crate::archive_conflicts::MemberSource,
        content: Box<Preview>,
    },
    Image {
        path: PathBuf,
        handle: iced::widget::image::Handle,
    },
    Dds {
        path: PathBuf,
        provenance: Option<Snapshot>,
        bytes: std::sync::Arc<Vec<u8>>,
        info: dds_preview::DdsInfo,
        selection: dds_preview::Selection,
        image: Result<iced::widget::image::Handle, String>,
    },
    Nif {
        path: PathBuf,
        provenance: Option<Snapshot>,
        model: crate::nif_preview::Model,
    },
    /// The head of a text file, and whether there was more.
    Text {
        path: PathBuf,
        body: String,
        truncated: bool,
    },
    /// Nothing could be shown, and this says why rather than showing an empty
    /// box - "no preview" with no reason reads as the feature being broken.
    Unsupported { path: PathBuf, why: String },
}

impl Preview {
    pub(crate) fn path(&self) -> &Path {
        match self {
            Preview::Archive { source, .. } => &source.path,
            Preview::Image { path, .. }
            | Preview::Dds { path, .. }
            | Preview::Nif { path, .. }
            | Preview::Text { path, .. }
            | Preview::Unsupported { path, .. } => path,
        }
    }
}

/// How much of a text file a preview reads.
///
/// A preview is a glance, and a log can be a hundred megabytes - reading one
/// whole to show its first screen is how a file browser freezes.
pub(crate) const PREVIEW_TEXT_CAP: usize = 64 * 1024;

const IMAGES: &[&str] = &["png", "jpg", "jpeg", "bmp", "gif", "webp", "ico", "tga"];

#[derive(Debug)]
pub(crate) struct Pending {
    pub id: u64,
    path: PathBuf,
    snapshot: Snapshot,
    cancel: Arc<AtomicBool>,
    /// Only redraws the model already shown, from another angle.
    view_change: bool,
}

/// Provenance of decoded bytes, retained when a control reuses cached content.
#[derive(Debug, Clone)]
pub(crate) struct Snapshot {
    target: Option<CollectionTarget>,
    identity: Option<eidos_conflicts::ArchiveIdentity>,
    epoch: u64,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

pub(crate) fn unsupported(path: &Path, why: impl Into<String>) -> Preview {
    Preview::Unsupported {
        path: path.into(),
        why: why.into(),
    }
}

#[cfg(test)]
pub(crate) fn read(path: &Path) -> Preview {
    read_cancel(path, &AtomicBool::new(false))
}

fn read_cancel(path: &Path, cancel: &AtomicBool) -> Preview {
    use std::os::unix::fs::OpenOptionsExt;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let limit = if ext == "nif" {
        crate::nif_preview::MAX_MODEL_BYTES
    } else if IMAGES.contains(&ext.as_str()) || ext == "dds" {
        dds_preview::MAX_DDS_BYTES
    } else {
        PREVIEW_TEXT_CAP
    };
    let read = (|| -> Result<(Vec<u8>, bool), String> {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path)
            .map_err(|e| e.to_string())?;
        let md = file.metadata().map_err(|e| e.to_string())?;
        if !md.is_file() {
            return Err(t("preview_not_regular").into());
        }
        let mut bytes = Vec::new();
        file.take((limit + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let truncated = bytes.len() > limit;
        bytes.truncate(limit);
        if truncated && limit != PREVIEW_TEXT_CAP {
            return Err(tf(
                "preview_input_too_big",
                &[("n", &(limit / 1024 / 1024))],
            ));
        }
        Ok((bytes, truncated))
    })();
    match read {
        Ok((data, truncated)) => from_bytes_cancel(path, data, truncated, cancel),
        Err(e) => unsupported(path, e),
    }
}

#[cfg(test)]
pub(crate) fn from_bytes(path: &Path, bytes: Vec<u8>, truncated: bool) -> Preview {
    from_bytes_cancel(path, bytes, truncated, &AtomicBool::new(false))
}

fn from_bytes_cancel(path: &Path, bytes: Vec<u8>, truncated: bool, cancel: &AtomicBool) -> Preview {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if ext == "dds" {
        return match dds_preview::inspect(&bytes) {
            // Open at the first mip of at most 2048 px. The pane is a fixed 760x560
            // with no zoom, so it never shows more than about 1448 physical px, and
            // 2048 is iced_wgpu's atlas page: one fragment and one staging chunk,
            // which the belt keeps for the life of the GUI. A 4K BC7 then decodes
            // 4 Mpx instead of 16.8 (measured ~28 ms instead of ~132 ms, 16 MiB
            // instead of 64), and an 8K one opens instead of failing the 64 MiB
            // bound. Only the first open picks: Mip -/+ requests arrive through
            // `start` with the user's own selection, so mip 0 stays one click away.
            Ok(info) => {
                let selection = dds_preview::Selection {
                    mip: dds_preview::fit_mip(&info, 2048),
                    ..Default::default()
                };
                dds(path, Arc::new(bytes), info, selection)
            }
            Err(error) => unsupported(path, tf("preview_dds_unreadable", &[("error", &error)])),
        };
    }
    if IMAGES.contains(&ext.as_str()) {
        return match image(&bytes, &ext) {
            Ok(handle) => Preview::Image {
                path: path.into(),
                handle,
            },
            Err(error) => unsupported(path, error),
        };
    }
    if ext == "nif" {
        return crate::nif_preview::from_bytes(path, &bytes, cancel);
    }
    if bytes.contains(&0) {
        return unsupported(path, t("preview_binary"));
    }
    let was_truncated = truncated || bytes.len() > PREVIEW_TEXT_CAP;
    let bytes = &bytes[..bytes.len().min(PREVIEW_TEXT_CAP)];
    Preview::Text {
        path: path.into(),
        body: String::from_utf8_lossy(bytes).into_owned(),
        truncated: was_truncated,
    }
}

fn image(bytes: &[u8], extension: &str) -> Result<Handle, String> {
    use image_decoder::ImageDecoder;
    let mut reader = image_decoder::ImageReader::new(std::io::Cursor::new(bytes));
    let format =
        image_decoder::ImageFormat::from_extension(extension).ok_or(t("preview_image_format"))?;
    reader.set_format(format);
    let mut limits = image_decoder::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let (width, height) = decoder.dimensions();
    if decoder.total_bytes() > dds_preview::MAX_RGBA_BYTES as u64
        || u64::from(width) * u64::from(height) * 4 > dds_preview::MAX_RGBA_BYTES as u64
    {
        return Err(t("preview_image_too_big").into());
    }
    let rgba = image_decoder::DynamicImage::from_decoder(decoder)
        .map_err(|e| e.to_string())?
        .into_rgba8();
    Ok(Handle::from_rgba(width, height, rgba.into_raw()))
}

fn dds(
    path: &Path,
    bytes: Arc<Vec<u8>>,
    info: dds_preview::DdsInfo,
    selection: dds_preview::Selection,
) -> Preview {
    let (info, selection, image) = match dds_preview::decode(&bytes, selection) {
        Ok(decoded) => (
            decoded.info,
            decoded.selection,
            Ok(Handle::from_rgba(
                decoded.width,
                decoded.height,
                decoded.rgba,
            )),
        ),
        Err(error) => (info, selection, Err(error)),
    };
    Preview::Dds {
        path: path.into(),
        provenance: None,
        bytes,
        info,
        selection,
        image,
    }
}

/// Snapshot instance, profile, file identity and a unique request before work.
pub(crate) fn start(
    app: &mut App,
    path: PathBuf,
    extension: Option<Operation>,
    selection: Option<dds_preview::Selection>,
    archive: Option<crate::archive_conflicts::MemberSource>,
) -> Task<Message> {
    start_control(app, path, extension, selection.map(Control::Dds), archive)
}

enum Control {
    Dds(dds_preview::Selection),
    Nif(crate::nif_render::View),
}

pub(crate) fn start_nif(
    app: &mut App,
    path: PathBuf,
    view: crate::nif_render::View,
) -> Task<Message> {
    if let Some(preview) = &mut app.preview {
        crate::nif_preview::requested_view(preview, view);
    }
    // One redraw at a time. Cancelling it at each mouse move would leave the image
    // still until the mouse stops; `complete` asks again for the last view.
    if app
        .preview_pending
        .as_ref()
        .is_some_and(|p| p.view_change && p.path == path)
    {
        return Task::none();
    }
    start_control(app, path, None, Some(Control::Nif(view)), None)
}

fn start_control(
    app: &mut App,
    path: PathBuf,
    extension: Option<Operation>,
    selection: Option<Control>,
    archive: Option<crate::archive_conflicts::MemberSource>,
) -> Task<Message> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    app.extension_picker = app.extension_picker.wrapping_add(1);
    app.preview_pending.take();
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let cancel = Arc::new(AtomicBool::new(false));
    let old = app.preview.clone();
    // Cached pixels keep the identity of the bytes originally decoded. A new
    // mip/channel request must not relabel old bytes with a replacement's identity.
    let snapshot = if selection.is_some() {
        old.as_ref()
            .and_then(cached_snapshot)
            .cloned()
            .unwrap_or(Snapshot {
                target: target(app),
                epoch: app.archive_epoch.get(),
                identity: None,
            })
    } else {
        Snapshot {
            target: target(app),
            epoch: app.archive_epoch.get(),
            identity: archive
                .as_ref()
                .map(|s| s.identity.clone())
                .or_else(|| eidos_conflicts::archive_identity(&path).ok()),
        }
    };
    let identity = snapshot.identity.clone();
    app.preview_pending = Some(Pending {
        id,
        path: path.clone(),
        snapshot,
        cancel: cancel.clone(),
        view_change: matches!(selection, Some(Control::Nif(_))),
    });
    if selection.is_none() {
        app.preview = Some(unsupported(&path, t("preview_reading")));
    }
    let addons = app.addons.clone();
    let context = crate::addon_context(app);
    let game = crate::selected_game(app)
        .map(|g| g.def.id.to_string())
        .unwrap_or_default();
    Task::perform(
        crate::background_work::run(move || {
            if cancel.load(Ordering::Relaxed) {
                return unsupported(&path, t("preview_cancelled"));
            }
            if let Some(operation) = extension {
                return extension_preview(&path, id, operation, &game, &addons, &context, &cancel)
                    .unwrap_or_else(|e| unsupported(&path, e));
            }
            if let Some(source) = archive {
                let limit = if Path::new(&source.member)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("nif"))
                {
                    crate::nif_preview::MAX_MODEL_BYTES
                } else {
                    dds_preview::MAX_DDS_BYTES
                };
                let result = eidos_conflicts::read_archive_member_checked(
                    &source.path,
                    &source.member,
                    limit as u64,
                    Some(&source.identity),
                );
                return match result {
                    Ok(bytes) => Preview::Archive {
                        content: Box::new(from_bytes_cancel(
                            Path::new(&source.member),
                            bytes,
                            false,
                            &cancel,
                        )),
                        source,
                    },
                    Err(e) => unsupported(&path, e.to_string()),
                };
            }
            if let (Some(selection), Some(old)) = (selection, old) {
                if identity.is_none() || identity != eidos_conflicts::archive_identity(&path).ok() {
                    return unsupported(&path, t("preview_source_changed"));
                }
                let selection = match selection {
                    Control::Nif(view) => {
                        return crate::nif_preview::change_view(old, view, &cancel)
                    }
                    Control::Dds(selection) => selection,
                };
                return match old {
                    Preview::Dds { bytes, info, .. } => dds(&path, bytes, info, selection),
                    Preview::Archive { source, content } => match *content {
                        Preview::Dds { bytes, info, .. } => Preview::Archive {
                            content: Box::new(dds(
                                Path::new(&source.member),
                                bytes,
                                info,
                                selection,
                            )),
                            source,
                        },
                        _ => unsupported(&path, t("preview_member_not_dds")),
                    },
                    _ => unsupported(&path, t("preview_file_not_dds")),
                };
            }
            read_cancel(&path, &cancel)
        }),
        move |preview| Message::PreviewReady(id, preview),
    )
}

fn cached_snapshot(preview: &Preview) -> Option<&Snapshot> {
    match preview {
        Preview::Dds { provenance, .. } | Preview::Nif { provenance, .. } => provenance.as_ref(),
        Preview::Archive { content, .. } => cached_snapshot(content),
        _ => None,
    }
}

fn retain_snapshot(preview: &mut Preview, snapshot: &Snapshot) {
    match preview {
        Preview::Dds { provenance, .. } | Preview::Nif { provenance, .. } => {
            *provenance = Some(snapshot.clone())
        }
        Preview::Archive { content, .. } => retain_snapshot(content, snapshot),
        _ => {}
    }
}

pub(crate) fn is_current(app: &App, id: u64, preview: &Preview) -> bool {
    let Some(pending) = app.preview_pending.as_ref().filter(|p| p.id == id) else {
        return false;
    };
    pending.snapshot.target == target(app)
        && pending.snapshot.epoch == app.archive_epoch.get()
        && pending.path == preview.path()
        && pending.snapshot.identity == eidos_conflicts::archive_identity(&pending.path).ok()
        && crate::nif_preview::dependencies_current(preview)
}

pub(crate) fn pending_cancel(app: &App, id: u64) -> Option<Arc<AtomicBool>> {
    app.preview_pending
        .as_ref()
        .filter(|p| p.id == id)
        .map(|p| p.cancel.clone())
}

/// Shows a finished preview. The task redraws a model whose view was changed
/// again in the meantime.
pub(crate) fn complete(app: &mut App, id: u64, mut preview: Preview) -> Task<Message> {
    let Some(pending) = app.preview_pending.as_ref().filter(|p| p.id == id) else {
        return Task::none();
    };
    let wanted = app
        .preview
        .as_ref()
        .filter(|_| pending.view_change)
        .and_then(crate::nif_preview::shown_view);
    let current = is_current(app, id, &preview);
    retain_snapshot(&mut preview, &pending.snapshot);
    app.preview_pending.take();
    if !current {
        app.preview = None;
        app.status = Some(t("preview_discarded").into());
        return Task::none();
    }
    let path = preview.path().to_path_buf();
    let drawn = crate::nif_preview::shown_view(&preview);
    app.preview = Some(preview);
    match wanted {
        Some(view) if drawn.is_some_and(|drawn| drawn != view) => start_nif(app, path, view),
        _ => Task::none(),
    }
}

fn extension_preview(
    path: &Path,
    id: u64,
    operation: Operation,
    game: &str,
    addons: &[eidos_addons::Addon],
    context: &eidos_addons::Context,
    cancel: &AtomicBool,
) -> Result<Preview, String> {
    let workspace = tempfile::tempdir().map_err(|e| e.to_string())?;
    let request = Request {
        protocol: 1,
        request_id: id.to_string(),
        operation,
        game: game.into(),
        input: path.canonicalize().map_err(|e| e.to_string())?,
        source: None,
        workspace: workspace.path().into(),
        answers: Default::default(),
    };
    for addon in eidos_addons::protocol::matching(addons, &request) {
        let reply = eidos_addons::protocol::invoke(addon, context, &request, cancel)?;
        match reply.outcome {
            Outcome::Declined => continue,
            Outcome::Handled {
                result: Payload::Preview { path: output },
            } => {
                let file = eidos_addons::protocol::regular_file(workspace.path(), &output)?;
                // Decode before deleting the helper workspace; Reveal keeps the original.
                let mut preview = read_cancel(&file, cancel);
                match &mut preview {
                    Preview::Image { path: origin, .. }
                    | Preview::Text { path: origin, .. }
                    | Preview::Dds { path: origin, .. }
                    | Preview::Nif { path: origin, .. }
                    | Preview::Unsupported { path: origin, .. } => *origin = path.into(),
                    Preview::Archive { .. } => return Err(t("preview_unexpected_helper").into()),
                }
                return Ok(preview);
            }
            Outcome::Handled {
                result:
                    Payload::SaveInfo {
                        fields,
                        plugins,
                        light_plugins,
                    },
            } => {
                let mut body = format!("{}\n\n", addon.name);
                for field in fields {
                    body.push_str(&format!("{}: {}\n", field.label, field.value));
                }
                body.push_str(&format!("\n{}:\n", t("tab_plugins")));
                for name in plugins.iter().chain(&light_plugins) {
                    body.push_str(name);
                    body.push('\n');
                }
                let truncated = body.len() > PREVIEW_TEXT_CAP;
                while body.len() > PREVIEW_TEXT_CAP {
                    body.pop();
                }
                return Ok(Preview::Text {
                    path: path.into(),
                    body,
                    truncated,
                });
            }
            Outcome::Manual { reason } | Outcome::Failed { message: reason } => return Err(reason),
            Outcome::Cancelled => return Err(t("preview_extension_cancelled").into()),
            _ => return Err(t("preview_extension_unexpected").into()),
        }
    }
    Err(t("preview_no_extension").into())
}
