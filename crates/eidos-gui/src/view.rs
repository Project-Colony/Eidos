//! The main window: menu bar, toolbar, the mod and plugin lists, the tabs on the
//! right, and the status bar. MO2's layout.
//!
//! Split out of `main.rs` unchanged. Everything here reads `App` and returns an
//! `Element`; the decisions live in `update`. [`view`] at the top is the root:
//! it picks what the window shows - an installer, the FOMOD wizard, a wizard
//! screen or the main window - and lays any open modal over it.

use crate::theme::*;
use crate::widgets::*;
use crate::*;

/// One entry in the category-filter dropdown (`None` id = "all").
#[derive(Debug, Clone, PartialEq, Eq)]
struct CategoryChoice {
    id: Option<i32>,
    label: String,
}

impl std::fmt::Display for CategoryChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

pub(crate) fn view(app: &App) -> Element<'_, Message> {
    if let Some(w) = &app.installer {
        let mut layers = Stack::new().push(installers::view(w));
        if let Some(preview) = &app.preview {
            layers = layers
                .push(
                    mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
                        .on_press(Message::ClosePreview),
                )
                .push(container(preview_dialog(preview)).center(Length::Fill));
        }
        return layers.into();
    }
    if let Some(w) = &app.fomod {
        let base = fomod_wizard_view(w);
        // A reinstall collision raised from inside the wizard must be able to
        // show over it (the wizard replaces the whole view).
        if let Some(c) = &app.collision {
            let scrim = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
                .on_press(Message::CollisionCancel);
            let dialog = container(collision_dialog(c)).center(Length::Fill);
            return Stack::new().push(base).push(scrim).push(dialog).into();
        }
        return base;
    }
    if app.screen == Screen::Main {
        return main_screen(app);
    }
    let inner = match app.screen {
        // Preferences replace the wizard's content as they replace the main
        // window's, under the same name button that opened them.
        _ if app.settings_open => Column::new()
            .spacing(16)
            .push(wizard::identity(true))
            .push(preferences_page(app))
            .into(),
        Screen::Welcome => welcome(app),
        Screen::Kind => kind_screen(app),
        Screen::Game => game_screen(app),
        Screen::NameLoc => nameloc_screen(app),
        Screen::Summary => summary_screen(app),
        Screen::Main => welcome(app),
    };
    let base: Element<'_, Message> = container(inner)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(20)
        .into();
    // The collection pane also belongs here, not only on the main screen.
    // `eidos-gui --collection` opens it before anything else, and with no
    // instance yet the window lands on the welcome screen - where a pane drawn
    // only by `main_screen` is a link that silently does nothing.
    if let Some(state) = &app.collection {
        let scrim = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
            .on_press(Message::CloseCollection);
        let free = app.nexus_account.as_ref().is_some_and(|a| !a.is_premium);
        let dialog = collection_overlay(state, free);
        return Stack::new().push(base).push(scrim).push(dialog).into();
    }
    // And unpacking, for the same reason and more sharply. A backup is restored
    // onto a machine that has no instance yet - that is the whole point of the
    // file - so the welcome screen is where this happens. Drawn only by
    // `main_screen`, it would be a button that silently does nothing on exactly
    // the machine it exists for.
    if let Some(job) = &app.transfer_job {
        let scrim = mouse_area(Space::new().width(Length::Fill).height(Length::Fill));
        let card = container(mouse_area(transfer_dialog(job)).on_press(Message::Noop))
            .center(Length::Fill);
        return Stack::new().push(base).push(scrim).push(card).into();
    }
    if let Some(state) = &app.unpack {
        let scrim = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
            .on_press(Message::CloseUnpackDialog);
        let dialog = container(mouse_area(unpack_dialog(state)).on_press(Message::Noop))
            .center(Length::Fill);
        return Stack::new().push(base).push(scrim).push(dialog).into();
    }
    base
}

pub(crate) const C_CHECK: Length = Length::Fixed(36.0);
pub(crate) const C_PRIO: Length = Length::Fixed(26.0);
/// The flags cell's width. The other columns carry their own (see
/// [`ModColumn::width`]); this one is built before the loop that lays them out,
/// so it needs the number here too - and the two must agree.
/// The ground behind a synthetic group header - a wash rather than the
/// separator's full-strength bar, because it is a fact about the list rather
/// than a row in it.
/// The band behind a collapsed group header. The sidebar tone, so a header
/// reads as furniture between rows rather than as a row of its own.
pub(crate) fn group_header_bg() -> Color {
    pal().bg_sidebar
}

pub(crate) const C_FLAGS: Length = Length::Fixed(46.0);

/// Every file in the Overwrite as `/`-joined paths relative to it (recursive).
/// [`overwrite_entries`] memoised against the view generation: the Overwrite tab
/// and the mod-info file tree re-render constantly, and each render used to walk
/// the whole tree again. Rebuilds only after something changes on disk.
///
/// Handed out as an `Rc`, because the memoisation used to be half of one: the
/// walk was cached but every HIT still cloned the whole Vec - against the real
/// 4902-file Overwrite this file documents, that was ~5k String allocations and
/// ~300 KB of memcpy per redraw, per pointer event, with the tab open. A cache
/// whose hit path allocates proportionally to the data is a cache in name only.
pub(crate) fn cached_entries(app: &App, dir: &Path) -> std::rc::Rc<Vec<String>> {
    let gen = app.view_generation.get();
    if let Some((at, entries)) = app.listing_cache.borrow().get(dir) {
        if *at == gen {
            return entries.clone(); // Rc bump, not a Vec copy
        }
    }
    let entries = std::rc::Rc::new(overwrite_entries(dir));
    app.listing_cache
        .borrow_mut()
        .insert(dir.to_path_buf(), (gen, entries.clone()));
    entries
}

/// One drawn line of the Overwrite tree.
pub(crate) struct OwRow {
    pub(crate) depth: usize,
    /// `/`-joined path relative to the Overwrite: the expansion key.
    pub(crate) rel: String,
    pub(crate) name: String,
    /// `Some(n)` for a folder holding `n` files (recursively), `None` for a file.
    pub(crate) files: Option<usize>,
}

/// The immediate children of `dir` inside a SORTED list of `/`-joined FILE paths.
///
/// The list is the one the tab already had and already caches, so the tree costs
/// no extra disk read - it is derived, not gathered. Sortedness is what makes it
/// cheap: every descendant of `dir` is one contiguous run, found by binary search,
/// and only a run belonging to an EXPANDED folder is ever scanned. A collapsed
/// Overwrite of 4902 files touches a few dozen strings.
///
/// Folders first, then files, each alphabetically - the order MO2 uses.
pub(crate) fn tree_children(entries: &[String], dir: &str) -> Vec<(String, Option<usize>)> {
    let prefix = if dir.is_empty() {
        String::new()
    } else {
        format!("{dir}/")
    };
    let lo = entries.partition_point(|e| e.as_str() < prefix.as_str());
    let mut dirs: Vec<(String, usize)> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    for e in &entries[lo..] {
        let Some(rest) = e.strip_prefix(prefix.as_str()) else {
            break;
        };
        match rest.split_once('/') {
            // A folder: count every file under it by extending the current run
            // rather than searching again.
            Some((head, _)) => match dirs.last_mut() {
                Some((n, c)) if n == head => *c += 1,
                _ => dirs.push((head.to_string(), 1)),
            },
            None => files.push(rest.to_string()),
        }
    }
    dirs.into_iter()
        .map(|(n, c)| (n, Some(c)))
        .chain(files.into_iter().map(|n| (n, None)))
        .collect()
}

/// Flatten the expanded parts of the Overwrite into the rows to draw, depth
/// first. Bounded by `limit` for the same reason the Data tree is: the point of
/// opening one level at a time is not to build the other 4900 rows.
pub(crate) fn overwrite_tree_rows(app: &App, entries: &[String], limit: usize) -> Vec<OwRow> {
    fn walk(
        app: &App,
        entries: &[String],
        dir: &str,
        depth: usize,
        limit: usize,
        out: &mut Vec<OwRow>,
    ) {
        if out.len() >= limit || depth > 32 {
            return;
        }
        for (name, files) in tree_children(entries, dir) {
            if out.len() >= limit {
                return;
            }
            let rel = if dir.is_empty() {
                name.clone()
            } else {
                format!("{dir}/{name}")
            };
            let expanded = files.is_some() && app.overwrite_expanded.contains(&rel);
            out.push(OwRow {
                depth,
                rel: rel.clone(),
                name,
                files,
            });
            if expanded {
                walk(app, entries, &rel, depth + 1, limit, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(app, entries, "", 0, limit, &mut out);
    out
}

/// Every file under `dir`, relative and sorted.
///
/// Capped at the same depth as its neighbours in this file, and it does not
/// follow symlinks. `restore_hidden_files` and `data_tree_rows` both already
/// guard this way - the latter saying "a symlink loop inside a mod would
/// otherwise recurse until the stack gives out" - and this walk was the one that
/// did not, in the crate that must never crash: it runs on the Mod Info dialog's
/// General tab, so merely SELECTING a mod containing `link -> ..` was enough to
/// take the whole GUI down. The install path can genuinely put a symlink into
/// `mods/`, since `overlay_dir` recreates them.
pub(crate) fn overwrite_entries(dir: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>, depth: usize) {
        if depth > 32 {
            return;
        }
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let is_real_dir = e
                .file_type()
                .map(|t| t.is_dir() && !t.is_symlink())
                .unwrap_or(false);
            if is_real_dir {
                walk(root, &p, out, depth + 1);
            } else if let Ok(rel) = p.strip_prefix(root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out, 0);
    out.sort();
    out
}

/// Delete everything inside a directory, keeping the directory itself.
pub(crate) fn clear_dir_contents(dir: &Path) -> std::io::Result<()> {
    for e in fs::read_dir(dir)?.flatten() {
        let p = e.path();
        if p.is_dir() {
            fs::remove_dir_all(&p)?;
        } else {
            fs::remove_file(&p)?;
        }
    }
    Ok(())
}

/// [`merged_listing`] memoised per directory against the view generation - it
/// read every enabled mod's directory on each redraw of the Data tab.
///
/// An `Rc` for the same reason as [`cached_entries`]: a filter walks every
/// directory of the merged tree on every redraw, and a hit that deep-cloned
/// each listing copied ~100k rows per pointer move on a 347-mod instance.
pub(crate) fn cached_merged_listing(app: &App, dir: &str) -> std::rc::Rc<Vec<DataRow>> {
    let gen = app.view_generation.get();
    if let Some((at, entries)) = app.data_listing.borrow().get(dir) {
        if *at == gen {
            return entries.clone(); // Rc bump, not a Vec copy
        }
    }
    let entries = std::rc::Rc::new(merged_listing(app, dir));
    app.data_listing
        .borrow_mut()
        .insert(dir.to_string(), (gen, entries.clone()));
    entries
}

/// How many expanded folders the Data tab re-lists before an index is cheaper.
///
/// Without the index a listing reads each layer's copy of every path component.
/// On a synthetic 251-layer, 90k-file tree (tmpfs, warm) the root cost 1.6 ms,
/// a folder two or three levels down about 5.5 ms, and the index build 64 ms.
/// The index grows with the file count, a listing with the layer count, so the
/// break-even is about a dozen folders there and more on bigger lists.
/// `data_expanded` survives every generation bump, so after Expand All each
/// click would re-list all of them.
const DATA_UNINDEXED_MAX_EXPANDED: usize = 8;

/// The union the Data tab reads, built once per view generation, with the label
/// of every layer root (see [`DataSources`]).
///
/// The same layers, order and overwrite `eidos-launch` mounts. Plain browsing
/// gets it WITHOUT the lower index: the tab lists the root and a few open
/// folders, and the index is a recursive walk of every enabled mod with a map
/// entry per file (64 ms against 1.6 ms for the root alone, on the tree
/// described at [`DATA_UNINDEXED_MAX_EXPANDED`]), redone on the UI thread after
/// every toggle, reorder, install and game exit because each one bumps the
/// generation, and then kept in the GUI's heap. A filter, conflicts-only or a wide expansion crosses
/// the whole tree, where an unindexed walk would cost dirs x layers x depth
/// directory reads (minutes), so those upgrade to the indexed stack for the
/// rest of the generation. Both answer every question identically
/// ([`eidos_core::LayerStack::new_unindexed`]), so the per-directory listings
/// already memoised stay valid across the upgrade and are not dropped.
pub(crate) fn data_stack(
    app: &App,
) -> Option<(
    std::rc::Rc<eidos_core::LayerStack>,
    std::rc::Rc<DataSources>,
)> {
    let gen = app.view_generation.get();
    let want_index = !app.data_query.trim().is_empty()
        || app.data_conflicts_only
        || app.data_expanded.len() > DATA_UNINDEXED_MAX_EXPANDED;
    if let Some((at, indexed, stack, sources)) = app.data_stack.borrow().as_ref() {
        // An indexed stack is never traded back down within a generation:
        // clearing and retyping a filter would otherwise pay the walk twice.
        if *at == gen && (*indexed || !want_index) {
            return Some((stack.clone(), sources.clone()));
        }
    }
    let inst = app.created.as_ref()?;
    let game = selected_game(app)?;
    // `load_order` is already highest-priority-first and already drops disabled
    // mods, separators and unmanaged rows - exactly what the mount is handed.
    let data = inst.game_files(&game.install_path, &game.data_path).data;
    let mut layers = inst.load_order();
    layers.push(data.clone());
    let stack = std::rc::Rc::new(
        if want_index {
            eidos_core::LayerStack::new(layers, inst.overwrite_dir())
        } else {
            eidos_core::LayerStack::new_unindexed(layers, inst.overwrite_dir())
        }
        .hiding_mod_metadata(),
    );

    // Where each real path came from, so a winner can be named.
    let mut sources = DataSources::new();
    sources.insert(inst.overwrite_dir(), t("view_overwrite_source").to_string());
    // Unmanaged rows are EXCLUDED. Their `path` is a single plugin file inside
    // the game's own Data directory, and a longest-prefix match against that
    // would attribute every vanilla file to whichever DLC row sorted first - and
    // put a Hide button on the pristine game install.
    for m in app
        .mods
        .iter()
        .filter(|m| m.is_active() && !m.is_unmanaged())
    {
        sources.insert(m.path.clone(), m.name.clone());
    }
    sources.insert(data, format!("[{}]", game.def.id));
    let sources = std::rc::Rc::new(sources);
    *app.data_stack.borrow_mut() = Some((gen, want_index, stack.clone(), sources.clone()));
    Some((stack, sources))
}

/// Every layer root of the Data tab's union, mapped to the label its rows show.
///
/// A map rather than a list, because attribution runs once per entry of the
/// merged tree: a linear `starts_with` scan over every enabled mod was
/// O(entries x mods), ~4.5 s of frozen UI for one filtered walk of a 347-mod
/// instance. [`data_source`] answers the same question in O(path depth).
pub(crate) type DataSources = HashMap<PathBuf, String>;

/// The label of the layer providing `real`: its LONGEST root prefix, so a mod
/// nested under another root is not attributed to the outer one. Walking
/// `ancestors()` from the deepest makes the first hit the longest match, and
/// `Path` hashes and compares by component exactly as `starts_with` matches.
pub(crate) fn data_source(sources: &DataSources, real: &Path) -> String {
    real.ancestors()
        .find_map(|a| sources.get(a))
        .cloned()
        .unwrap_or_default()
}

/// One line per FILE of the merged union, `<path>\t<source>`, depth first in
/// `list_dir_typed` order, for a bug report: the whole text goes through
/// `eidos_log::redact`, so a home folder in a mod name is scrubbed, not dropped.
pub(crate) fn merged_tree_text(stack: &eidos_core::LayerStack, sources: &DataSources) -> String {
    fn walk(
        stack: &eidos_core::LayerStack,
        sources: &DataSources,
        dir: &str,
        depth: usize,
        out: &mut String,
    ) {
        // Same cap as `data_tree_rows`: a symlink loop must not recurse forever.
        if depth > 32 {
            return;
        }
        for (name, real, ftype) in stack.list_dir_typed(dir) {
            let rel = if dir.is_empty() {
                name
            } else {
                format!("{dir}/{name}")
            };
            if ftype.map(|t| t.is_dir()).unwrap_or_else(|| real.is_dir()) {
                walk(stack, sources, &rel, depth + 1, out);
            } else {
                out.push_str(&format!("{rel}\t{}\n", data_source(sources, &real)));
            }
        }
    }
    let mut out = String::new();
    walk(stack, sources, "", 0, &mut out);
    eidos_log::redact(&out).into_owned()
}

/// The entries of ONE directory of the merged view (`dir` relative to `Data`,
/// `""` for the root): each name, the source providing it, whether it is a
/// folder, and the real path behind it.
///
/// Answered by the SAME `LayerStack` the mount serves from. It used to be a
/// third, independent reimplementation of the merge, and it had drifted: it
/// showed `.eidoswh.<name>` whiteout markers as ordinary rows, and showed the
/// lower-layer files those markers DELETE as winners - so the tab claimed the
/// game would see files the mount hides.
///
/// One level at a time, so expanding a node costs one directory read per layer
/// that has it rather than a full recursive walk of every enabled mod.
pub(crate) fn merged_listing(app: &App, dir: &str) -> Vec<DataRow> {
    let Some((stack, sources)) = data_stack(app) else {
        return Vec::new();
    };
    let conflicts = app.conflicts.as_ref();

    let mut out: Vec<DataRow> = stack
        .list_dir_typed(dir)
        .into_iter()
        .map(|(name, real, ftype)| {
            let source = data_source(&sources, &real);
            let md = fs::symlink_metadata(&real).ok();
            let is_dir = ftype.map(|t| t.is_dir()).unwrap_or_else(|| real.is_dir());
            // The conflict map is keyed by lowercased relative path and is
            // already computed for the mod list, so this is a lookup, not a walk.
            // ASCII-only case folding, because that is how `eidos-conflicts`
            // keys the map. Unicode `to_lowercase` disagrees with it for any
            // path containing a non-ASCII capital, and the lookup would then
            // silently never match - a contested file quietly unflagged.
            let rel = if dir.is_empty() {
                name.to_ascii_lowercase()
            } else {
                format!("{}/{}", dir.to_ascii_lowercase(), name.to_ascii_lowercase())
            };
            let conflicted = !is_dir
                && conflicts.is_some_and(|c| {
                    c.files
                        .get(&rel)
                        .is_some_and(eidos_conflicts::FileNode::is_conflicted)
                });
            let also_in = conflicts
                .and_then(|c| {
                    c.files.get(&rel).map(|n| {
                        n.alternatives
                            .iter()
                            .map(|&o| c.name(o).to_string())
                            .collect()
                    })
                })
                .filter(|_| !is_dir)
                .unwrap_or_default();
            DataRow {
                name,
                source,
                is_dir,
                real,
                size: md.as_ref().filter(|m| m.is_file()).map(|m| m.len()),
                mtime: md.as_ref().and_then(|m| m.modified().ok()),
                conflicted,
                also_in,
            }
        })
        .collect();
    // Folders first, then files, each alphabetically - the ordering every file
    // browser uses, and the one that makes a deep tree navigable.
    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    out
}

/// MO2's hide/unhide, which is a rename and never a delete (`filetree.cpp:375-391`
/// drives exactly this through a `FileRenamer` constructed with HIDE / UNHIDE):
/// hiding appends `.mohidden`, unhiding strips it. Refuses to hide something
/// already hidden or unhide something that is not, so a stale row cannot
/// double-suffix a file into `foo.dds.mohidden.mohidden`.
///
/// Works on directories too - hiding `meshes/` suppresses the whole subtree.
pub(crate) fn set_hidden(path: &Path, hide: bool) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind};
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, t("view_err_unusable_name")))?;
    let already = eidos_core::is_hidden_name(name);
    if already == hide {
        let what = if hide {
            t("view_err_already_hidden")
        } else {
            t("view_err_not_hidden")
        };
        return Err(Error::new(ErrorKind::AlreadyExists, what));
    }
    let target = if hide {
        path.with_file_name(format!("{name}{}", eidos_core::HIDDEN_SUFFIX))
    } else {
        path.with_file_name(&name[..name.len() - eidos_core::HIDDEN_SUFFIX.len()])
    };
    // Never let a hide silently swallow an existing file: unhiding onto a name the
    // mod already carries would destroy the live copy.
    let parent = target
        .parent()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, t("view_err_missing_parent")))?;
    let target_name = target
        .file_name()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, t("view_err_missing_name")))?;
    for entry in fs::read_dir(parent)? {
        let entry = entry?;
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(&target_name.to_string_lossy())
        {
            return Err(Error::new(
                ErrorKind::AlreadyExists,
                tf("view_err_exists", &[("path", &entry.path().display())]),
            ));
        }
    }
    fs::rename(path, &target)?;
    Ok(target)
}

/// Unhide everything under `root`, MO2's `restoreHiddenFiles`. Returns how many
/// entries were restored.
///
/// Deepest first, so renaming a hidden directory never invalidates the paths of
/// the hidden files collected inside it.
pub(crate) fn restore_hidden_files(root: &Path) -> std::io::Result<usize> {
    fn collect(dir: &Path, depth: usize, out: &mut Vec<(usize, PathBuf)>) -> std::io::Result<()> {
        if depth > 32 {
            return Err(std::io::Error::other(t("view_err_hidden_depth")));
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            // Links are entries to rename, never directories to traverse.
            if entry.file_type()?.is_dir() {
                collect(&path, depth + 1, out)?;
            }
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(eidos_core::is_hidden_name)
            {
                out.push((depth, path));
            }
        }
        Ok(())
    }
    let mut found = Vec::new();
    collect(root, 0, &mut found)?;
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    let mut done = 0;
    for (_, path) in found {
        set_hidden(&path, false).map_err(|e| {
            std::io::Error::new(
                e.kind(),
                tf(
                    "view_err_restore_partial",
                    &[("done", &done), ("path", &path.display()), ("error", &e)],
                ),
            )
        })?;
        done += 1;
    }
    Ok(done)
}

/// One rendered line of the Data tree: how deep it sits, its full path relative
/// to `Data` (the expansion key and what a hide acts on), and the merged-listing
/// entry itself.
pub(crate) struct TreeRow {
    pub(crate) depth: usize,
    pub(crate) rel: String,
    pub(crate) row: DataRow,
}

/// Flatten the expanded parts of the merged tree into the rows to draw, depth
/// first. Bounded by `limit`: a fully-expanded Skyrim Data tree is six figures of
/// files, and the whole point of expanding a level at a time is not to build them.
pub(crate) fn data_tree_rows(app: &App, limit: usize) -> Vec<TreeRow> {
    fn walk(app: &App, dir: &str, depth: usize, limit: usize, out: &mut Vec<TreeRow>) {
        // Guard against a pathological tree as well as the row budget: a symlink
        // loop inside a mod would otherwise recurse until the stack gives out.
        if out.len() >= limit || depth > 32 {
            return;
        }
        // A filter reaches INTO folders: a name typed in the box is somewhere in
        // the tree, not necessarily on the level currently expanded, so a
        // directory is walked even when its own name does not match, and then
        // dropped if nothing under it survived.
        let query = app.data_query.trim().to_lowercase();
        let filtering = !query.is_empty() || app.data_conflicts_only;
        for row in cached_merged_listing(app, dir).iter() {
            // Checked against the KEPT count, and re-checked after each subtree.
            // Filtering removes rows again, so `out.len()` alone stopped being a
            // bound the moment a filter was typed: the walk then stat'd the
            // entire merged tree on every redraw, inside `view()`.
            if out.len() >= limit {
                return;
            }
            let keeps = !filtering
                || (row.name.to_lowercase().contains(&query)
                    && (!app.data_conflicts_only || row.conflicted));
            // A file that does not match has nothing under it to earn it a row,
            // so it is passed over before its path is built or it is cloned: a
            // selective filter crosses nearly the whole tree on every redraw.
            if !keeps && !row.is_dir {
                continue;
            }
            let rel = if dir.is_empty() {
                row.name.clone()
            } else {
                format!("{dir}/{}", row.name)
            };
            let expanded = row.is_dir && (app.data_expanded.contains(&rel) || filtering);
            let at = out.len();
            out.push(TreeRow {
                depth,
                rel: rel.clone(),
                row: row.clone(),
            });
            if expanded {
                walk(app, &rel, depth + 1, limit, out);
            }
            // A folder earns its row by what is under it - unless the budget ran
            // out inside it, in which case it is KEPT: it may well contain a
            // match nobody got to look for, and dropping it would both hide that
            // and shorten the list below the budget, suppressing the "showing
            // the first N" notice that explains why.
            let budget_spent = out.len() >= limit;
            if !keeps && !budget_spent && out.len() == at + 1 {
                out.remove(at);
            }
        }
    }
    let mut out = Vec::new();
    walk(app, "", 0, limit, &mut out);
    out
}

/// The menu bar. iced 0.13 has no native dropdown widget, so the top-level items
/// that carry ONE useful action fire it directly (Tools -> Executables, Run,
/// Refresh, Help -> About); File and View open small floating menus, because they
/// each host several things.
/// The ids the two menu-bar dropdowns hang from.
///
/// A `container` around each button, because that is the widget iced reports a
/// laid-out rectangle for - `Button::operate` passes no id at all. Without
/// them, a dropdown's x can only be guessed, and a button is exactly as wide as
/// its label in whatever font the machine resolves.
pub(crate) const FILE_MENU_ANCHOR: &str = "menu-bar-file";
pub(crate) const VIEW_MENU_ANCHOR: &str = "menu-bar-view";
/// And the toolbar's Filters button, whose pane had the same defect twice over:
/// its hardcoded x also moved with the window width and with the split divider.
pub(crate) const FILTERS_ANCHOR: &str = "toolbar-filters";

/// A menu-bar item, lit while its own dropdown is open.
///
/// Without this the two buttons look identical open or shut, so the card has no
/// visible parent - it is a panel that appeared, rather than a menu that came
/// out of something. Lit with the same colour a row uses under the pointer, so
/// the bar and the card agree.
fn bar_item<'a>(label: &'a str, msg: Message, open: bool) -> Element<'a, Message> {
    if !open {
        return flat_btn(label, msg);
    }
    button(text(label).size(sz(13)))
        .padding(6)
        .on_press(msg)
        .style(|_t: &Theme, _s| button::Style {
            background: Some(Background::Color(sel_bg())),
            text_color: sel_fg(),
            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

pub(crate) fn menu_bar<'a>(app: &App) -> Element<'a, Message> {
    let mut row = Row::new()
        .spacing(0)
        .push(
            container(bar_item(
                t("menu_file"),
                Message::OpenFileMenu,
                app.file_menu_open,
            ))
            .id(menu_anchor_id(FILE_MENU_ANCHOR)),
        )
        .push(
            container(bar_item(
                t("menu_view"),
                Message::OpenViewMenu,
                app.view_menu_open,
            ))
            .id(menu_anchor_id(VIEW_MENU_ANCHOR)),
        )
        .push(flat_btn(t("menu_tools"), Message::ShowExecutablesDialog))
        // Shortcut hints inline, MO2-style (the keys are wired in `subscription`).
        .push(flat_btn(t("menu_run"), Message::Run))
        .push(flat_btn(t("menu_refresh"), Message::Refresh))
        .push(flat_btn(t("menu_help"), Message::ShowAbout));
    // Help ends a left-packed row, so a link after it moves nothing. It never
    // wraps: in a narrow window or at a large text size a wrapped link would
    // make the bar taller and push every row down. Cut at the edge instead.
    if let Some(v) = &app.eidos_release {
        row = row.push(
            button(
                text(tf("menu_eidos_release", &[("version", v)]))
                    .size(sz(13))
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .padding(6)
            .on_press(Message::OpenUrl(eidos_nexus::release::notes_url(v)))
            .style(button::text),
        );
    }
    container(row)
        .width(Length::Fill)
        .padding(1)
        .style(bar_style)
        .into()
}

/// The File dropdown: every folder that matters, in one place.
///
/// Worth more on Linux than the same menu is on Windows. The paths a modder
/// actually needs - the game's INI directory, the prefix's My Games - live at
/// `steamapps/compatdata/<appid>/pfx/drive_c/users/steamuser/Documents/My Games/…`,
/// which nobody retypes and no file manager bookmarks by accident. Eidos already
/// resolves every one of them; they were just never offered.
///
/// An entry whose path cannot be resolved right now (no instance open, no Proton
/// prefix yet) is drawn inert rather than hidden, so the menu does not change
/// shape underneath the user and the absence is legible.
pub(crate) fn file_menu_card<'a>(app: &App) -> Element<'a, Message> {
    /// `owned` = a directory Eidos creates on demand (downloads before the first
    /// download, overwrite before the first run). Those stay live and are created
    /// when opened; a path outside Eidos - the game, the prefix - is only offered
    /// when it is really there.
    fn entry<'a>(label: &'a str, path: Option<PathBuf>, owned: bool) -> Element<'a, Message> {
        match path.filter(|p| owned || p.exists()) {
            Some(p) => menu_item_owned(label.to_string(), Message::OpenFolder(p)),
            // Ink from the palette, not a surface colour: `background.weak` is
            // meant to be painted BEHIND text, and used as text it came out at
            // 1.33:1 on the card - a blank row rather than a greyed one, which
            // is the opposite of the "the absence is legible" this exists for.
            None => dimmed(label),
        }
    }
    /// A row that cannot be used now, drawn in place rather than left out.
    fn dimmed<'a>(label: &'a str) -> Element<'a, Message> {
        container(menu_label(label))
            .width(Length::Fill)
            .padding([4, 8])
            .style(|_t: &Theme| container::Style {
                text_color: Some(pal().text_dimmer),
                ..Default::default()
            })
            .into()
    }

    let inst = app.created.as_ref();
    let game = selected_game(app);
    // The profile's INIs are the ones Eidos owns; the prefix copy is what the
    // game reads. Both are worth reaching, and only one of them is guessable.
    let prefix_inis = game.and_then(|g| {
        let spec = g.plugin_spec()?;
        let prefix = g.prefix()?;
        Some(eidos_plugins::documents_my_games_dir(&prefix, &spec))
    });

    let prefix = game.and_then(|g| g.prefix());
    let mut col = Column::new()
        .spacing(1)
        .push(entry(
            t("menu_instance_folder"),
            inst.map(|i| i.root.clone()),
            true,
        ))
        .push(entry(
            t("menu_mods_folder"),
            inst.map(|i| i.mods_dir()),
            true,
        ))
        .push(entry(
            t("menu_downloads_folder"),
            inst.map(|i| i.downloads_dir()),
            true,
        ))
        .push(entry(
            t("menu_overwrite_folder"),
            inst.map(|i| i.overwrite_dir()),
            true,
        ))
        .push(entry(
            t("menu_active_profile"),
            inst.map(|i| i.active().dir()),
            true,
        ))
        .push(menu_sep())
        .push(entry(
            t("menu_game_install"),
            game.map(|g| g.install_path.clone()),
            false,
        ))
        .push(entry(
            t("menu_game_data"),
            game.map(|g| g.data_path.clone()),
            false,
        ))
        .push(entry(t("menu_game_inis"), prefix_inis, false))
        .push(menu_sep())
        .push(entry(
            t("menu_prefix_drive_c"),
            prefix.as_ref().map(|p| p.join("drive_c")),
            false,
        ));
    for (key, title) in [
        ("menu_prefix_winecfg", "winecfg"),
        ("menu_prefix_regedit", "regedit"),
        ("menu_prefix_explorer", "explorer"),
        ("menu_prefix_uninstaller", "uninstaller"),
    ] {
        let ready = inst.is_some()
            && prefix
                .as_deref()
                .is_some_and(|p| eidos_instance::prefix_tool(p, title).is_some());
        col = col.push(if ready {
            menu_item_owned(t(key).to_string(), Message::RunTool(title.to_string()))
        } else {
            dimmed(t(key))
        });
    }
    let col = col
        .push(menu_sep())
        .push(menu_item_owned(
            t("menu_open_collection").to_string(),
            Message::ShowCollection(String::new()),
        ))
        .push(menu_item(t("menu_instances"), Message::ShowInstanceManager))
        .push(menu_item(t("menu_export_list"), Message::ShowExportDialog))
        .push(menu_sep())
        // The File menu rather than the toolbar: the toolbar's left group is
        // already eight buttons on a row that does not wrap at the 480 px
        // minimum width, and both of these can be HIDDEN with the toolbar,
        // while the File menu cannot.
        .push(menu_item(t("menu_pack"), Message::ShowPackDialog))
        .push(menu_item(t("menu_unpack"), Message::ShowUnpackDialog))
        .push(menu_sep())
        .push(entry(
            t("menu_logs_folder"),
            Some(eidos_log::log_dir()),
            true,
        ))
        .push(entry(
            t("menu_extensions_folder"),
            Some(eidos_addons::user_addons_dir()),
            true,
        ));
    menu_frame(col.into())
}

/// The View dropdown's contents (floats over the window via the Stack, dismissed
/// by a click outside). Hosts the toolbar/status-bar toggles + collapse/expand-all.
pub(crate) fn view_menu_card<'a>(app: &App) -> Element<'a, Message> {
    let toolbar_label = if app.ui_toolbar_visible {
        t("menu_hide_toolbar")
    } else {
        t("menu_show_toolbar")
    };
    let status_label = if app.ui_statusbar_visible {
        t("menu_hide_statusbar")
    } else {
        t("menu_show_statusbar")
    };
    let mut col = Column::new()
        .spacing(1)
        .push(menu_item(toolbar_label, Message::ToggleToolbar))
        .push(menu_item(status_label, Message::ToggleStatusBar))
        .push(menu_sep())
        .push(menu_item(t("menu_ini_editor"), Message::ShowIniEditor))
        .push(menu_item(t("menu_log"), Message::ShowLogPane))
        .push(menu_item(t("menu_extensions"), Message::ShowAddons))
        .push(menu_sep());
    // The columns, each a tick. Not a submenu: eight items is a short list, and
    // a submenu here would hide the one thing somebody opens this menu to find.
    for c in ModColumn::ALL {
        let on = app.mod_columns.contains(&c);
        col = col.push(menu_item_owned(
            format!("{} {}", if on { "\u{2713}" } else { "\u{2007}" }, c.title()),
            Message::ToggleModColumn(c),
        ));
    }
    col = col.push(menu_sep());
    for g in GroupBy::ALL {
        let on = app.group_by == Some(g);
        col = col.push(menu_item_owned(
            format!("{} {}", if on { "\u{2713}" } else { "\u{2007}" }, g.label()),
            Message::SetGroupBy((!on).then_some(g)),
        ));
    }
    if app.mod_sort.is_some() || app.group_by.is_some() {
        // Say it, and offer the way out. A sorted or grouped list refuses drags,
        // and a user who does not know why cannot fix it.
        col = col.push(menu_sep()).push(menu_item(
            t("menu_back_to_load_order"),
            // Clears BOTH, in one message. Cycling the sort was wrong: from
            // descending it goes to off, but from ascending it goes to
            // descending - so the entry re-sorted the list instead of undoing
            // it, on the click of a line that says "back".
            Message::ClearListOrder,
        ));
    }
    let col = col
        .push(menu_sep())
        .push(menu_item(
            t("menu_collapse_all"),
            Message::CollapseAllGroups,
        ))
        .push(menu_item(t("menu_expand_all"), Message::ExpandAllGroups))
        .push(menu_sep())
        .push(set_all_item(app, true))
        .push(set_all_item(app, false));
    menu_frame(col.into())
}

/// "Enable all" / "Disable all", armed on the first click.
///
/// The label carries the COUNT and, under a filter, the word "shown" - because
/// this deliberately touches only the rows on screen, and a user who forgot a
/// filter was running would otherwise read "Disable all" as meaning everything.
/// Two clicks rather than a modal, matching the batch remove in the same menus.
fn set_all_item<'a>(app: &App, enable: bool) -> Element<'a, Message> {
    let n = mods_visible_for_bulk(app).len();
    let armed = app.confirm_set_all == Some(enable);
    // A FOLD narrows this as much as a filter does - a mod inside a collapsed
    // group is not drawn, so it is not touched - and saying so only for filters
    // left the commonest case silent. The count already tells the truth; the
    // word is what stops it being read as "everything".
    let narrowed = is_filtering(app)
        || n < app
            .mods
            .iter()
            .filter(|m| !m.is_separator() && !m.is_unmanaged())
            .count();
    let key = match (armed, enable, narrowed) {
        (true, true, false) => "view_confirm_enable_all",
        (true, true, true) => "view_confirm_enable_shown",
        (true, false, false) => "view_confirm_disable_all",
        (true, false, true) => "view_confirm_disable_shown",
        (false, true, false) => "view_enable_all",
        (false, true, true) => "view_enable_shown",
        (false, false, false) => "view_disable_all",
        (false, false, true) => "view_disable_shown",
    };
    let label = tf(key, &[("n", &n)]);
    button(text(label).size(sz(12)))
        .width(Length::Fill)
        .padding([4, 8])
        .on_press(Message::SetAllModsEnabled(enable))
        .style(if armed { button::danger } else { button::text })
        .into()
}

pub(crate) fn toolbar<'a>(app: &App) -> Element<'a, Message> {
    // Greyed (no on_press) while a Nexus call for that action is in flight; the
    // first selected mod is the endorse target (MO2's toolbar endorse button); it
    // must be a real mod with a Nexus id to act on.
    let endorse_target = app.selected_mod.filter(|&i| {
        app.mods.get(i).is_some_and(|m| {
            !m.is_separator() && app.meta_cache.get(&m.name).and_then(|r| r.mod_id).is_some()
        })
    });
    let endorse_msg = (app.endorsing.is_none())
        .then(|| endorse_target.map(Message::ModEndorse))
        .flatten();
    let update_msg = (!app.update_in_progress).then_some(Message::CheckUpdates);
    let row = Row::new()
        .spacing(2)
        .push(icon_text_btn(
            IC_INSTALL,
            t("toolbar_install_mod"),
            Message::InstallMod,
        ))
        .push(icon_text_btn(
            IC_NEXUS,
            t("toolbar_nexus"),
            Message::OpenNexusGame,
        ))
        .push(icon_text_btn(
            IC_CHANGE_GAME,
            t("toolbar_change_game"),
            Message::ChangeGame,
        ))
        .push(icon_text_btn(
            IC_REFRESH,
            t("toolbar_refresh"),
            Message::Refresh,
        ))
        .push(icon_text_btn(
            IC_EXECUTABLES,
            t("toolbar_executables"),
            Message::ShowExecutablesDialog,
        ))
        .push(text_btn(t("toolbar_backups"), Message::ShowBackupsDialog))
        .push(icon_text_btn(
            IC_TOOLS,
            t("toolbar_tool_setup"),
            Message::SetupPrereqs,
        ))
        .push(Space::new().width(Length::Fill))
        .push(icon_btn(IC_ENDORSE, 20.0, endorse_msg))
        .push(icon_btn(IC_UPDATE, 20.0, update_msg))
        .push(icon_btn(IC_HELP, 20.0, Some(Message::ShowAbout)));
    container(row)
        .width(Length::Fill)
        .padding(2)
        .style(bar_style)
        .into()
}

#[allow(clippy::too_many_arguments)]
/// A name on ONE line, cut to its column and dissolved into `bg` at the edge.
///
/// MO2 elides with an ellipsis (Qt's default `ElideRight`; it only switches to
/// `ElideLeft` for path columns, where the end is what matters). iced 0.14 has
/// no elision, and faking one means measuring a proportional font to decide
/// where to cut the string - a guess that is wrong again at every window width.
///
/// A fade needs no measurement at all. The gradient runs from transparent to the
/// row's own colour, so where the name is short it blends the background into
/// the background and cannot be seen; where the name overflows it dissolves the
/// cut. It re-answers the question on every resize without being asked.
pub(crate) fn name_cell<'a>(name: String, bg: Color) -> Element<'a, Message> {
    let label = container(
        // Without this the text wraps and the row grows; with it, and without
        // the clip below, the text would instead paint over the next column -
        // iced does not clip text to its node.
        text(name)
            .size(sz(13))
            .wrapping(iced::widget::text::Wrapping::None),
    )
    .width(Length::Fill)
    .clip(true);

    let fade = container(Space::new())
        .width(Length::Fixed(NAME_FADE_W))
        .height(Length::Fill)
        .style(move |_t: &Theme| container::Style {
            background: Some(Background::Gradient(iced::Gradient::Linear(
                // Left to right: nothing, then the row colour.
                iced::gradient::Linear::new(std::f32::consts::FRAC_PI_2)
                    .add_stop(0.0, Color { a: 0.0, ..bg })
                    .add_stop(1.0, bg),
            ))),
            ..Default::default()
        });

    Stack::new()
        .width(Length::Fill)
        .push(label)
        // Pinned right: the Fill spacer pushes the fade to the edge of whatever
        // width the column ends up with.
        .push(Row::new().push(Space::new().width(Length::Fill)).push(fade))
        .into()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn mod_row<'a>(
    i: usize,
    m: &ModEntry,
    meta: Option<&RowMeta>,
    flag_icon: Option<&'static [u8]>,
    hidden_icon: Option<&'static [u8]>,
    bg: Color,
    columns: &[ModColumn],
    aim: bool,
) -> Element<'a, Message> {
    // Unmanaged content - the game's own DLCs and Creation Club plugins - is
    // listed so the mod list matches what will actually load, but none of it is
    // ours to move, disable or remove. MO2 renders these the same way: present,
    // greyed, inert. A checkbox with no `on_toggle` draws disabled, which is
    // exactly the look.
    let toggle = if m.unmanaged {
        checkbox(true).size(sz(16))
    } else {
        checkbox(m.enabled)
            .on_toggle(move |_| Message::ToggleMod(i))
            .size(sz(16))
    };

    // MO2's conflict emblem plus an optional hidden-files glyph (a mod can be both).
    let mut flags = Row::new().spacing(2);
    if let Some(bytes) = flag_icon {
        flags = flags.push(icon(bytes, 14.0));
    }
    if let Some(bytes) = hidden_icon {
        flags = flags.push(icon(bytes, 14.0));
    }
    // A note rides here rather than taking a column of its own. Notes are long
    // and read on demand; a column would cost width off the NAME on every row to
    // show the first six characters of something most rows do not have.
    // The mod's Nexus page is gone. It rides here rather than in the Version
    // column because an unavailable mod will never show an update - it would
    // otherwise pass through every check invisibly and only be noticed by
    // someone going looking for the page.
    if meta.is_some_and(|r| r.nexus_gone) {
        flags = flags.push(
            tooltip(
                text("\u{2298}")
                    .size(sz(12))
                    .font(colony_ui::fonts::glyph_font())
                    .color(conflict_loses_fg()),
                container(text(t("view_flag_nexus_gone")).size(sz(11)))
                    .padding(6)
                    .style(card_style),
                tooltip::Position::Left,
            )
            .gap(4),
        );
    }
    // MO2's two state flags. Both are advisory - the mod still loads, and Eidos
    // still deploys it - so they are a glyph with an explanation on hover rather
    // than anything that blocks. "Mark as valid" on the row menu silences either.
    if meta.is_some_and(|r| r.invalid_data) {
        flags = flags.push(
            tooltip(
                text("\u{26A0}")
                    .size(sz(12))
                    .font(colony_ui::fonts::glyph_font())
                    .color(conflict_loses_fg()),
                container(text(t("view_flag_invalid_data")).size(sz(11)))
                    .padding(6)
                    .style(card_style),
                tooltip::Position::Left,
            )
            .gap(4),
        );
    }
    if let Some(other) = meta.and_then(|r| r.other_game.clone()) {
        flags = flags.push(
            tooltip(
                text("\u{25C6}")
                    .size(sz(12))
                    .font(colony_ui::fonts::glyph_font())
                    .color(conflict_loses_fg()),
                container(text(tf("view_flag_other_game", &[("game", &other)])).size(sz(11)))
                    .padding(6)
                    .style(card_style),
                tooltip::Position::Left,
            )
            .gap(4),
        );
    }
    if let Some(note) = meta
        .and_then(|r| r.notes.clone())
        .filter(|n| !n.trim().is_empty())
    {
        flags = flags.push(
            tooltip(
                text("\u{270E}")
                    .size(sz(12))
                    .font(colony_ui::fonts::glyph_font()),
                container(text(note).size(sz(11)))
                    .padding(6)
                    .style(card_style),
                tooltip::Position::Left,
            )
            .gap(4),
        );
    }
    let flag_cell: Element<'a, Message> = container(flags).width(C_FLAGS).into();

    // MO2's Version column; an update marker prefixes it when Nexus has a newer one.
    let version = meta.and_then(|r| r.version.clone()).unwrap_or_default();
    let version = match meta {
        Some(r) if r.update => format!("^ {version}"),
        _ => version,
    };
    // MO2's Category column: the mod's primary category, resolved to a name.
    let category = meta
        .and_then(|r| r.category_name.clone())
        .unwrap_or_default();
    // MO2's Content column: a compact letters summary of what the mod ships.
    let content = meta.map(|r| r.content_tags.clone()).unwrap_or_default();

    // A backup contributes nothing to the game, so its checkbox does nothing -
    // a tick that deployed two copies of one mod over each other would be worse
    // than no tick at all. Drawn inert, like unmanaged content.
    let toggle: Element<'a, Message> = if m.is_backup() {
        checkbox(false).size(sz(16)).into()
    } else {
        toggle.into()
    };
    let mut row = Row::new()
        .spacing(6)
        .height(Length::Fixed(scaled(MOD_ROW_H)))
        .align_y(iced::Alignment::Center)
        .push(container(toggle).width(C_CHECK))
        .push(text(format!("{:>2}", i + 1)).size(sz(12)).width(C_PRIO))
        .push(name_cell(m.name.clone(), bg));
    let mut flag_cell = Some(flag_cell);
    for col in columns {
        let w = Length::Fixed(col.width());
        // One line, cut at the column's edge. A row has a fixed height, so a
        // value that wrapped ("Models & Textures", "Weather & Lighting") drew its
        // second line over the row below.
        let cell = |s: String, size: f32| {
            container(
                text(s)
                    .size(size)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(w)
            .clip(true)
        };
        row = match col {
            ModColumn::Category => row.push(cell(
                if m.unmanaged {
                    t("view_game_content").to_string()
                } else {
                    category.clone()
                },
                sz(11),
            )),
            ModColumn::Content => row.push(cell(content.clone(), sz(10))),
            ModColumn::Version => row.push(cell(version.clone(), sz(11))),
            ModColumn::Author => row.push(cell(
                meta.and_then(|r| r.author.clone()).unwrap_or_default(),
                sz(11),
            )),
            ModColumn::Installed => row.push(cell(
                meta.and_then(|r| r.installed_at)
                    .map(fmt_day)
                    .unwrap_or_default(),
                sz(11),
            )),
            ModColumn::ModId => row.push(cell(
                meta.and_then(|r| r.mod_id)
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
                sz(11),
            )),
            ModColumn::Game => row.push(cell(
                meta.and_then(|r| r.game_name.clone()).unwrap_or_default(),
                sz(11),
            )),
            // Taken rather than cloned: the flags cell is built once above and
            // there is exactly one of it.
            ModColumn::Flags => match flag_cell.take() {
                Some(cell) => row.push(cell),
                None => row,
            },
        };
    }

    // Left-press selects + arms a drag, entering during a drag retargets the drop,
    // release commits it; right-click opens the action menu (MO2's context menu).
    // Inner buttons still get their own clicks; the mouse_area catches the rest.
    if m.unmanaged {
        // No drag, no context menu: there is no action on this row that would do
        // anything, and offering one only invites the question of why it failed.
        return container(row).into();
    }
    // `on_enter` only while a mod drag is live, like `drop_gap`'s strips:
    // without a drag the handler does nothing, but each row the pointer
    // crossed was still a message and so a whole-window rebuild. A row gains
    // it on the press that arms the drag; `mouse_area` tracks hover with or
    // without the callback, so the row under the pointer fires no false enter.
    let area = mouse_area(row).on_press(Message::DragStart(i));
    let area = if aim {
        area.on_enter(Message::DragOverGap(i))
    } else {
        area
    };
    area.on_release(Message::DragDrop)
        // MO2's three: plain opens Information, Ctrl opens the folder, Shift
        // opens the Nexus page. A double-click still delivers both presses, so
        // this arrives AFTER a drag has been armed and dropped on itself - which
        // is a no-op move, and why it can be layered on without a mode.
        .on_double_click(Message::ModDoubleClick(i))
        .on_right_press(Message::OpenModMenu(i))
        .into()
}

/// A group header the grouping invented, as opposed to a separator the user
/// wrote. Deliberately quieter than a separator: it is a fact about the list
/// rather than something in it, and dressing it up like a separator would
/// invite the right-click that a separator answers and this cannot.
fn group_header_row<'a>(label: String, count: usize, folded: bool) -> Element<'a, Message> {
    let msg = Message::ToggleGroupFold(label.clone());
    let row = Row::new()
        .spacing(6)
        .height(Length::Fixed(scaled(MOD_ROW_H)))
        .align_y(iced::Alignment::Center)
        .push(
            text(if folded { "[+]" } else { "[-]" })
                .size(sz(11))
                .width(C_CHECK),
        )
        .push(text(label).size(sz(12)).width(Length::Fill))
        .push(text(format!("{count}")).size(sz(11)).width(C_PRIO));
    mouse_area(
        container(row)
            .padding([0, 4])
            .style(|_: &Theme| container::Style {
                background: Some(Background::Color(group_header_bg())),
                ..Default::default()
            }),
    )
    .on_press(msg)
    .into()
}

/// A date with no time: an install date is read as "which week was this", and a
/// clock on every row is width spent on a precision nobody wants.
fn fmt_day(t: std::time::SystemTime) -> String {
    let secs = t
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let (y, m, d, ..) = eidos_log::civil_from_unix(secs);
    format!("{y:04}-{m:02}-{d:02}")
}

/// A separator the user has given no colour of their own.
pub(crate) fn separator_accent() -> Color {
    pal().border_subtle
}

/// A separator (group divider) row, MO2-style: a full-width coloured bar with the
/// display name centred, no checkbox / version / conflict flags, but still movable.
pub(crate) fn separator_row<'a>(
    i: usize,
    m: &ModEntry,
    color: Option<[u8; 3]>,
    collapsed: bool,
    selected: bool,
    aim: bool,
) -> Element<'a, Message> {
    let bg = color
        .map(|[r, g, b]| Color::from_rgb8(r, g, b))
        .unwrap_or(separator_accent());

    // The collapse/expand toggle sits in the checkbox column (a separator has no
    // checkbox); it hides/shows the mods grouped beneath this separator.
    let collapse = button(text(if collapsed { "[+]" } else { "[-]" }).size(sz(11)))
        .padding([1, 4])
        .on_press(Message::ToggleCollapse(m.display_name().to_string()))
        .style(button::text);

    // One line here too, and clipped rather than faded: this name is CENTRED, so
    // a fade would have to work from both ends, and a separator that needs one is
    // a separator whose name should be shorter.
    let name = container(
        text(m.display_name().to_string())
            .size(sz(13))
            .wrapping(iced::widget::text::Wrapping::None),
    )
    .width(Length::Fill)
    .clip(true)
    .align_x(iced::alignment::Horizontal::Center);

    let row = Row::new()
        .spacing(6)
        .height(Length::Fixed(scaled(MOD_ROW_H)))
        .align_y(iced::Alignment::Center)
        .push(container(collapse).width(C_CHECK))
        .push(text(format!("{:>2}", i + 1)).size(sz(12)).width(C_PRIO))
        .push(name);

    // `on_enter` only during a mod drag, as on `mod_row`.
    let area = mouse_area(row).on_press(Message::DragStart(i));
    let area = if aim {
        area.on_enter(Message::DragOverGap(i))
    } else {
        area
    };
    container(
        area.on_release(Message::DragDrop)
            .on_right_press(Message::OpenModMenu(i)),
    )
    .width(Length::Fill)
    .padding(3)
    .style(move |_t: &Theme| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: if selected { accent() } else { bg },
            width: if selected { 2.0 } else { 0.0 },
            radius: 0.0.into(),
        },
        ..Default::default()
    })
    .into()
}

pub(crate) fn modlist_pane<'a>(app: &App) -> Element<'a, Message> {
    let active = app.mods.iter().filter(|m| m.is_active()).count();
    let (names, active_name) = cached_profiles(app);
    let mut profile = Row::new()
        .spacing(6)
        .push(text(t("view_profile")).size(sz(12)));
    if app.created.is_some() {
        for name in names {
            let selected = name == active_name;
            // Left-click switches (MO2's profile selector); right-click opens the
            // rename / copy / delete menu (MO2's Profiles dialog actions).
            let chip = button(text(name.clone()).size(sz(12)))
                .padding(4)
                .on_press(Message::SwitchProfile(name.clone()))
                .style(if selected {
                    button::primary
                } else {
                    button::secondary
                });
            profile = profile
                .push(mouse_area(chip).on_right_press(Message::ProfileMenuOpen(name.clone())));
        }
    }
    let profile = profile
        .push(tool_btn(t("view_new_profile"), Message::NewProfile))
        .push(Space::new().width(Length::Fill))
        .push(
            text(tf(
                "view_list_stats",
                &[
                    ("active", &active),
                    ("endorsed", &app.endorsed_count),
                    ("updates", &app.updated_count),
                    ("budget", &nexus_budget_suffix(app)),
                ],
            ))
            .size(sz(12)),
        );

    // The category catalog (resolves ids -> names; drives the filter + the column).
    let cats = app.categories.as_ref();

    // Category-filter dropdown: "All" + the top-level categories actually in use.
    let mut choices = vec![CategoryChoice {
        id: None,
        label: t("view_all_categories").to_string(),
    }];
    if let Some(cf) = &cats {
        let mut used: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();
        for r in app.meta_cache.values() {
            if let Some(mut cur) = r.category_id {
                for _ in 0..32 {
                    match cf.parent_id(cur) {
                        Some(p) if p != 0 && p != cur => cur = p,
                        _ => break,
                    }
                }
                used.insert(cur);
            }
        }
        for (id, name) in cf.all_top_level() {
            if used.contains(&id) {
                choices.push(CategoryChoice {
                    id: Some(id),
                    label: name.to_string(),
                });
            }
        }
    }
    let selected = choices
        .iter()
        .find(|c| c.id == app.category_filter)
        .cloned();

    // MO2's mod-list filter box + a category dropdown + a button to drop a separator.
    //
    // The box takes what the five controls after it leave. In a narrow pane that
    // was a few characters, and "Install folder" wrapped inside its button; so
    // when they would leave it less than a usable width, the three that add
    // something move to a line of their own. Measured, because the labels'
    // width depends on the language and the font.
    let adders = [
        t("view_add_separator"),
        t("view_add_empty_mod"),
        t("view_install_folder"),
    ];
    let controls = choices
        .iter()
        .map(|c| text_width(&c.label, sz(12)))
        .fold(0.0, f32::max)
        // The pick list's padding, then its arrow and the gap before it.
        + 2.0 * 5.0
        + sz(12)
        + 8.0
        + text_width(&filter_button_label(app), sz(12))
        + 2.0 * 5.0
        + adders
            .iter()
            .map(|l| text_width(l, sz(12)) + 2.0 * 6.0)
            .sum::<f32>()
        + 5.0 * 6.0;
    // The pane's inner width: its share of the window, less the frame and
    // the padding around the list.
    let pane = app.window.width * app.split - 30.0;
    let one_line = pane - controls >= scaled(150.0);
    let mut search = Row::new()
        .spacing(6)
        .push(
            text_input(t("view_filter_placeholder"), &app.search)
                .id(filter_input_id())
                .on_input(Message::SearchChanged)
                .padding(5)
                .size(sz(12)),
        )
        .push(
            pick_list(choices, selected, |c: CategoryChoice| {
                Message::CategoryFilterChanged(c.id)
            })
            .text_size(sz(12))
            .padding(5),
        )
        .push(filter_button(app));
    let mut adders_row = Row::new().spacing(6);
    for (label, msg) in adders.into_iter().zip([
        Message::AddSeparator(0),
        Message::CreateEmptyMod,
        Message::InstallFromFolder,
    ]) {
        if one_line {
            search = search.push(tool_btn(label, msg));
        } else {
            adders_row = adders_row.push(tool_btn(label, msg));
        }
    }
    let search: Element<'a, Message> = if one_line {
        search.into()
    } else {
        Column::new()
            .spacing(6)
            .push(search)
            .push(adders_row)
            .into()
    };

    // A heading that can be clicked to sort by it. The arrow says which way, and
    // its absence says "load order", which is the state that matters most: it is
    // the only one where dragging works.
    let head = |label: &str, key: Option<SortKey>, width: Length| -> Element<'a, Message> {
        let Some(key) = key else {
            return text(label.to_string()).size(sz(11)).width(width).into();
        };
        // Nerd Font carets, in the glyph font so the dyslexia font cannot drop them.
        let arrow = match app.mod_sort {
            Some(s) if s.by == key && s.ascending => "\u{f0d8}",
            Some(s) if s.by == key => "\u{f0d7}",
            _ => "",
        };
        button(
            Row::new()
                .spacing(4)
                .push(text(label.to_string()).size(sz(11)))
                .push(
                    text(arrow)
                        .size(sz(10))
                        .font(colony_ui::fonts::glyph_font()),
                ),
        )
        .padding(0)
        .width(width)
        .style(button::text)
        .on_press(Message::CycleModSort(key))
        .into()
    };
    let mut header = Row::new()
        .spacing(6)
        .push(text("").width(C_CHECK))
        .push(head("#", None, C_PRIO))
        .push(head(
            t("view_col_mod_name"),
            Some(SortKey::Name),
            Length::Fill,
        ));
    for col in &app.mod_columns {
        // Flags is a row of glyphs with no order anybody would want; every other
        // column sorts.
        let key = (*col != ModColumn::Flags).then_some(SortKey::Column(*col));
        header = header.push(head(col.title(), key, Length::Fixed(col.width())));
    }

    let query = app.search.trim().to_lowercase();
    // No spacing: the insertion strips below provide the separation, and they
    // must be part of the flow so the layout is identical with and without a drag.
    let mut list = Column::new();
    // One entry per row actually drawn, feeding the conflict strip beside the
    // scrollbar. Filled in the same order the rows are pushed.
    let mut tints: Vec<Option<Color>> = Vec::new();
    let mut shown = 0usize;
    if app.mods.is_empty() {
        list = list.push(text(t("view_no_mods_yet")).size(sz(12)));
    }
    // Decided up front, because whether a separator draws depends on whether any
    // mod BELOW it survives the filter - which the single downward pass this used
    // to be could not know when it reached the header.
    let filtering = is_filtering(app);
    let vis = mod_row_visibility(app, cats);
    // The live drag's insertion point, if any, so exactly one gap draws the line.
    // Drawn iff releasing HERE would move the block - the SAME predicate the
    // DragDrop commit uses, so the line and the drop cannot disagree. The old
    // filter hid the line on the grabbed row's own edges unconditionally, while
    // the commit only treats those gaps as a no-op for a SINGLE row: a
    // multi-row drag released there moved the block with no line on screen.
    // (`aimed` inside the predicate is what keeps a plain click from flashing.)
    let live_gap = app
        .drag_state
        .filter(|d| !mod_drop_is_noop(app, d))
        .map(|d| d.gap)
        // A download being dropped in has no row in the list yet, so it has no
        // "own edge" to suppress: every aimed gap really would install there.
        .or_else(|| {
            app.download_drag
                .as_ref()
                .filter(|d| d.aimed)
                .map(|d| d.gap)
        });
    let dragging = app.drag_state.is_some() || app.download_drag.is_some();
    // Which drag the strips answer to. Only one can be live - a press on a
    // download row cancels a mod drag through the same release ladder - so this
    // is a choice, not a merge.
    let (over_gap, drop_msg): (fn(usize) -> Message, Message) = if app.download_drag.is_some() {
        (Message::DownloadDragOverGap, Message::DownloadDragDrop)
    } else {
        (Message::DragOverGap, Message::DragDrop)
    };
    // Load order is `0..len`, so the common path is exactly what it was. Any
    // other order disables the insertion strips: a drop in a sorted list has no
    // meaning to give the row it lands on, which is why MO2 disables it too.
    let entries = display_entries(app);
    let plugin_origins = selected_plugin_origin_mods(app);
    let reorderable = app.mod_sort.is_none() && app.group_by.is_none();
    let dragging = dragging && reorderable;
    for entry in &entries {
        // A header the grouping invented. It heads rows that are not adjacent in
        // the real list, so it has none of a separator's actions - there is
        // nothing in `mods` behind it to rename, colour, move or remove.
        let i = match entry {
            ListEntry::Group(label, n) => {
                let folded = app.groups_collapsed.contains(label);
                list = list.push(group_header_row(label.clone(), *n, folded));
                tints.push(None);
                continue;
            }
            ListEntry::Row(i) => *i,
        };
        let m = &app.mods[i];
        // A row is highlighted when it is the focus row or in the multi-selection.
        let selected = app.selected_mod == Some(i) || app.selected_mods.contains(&i);
        // A separator renders as a full-width group header - no checkbox, version,
        // conflict flags, or content (it never queries the ConflictMap). It draws
        // whatever its own group's fold state, since a folded header is exactly
        // what the user clicks to unfold; a filter hides it like any other row.
        if m.is_separator() {
            if !vis[i] {
                continue;
            }
            // Folding is suspended under a filter, so the header draws unfolded:
            // the mods it heads ARE on screen, and a [+] next to them would lie.
            let collapsed = !filtering && app.collapsed.contains(m.display_name());
            let color = app.meta_cache.get(&m.name).and_then(|r| r.color);
            // Every VISIBLE row gets a strip above it, separators included, or the
            // slot just before a group header would be unreachable.
            if reorderable {
                list = list.push(drop_gap(
                    i,
                    live_gap == Some(i),
                    dragging,
                    over_gap,
                    drop_msg.clone(),
                ));
            }
            list = list.push(separator_row(
                i,
                m,
                color,
                collapsed,
                selected,
                app.drag_state.is_some(),
            ));
            tints.push(None); // a separator has no conflict of its own
            continue;
        }
        if !vis[i] {
            continue;
        }
        shown += 1;
        // MO2's conflict emblems; a disabled mod shows none (the checkbox says it).
        let flag_icon = if !m.enabled {
            None
        } else if let Some(c) = &app.conflicts {
            match c.state((i + 1) as u32) {
                ConflictState::Overwrites => Some(IC_CONFLICT_OVERWRITE),
                ConflictState::Overwritten => Some(IC_CONFLICT_OVERWRITTEN),
                ConflictState::Mixed => Some(IC_CONFLICT_MIXED),
                ConflictState::Redundant => Some(IC_CONFLICT_REDUNDANT),
                ConflictState::None => None,
            }
        } else {
            None
        };
        // A separate hidden-files glyph (MO2's FLAG_HIDDEN_FILES), shown alongside.
        let hidden_icon = if m.enabled {
            app.conflicts
                .as_ref()
                .and_then(|c| c.mod_conflicts((i + 1) as u32))
                .filter(|mc| mc.has_hidden)
                .map(|_| IC_CONFLICT_HIDDEN)
        } else {
            None
        };
        let meta = app.meta_cache.get(&m.name);
        // The insertion strip ABOVE this row. Always rendered (stable layout),
        // targetable during a drag. Every gap is a target, the very top included:
        // the game's own content is written to modlist.txt now, so a row landing
        // above it keeps its place.
        if reorderable {
            list = list.push(drop_gap(
                i,
                live_gap == Some(i),
                dragging,
                over_gap,
                drop_msg.clone(),
            ));
        }
        // Computed once and handed to both: the row paints this colour, and the
        // name cell fades into it.
        let conflict = mod_row_tint(app, i, &plugin_origins);
        tints.push(conflict);
        // The mod's own colour, washed down to a row background. MO2 colours any
        // mod through the Notes column; Eidos already stored the colour per mod
        // and only ever offered the picker on separators.
        let tint = meta
            .and_then(|r| r.color)
            .map(|rgb| mod_tint(rgb, i % 2 == 0));
        let bg = row_background(i % 2 == 0, selected, conflict, tint);
        list = list.push(list_row(
            mod_row(
                i,
                m,
                meta,
                flag_icon,
                hidden_icon,
                bg,
                &app.mod_columns,
                app.drag_state.is_some(),
            ),
            i % 2 == 0,
            selected,
            conflict,
            tint,
        ));
    }
    // The trailing strip: the only way to aim at the end of the list, since
    // hovering a row always means "above it". Drawn even for an EMPTY list, or a
    // download dragged into a fresh instance could never become aimed and the
    // release would install nothing, silently - the one case where there is
    // nothing else on screen to aim at.
    let end = app.mods.len();
    if reorderable {
        list = list.push(drop_gap(
            end,
            live_gap == Some(end),
            dragging,
            over_gap,
            drop_msg.clone(),
        ));
    }
    // `shown` counts mods only, so this cannot fire on a list that is all folded
    // groups - and it only speaks when something was actually asked.
    if !app.mods.is_empty() && shown == 0 && filtering {
        // Say which of the three narrowings is responsible, or the user is left
        // staring at an empty list with the guilty control off screen.
        let mut by: Vec<String> = Vec::new();
        if !query.is_empty() {
            by.push(tf("view_no_mods_named", &[("name", &app.search.trim())]));
        }
        if app.category_filter.is_some() {
            by.push(t("view_no_mods_in_category").to_string());
        }
        if app.filters.any() {
            by.push(tf(
                "view_no_mods_matching",
                &[("n", &app.filters.active_count())],
            ));
        }
        list = list.push(text(tf("view_no_mods_by", &[("by", &by.join(", "))])).size(sz(12)));
    }

    let overwrite = button(
        Row::new()
            .spacing(6)
            .push(text("").width(C_CHECK))
            .push(text("").width(C_PRIO))
            .push(
                text(t("view_overwrite_row"))
                    .size(sz(13))
                    .width(Length::Fill),
            ),
    )
    .padding(2)
    .on_press(Message::SelectTab(Tab::Overwrite))
    .style(button::text);

    // `on_release` is the catch-all: a row or a strip that handles the release
    // captures it and this never fires, but a release landing anywhere else in
    // the list - a header, a gap the layout moved, empty space below the last
    // row - disarms instead of leaving a drag live for the next click to commit.
    //
    // A release OUTSIDE the list is caught globally instead of by `on_exit`, and
    // that is the whole difference: `mouse_area` cannot tell "left while
    // dragging" from "let go out there", so cancelling on exit meant dragging
    // upward past the header dropped the mod every time.
    // No release handler here. Every release is decided in ONE place -
    // `Message::PointerReleased`, from the global listener - which drops at the
    // aimed gap or disarms if none was aimed.
    //
    // There used to be an `on_release(DragCancel)` as a catch-all, from before
    // that listener existed. With both, a release that did not land exactly on a
    // drop strip raced: this one cancelled the drag before the global one could
    // commit it. Releasing over a row lost the drop, and once the auto-scroll
    // bands existed - which are never drop strips - dragging any distance made
    // it certain.
    let list_area = mouse_area(
        scrollable(list)
            .id(mod_scroll_id())
            .width(Length::Fill)
            .height(Length::Fill),
    );
    // The conflict marks go ON the scrollbar, at the same fraction of the list,
    // so the mod a tint refers to can be found without reading every row on the
    // way. Stacked rather than placed beside it: a strip in the flow pushed the
    // whole list sideways to make room, which is a lot of shifted UI for a hint.
    // Nothing in the strip handles events, so the scrollbar keeps the pointer.
    let mut layers = Stack::new().push(list_area).push(
        Row::new()
            .push(Space::new().width(Length::Fill))
            .push(scroll_marks(&tints)),
    );
    // Auto-scroll bands, and only once the drag is REALLY under way. `DragStart`
    // fires on press, so keying these off "a drag exists" put them under the
    // pointer on every click - and `mouse_area` publishes `on_enter` the first
    // time it is laid out beneath a stationary cursor. `aimed` means the pointer
    // has crossed an insertion point, which no plain click does.
    if app.drag_state.is_some_and(|d| d.aimed)
        || app.download_drag.as_ref().is_some_and(|d| d.aimed)
    {
        // `on_move` gives the pointer's position INSIDE the band, so depth is
        // just its height normalised - 1.0 hard against the edge of the list.
        let band = |edge: ScrollEdge| {
            mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
                .on_enter(Message::DragScrollEdge(Some(edge)))
                .on_move(move |p| {
                    let t = (p.y / DRAG_SCROLL_BAND).clamp(0.0, 1.0);
                    Message::DragScrollDepth(match edge {
                        ScrollEdge::Up => 1.0 - t,
                        ScrollEdge::Down => t,
                    })
                })
                .on_exit(Message::DragScrollEdge(None))
        };
        layers = layers.push(
            Column::new()
                .push(container(band(ScrollEdge::Up)).height(Length::Fixed(DRAG_SCROLL_BAND)))
                .push(Space::new().height(Length::Fill))
                .push(container(band(ScrollEdge::Down)).height(Length::Fixed(DRAG_SCROLL_BAND))),
        );
    }
    let list_area = layers;

    // ALWAYS in the flow, at a fixed height, even when it has nothing to say.
    // Appearing and disappearing moved every row below it by its own height, so
    // clicking a mod scrolled the list out from under the pointer - and if the
    // button came up somewhere that was no longer a row, the armed drag was
    // never released and the next click moved the mod. The same mistake the
    // insertion strips were built to avoid, made again one panel over.
    let legend =
        container(conflict_legend(app).unwrap_or_else(|| Space::new().width(0).height(0).into()))
            // Tall enough for the 12px swatch and the 11pt label without clipping,
            // and identical whether or not there is anything to show.
            .height(Length::Fixed(20.0))
            .align_y(iced::alignment::Vertical::Center);

    let mut inner = Column::new()
        .spacing(6)
        .push(profile)
        .push(search)
        .push(legend)
        .push(header)
        .push(list_area);
    // Under the list, not above it: they arrive seconds after Check for
    // updates, and above the list each one pushed every row down a line.
    for n in &app.collection_notices {
        inner = inner.push(collection_notice_row(n));
    }
    let inner = inner.push(overwrite);

    // The two panes share the width by a ratio the user drags, not by a constant.
    // A thousandth of the window is finer than a pixel on any screen this runs on.
    let portion = (app.split * 1000.0) as u16;
    container(inner)
        .width(Length::FillPortion(portion))
        .height(Length::Fill)
        .padding(8)
        .style(panel_style)
        .into()
}

/// One line under the mod list: an installed collection has a newer revision.
fn collection_notice_row<'a>(n: &CollectionNotice) -> Element<'a, Message> {
    let mut label = tf(
        "collection_revision_available",
        &[("name", &n.name), ("latest", &n.latest), ("have", &n.have)],
    );
    let mut hover = String::new();
    if let Some(d) = &n.diff {
        label.push_str(&format!(
            "  +{} ~{} -{}",
            d.added.len(),
            d.updated.len(),
            d.dropped.len()
        ));
        for (sign, names) in [("+", &d.added), ("~", &d.updated), ("-", &d.dropped)] {
            for name in names {
                hover.push_str(&format!("{sign} {name}\n"));
            }
        }
    }
    let line = text(label).size(sz(12));
    let line: Element<'a, Message> = if hover.is_empty() {
        line.into()
    } else {
        tooltip(
            line,
            text(hover.trim_end().to_string()).size(sz(12)),
            tooltip::Position::Top,
        )
        .style(container::bordered_box)
        .into()
    };
    Row::new()
        .spacing(6)
        .align_y(iced::alignment::Vertical::Center)
        .push(line)
        .push(Space::new().width(Length::Fill))
        .push(tool_btn(
            t("collection_revision_update"),
            Message::ShowCollection(format!(
                "nxm://{}/collections/{}/revisions/latest",
                n.domain, n.slug
            )),
        ))
        .into()
}

/// A single left-aligned action in the mod context menu.
/// A menu row whose label is owned, so the resulting element borrows nothing.
pub(crate) fn menu_item_owned<'a>(label: String, msg: Message) -> Element<'a, Message> {
    button(menu_label(label))
        .width(Length::Fill)
        .padding([4, 8])
        .on_press(msg)
        .style(menu_row_style)
        .into()
}

pub(crate) fn menu_item<'a>(label: &'a str, msg: Message) -> Element<'a, Message> {
    button(menu_label(label))
        .width(Length::Fill)
        .padding([4, 8])
        .on_press(msg)
        .style(menu_row_style)
        .into()
}

/// A menu row's label: one line, always.
///
/// iced wraps text by word, and a menu whose rows are not all the same height
/// reads as broken rather than as truncated. Clipping is the lesser answer for a
/// list somebody is scanning down.
fn menu_label<'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
) -> iced::widget::Text<'a, Theme> {
    text(label)
        .size(sz(12))
        .wrapping(iced::widget::text::Wrapping::None)
}

/// What a menu row looks like under the pointer.
///
/// `button::text` fades the label by 20% on hover and does nothing else, which
/// in a twenty-row list leaves nothing to track down the menu with - the single
/// loudest reason these read as unfinished. The fill is the palette's hover
/// tone, the one every Colony list uses, so the menus agree with every list in
/// the program and with all 57 palettes.
fn menu_row_style(theme: &Theme, status: button::Status) -> button::Style {
    let base = button::text(theme, status);
    match status {
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(hover_bg())),
            text_color: pal().text_primary,
            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },
            ..base
        },
        _ => base,
    }
}

/// MO2's right-click plugin menu: jump to the mod that ships this plugin, send
/// the selection to either end of the load order, or set every plugin at once.
///
/// "Which mod does this ESP come from" is asked dozens of times while debugging
/// a load order, and until now the only answer was the row's hover tooltip.
pub(crate) fn plugin_menu_card<'a>(app: &App, i: usize) -> Element<'a, Message> {
    let Some(list) = app.plugins.as_ref() else {
        return Space::new()
            .width(Length::Shrink)
            .height(Length::Shrink)
            .into();
    };
    let Some(p) = list.plugins.get(i) else {
        return Space::new()
            .width(Length::Shrink)
            .height(Length::Shrink)
            .into();
    };
    let picked = app.selected_plugins.len().max(1);
    let mut col = Column::new()
        .spacing(1)
        .push(text(p.name.clone()).size(sz(13)))
        .push(menu_sep());

    // The origin actions are only offered when there IS an origin: vanilla
    // content belongs to no mod, and a greyed row that never explains itself is
    // worse than no row.
    match plugin_origin_row(app, i) {
        Some(row) => {
            let name = app
                .mods
                .get(row)
                .map(|m| m.display_name().to_string())
                .unwrap_or_default();
            col = col
                .push(menu_item_owned(
                    tf("plugin_menu_open_mod_folder", &[("name", &name)]),
                    Message::OpenPluginOrigin(i),
                ))
                .push(menu_item(
                    t("plugin_menu_mod_info"),
                    Message::ShowPluginOriginInfo(i),
                ));
        }
        None => {
            col =
                col.push(container(text(t("plugin_menu_from_game")).size(sz(11))).padding([4, 8]));
        }
    }
    if let Some(name) = plugin_clean_target(app, i) {
        col = col.push(menu_item(
            t("plugin_menu_clean"),
            Message::CleanPlugins(vec![name]),
        ));
    }
    // Not from the Overwrite: it outranks the new mod, so the flag would not load.
    let light_candidate = p.origin_mod != "overwrite"
        && app
            .loot_meta
            .as_ref()
            .and_then(|m| m.get(&p.name.to_ascii_lowercase()))
            .is_some_and(|b| b.light_candidate);
    if light_candidate {
        col = col.push(menu_item(
            t("plugin_menu_flag_light"),
            Message::FlagPluginLight(i),
        ));
    }

    col = col
        .push(menu_sep())
        .push(menu_item_owned(
            if picked > 1 {
                tf("plugin_menu_send_n_top", &[("n", &picked)])
            } else {
                t("plugin_menu_send_top").to_string()
            },
            Message::PluginsSendTop,
        ))
        .push(menu_item_owned(
            if picked > 1 {
                tf("plugin_menu_send_n_bottom", &[("n", &picked)])
            } else {
                t("plugin_menu_send_bottom").to_string()
            },
            Message::PluginsSendBottom,
        ))
        .push(send_to_plugin_priority(app, i))
        .push(menu_sep())
        .push(menu_item_owned(
            set_all_plugins_label(app, true),
            Message::PluginsSetAll(true),
        ))
        .push(menu_item_owned(
            set_all_plugins_label(app, false),
            Message::PluginsSetAll(false),
        ));

    // One frame for all six menus. This card used to draw its own - 240 wide,
    // a 1.5 px border at radius 8, against menu_frame's 210 at 1.0 and radius 3
    // - so right-clicking a mod and then a plugin visibly changed the shape of
    // the popup. It also inherits menu_frame's shadow and its press guard.
    menu_frame(col.into())
}

/// "Activate all", or under a filter "Activate all shown (n)": the action then
/// touches only the drawn rows, and the label must not read as everything.
pub(crate) fn set_all_plugins_label(app: &App, on: bool) -> String {
    if app.plugin_search.trim().is_empty() {
        let key = if on {
            "plugin_menu_activate_all"
        } else {
            "plugin_menu_deactivate_all"
        };
        return t(key).to_string();
    }
    let key = if on {
        "plugin_menu_activate_shown"
    } else {
        "plugin_menu_deactivate_shown"
    };
    tf(key, &[("n", &drawn_plugin_rows(app).len())])
}

/// The profile names and the active one, memoised against the view generation.
///
/// Read straight from disk this cost a `read_dir` plus a stat per profile and a
/// file read for the active name, on every frame the main screen was drawn -
/// which is every pointer move. Every path that creates, renames, deletes or
/// switches a profile bumps the view generation, so the memo cannot go stale.
pub(crate) fn cached_profiles(app: &App) -> (Vec<String>, String) {
    let gen = app.view_generation.get();
    if let Some((at, names, active)) = app.profiles_cache.borrow().as_ref() {
        if *at == gen {
            return (names.clone(), active.clone());
        }
    }
    let (names, active) = match app.created.as_ref() {
        Some(inst) => (inst.profiles(), inst.active_profile()),
        None => (Vec::new(), String::new()),
    };
    *app.profiles_cache.borrow_mut() = Some((gen, names.clone(), active.clone()));
    (names, active)
}

/// The host of a URL, for a menu label: `https://www.loverslab.com/x` ->
/// `loverslab.com`. Falls back to the whole string when it does not parse,
/// which is better than an entry reading "Visit ".
pub(crate) fn url_host(url: &str) -> String {
    url.split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or(url)
        .trim_start_matches("www.")
        .to_string()
}

/// What is left of the Nexus request budget, appended to the counters line.
///
/// Empty until something has actually asked Nexus a question: an invented "1000
/// left" before the first call would be a guess, and the whole value of the
/// number is that it is the one the server last reported.
///
/// The hourly figure is the one shown, because it is the one that runs out - the
/// daily budget is large enough that it is only interesting once the hourly one
/// has stopped mattering, so it appears only when it is the smaller of the two.
pub(crate) fn nexus_budget_suffix(app: &App) -> String {
    match (app.nexus_hourly_left, app.nexus_daily_left) {
        (None, None) => String::new(),
        (h, d) => {
            let n = match (h, d) {
                (Some(h), Some(d)) => h.min(d),
                (Some(h), None) => h,
                (None, Some(d)) => d,
                (None, None) => return String::new(),
            };
            tf("view_nexus_budget", &[("n", &n)])
        }
    }
}

/// MO2's "Send to priority..." for plugins: an inline field that takes a load
/// index, opened by the menu row above it.
///
/// The field replaces the row rather than opening a dialog, exactly as the mod
/// list's does - a modal for one number is a lot of ceremony, and the menu is
/// already floating where the user is looking.
fn send_to_plugin_priority<'a>(app: &App, i: usize) -> Element<'a, Message> {
    match app
        .plugin_send_priority
        .as_ref()
        .filter(|(row, _)| *row == i)
    {
        Some((_, typed)) => text_input(t("view_row_number"), typed)
            .on_input(Message::PluginSendToPriorityChanged)
            .on_submit(Message::PluginSendToPriorityCommit)
            .padding(5)
            .size(sz(12))
            .into(),
        None => menu_item(
            t("view_send_to_priority"),
            Message::PluginSendToPriorityStart,
        ),
    }
}

/// The Filters button's label: the count of criteria narrowing the list, if any.
pub(crate) fn filter_button_label(app: &App) -> String {
    match app.filters.active_count() {
        0 => t("view_filters").to_string(),
        n => tf("view_filters_n", &[("n", &n)]),
    }
}

/// The Filters button, badged with how many criteria are currently narrowing
/// the list - so a list that looks short always says why.
pub(crate) fn filter_button<'a>(app: &App) -> Element<'a, Message> {
    let n = app.filters.active_count();
    container(
        button(text(filter_button_label(app)).size(sz(12)))
            .padding(5)
            .on_press(Message::ToggleFilterPane)
            .style(if n > 0 { button::primary } else { button::text }),
    )
    .id(menu_anchor_id(FILTERS_ANCHOR))
    .into()
}

/// MO2's filter pane: one row per criterion, each cycling off -> only -> except.
///
/// Three settings rather than a checkbox because "only conflicted mods" and
/// "everything except conflicted mods" are both real questions, and every
/// criterion here is read from data the list already computes.
pub(crate) fn filter_pane<'a>(app: &App) -> Element<'a, Message> {
    let mut col = Column::new().spacing(2).push(
        Row::new()
            .align_y(iced::Alignment::Center)
            .push(
                text(t("view_filters_heading"))
                    .size(sz(11))
                    .width(Length::Fill),
            )
            .push(
                button(text(t("view_filters_clear")).size(sz(11)))
                    .padding([2, 8])
                    .style(button::text)
                    .on_press(Message::ClearFilters),
            ),
    );
    // Always drawn, one line in either mode, so the rows below never move.
    col = col.push(
        button(
            text(t(if app.filters.match_any {
                "view_filters_match_any"
            } else {
                "view_filters_match_all"
            }))
            .size(sz(11)),
        )
        .width(Length::Fill)
        .padding([2, 6])
        .style(button::text)
        .on_press(Message::ToggleFilterMatch),
    );
    let mut rows = Column::new().spacing(2);
    for (label, state, field) in app.filters.rows() {
        // The state rows end where the content rows (Archives onwards) start.
        if field == FilterField::Archives {
            rows = rows.push(menu_sep());
        }
        rows = rows.push(
            button(
                Row::new()
                    .spacing(6)
                    .push(text(state.mark()).size(sz(11)).font(colony_ui::ui_font()))
                    .push(text(label).size(sz(12)).width(Length::Fill))
                    .push(
                        text(match state {
                            Criterion::Off => "",
                            Criterion::Require => t("view_filter_only"),
                            Criterion::Exclude => t("view_filter_except"),
                        })
                        .size(sz(10)),
                    ),
            )
            .width(Length::Fill)
            .padding([3, 6])
            .style(button::text)
            .on_press(Message::CycleFilter(field)),
        );
    }
    // Twenty rows outgrow a small window. An embedded scrollbar takes its own
    // width instead of covering the "only" and "except" labels.
    col = col.push(container(scrollable(rows).spacing(2)).max_height(scaled(440.0)));
    // Wrapped in a mouse_area that SWALLOWS the press. iced's Stack dispatches
    // top-down and stops only when a widget captures the event; a bare container
    // never captures, so every click landing on the card's own padding, on the
    // header text, or in the gap between two rows fell straight through to the
    // full-window catcher behind it and closed the pane. `on_right_press` is set
    // for the same reason: mouse_area captures a right press only when it has a
    // handler, so without it a right-click reached the mod list THROUGH the open
    // pane and opened a context menu underneath it.
    mouse_area(
        container(col)
            .width(Length::Fixed(scaled(260.0)))
            .padding(6)
            .style(card_style),
    )
    .on_press(Message::Noop)
    .on_right_press(Message::Noop)
    .into()
}

/// A small separator line inside the context menu.
pub(crate) fn menu_sep<'a>() -> Element<'a, Message> {
    // The fill goes on the INNER container, inside the padding. Painted on the
    // padded one, the [2, 6] padding was inside the colour, so what should be a
    // hairline drew as a 5 px full-bleed bar slicing the card in two.
    container(
        container(Space::new().width(Length::Fill).height(Length::Fixed(1.0))).style(
            |_t: &Theme| container::Style {
                background: Some(Background::Color(pal().border_subtle)),
                ..Default::default()
            },
        ),
    )
    .padding([3, 6])
    .into()
}

/// MO2's right-click mod menu, rendered as a floating card (the action set from
/// modlistviewactions.cpp: enable/disable, send-to-top/bottom, explorer, Nexus,
/// reinstall, rename, remove). Shows the rename editor when a rename is in flight.
pub(crate) fn mod_menu_card<'a>(app: &App, i: usize) -> Element<'a, Message> {
    let Some(m) = app.mods.get(i) else {
        return Space::new()
            .width(Length::Shrink)
            .height(Length::Shrink)
            .into();
    };

    // When more than one mod is selected, the right-click menu becomes a batch menu
    // (MO2 swaps the per-mod actions for selection-wide ones).
    if app.selected_mods.len() > 1 {
        return batch_mod_menu_card(app);
    }

    let title = Row::new()
        .spacing(6)
        .push(
            text(m.display_name().to_string())
                .size(sz(13))
                .width(Length::Fill),
        )
        .push(
            button(text("x").size(sz(13)))
                .padding([1, 6])
                .on_press(Message::CloseMenu)
                .style(button::text),
        );

    let mut col = Column::new().spacing(1).push(title);

    // A read-only info line (MO2 surfaces version/category/Nexus id on the row).
    if let Some(r) = app.meta_cache.get(&m.name) {
        let mut bits: Vec<String> = Vec::new();
        if let Some(v) = &r.version {
            bits.push(format!("v{v}"));
        }
        if let Some(c) = &r.category_name {
            bits.push(tf("mod_menu_category", &[("name", c)]));
        }
        if let Some(id) = r.mod_id {
            bits.push(format!("Nexus #{id}"));
        }
        if !bits.is_empty() {
            col = col.push(text(bits.join("  ·  ")).size(sz(10)));
        }
    }

    col = col.push(menu_sep());

    // Inline rename editor (MO2 renameMod) takes over the card while active.
    if let Some((ri, name)) = &app.rename {
        if *ri == i {
            let editor = text_input(t("mod_menu_new_name"), name)
                .on_input(Message::RenameChanged)
                .on_submit(Message::RenameCommit)
                .padding(5)
                .size(sz(12));
            let actions = Row::new()
                .spacing(6)
                .push(tool_btn(t("common_save"), Message::RenameCommit))
                .push(tool_btn(t("common_cancel"), Message::CloseMenu));
            col = col.push(editor).push(actions);
            return menu_frame(col.into());
        }
    }

    // A separator gets a reduced menu: rename, colour, reorder, add-above, remove
    // (no enable/disable, information, reinstall, or Nexus - MO2 parity).
    if m.is_separator() {
        let current = app.meta_cache.get(&m.name).and_then(|r| r.color);
        col = col
            .push(menu_item(t("mod_menu_rename"), Message::RenameStart(i)))
            .push(menu_item_owned(
                t("mod_menu_collapse_others").to_string(),
                Message::CollapseOthers(m.display_name().to_string()),
            ))
            .push(separator_swatches(i, current))
            .push(menu_sep())
            .push(menu_item(t("mod_menu_send_top"), Message::ModSendTop(i)))
            .push(menu_item(
                t("mod_menu_send_bottom"),
                Message::ModSendBottom(i),
            ))
            // The same targeted moves every other row gets. MO2's separator menu
            // calls `addSendToContextMenu()` unchanged (modlistcontextmenu.cpp:395);
            // the conflict entries drop out on their own, because a separator owns
            // no files and so carries no conflict flags - which is MO2's reason
            // too, rather than a test for separator-ness.
            .push(send_to_targets(app, i))
            .push(menu_sep())
            // On a separator, "inside" is the only placement that reads
            // naturally, and it means the END of the group it heads - the same
            // range the fold machinery uses.
            .push(menu_item(
                t("mod_menu_install_inside"),
                Message::InstallAt(group_children(&app.mods, i).end),
            ))
            .push(menu_item(
                t("mod_menu_new_empty_inside"),
                Message::CreateEmptyModAt(group_children(&app.mods, i).end),
            ))
            .push(menu_item(
                t("mod_menu_add_separator_above"),
                Message::AddSeparator(i),
            ))
            .push(menu_sep())
            .push(menu_item(
                t("mod_menu_open_folder"),
                Message::ModOpenFolder(i),
            ))
            .push(menu_sep())
            .push(remove_button(app, i));
        return menu_frame(col.into());
    }

    col = col
        .push(menu_item(
            t("mod_menu_information"),
            Message::ShowModInfo(i),
        ))
        .push(menu_sep())
        .push(menu_item(
            if m.enabled {
                t("mod_menu_disable")
            } else {
                t("mod_menu_enable")
            },
            Message::ToggleMod(i),
        ))
        .push(menu_sep())
        .push(menu_item(t("mod_menu_send_top"), Message::ModSendTop(i)))
        .push(menu_item(
            t("mod_menu_send_bottom"),
            Message::ModSendBottom(i),
        ))
        .push(send_to_targets(app, i))
        .push(menu_sep())
        .push(menu_item(
            t("mod_menu_open_folder"),
            Message::ModOpenFolder(i),
        ));

    // Visit on Nexus + Endorse + Track only when we have a mod id to act on. The
    // Endorse / Track labels reflect the current state (MO2 toggles them).
    let meta = app.created.as_ref().map(|inst| inst.mod_meta(&m.name));
    let has_nexus = app.meta_cache.get(&m.name).and_then(|r| r.mod_id).is_some();
    // Every page this mod has, not just the Nexus one. A mod can have both - a
    // Nexus listing and a GitHub the author actually updates - and a single
    // entry could only ever offer one of them.
    if let Some(url) = meta.as_ref().and_then(|mm| mm.url()) {
        col = col.push(menu_item_owned(
            tf("mod_menu_visit", &[("site", &url_host(&url))]),
            Message::OpenUrl(url),
        ));
    }
    // The person who published it, not just the page. Offered only when Nexus
    // actually gave a profile URL - it is a real account there, unlike the
    // free-text Author field, which is why nothing links to that one.
    if let Some((who, url)) = meta
        .as_ref()
        .and_then(|mm| mm.uploader().zip(mm.uploader_url()))
    {
        col = col.push(menu_item_owned(
            tf("mod_menu_visit_profile", &[("name", &who)]),
            Message::OpenUrl(url),
        ));
    }
    if has_nexus {
        col = col.push(menu_item(
            t("mod_menu_visit_nexus"),
            Message::ModVisitNexus(i),
        ));
        let endorsed = meta.as_ref().is_some_and(|mm| mm.endorsed());
        let endorse_label = if endorsed {
            t("mod_menu_abstain")
        } else {
            t("mod_menu_endorse")
        };
        col = col.push(menu_item(endorse_label, Message::ModEndorse(i)));
        let tracked = meta.as_ref().is_some_and(|mm| mm.tracked());
        let track_label = if tracked {
            t("mod_menu_untrack")
        } else {
            t("mod_menu_track")
        };
        col = col.push(menu_item(track_label, Message::ModTrack(i)));
    }
    // A backup's menu is short: it is not a mod, so enabling, reinstalling,
    // endorsing and the rest have nothing to act on. Restoring is what it is for.
    if m.is_backup() {
        let armed = app.confirm_restore.as_deref() == Some(m.name.as_str());
        col = col.push(menu_item_owned(
            if armed {
                t("mod_menu_restore_confirm").to_string()
            } else {
                t("mod_menu_restore_backup").to_string()
            },
            if armed {
                Message::ConfirmModRestoreBackup(m.name.clone())
            } else {
                Message::ModRestoreBackup(i)
            },
        ));
    } else if !m.is_separator() && !m.unmanaged {
        col = col.push(menu_item(t("mod_menu_back_up"), Message::ModBackup(i)));
    }
    // Offered only when there is actually a warning to silence, so the menu does
    // not carry a line whose effect nobody can see.
    let flagged = app
        .meta_cache
        .get(&m.name)
        .is_some_and(|r| r.invalid_data || r.other_game.is_some());
    if flagged {
        col = col.push(menu_item(
            t("mod_menu_mark_valid"),
            Message::ModMarkValid(i),
        ));
    }
    // Ignore update is a local flag (MO2 shows it for any mod, Nexus id or not).
    let ignored = meta.as_ref().is_some_and(|mm| mm.ignore_update());
    let ignore_label = if ignored {
        t("mod_menu_check_updates")
    } else {
        t("mod_menu_ignore_updates")
    };
    col = col.push(menu_item(ignore_label, Message::ModIgnoreUpdate(i)));

    // Bulk unhide, offered only when the mod actually has hidden files - the
    // conflict scan already tracks that (it is what drives the hidden glyph on the
    // row), so this costs no extra walk.
    let has_hidden = app
        .conflicts
        .as_ref()
        .and_then(|c| c.mod_conflicts((i + 1) as u32))
        .is_some_and(|mc| mc.has_hidden);
    if has_hidden {
        col = col.push(menu_item(
            t("mod_menu_unhide_all"),
            Message::RestoreHiddenFiles(i),
        ));
    }

    col = col
        .push(menu_item(
            t("mod_menu_categories"),
            Message::ShowCategoriesDialog(i),
        ))
        .push(separator_swatches(
            i,
            app.meta_cache.get(&m.name).and_then(|r| r.color),
        ))
        .push(menu_sep())
        // The gap is an INSERTION index: `i` is above this row, `i + 1` below.
        .push(menu_item(
            t("mod_menu_install_above"),
            Message::InstallAt(i),
        ))
        .push(menu_item(
            t("mod_menu_install_below"),
            Message::InstallAt(i + 1),
        ))
        .push(menu_item(
            t("mod_menu_new_empty_above"),
            Message::CreateEmptyModAt(i),
        ))
        .push(menu_sep())
        .push(menu_item(t("mod_menu_reinstall"), Message::ModReinstall(i)))
        .push(menu_item(
            t("mod_menu_reinstall_fresh"),
            Message::ModReinstallFresh(i),
        ))
        .push(menu_item(t("mod_menu_rename"), Message::RenameStart(i)))
        .push(menu_item(
            t("mod_menu_add_separator_above"),
            Message::AddSeparator(i),
        ))
        .push(menu_sep())
        .push(remove_button(app, i));

    menu_frame(col.into())
}

/// The batch context menu shown when several mods are selected at once (MO2's
/// multi-row right-click): enable/disable, send-to-top/bottom, and a two-click
/// Remove that wipes the whole selection from disk.
pub(crate) fn batch_mod_menu_card<'a>(app: &App) -> Element<'a, Message> {
    let targets = real_selection(app);
    let n = targets.len();
    // Mirror the batch toggle's decision so the label reads true ("Disable" when
    // any selected mod is on, else "Enable").
    let any_on = targets
        .iter()
        .any(|&i| app.mods.get(i).is_some_and(|m| m.enabled));
    let toggle_label = if any_on {
        t("mod_menu_disable_selected")
    } else {
        t("mod_menu_enable_selected")
    };

    let title = Row::new()
        .spacing(6)
        .push(
            text(tf("mod_menu_n_selected", &[("n", &n)]))
                .size(sz(13))
                .width(Length::Fill),
        )
        .push(
            button(text("x").size(sz(13)))
                .padding([1, 6])
                .on_press(Message::CloseMenu)
                .style(button::text),
        );

    // Two-click guard: the first click arms (BatchRemoveMods), the second executes
    // (ConfirmBatchRemove). The label + danger style flip once armed.
    let (remove_label, remove_msg) = if app.confirm_batch_remove {
        (t("mod_menu_confirm_remove"), Message::ConfirmBatchRemove)
    } else {
        (t("mod_menu_remove_selected"), Message::BatchRemoveMods)
    };
    let remove = button(text(remove_label).size(sz(12)))
        .width(Length::Fill)
        .padding([4, 8])
        .on_press(remove_msg)
        .style(if app.confirm_batch_remove {
            button::danger
        } else {
            button::text
        });

    let col = Column::new()
        .spacing(1)
        .push(title)
        .push(menu_sep())
        .push(menu_item(toggle_label, Message::BatchToggleMods))
        .push(menu_sep())
        .push(menu_item(t("mod_menu_send_top"), Message::BatchSendTop))
        .push(menu_item(
            t("mod_menu_send_bottom"),
            Message::BatchSendBottom,
        ))
        .push(menu_sep())
        // Anchored on the first REAL target: `real_selection` drops separators
        // and unmanaged rows, so a selection of nothing but those is empty here
        // and indexing it would panic.
        .push(match targets.first() {
            Some(&first) => menu_item(
                t("mod_menu_categories"),
                Message::ShowCategoriesDialog(first),
            ),
            None => Space::new()
                .width(Length::Shrink)
                .height(Length::Shrink)
                .into(),
        })
        .push(menu_sep())
        .push(remove);
    menu_frame(col.into())
}

/// The two-click Remove button shared by the mod and separator menus.
pub(crate) fn remove_button<'a>(app: &App, i: usize) -> Element<'a, Message> {
    let label = if app.confirm_remove == Some(i) {
        t("mod_menu_confirm_remove")
    } else {
        t("mod_menu_remove")
    };
    button(text(label).size(sz(12)))
        .width(Length::Fill)
        .padding([4, 8])
        .on_press(Message::ModRemove(i))
        .style(if app.confirm_remove == Some(i) {
            button::danger
        } else {
            button::text
        })
        .into()
}

/// The eight Colony accents as colour swatches for a mod or a separator (iced
/// has no native colour dialog), plus an "x" to clear back to the default.
///
/// On a separator the colour paints the whole header bar; on an ordinary mod it
/// is washed down into the row background - see `mod_tint`.
pub(crate) fn separator_swatches<'a>(i: usize, current: Option<[u8; 3]>) -> Element<'a, Message> {
    let mut row = Row::new()
        .spacing(3)
        .align_y(iced::Alignment::Center)
        .push(text(t("mod_menu_colour")).size(sz(10)));
    for a in colony_ui::ACCENT_OVERRIDES {
        // Stored as the bytes MO2 writes into meta.ini, not as an accent key.
        let [_, r, g, b] = a.color.to_be_bytes();
        let rgb = [r, g, b];
        let sel = current == Some(rgb);
        let sw = button(
            Space::new()
                .width(Length::Fixed(15.0))
                .height(Length::Fixed(13.0)),
        )
        .padding(0)
        .on_press(Message::SetSeparatorColor(i, Some(rgb)))
        .style(move |_t: &Theme, _s: button::Status| button::Style {
            background: Some(Background::Color(Color::from_rgb8(r, g, b))),
            border: Border {
                color: pal().text_primary,
                width: if sel { 2.0 } else { 0.5 },
                radius: 2.0.into(),
            },
            ..Default::default()
        });
        row = row.push(sw);
    }
    row.push(
        button(text("x").size(sz(10)))
            .padding([1, 4])
            .on_press(Message::SetSeparatorColor(i, None))
            .style(button::text),
    )
    .into()
}

/// The bordered card chrome around the context menu's contents.
pub(crate) fn menu_frame<'a>(content: Element<'a, Message>) -> Element<'a, Message> {
    // 240 rather than 210: at 210 the frame gave 182 px of text, and several
    // labels the program already ships - "Game INIs (in the Proton prefix)",
    // "Back to load order (drag needs it)", "Pack this instance..." - were
    // wrapping to a second line inside a list of single-line rows.
    mouse_area(
        container(content)
            .width(Length::Fixed(scaled(240.0)))
            .padding(6)
            .style(|_t: &Theme| container::Style {
                background: Some(Background::Color(pal().bg_card)),
                border: Border {
                    color: accent(),
                    width: 1.0,
                    radius: 3.0.into(),
                },
                // The one thing that says "this is on top of the window" rather
                // than "this is part of it". The card fill is 1.10:1 against the
                // page behind it and the border is the same hairline the panels
                // already draw, so without a shadow a menu and a panel are the
                // same object.
                shadow: iced::Shadow {
                    color: shade(0.28),
                    offset: iced::Vector::new(0.0, 3.0),
                    blur_radius: 10.0,
                },
                ..Default::default()
            }),
    )
    // Swallow the press. iced's Stack dispatches top-down and stops only when a
    // widget CAPTURES the event; a bare container never does, so a click on the
    // frame's padding, on a separator, or on an inert row fell through to the
    // dismiss catcher behind and closed the menu the user was reading. The
    // filter pane already guarded itself this way; the menus did not.
    .on_press(Message::Noop)
    .on_right_press(Message::Noop)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::*;

    #[test]
    fn saved_tree_lists_each_winner_with_its_source_redacted() {
        let home = std::env::var("HOME").unwrap();
        let dir = std::env::temp_dir().join(format!("eidos-tree-{}", std::process::id()));
        let (game, modroot, ow) = (
            dir.join("game"),
            dir.join("mods/AAA"),
            dir.join("overwrite"),
        );
        for (p, body) in [
            (game.join("Skyrim.esm"), "v"),
            (modroot.join("textures/a.dds"), "mod"),
            (modroot.join("textures/b.dds"), "only the mod"),
            (modroot.join("meta.ini"), "[General]"),
            (modroot.join("fomod/ModuleConfig.xml"), "<x/>"),
            (ow.join("textures/a.dds"), "ow"),
        ] {
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, body).unwrap();
        }
        let stack =
            eidos_core::LayerStack::new_unindexed(vec![modroot.clone(), game.clone()], ow.clone())
                .hiding_mod_metadata();
        let mut sources = DataSources::new();
        sources.insert(ow, "Overwrite".into());
        sources.insert(modroot, format!("{home}/AAA"));
        sources.insert(game, "[skyrimse]".into());
        let text = merged_tree_text(&stack, &sources);
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines.contains(&"Skyrim.esm\t[skyrimse]"));
        assert!(
            lines.contains(&"textures/a.dds\tOverwrite"),
            "the winner, once: {lines:?}"
        );
        assert_eq!(
            lines
                .iter()
                .filter(|l| l.starts_with("textures/a.dds"))
                .count(),
            1
        );
        assert!(!text.contains("meta.ini") && !text.contains("fomod/"));
        let b = lines
            .iter()
            .find(|l| l.starts_with("textures/b.dds\t"))
            .expect("a line for the mod's own file");
        assert!(
            b.ends_with("AAA") && !b.contains(&home),
            "redacted, not dropped: {b}"
        );
        assert!(!text.contains(&home), "{text}");
        fs::remove_dir_all(dir).unwrap();
    }

    fn sorted(v: &[&str]) -> Vec<String> {
        let mut o: Vec<String> = v.iter().map(|s| s.to_string()).collect();
        o.sort();
        o
    }

    #[test]
    fn the_tree_shows_one_level_and_counts_what_is_below() {
        // Lin's real Overwrite in miniature: a Root/ subtree beside the tool's own
        // files. The root level must be four rows, not 4902.
        let e = sorted(&[
            "CalienteTools/BodySlide/Config.xml",
            "CalienteTools/BodySlide/Log_BS.txt",
            "Root/meshes/actors/body.nif",
            "Root/meshes/armor/boots.nif",
            "Root/d3dx9_42.log",
            "note.txt",
        ]);
        let top = tree_children(&e, "");
        assert_eq!(
            top,
            vec![
                ("CalienteTools".to_string(), Some(2)),
                ("Root".to_string(), Some(3)),
                ("note.txt".to_string(), None),
            ],
            "folders first with their recursive file count, then loose files"
        );
        assert_eq!(
            tree_children(&e, "Root"),
            vec![
                ("meshes".to_string(), Some(2)),
                ("d3dx9_42.log".to_string(), None)
            ]
        );
        assert_eq!(
            tree_children(&e, "Root/meshes/actors"),
            vec![("body.nif".to_string(), None)]
        );
    }

    #[test]
    fn a_prefix_that_is_not_a_path_component_is_not_a_child() {
        // "Rootless" must not be mistaken for something under "Root", which is
        // what a bare starts_with would do.
        let e = sorted(&["Root/a.nif", "Rootless/b.nif", "Roo/c.nif"]);
        assert_eq!(tree_children(&e, "Root"), vec![("a.nif".to_string(), None)]);
    }

    #[test]
    fn nothing_is_expanded_so_only_the_top_level_is_drawn() {
        let e = sorted(&[
            "Root/meshes/actors/body.nif",
            "Root/meshes/armor/boots.nif",
            "CalienteTools/BodySlide/Config.xml",
        ]);
        let app = nav_app(&[]);
        let rows = overwrite_tree_rows(&app, &e, 3000);
        assert_eq!(
            rows.len(),
            2,
            "two folders closed, and none of their contents"
        );
        assert!(rows.iter().all(|r| r.depth == 0));
    }

    #[test]
    fn expanding_a_folder_reveals_exactly_its_children() {
        let e = sorted(&[
            "Root/meshes/actors/body.nif",
            "Root/meshes/armor/boots.nif",
            "Root/d3dx9_42.log",
        ]);
        let mut app = nav_app(&[]);
        app.overwrite_expanded.insert("Root".to_string());
        let rows = overwrite_tree_rows(&app, &e, 3000);
        let drawn: Vec<&str> = rows.iter().map(|r| r.rel.as_str()).collect();
        assert_eq!(drawn, vec!["Root", "Root/meshes", "Root/d3dx9_42.log"]);
        // Still closed one level down: the grandchildren stay out.
        assert!(!drawn.iter().any(|r| r.starts_with("Root/meshes/")));

        app.overwrite_expanded.insert("Root/meshes".to_string());
        let deep = overwrite_tree_rows(&app, &e, 3000);
        assert_eq!(
            deep.iter().filter(|r| r.depth == 2).count(),
            2,
            "actors and armor"
        );
    }

    #[test]
    fn the_row_budget_is_respected() {
        let many: Vec<String> = (0..500).map(|i| format!("d/f{i:04}.txt")).collect();
        let mut app = nav_app(&[]);
        app.overwrite_expanded.insert("d".to_string());
        assert_eq!(overwrite_tree_rows(&app, &many, 10).len(), 10);
    }

    #[test]
    fn a_menu_label_names_the_host_not_the_whole_url() {
        assert_eq!(
            url_host("https://www.loverslab.com/files/file/123-x/"),
            "loverslab.com"
        );
        assert_eq!(url_host("https://github.com/a/b"), "github.com");
        assert_eq!(url_host("http://example.org"), "example.org");
        // Anything unparseable falls back to the whole string rather than
        // rendering an entry that reads "Visit ".
        assert_eq!(url_host("nonsense"), "nonsense");
    }

    #[test]
    fn restoring_hidden_files_keeps_external_links_opaque_and_reports_collisions() {
        let (app, root) = list_app(&["Personal"]);
        let dir = app.mods[0].path.clone();
        let outside = root.join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("sentinel.mohidden"), b"outside").unwrap();
        std::os::unix::fs::symlink(&outside, dir.join("link")).unwrap();
        fs::write(dir.join("local.mohidden"), b"local").unwrap();
        assert_eq!(restore_hidden_files(&dir).unwrap(), 1);
        assert!(outside.join("sentinel.mohidden").is_file());
        fs::write(dir.join("local.mohidden"), b"new").unwrap();
        assert!(restore_hidden_files(&dir).is_err());
        assert_eq!(fs::read(dir.join("local")).unwrap(), b"local");
        assert_eq!(fs::read(dir.join("local.mohidden")).unwrap(), b"new");
        fs::remove_file(dir.join("local.mohidden")).unwrap();
        fs::write(dir.join("LOCAL.mohidden"), b"new").unwrap();
        assert!(restore_hidden_files(&dir).is_err());
        assert_eq!(fs::read(dir.join("local")).unwrap(), b"local");
        assert!(dir.join("LOCAL.mohidden").is_file());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_nexus_budget_shows_only_once_the_server_has_answered() {
        let mut app = nav_app(&[]);
        assert_eq!(
            nexus_budget_suffix(&app),
            "",
            "no invented number before the first call"
        );

        // The smaller of the two buckets is the one that matters: the daily
        // budget is large enough to be uninteresting until the hourly is spent.
        app.nexus_hourly_left = Some(1400);
        app.nexus_daily_left = Some(2200);
        assert!(nexus_budget_suffix(&app).contains("1400"));
        app.nexus_hourly_left = Some(2400);
        app.nexus_daily_left = Some(90);
        assert!(nexus_budget_suffix(&app).contains("90"));
        // And one bucket alone is still worth saying.
        app.nexus_daily_left = None;
        assert!(nexus_budget_suffix(&app).contains("2400"));
    }

    #[test]
    fn the_data_tree_hides_what_the_mount_hides() {
        // The tab used to re-implement the union merge beside the real one, and
        // had drifted: it showed `.eidoswh.<name>` markers as ordinary rows, and
        // showed the lower-layer files those markers DELETE as winners - so it
        // claimed the game would see files the mount hides.
        let (app, root) = data_app(
            &[("mod.esp", "from the mod")],
            &[(&format!("{}Skyrim.esm", eidos_core::WHITEOUT_PREFIX), "")],
        );
        let names: Vec<String> = merged_listing(&app, "")
            .into_iter()
            .map(|r| r.name)
            .collect();
        assert!(names.contains(&"mod.esp".to_string()), "{names:?}");
        assert!(
            !names
                .iter()
                .any(|n| n.starts_with(eidos_core::WHITEOUT_PREFIX)),
            "the marker is bookkeeping, not a file: {names:?}"
        );
        assert!(
            !names.contains(&"Skyrim.esm".to_string()),
            "a whited-out file is NOT in the merged view: {names:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_data_tab_leaves_out_a_mods_manager_files() {
        let (app, root) = data_app(
            &[
                ("meta.ini", "x"),
                ("readme.txt", "x"),
                ("Root/skse64_loader.exe", "x"),
                ("mod.esp", "x"),
            ],
            &[],
        );
        let names: Vec<_> = merged_listing(&app, "")
            .into_iter()
            .map(|r| r.name)
            .collect();
        assert_eq!(names, ["mod.esp", "Skyrim.esm"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_contested_data_row_lists_the_layers_it_beats() {
        let (mut app, root) = data_app(
            &[("textures/shared.dds", "mod")],
            &[("textures/shared.dds", "generated")],
        );
        app.conflicts = compute_conflicts(&app);
        let rows = merged_listing(&app, "textures");
        let row = rows.iter().find(|r| r.name == "shared.dds").unwrap();
        assert_eq!(row.source, "[Overwrite]");
        assert_eq!(row.also_in, ["AAA"]);
        let top = merged_listing(&app, "");
        let folder = top.iter().find(|r| r.name == "textures").unwrap();
        assert!(
            folder.also_in.is_empty(),
            "a folder has no providers to list"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_data_row_names_the_layer_that_actually_provides_it() {
        let (app, root) = data_app(&[("mod.esp", "x")], &[("gen.json", "y")]);
        let rows = merged_listing(&app, "");
        let by = |n: &str| {
            rows.iter()
                .find(|r| r.name == n)
                .map(|r| r.source.clone())
                .unwrap_or_default()
        };
        assert_eq!(by("gen.json"), "[Overwrite]");
        assert_eq!(by("mod.esp"), "AAA");
        assert_eq!(by("Skyrim.esm"), "[skyrimse]");
        // And the size column reads the WINNER's file, not some other layer's.
        let m = rows.iter().find(|r| r.name == "mod.esp").unwrap();
        assert_eq!(m.size, Some(1));
        assert!(m.real.ends_with("mods/AAA/mod.esp"), "{:?}", m.real);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_data_source_is_the_longest_root_found_by_lookup() {
        // Attribution used to scan every root per entry, O(entries x mods). The
        // lookup must keep its longest-prefix rule: a mod nested under another
        // root belongs to the inner one, and a sibling that merely shares a
        // string prefix (`mods/A` vs `mods/AB`) is not a match at all.
        let mut sources = DataSources::new();
        sources.insert(PathBuf::from("/i/mods/A"), "A".to_string());
        sources.insert(PathBuf::from("/i/mods/A/inner"), "Inner".to_string());
        sources.insert(PathBuf::from("/g/Data"), "[skyrimse]".to_string());
        let src = |p: &str| data_source(&sources, Path::new(p));
        assert_eq!(src("/i/mods/A/inner/x.nif"), "Inner");
        assert_eq!(src("/i/mods/A/meshes/x.nif"), "A");
        assert_eq!(src("/i/mods/A"), "A");
        assert_eq!(src("/i/mods/AB/x.nif"), "");
        assert_eq!(src("/g/Data/Skyrim.esm"), "[skyrimse]");
    }

    #[test]
    fn the_data_filter_reaches_into_folders_and_drops_empty_ones() {
        let (mut app, root) = data_app(
            &[("meshes/actors/thing.nif", "x"), ("scripts/other.pex", "y")],
            &[],
        );
        // Unfiltered and unexpanded: only the top level draws.
        let top: Vec<String> = data_tree_rows(&app, 500)
            .into_iter()
            .map(|r| r.rel)
            .collect();
        assert!(top.contains(&"meshes".to_string()));
        assert!(
            !top.iter().any(|r| r.contains('/')),
            "nothing is expanded: {top:?}"
        );

        // A filter looks THROUGH folders - the match is somewhere in the tree,
        // not necessarily on the level the user happens to have open.
        app.data_query = "thing".to_string();
        let hits: Vec<String> = data_tree_rows(&app, 500)
            .into_iter()
            .map(|r| r.rel)
            .collect();
        assert!(
            hits.contains(&"meshes/actors/thing.nif".to_string()),
            "{hits:?}"
        );
        assert!(
            hits.contains(&"meshes".to_string()),
            "its parents stay, to reach it: {hits:?}"
        );
        assert!(
            !hits.iter().any(|r| r.starts_with("scripts")),
            "a branch with no match is dropped whole: {hits:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn conflicts_only_needs_a_conflict_map_and_says_nothing_without_one() {
        let (mut app, root) = data_app(&[("mod.esp", "x")], &[]);
        app.data_conflicts_only = true;
        assert!(app.conflicts.is_none());
        // No map means nothing is KNOWN to conflict. Reporting rows as
        // contested on no evidence would be worse than an empty list.
        assert!(data_tree_rows(&app, 500).is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn plain_browsing_skips_the_index_and_a_whole_tree_walk_builds_it() {
        // The indexed stack walked every enabled mod on the UI thread after each
        // toggle while the Data tab was open, to answer one root listing.
        let (mut app, root) = data_app(&[("meshes/actors/thing.nif", "x")], &[]);
        let indexed = |app: &App| {
            let cached = app.data_stack.borrow();
            let (_, indexed, stack, _) = cached.as_ref().expect("built by the walk");
            assert_eq!(*indexed, stack.index_declined().is_none());
            *indexed
        };
        let browsed = data_tree_rows(&app, 500);
        assert!(!indexed(&app), "browsing the root needs no index");

        // A filter crosses every folder: unindexed, that is a read of each
        // layer's copy of every path component, per folder.
        app.data_query = "thing".to_string();
        let hits: Vec<String> = data_tree_rows(&app, 500)
            .into_iter()
            .map(|r| r.rel)
            .collect();
        assert!(indexed(&app), "a filter upgrades the stack");
        assert!(
            hits.contains(&"meshes/actors/thing.nif".to_string()),
            "{hits:?}"
        );
        // And keeps it for the generation: clearing the filter does not drop
        // back, or retyping it would pay the walk again.
        app.data_query.clear();
        let again = data_tree_rows(&app, 500);
        assert!(indexed(&app));
        assert_eq!(
            browsed.iter().map(|r| &r.rel).collect::<Vec<_>>(),
            again.iter().map(|r| &r.rel).collect::<Vec<_>>(),
            "both stacks answer alike"
        );

        // A new generation starts unindexed again; a wide expansion upgrades.
        app.view_generation.set(app.view_generation.get() + 1);
        data_tree_rows(&app, 500);
        assert!(!indexed(&app));
        app.data_expanded = (0..=DATA_UNINDEXED_MAX_EXPANDED)
            .map(|i| format!("dir{i}"))
            .collect();
        // Asked directly: the root listing is already memoised for this
        // generation, and these folders do not exist to be listed.
        data_stack(&app);
        assert!(indexed(&app), "many open folders cost more than one index");
        let _ = fs::remove_dir_all(&root);
    }
}
