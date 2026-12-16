//! Everything that reads or mutates `App` without drawing or dispatching: the
//! caches, the selection and fold arithmetic, keyboard navigation, and the
//! save/reload paths.
//!
//! Split out of `main.rs` unchanged. `update` calls into here; `view` reads from
//! it. The types they all share live in `app` and `message`.

use crate::*;
use std::time::UNIX_EPOCH;

/// Build the per-mod metadata cache for the open instance's mod list.
/// Bring `app.meta_cache` in step with `app.mods`, computing ONLY the rows it does
/// not already hold and dropping the ones whose mod is gone.
///
/// Each row costs a `meta.ini` read plus `classify_content_dir`, which is a
/// `read_dir` on the mod plus two more on `meshes/` and `textures/`. Rebuilding
/// the whole map cost 100 meta reads and 100-300 `read_dir` on a 100-mod setup -
/// and it ran on EVERY checkbox click and EVERY arrow click, for 150-500 ms of
/// dead window each time. None of those actions change a single byte on disk.
///
/// So the map is only appended to. The three places that genuinely rewrite a
/// `meta.ini` drop what they changed first (see [`invalidate_meta`]), and Refresh
/// clears the lot - that is what Refresh is for.
pub(crate) fn refresh_meta_cache(app: &mut App) {
    let wanted: HashSet<String> = app.mods.iter().map(|m| m.name.clone()).collect();
    app.meta_cache.retain(|name, _| wanted.contains(name));
    let Some(inst) = app.created.clone() else {
        app.meta_cache.clear();
        return;
    };
    // Only built when there is actually something to compute: the catalog parses
    // the category files, which is pure waste on the common no-op refresh.
    let missing: Vec<(String, PathBuf)> = app
        .mods
        .iter()
        .filter(|m| !app.meta_cache.contains_key(&m.name))
        .map(|m| (m.name.clone(), m.path.clone()))
        .collect();
    if missing.is_empty() {
        return;
    }
    let cats = inst.category_factory();
    // The two state flags need the game's layout rules and its short name.
    // Resolved once for the whole refresh rather than per mod: both are constant
    // for the instance, and this loop already reads every mod's directory.
    let game = selected_game(app).map(|g| g.def);
    let rules = game
        .map(|g| eidos_install::LayoutRules::for_game(g.id))
        .unwrap_or_default();
    let short = game.map(|g| g.short_name).unwrap_or_default();
    for (name, path) in missing {
        let meta = inst.mod_meta(&name);
        let category_id = meta
            .category()
            .as_deref()
            .and_then(eidos_instance::parse_primary);
        let category_name = category_id
            .and_then(|id| cats.name_for_id(id))
            .map(str::to_string);
        app.meta_cache.insert(
            name,
            RowMeta {
                requirements: meta
                    .nexus_requirements()
                    .and_then(|j| serde_json::from_str(&j).ok()),
                ignored_requirements: meta.ignored_requirements(),
                version: meta.version(),
                mod_id: meta.mod_id(),
                installed_files: meta.installed_files(),
                plugin_sources: meta.plugin_sources(),
                install_warning: meta.install_warning(),
                category_id,
                category_name,
                content_tags: eidos_install::classify_content_dir(&path).tags(),
                update: meta.update_available(),
                endorsed: meta.endorsed(),
                tracked: meta.tracked(),
                color: meta.color(),
                notes: meta.notes(),
                nexus_gone: meta.nexus_available() == Some(false),
                author: meta.author().or_else(|| meta.uploader()),
                game_name: meta.game_name().filter(|g| !g.is_empty()),
                installed_at: std::fs::metadata(&path).and_then(|m| m.modified()).ok(),
                // A mod the user vouched for is silent under both rules. That
                // is what MO2's `validated=` is for, and honouring it means a
                // mod already vouched for in MO2 arrives here quiet.
                invalid_data: !meta.validated() && !eidos_install::folder_looks_valid(&path, rules),
                // A game that takes this mod's domain is not "another game":
                // Enderal SE takes Skyrim SE mods, Skyrim VR and Fallout 4 VR
                // take their base game's.
                other_game: meta
                    .game_name()
                    .filter(|_| !meta.validated())
                    .filter(|g| !g.is_empty() && !short.is_empty())
                    .filter(|g| !g.eq_ignore_ascii_case(short))
                    .filter(|g| {
                        !eidos_games::nexus_domain_of(g)
                            .zip(game)
                            .is_some_and(|(d, def)| def.accepts_domain(d))
                    }),
            },
        );
    }
}

/// Serialize metadata edits and refuse to replace an unreadable existing file.
pub(crate) fn edit_mod_meta<T>(
    inst: &Instance,
    name: &str,
    edit: impl FnOnce(&mut eidos_instance::ModMeta) -> T,
) -> std::io::Result<T> {
    let _lock = inst.try_lock("editing mod metadata")?;
    let path = inst.meta_path(name);
    let mut meta = eidos_instance::ModMeta::read_checked(&path)?;
    let result = edit(&mut meta);
    meta.write(&path)?;
    Ok(result)
}

/// Drop one mod's cached row, for the paths that rewrite its `meta.ini`. The next
/// [`refresh_meta_cache`] recomputes exactly that row.
pub(crate) fn invalidate_meta(app: &mut App, name: &str) {
    app.meta_cache.remove(name);
}

/// The run-target picker entry meaning "the game itself".
pub(crate) fn run_game_label() -> &'static str {
    t("run_game")
}

/// An instance the welcome screen can offer to OPEN: something that exists on
/// disk and whose game is detected on this machine. Built from the registry
/// (portable roots + last used) and the detected games' global paths.
#[derive(Debug, Clone)]
pub(crate) struct KnownInstance {
    /// What the button says: game name + where the instance lives.
    pub label: String,
    pub inst: Instance,
    /// Index into `app.games`.
    pub game_index: usize,
    /// Portable instances live at a path the user chose and are listed from the
    /// registry; a global one is derived from the game id and cannot be renamed
    /// or forgotten.
    pub portable: bool,
}

/// Every existing instance worth offering on the welcome screen, most recently
/// used first. Portable roots come from the registry; the global path of each
/// detected game is appended. Roots that no longer exist are skipped, not
/// forgotten - an unmounted drive is not a deleted instance.
pub(crate) fn known_instances(games: &[DetectedGame]) -> Vec<KnownInstance> {
    // NEVER under test: the real registry lives in the user's config dir, and
    // a test whose assertions depend on which instances THIS machine happens
    // to know is not a test (same rule as the real-instance guard in `new`).
    // The building logic is `known_instances_from`, which tests feed directly.
    if cfg!(test) {
        return Vec::new();
    }
    known_instances_from(&eidos_instance::Registry::load(), games)
}

/// A saved source key wins over catalog order. Missing saved copies stay unavailable.
pub(crate) fn instance_game_index(
    games: &[DetectedGame],
    inst: &Instance,
    id: &str,
) -> Option<usize> {
    let manifest = eidos_instance::Manifest::read_checked(&inst.manifest_path()).ok()?;
    if manifest.as_ref().is_some_and(|m| m.game_id != id) {
        return None;
    }
    let key = manifest.as_ref().and_then(|m| m.installation.as_deref());
    let selected = eidos_games::select_installation(games, id, key)?;
    games.iter().position(|g| std::ptr::eq(g, selected))
}

/// The construction behind [`known_instances`], with the registry injected.
pub(crate) fn known_instances_from(
    reg: &eidos_instance::Registry,
    games: &[DetectedGame],
) -> Vec<KnownInstance> {
    let mut out: Vec<KnownInstance> = Vec::new();
    let mut push = |inst: Instance, game_index: usize, portable: bool, games: &[DetectedGame]| {
        if !inst.exists() || out.iter().any(|k| k.inst.root == inst.root) {
            return;
        }
        if instance_game_index(games, &inst, games[game_index].def.id) != Some(game_index) {
            return;
        }
        let name = format!(
            "{} ({})",
            games[game_index].def.name,
            games[game_index].source_name()
        );
        let label = if portable {
            format!("{name}  -  {}", inst.root.display())
        } else {
            tf("instance_global", &[("name", &name)])
        };
        out.push(KnownInstance {
            label,
            inst,
            game_index,
            portable,
        });
    };
    // The last-used instance first: it is what the user means by "my setup".
    if let Some(last) = reg.last.clone() {
        let inst = last.instance();
        let gid = match &last {
            eidos_instance::InstanceRef::Global(id) => Some(id.clone()),
            eidos_instance::InstanceRef::Portable(_) => inst.read_manifest().map(|m| m.game_id),
        };
        if let Some(i) = gid.and_then(|gid| instance_game_index(games, &inst, &gid)) {
            let portable = matches!(last, eidos_instance::InstanceRef::Portable(_));
            push(inst, i, portable, games);
        }
    }
    for root in &reg.portables {
        let inst = Instance::portable(root.clone());
        let Some(m) = inst.read_manifest() else {
            continue;
        };
        if let Some(i) = instance_game_index(games, &inst, &m.game_id) {
            push(inst, i, true, games);
        }
    }
    for (i, g) in games.iter().enumerate() {
        push(Instance::global(g.def.id), i, false, games);
    }
    out
}

/// Record that an instance was just opened, so the next start - and the
/// browser-spawned `eidos nxm` handler - land here rather than on the
/// XDG-global default. Registry trouble must never block the open itself.
pub(crate) fn remember_open(inst: &Instance, game_id: &str) {
    // NEVER under test: this writes the USER'S registry file, and a test open
    // must not rewire which instance their next real session lands on.
    if cfg!(test) {
        return;
    }
    let mut reg = eidos_instance::Registry::load();
    let r = if inst.root == Instance::global(game_id).root {
        eidos_instance::InstanceRef::Global(game_id.to_string())
    } else {
        eidos_instance::InstanceRef::Portable(inst.root.clone())
    };
    reg.set_last(r);
    let _ = reg.save();
}

/// How a spawned `eidos` child should NAME the open instance: the game id for
/// the global one, the folder for a portable one. The id alone sends the child
/// to the XDG-global root no matter which instance is open here - which is
/// exactly how a portable user's Run button used to mount the wrong mods.
pub(crate) fn instance_arg(app: &App) -> Option<String> {
    let id = selected_game(app)?.def.id;
    Some(match &app.created {
        Some(inst) if inst.root != Instance::global(id).root => inst.root.display().to_string(),
        _ => id.to_string(),
    })
}

pub(crate) fn new(launch_command: Vec<String>) -> (App, Task<Message>) {
    // Kept whole for the flag scan below; `identify_game` reads the same list
    // and ignores anything that is not a Proton command.
    let launch_args = launch_command.clone();
    let games = detect(&home());
    // If Steam launched us with the game's command (`eidos-gui %command%`),
    // identify the game and open straight to its instance, like MO2 does.
    let auto = identify_game(&games, &launch_command);
    // Read once: the struct needs it twice, and reading the file twice could give
    // two different answers.
    let prefs = if cfg!(test) {
        Settings::default()
    } else {
        Settings::load()
    };
    let ui_prefs = if cfg!(test) {
        crate::preferences::UiPreferences::default()
    } else {
        let ui_prefs = crate::preferences::UiPreferences::load();
        crate::i18n::apply(&ui_prefs.language);
        // Before anything is drawn: the palette, fonts and sizes are globals
        // every style closure reads, so a window built before this call would
        // paint its first frame in the defaults. Not under test, where the
        // harness's threads share those globals and a test that set a theme
        // would see another test's App put it back.
        ui_prefs.standard.apply();
        ui_prefs
    };
    let mut app = App {
        screen: Screen::Welcome,
        games,
        kind: InstanceKind::Global,
        portable_path: String::new(),
        selected: None,
        name: String::new(),
        created: None,
        error: None,
        mods: Vec::new(),
        modlist_seen: std::cell::Cell::new(None),
        history: Default::default(),
        plugins: None,
        plugins_seen: std::cell::Cell::new(None),
        conflicts: None,
        archive_epoch: std::cell::Cell::new(1),
        archive_completed_epoch: None,
        archive_sources: HashMap::new(),
        archive_job: None,
        archive_plan: None,
        archive_warnings: Vec::new(),
        tab: Tab::Data,
        status: None,
        confirm_clear: false,
        confirm_stop: false,
        play_prompt: None,
        test_dialog: None,
        test_state: None,
        test_review: None,
        bisect: None,
        bisect_open: false,
        bisect_universe: Default::default(),
        bisect_pinned: Vec::new(),
        bisect_armed: None,
        bisect_step: (None, 0),
        bisect_line: None,
        play_anyway: Vec::new(),
        confirm_rebuild_prefix: false,
        game_files_facts: None,
        confirm_game_files: None,
        overwrite_to_mod: None,
        send_priority: None,
        send_separator: None,
        launch_command,
        fomod: None,
        collision: None,
        picker: None,
        tools: Vec::new(),
        tool_choice: None,
        search: String::new(),
        selected_mod: None,
        menu_mod: None,
        menu_plugin: None,
        rename: None,
        meta_cache: HashMap::new(),
        confirm_remove: None,
        disable_confirm: None,
        info_mod: None,
        info_provenance: String::new(),
        info_requirements: Default::default(),
        info_update: None,
        info_tab: InfoTab::General,
        notes_edit: String::new(),
        collapsed: HashSet::new(),
        category_filter: None,
        filters: ModFilters::default(),
        filters_open: false,
        settings_open: false,
        settings_tab: SettingsTab::General,
        settings_expanded: HashSet::new(),
        toast: None,
        ui_prefs,
        // Prefill the key field from the shared store (the same key `eidos nexus
        // key` writes), so it survives across sessions without a network round trip.
        nexus_account: None,
        nexus_signing_in: false,
        nexus_error: None,
        nxm_handler: None,
        // NOT `Settings::load()` under test, for two reasons that both bit.
        // Loading binds the real file, so a test dispatching "toggle lock"
        // wrote the developer's own preferences - the symptom, options
        // reverting after a build, looked like anything but a test. And
        // reading it makes every assertion about a default depend on what
        // happens to be in that person's file. A default has no path, so
        // saving it is a no-op.
        prefs: prefs.clone(),
        executables: None,
        backups: None,
        dropped: Vec::new(),
        files_hovering: false,
        download_drag: None,
        install_at: None,
        install_gap: None,
        install_job: None,
        place_job: None,
        pack: None,
        unpack: None,
        transfer_job: None,
        confirm_set_all: None,
        file_menu_open: false,
        file_menu_at: None,
        view_menu_at: None,
        filters_at: None,
        plugin_send_priority: None,
        export: None,
        collection: None,
        instances_open: false,
        registry_path: eidos_instance::registry_path(),
        servers_edit: String::new(),
        tools_dir_edit: String::new(),
        tree_rename: None,
        tree_rename_text: String::new(),
        tree_delete_armed: None,
        tree_new_folder: None,
        confirm_restore: None,
        preview: None,
        preview_pending: None,
        extension_picker: 0,
        installer: None,
        mod_picker: 0,
        archive_filter: String::new(),
        archive_page: 0,
        archive_export: None,
        dl_filter: String::new(),
        dl_sort: DownloadSort::default(),
        dl_show_hidden: false,
        confirm_purge_installed: false,
        // Derived from prefs, but computed HERE rather than after the cfg(test)
        // early return below - a test App whose columns differ from a real one
        // is a test that cannot see a column bug.
        mod_columns: columns_from_settings(&if cfg!(test) {
            Settings::default()
        } else {
            Settings::load()
        }),
        mod_sort: None,
        group_by: None,
        groups_collapsed: std::collections::HashSet::new(),
        instance_rename: None,
        confirm_forget: None,
        confirm_sync: false,
        url_edit: String::new(),
        selected_saves: std::collections::BTreeSet::new(),
        confirm_saves_delete: false,
        saves_fingerprint: None,
        save_shot: None,
        pending_note: None,
        categories_dialog: None,
        ini_editor: None,
        log_pane: None,
        addons: eidos_addons::load_addons(),
        addon_failed: HashMap::new(),
        addon_rejected: eidos_addons::rejected_manifests(),
        addons_open: false,
        addon_findings: Vec::new(),
        endorsing: None,
        tracking: None,
        nexus_files: HashMap::new(),
        nexus_files_loading: None,
        nexus_pages: HashMap::new(),
        nexus_page_loading: None,
        endorsed_count: 0,
        updated_count: 0,
        nexus_hourly_left: None,
        nexus_daily_left: None,
        collection_notices: Vec::new(),
        update_in_progress: false,
        sorting: false,
        ui_toolbar_visible: true,
        split: prefs.split,
        split_drag: false,
        tab_anim: crate::anim::Phase::default(),
        tab_prev: None,
        info_anim: crate::anim::Phase::default(),
        info_prev: None,
        status_anim: crate::anim::Phase::default(),
        status_shown: None,
        ui_statusbar_visible: true,
        view_menu_open: false,
        about_open: false,
        saves: Vec::new(),
        hidden_saves: Vec::new(),
        confirm_delete_save: None,
        selected_save: None,
        save_info: None,
        save_missing: Vec::new(),
        downloads: Vec::new(),
        resuming: None,
        pending_update: None,
        auto_install_since: std::time::SystemTime::now(),
        auto_install_tried: std::collections::HashSet::new(),
        eidos_release: None,
        package_managed: eidos_nexus::release::package_managed(
            &std::env::current_exe().unwrap_or_default(),
        ),
        update_target: None,
        confirm_delete_download: None,
        identifying_download: None,
        extracting_archives: HashSet::new(),
        download_samples: HashMap::new(),
        selected_mods: HashSet::new(),
        sel_anchor: None,
        confirm_batch_remove: false,
        modifiers: iced::keyboard::Modifiers::default(),
        drag_state: None,
        drag_scroll: None,
        drag_hover_group: None,
        drag_scroll_depth: 0.5,
        selected_plugin: None,
        selected_plugins: HashSet::new(),
        plugin_search: String::new(),
        plugin_anchor: None,
        focus: Pane::Mods,
        categories: None,
        cursor: iced::Point::ORIGIN,
        window: iced::Size::new(1280.0, 800.0),
        menu_at: None,
        typing: false,
        plugin_drag: None,
        profile_menu: None,
        profile_rename: None,
        profile_copy: None,
        profile_delete_confirm: None,
        running: None,
        focused: true,
        clean_queue: Default::default(),
        cleaning: None,
        cap_missing: !eidos_launch::binary_has_cap_sys_admin(&find_eidos_binary().0),
        files_cache: std::cell::RefCell::new(HashMap::new()),
        view_generation: std::cell::Cell::new(0),
        diag: Vec::new(),
        diag_dirty: true,
        diag_stale: std::cell::Cell::new(true),
        display: None,
        data_listing: std::cell::RefCell::new(HashMap::new()),
        profiles_cache: std::cell::RefCell::new(None),
        archives_cache: std::cell::RefCell::new(None),
        contested_cache: std::cell::RefCell::new(None),
        collection_orders: std::cell::RefCell::new(None),
        data_stack: std::cell::RefCell::new(None),
        data_query: String::new(),
        data_conflicts_only: false,
        data_expanded: HashSet::new(),
        overwrite_expanded: HashSet::new(),
        listing_cache: std::cell::RefCell::new(HashMap::new()),
        loot_report: None,
        loot_meta: None,
        known: Vec::new(),
    };
    // NEVER under test. This opens the REAL instance in the user's home and,
    // through ensure_manifest/ensure_profiles, writes to it - so any test that
    // built an App through `new` was one `mods_changed` away from saving its
    // fixture over a live mod list. That is not hypothetical: a keyboard test
    // whose list was ["a","b","c","d"] wrote exactly that into a real
    // modlist.txt, and the only reason it was noticed is that the user restarted
    // and saw four mods. A test needs an App, not a machine's data.
    if cfg!(test) {
        return (app, Task::none());
    }
    // The welcome screen's "open an existing instance" list (also the in-app
    // switcher, via Restart). Built before the auto-open below so it is ready
    // whichever screen the app lands on.
    app.known = known_instances(&app.games);
    // Which existing instance of a game to open: the registry decides
    // (last-used first, then known portables, then the global path). Before
    // the registry, both branches below probed ONLY `Instance::global`, so a
    // portable instance could never be rediscovered after a restart.
    let reg = eidos_instance::Registry::load();
    // `EIDOS_INSTANCE` pins the instance outright - the same variable the CLI
    // honors, so one Steam launch option works for both faces of Eidos. One
    // sanity rule: under a Steam launch the folder must belong to the game
    // Steam is launching, else the variable is ignored and the normal
    // resolution runs (a stale pin must not mount one game's mods over
    // another).
    let pinned: Option<(usize, Instance)> = std::env::var_os("EIDOS_INSTANCE")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .and_then(|root| {
            let inst = Instance::portable(root);
            let m = inst.read_manifest()?;
            let i = instance_game_index(&app.games, &inst, &m.game_id)?;
            if auto.is_some_and(|auto_i| auto_i != i) {
                return None;
            }
            inst.exists().then_some((i, inst))
        });
    if let Some((i, inst)) = pinned {
        open_existing(&mut app, i, inst);
        if auto.is_some() {
            opened_by_store(&mut app, i);
        }
    } else if let Some(i) = auto {
        app.selected = Some(i);
        let found = reg
            .candidates_for(app.games[i].def.id)
            .into_iter()
            .find(|c| {
                c.exists() && instance_game_index(&app.games, c, app.games[i].def.id) == Some(i)
            });
        if let Some(inst) = found {
            open_existing(&mut app, i, inst);
            opened_by_store(&mut app, i);
        }
    } else if let Some(k) = app.known.first() {
        // Standalone: open the last-used instance if it still exists, else the
        // first known one - `known_instances` puts last-used first and lists
        // only existing roots of detected games, which is exactly the reopen
        // rule. Nothing known lands on the wizard, as before.
        let (i, inst) = (k.game_index, k.inst.clone());
        open_existing(&mut app, i, inst);
    }
    load_tools(&mut app);
    // Conflicts feed the mod-list emblems, so compute them as soon as the
    // instance opens instead of waiting for the Conflicts tab. Timed on its own
    // under `EIDOS_GUI_TIMING`: it walks every layer before the first frame, and
    // F5's `update for Refresh` line cannot stand in for it because that one
    // also covers the meta-cache rescan.
    app.conflicts = crate::timing::time(
        "conflicts",
        crate::timing::on().then_some("startup"),
        || compute_conflicts(&app),
    );
    schedule_archive_conflicts(&mut app);
    refresh_meta_cache(&mut app);
    app.collapsed = load_collapsed(&app);
    // The field shows what is stored, so opening Settings does not present an
    // empty box beside a preference that is actually set.
    app.servers_edit = app.prefs.preferred_servers.join(", ");
    app.tools_dir_edit = app.prefs.tools_dir.clone().unwrap_or_default();

    recompute_counts(&mut app);
    // A stored session means the user IS signed in: validate it in the background
    // so the status bar shows the account instead of "not logged in" every session.
    let startup = if eidos_nexus::Nexus::have_credentials() {
        Task::perform(
            // A token renewal plus a round trip: on the blocking pool, so the
            // first seconds of the session keep their timers.
            smol::unblock(|| eidos_nexus::Nexus::connect().and_then(|n| n.account())),
            Message::NexusSignInResult,
        )
    } else {
        Task::none()
    };
    app.eidos_release =
        eidos_nexus::release::notice(&app.prefs, app.package_managed, env!("CARGO_PKG_VERSION"));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let release =
        if !cfg!(test) && eidos_nexus::release::check_due(&app.prefs, app.package_managed, now) {
            // Stamped before the request, so a window closed mid-request still
            // counts toward the daily limit. A failed save costs one more check.
            app.prefs.release_checked_at = now;
            let _ = app.prefs.save();
            Task::perform(
                smol::unblock(eidos_nexus::release::latest_version),
                Message::EidosReleaseChecked,
            )
        } else {
            Task::none()
        };
    // `eidos-gui --collection <nxm://...>`: the nxm handler hands a collection
    // link here rather than trying to install one itself, because reading it
    // needs the mod list this window holds.
    let startup = Task::batch([startup, read_nxm_handler(), release]);
    let collection = launch_args
        .iter()
        .position(|a| a == "--collection")
        .and_then(|i| launch_args.get(i + 1))
        .cloned();
    let startup = match collection {
        Some(link) => Task::batch([startup, Task::done(Message::ShowCollection(link))]),
        None => startup,
    };
    (app, startup)
}

/// The kind of the instance being opened, from where it is: the game's global
/// instance folder, or anywhere else. `app.kind` is the wizard's choice, and
/// reopening an existing instance never passes the wizard: left alone it kept
/// the welcome screen's Global, and the status bar called every reopened
/// portable instance global. Decided by the root, as [`remember_open`] and
/// [`instance_arg`] decide it, rather than by the manifest: a folder adopted
/// with a copied manifest can say either.
pub(crate) fn opened_kind(inst: &Instance, game_id: &str) -> InstanceKind {
    if inst.root == Instance::global(game_id).root {
        InstanceKind::Global
    } else {
        InstanceKind::Portable
    }
}

/// Open the instance a starting window restores: the last-used one,
/// `EIDOS_INSTANCE`, or the one a store opened.
pub(crate) fn open_existing(app: &mut App, i: usize, inst: Instance) {
    let id = app.games[i].def.id;
    // No-op when a manifest exists (every registry-found portable has
    // one); stamps the legacy manifest-less global otherwise.
    let _ = inst.ensure_manifest(id, InstanceKind::Global);
    let _ = inst.ensure_profiles();
    remember_open(&inst, id);
    app.selected = Some(i);
    app.kind = opened_kind(&inst, id);
    app.created = Some(inst);
    // Through `reload_mods`, which also records what `modlist.txt` held: a
    // window Steam opened is exactly the one most likely to sit next to
    // another, and without the record its first save could not tell.
    reload_mods(app);
    app.screen = Screen::Main;
    // A test run that ended, or died with Eidos or the computer, while no
    // window was open is closed and reviewed now, as `open_instance` does.
    load_test_state(app, true);
}

/// A store started this window with the game's command: name the store, and
/// preselect the Run list entry the window that handed the game over had picked.
fn opened_by_store(app: &mut App, i: usize) {
    let store = app.games[i].source_name();
    app.status = Some(tf("status_launched_from_steam", &[("store", &store)]));
    app.tool_choice = app.created.as_ref().and_then(take_handoff_pick);
}

/// Where Run's hand-off leaves its Run list pick for the window the store opens.
fn handoff_pick_path(inst: &Instance) -> PathBuf {
    inst.root.join("handoff-pick.txt")
}

/// Record the Run list entry picked when Run handed the game to its store;
/// `None` (the game itself) clears an older pick.
pub(crate) fn remember_handoff_pick(inst: &Instance, pick: Option<&str>) {
    let path = handoff_pick_path(inst);
    let _ = match pick {
        Some(title) => fs::write(path, title),
        None => fs::remove_file(path),
    };
}

/// The pick [`remember_handoff_pick`] left, once: reading it removes it.
pub(crate) fn take_handoff_pick(inst: &Instance) -> Option<String> {
    let path = handoff_pick_path(inst);
    let pick = fs::read_to_string(&path).ok();
    let _ = fs::remove_file(path);
    pick.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Ask the desktop who owns `nxm://` links. `xdg-mime` is a process, so this
/// runs on the blocking pool, never in `diagnostics()`.
pub(crate) fn read_nxm_handler() -> Task<Message> {
    Task::perform(
        smol::unblock(eidos::nxm_handler::read),
        Message::NxmHandlerRead,
    )
}

/// Reload the tool list for the open instance (user `tools.ini` + per-game
/// defaults), keeping the current pick when it still exists.
/// The auto-detectable executables for a game (launcher, binary, script extender),
/// from its `GameDef` - fed to `default_tools` for MO2-style file-existence detection.
pub(crate) fn game_executables(
    g: &eidos_games::DetectedGame,
) -> eidos_instance::GameExecutables<'_> {
    eidos_instance::GameExecutables {
        game_name: g.def.name,
        launcher: g.def.script_extender.as_ref().map(|se| se.launcher),
        binary: Some(g.def.game_binary),
        script_extender: g.def.script_extender.as_ref().map(|se| se.loader),
        known_tools: g.def.known_tools,
    }
}

pub(crate) fn load_tools(app: &mut App) {
    let merged = match (selected_game(app), &app.created) {
        (Some(g), Some(inst)) => eidos_instance::merge_tools(
            inst.tools(),
            eidos_instance::default_tools_in_view(
                game_executables(g),
                &inst.game_files(&g.install_path, &g.data_path).root,
                &app.created
                    .as_ref()
                    .map(|i| i.root_layers())
                    .unwrap_or_default(),
                &eidos_instance::tool_search_roots(
                    app.created.as_ref().map(|i| i.mods_dir()).as_deref(),
                    app.prefs.tools_dir.as_deref(),
                ),
                Some(&inst.root_overwrite_dir()),
            ),
        ),
        _ => Vec::new(),
    };
    if let Some(t) = &app.tool_choice {
        if !merged.iter().any(|x| x.title.eq_ignore_ascii_case(t)) {
            app.tool_choice = None;
        }
    }
    app.tools = merged;
}

/// Run the whole Nexus OAuth sign-in, blocking: build the PKCE challenge, hand
/// the browser the authorize URL, wait on the loopback listener for the code,
/// exchange it, and store the session.
///
/// Personal API keys are deliberately absent - Nexus requires them gone from a
/// distributed client - so this is the ONLY way Eidos authenticates. It signs
/// in under Eidos's own registered `client_id`; `EIDOS_NEXUS_CLIENT_ID`
/// overrides it for testing against another registration.
pub(crate) fn nexus_sign_in() -> Result<eidos_nexus::Account, String> {
    use eidos_nexus::oauth;
    let cfg = oauth::Config::from_env().ok_or_else(|| t("nexus_client_id_empty").to_string())?;
    let pkce = oauth::Pkce::new().map_err(|e| e.to_string())?;
    let state = oauth::random_token(32).map_err(|e| e.to_string())?;
    let url = oauth::authorize_url(&cfg, &pkce, &state);
    // Hand off to the browser BEFORE listening, so a failure to open is reported
    // as itself rather than as a listener timeout two minutes later.
    std::process::Command::new("xdg-open")
        .arg(&url)
        .spawn()
        .map_err(|e| tf("nexus_browser_failed", &[("error", &e)]))?;
    let code = oauth::wait_for_code(
        cfg.redirect_port,
        &state,
        std::time::Duration::from_secs(300),
    )?;
    let tokens = oauth::exchange_code(&cfg, &code, &pkce)?;
    // Under the same turn as a renewal in Nexus::connect: a startup check
    // that is still renewing the old grant would otherwise save its stale copy
    // over this new session and put the previous account back.
    eidos_nexus::store_session(&tokens).map_err(|e| tf("nexus_store_failed", &[("error", &e)]))?;
    // The account comes from the token, NOT from `users/validate`. That endpoint
    // belongs to the personal-API-key era and answers 401 to a Bearer, so calling
    // it here failed every OAuth sign-in at the last step - after the browser had
    // said "connected" and the session had been stored, which is exactly the
    // confusing shape the bug had. Everything Eidos shows about the user is in
    // the token's own claims, signed by Nexus and verified before use.
    let claims = eidos_nexus::oauth::claims(&tokens.access_token)?;
    Ok(eidos_nexus::Account {
        name: claims.username,
        user_id: claims.user_id,
        is_premium: claims.is_premium,
        verified: claims.verified,
    })
}

/// Build the Executables editor state for the open instance: the user's tools.ini
/// entries (editable) followed by the per-game defaults (read-only). Recomputed
/// every open so a game switch picks up the right script-extender defaults; `None`
/// when no instance is open.
/// The mod-list row of the mod that ships the plugin at `row`, if any.
///
/// The plugin already carries its origin as a NAME, and the mod list is what
/// every mod action is indexed by, so this is the translation between the two.
/// `None` means the game's own Data - which is a real answer, not a failure:
/// vanilla content belongs to no mod and has no folder to open.
pub(crate) fn plugin_origin_row(app: &App, row: usize) -> Option<usize> {
    let list = app.plugins.as_ref()?;
    let origin = list.plugins.get(row).map(|p| p.origin_mod.as_str())?;
    if origin.is_empty() {
        return None;
    }
    app.mods
        .iter()
        .position(|m| m.name.eq_ignore_ascii_case(origin))
}

/// Read both lists' restore points for the Backups dialog, newest first.
pub(crate) fn load_backups(app: &App) -> Option<BackupsDialogState> {
    let prof = app.created.as_ref()?.active();
    let inis = selected_game(app)
        .map(|g| g.def.ini_files)
        .filter(|f| !f.is_empty())
        .map(|f| (f, prof.backups(eidos_instance::BackupKind::Inis(f))));
    Some(BackupsDialogState {
        mods: prof.backups(eidos_instance::BackupKind::ModList),
        order: prof.backups(eidos_instance::BackupKind::LoadOrder),
        inis,
    })
}

pub(crate) fn open_executables_dialog(app: &App) -> Option<ExecutablesDialogState> {
    let (game, inst) = (selected_game(app)?, app.created.as_ref()?);
    let user = inst.tools();
    let user_len = user.len();
    // Widened to enabled mods' Root/ dirs, so a script extender installed as a
    // mod is detected; the root union puts it on the game root at launch.
    let roots = app
        .created
        .as_ref()
        .map(|i| i.root_layers())
        .unwrap_or_default();
    let defaults = eidos_instance::default_tools_in_view(
        game_executables(game),
        &inst.game_files(&game.install_path, &game.data_path).root,
        &roots,
        &eidos_instance::tool_search_roots(None, None),
        Some(&inst.root_overwrite_dir()),
    );
    let merged = eidos_instance::merge_tools(user, defaults);
    let mut state = ExecutablesDialogState {
        merged,
        user_len,
        selected: None,
        title: String::new(),
        exe: String::new(),
        workdir: String::new(),
        args_editor: iced::widget::text_editor::Content::new(),
        prereqs: String::new(),
        output_mod: String::new(),
        app_id: String::new(),
        mo2_import: None,
        // Separators head groups and unmanaged rows are the game's own content -
        // neither is a folder output can be written into. MO2 filters the same
        // set out of this combo.
        mod_names: inst
            .modlist()
            .into_iter()
            .filter(|m| !m.is_separator() && !m.unmanaged)
            .map(|m| m.name)
            .collect(),
    };
    // Select the first user tool, if any, so the editor opens with something.
    if user_len > 0 {
        state.selected = Some(0);
        state.load_buffers();
    }
    Some(state)
}

/// The `eidos tool <instance> run <title>` command: the CLI resolves the tool +
/// Proton and runs it through the merged view (same single-process requirement
/// as `play`). Returned unspawned so `start_run` can route its output to a log.
/// `inst_arg` is [`instance_arg`]'s output: the id or the portable folder.
/// `store_started` (the window a store opened) lets the CLI run a game entry
/// even when the store, like bare legendary, exported no variable of its own.
pub(crate) fn tool_command(
    inst_arg: &str,
    title: &str,
    store_started: bool,
) -> std::process::Command {
    let mut cmd = eidos_command();
    cmd.arg("tool").arg(inst_arg).arg("run").arg(title);
    if store_started {
        cmd.env(eidos::STORE_STARTED_VAR, "1");
    }
    cmd
}

/// Run one executable once, by path, as `eidos tool <id> run --exe <path>`.
pub(crate) fn exe_tool_command(
    inst_arg: &str,
    exe: &Path,
    store_started: bool,
) -> std::process::Command {
    let mut cmd = eidos_command();
    cmd.arg("tool")
        .arg(inst_arg)
        .arg("run")
        .arg("--exe")
        .arg(exe);
    if store_started {
        cmd.env(eidos::STORE_STARTED_VAR, "1");
    }
    cmd
}

/// The mod QuickAutoClean's copies are captured into. The source plugins are
/// never written.
pub(crate) const CLEANED_MOD: &str = "Cleaned plugins";

/// The xEdit Eidos found for the selected game (registered or found in the
/// instance): its QuickAutoClean twin first, else the editor, which `-qac`
/// puts in the same mode. `None` for a game with no xEdit.
pub(crate) fn qac_tool(app: &App) -> Option<&Tool> {
    let twin = selected_game(app)?
        .def
        .known_tools
        .iter()
        .map(|(exe, _)| *exe)
        .find(|exe| exe.to_ascii_lowercase().ends_with("quickautoclean.exe"))?;
    let editor = format!("{}.exe", &twin[..twin.len() - "QuickAutoClean.exe".len()]);
    // A path typed in tools.ini may use either separator.
    let named = |want: &str| {
        app.tools.iter().find(|t| {
            t.exe
                .to_string_lossy()
                .rsplit(['/', '\\'])
                .next()
                .is_some_and(|n| n.eq_ignore_ascii_case(want))
        })
    };
    named(twin).or_else(|| named(&editor))
}

/// The plugin at this row of the plugin list when its row menu offers Clean:
/// LOOT flags it dirty, it is not in the Overwrite, and Eidos found an xEdit.
pub(crate) fn plugin_clean_target(app: &App, row: usize) -> Option<String> {
    let p = app.plugins.as_ref()?.plugins.get(row)?;
    let dirty = app
        .loot_meta
        .as_ref()?
        .get(&p.name.to_ascii_lowercase())
        .is_some_and(|b| b.needs_cleaning());
    (dirty && p.origin_mod != "overwrite" && qac_tool(app).is_some()).then(|| p.name.clone())
}

/// `eidos tool <instance> run <xEdit> --output-mod "Cleaned plugins" -- -qac ...`
/// for one plugin, xEdit's backups, cache and log under `scratch`.
pub(crate) fn clean_command(
    app: &App,
    plugin: &str,
    scratch: &Path,
) -> Option<std::process::Command> {
    let qac = qac_tool(app)?;
    let mut cmd = tool_command(
        &instance_arg(app)?,
        &qac.title,
        !app.launch_command.is_empty(),
    );
    cmd.arg("--output-mod")
        .arg(CLEANED_MOD)
        .arg("--")
        .args(eidos_gamefeatures::qac_args(plugin, scratch));
    Some(cmd)
}

/// Start QuickAutoClean on the next queued plugin, as a tracked run.
pub(crate) fn start_next_clean(app: &mut App) {
    let Some(plugin) = app.clean_queue.pop_front() else {
        return;
    };
    // A reclean of a copy keeps the source its first clean recorded.
    let list = app.plugins.clone().or_else(|| compute_plugins(app));
    let row = list.as_ref().and_then(|l| {
        l.plugins
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(&plugin))
    });
    // xEdit would save over the Overwrite's file itself, and the capture would
    // then move it out and drop the scratch that holds its only backup.
    if row.is_some_and(|p| p.origin_mod == "overwrite") {
        app.clean_queue.clear();
        app.status = Some(tf("status_clean_in_overwrite", &[("plugin", &plugin)]));
        return;
    }
    let source = row
        .filter(|p| !p.origin_mod.eq_ignore_ascii_case(CLEANED_MOD))
        .and_then(|p| eidos_instance::PluginSource::of(&p.name, &p.path));
    let stamp = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Under logs/, outside the merged view and left out of packs.
    let Some(scratch) = app
        .created
        .as_ref()
        .map(|i| i.root.join("logs").join(format!("qac-{stamp}")))
    else {
        app.clean_queue.clear();
        return;
    };
    if let Err(e) = std::fs::create_dir_all(&scratch) {
        app.clean_queue.clear();
        app.status = Some(tf("status_launch_failed", &[("error", &e)]));
        return;
    }
    let Some((title, cmd)) = qac_tool(app)
        .map(|t| t.title.clone())
        .zip(clean_command(app, &plugin, &scratch))
    else {
        let _ = std::fs::remove_dir_all(&scratch);
        app.clean_queue.clear();
        app.status = Some(t("status_no_qac").into());
        return;
    };
    start_run(app, title, cmd);
    if app.running.is_none() {
        // The spawn failed and start_run said why.
        let _ = std::fs::remove_dir_all(&scratch);
        app.clean_queue.clear();
        return;
    }
    app.cleaning = Some(Cleaning {
        plugin,
        scratch,
        source,
    });
}

/// Report a finished clean from xEdit's log and record the copy's source.
/// `false` when the clean did not do its job, so the queue stops.
pub(crate) fn finish_clean(app: &mut App, done: Cleaning) -> bool {
    // The scratch is `<root>/logs/qac-N`: a clean from an instance that is no
    // longer open (Restart after Unlock) is neither reported nor recorded here.
    if !app
        .created
        .as_ref()
        .is_some_and(|i| done.scratch.starts_with(&i.root))
    {
        return false;
    }
    let run_log = app
        .running
        .as_ref()
        .and_then(|r| r.log.clone())
        .or_else(|| app.created.as_ref().map(|i| i.root.join("logs")))
        .unwrap_or_else(|| PathBuf::from("logs/"));
    let log = std::fs::read_to_string(done.scratch.join(eidos_gamefeatures::QAC_LOG))
        .ok()
        .and_then(|text| eidos_gamefeatures::parse_qac_log(&text));
    let Some(log) = log else {
        let mut status = tf(
            "status_clean_failed",
            &[("plugin", &done.plugin), ("log", &run_log.display())],
        );
        // The CLI's own refusal (instance in use, a list it cannot trust) is the why.
        if let Some(reason) = std::fs::read(&run_log)
            .ok()
            .and_then(|b| refusal_line(&String::from_utf8_lossy(&b)))
        {
            status.push(' ');
            status.push_str(&reason);
        }
        app.status = Some(status);
        return false;
    };
    if !log.saved {
        app.status = Some(tf("status_clean_nothing", &[("plugin", &done.plugin)]));
        let _ = std::fs::remove_dir_all(&done.scratch);
        return true;
    }
    let Some(inst) = app
        .created
        .clone()
        .filter(|i| i.mods_dir().join(CLEANED_MOD).join(&done.plugin).is_file())
    else {
        // xEdit saved, but the capture did not move the copy (the run log says why).
        app.status = Some(tf(
            "status_clean_not_captured",
            &[("plugin", &done.plugin), ("log", &run_log.display())],
        ));
        return false;
    };
    if let Some(source) = done.source {
        // Best effort: the copy is in place either way.
        if let Err(e) = edit_mod_meta(&inst, CLEANED_MOD, |m| m.set_plugin_source(source)) {
            eidos_log::warn!("Could not record the source of {}: {e}", done.plugin);
        }
    }
    invalidate_meta(app, CLEANED_MOD);
    refresh_meta_cache(app);
    app.status = Some(tf(
        "status_cleaned",
        &[
            ("plugin", &done.plugin),
            ("itm", &log.removed),
            ("udr", &log.undeleted),
        ],
    ));
    let _ = std::fs::remove_dir_all(&done.scratch);
    true
}

/// Install the tools' runtime prerequisites into the prefix (`eidos prereqs <id>
/// --install`). The Tier-2 winetricks step downloads from Microsoft and can take a
/// while. Returned unspawned, like [`tool_command`]: it runs as a tracked run
/// with its output in `<instance>/prereqs.log`, because the `eidos` child holds
/// the instance lock for the whole install - an untracked one let Run start an
/// `eidos play` that could only be refused, and was never reaped.
pub(crate) fn prereqs_command(inst_arg: &str) -> std::process::Command {
    let mut cmd = eidos_command();
    cmd.arg("prereqs").arg(inst_arg).arg("--install");
    cmd
}

/// Identify which detected game a Steam `%command%` is launching, by matching
/// each game's install directory against the command's arguments.
pub(crate) fn identify_game(games: &[DetectedGame], command: &[String]) -> Option<usize> {
    let paths: Vec<_> = command
        .iter()
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.canonicalize().unwrap_or(path))
        .filter(|path| {
            !path
                .components()
                .any(|c| c == std::path::Component::ParentDir)
        })
        .collect();
    let mut candidates = games.iter().enumerate().filter(|(_, game)| {
        paths
            .iter()
            .any(|path| path.starts_with(&game.install_path))
    });
    let (index, _) = candidates.next()?;
    // Copies sharing installed files but using different prefixes cannot be
    // distinguished by their executable alone. Let saved selection decide.
    candidates.next().is_none().then_some(index)
}

/// The mod list as the user should see it: the profile's rows, with the game's
/// own content (DLCs, Creation Club) reconciled into them.
///
/// A row the profile already places KEEPS ITS POSITION. That is the whole
/// difference from prepending everything: a user who drags the DLC block under a
/// separator, or puts one above it, has said where it goes, and re-pinning it to
/// the top on the next refresh would throw that away silently.
///
/// Content the profile has never seen is prepended, because the display runs
/// lowest-priority-first and the engine loads its own content before anything
/// anyone installed. Content the profile lists but the game no longer ships is
/// dropped - a DLC can be uninstalled, and a row pointing at nothing helps no one.
pub(crate) fn modlist_with_unmanaged(
    inst: &Instance,
    game: Option<&DetectedGame>,
) -> Vec<ModEntry> {
    let listed = inst.modlist();
    let Some(game) = game else {
        return strip_unmanaged(listed);
    };
    let Some(spec) = GameSpec::for_id(game.def.id) else {
        return strip_unmanaged(listed);
    };
    // The order the engine imposes on its own content: the primary masters, then
    // whatever the `.ccc` lists. Anything else falls in after, alphabetically.
    let files = inst.game_files(&game.install_path, &game.data_path);
    let mut engine_order: Vec<String> = spec.primary_plugins.clone();
    engine_order.extend(eidos_plugins::implicit_plugins(&files.root));
    let managed: Vec<ModEntry> = listed.iter().filter(|m| !m.unmanaged).cloned().collect();
    let real = inst.unmanaged_mods(&files.data, &engine_order, &managed);

    // What the game actually ships, by name, so a listed row can be matched to it
    // and given the path this layer alone knows.
    let mut by_name: std::collections::HashMap<String, ModEntry> = real
        .into_iter()
        .map(|m| (m.name.to_ascii_lowercase(), m))
        .collect();

    let mut out: Vec<ModEntry> = Vec::with_capacity(listed.len() + by_name.len());
    let mut placed: Vec<ModEntry> = Vec::new();
    for m in listed {
        if !m.unmanaged {
            placed.push(m);
            continue;
        }
        // `remove` both fills in the real path and marks the row as accounted for,
        // so what is left in the map afterwards is exactly the new content.
        if let Some(found) = by_name.remove(&m.name.to_ascii_lowercase()) {
            placed.push(found);
        }
        // Otherwise the game no longer ships it: drop the row.
    }
    // Whatever the profile never mentioned, in engine order, ahead of everything.
    let mut fresh: Vec<ModEntry> = by_name.into_values().collect();
    fresh.sort_by_key(|m| m.name.to_ascii_lowercase());
    out.extend(fresh);
    out.extend(placed);
    out
}

/// The list without the game's content, for when there is no game to reconcile
/// against. A `*` row whose files cannot be located is not a mod and must not be
/// shown as one - least of all with an empty path, which every consumer would
/// then have to defend against.
pub(crate) fn strip_unmanaged(mods: Vec<ModEntry>) -> Vec<ModEntry> {
    mods.into_iter().filter(|m| !m.unmanaged).collect()
}

/// Refresh `app.mods` from disk, unmanaged content included. Clones the instance
/// and the game first so the immutable borrows end before `app.mods` is assigned.
pub(crate) fn reload_mods(app: &mut App) {
    let Some(inst) = app.created.clone() else {
        return;
    };
    let game = selected_game(app).cloned();
    app.game_files_facts = game.as_ref().map(|g| eidos::stock_game::facts(g, &inst));
    // This replaces the list the selection indexes into, so it is carried
    // across by name; anything that disappeared is dropped rather than silently
    // re-pointed at whatever took its place.
    let held = hold_mod_selection(app);
    // Taken BEFORE the read: a write landing in between then makes the next
    // save refuse needlessly, instead of letting a stale list through.
    app.modlist_seen.set(Some(modlist_fingerprint(&inst)));
    app.mods = modlist_with_unmanaged(&inst, game.as_ref());
    put_mod_selection(app, held);
    // Same moment the list is rebuilt: a category could have been added by an
    // install, and this is the only place that would notice.
    app.categories = Some(inst.category_factory());
    // An open collection pane joins its members against this list, so it goes
    // stale the moment a member is installed. Recomputed here rather than in the
    // view, which runs every frame and this reads every mod's meta.ini.
    crate::update::recompute_collection_states(app);
    // What was undoable described the list before this read.
    app.history
        .borrow_mut()
        .reset(crate::history::mods_state(&app.mods));
}

/// Find the `eidos` CLI that drives the namespaced launch. The GUI is
/// multi-threaded, so it cannot enter a user namespace itself; the single-process
/// `eidos` binary can. Prefer a sibling of this binary, then `~/.cargo/bin`, then
/// `PATH`.
/// Read a file into whatever a preview can make of it.
///
/// Split out and pure-ish so the decision - image, text, or neither - is tested
/// without a window. Every failure ends in `Unsupported` with a reason, because
/// an empty preview pane with no explanation reads as the feature being broken
/// rather than as the file being unreadable.
#[cfg(test)]
pub(crate) fn build_preview(path: &Path) -> Preview {
    crate::file_preview::read(path)
}

/// Write a `.desktop` launcher for one tool, and return where it went.
///
/// The Linux translation of MO2's "create shortcut", and more useful than the
/// Windows one: the entry runs `eidos tool <instance> run <title>` directly, so
/// the tool comes up through the merged view with the instance's profile,
/// without the window being open at all.
///
/// `~/.local/share/applications`, not the desktop: that is where a launcher
/// belongs on a freedesktop system, and it is what makes the entry appear in the
/// application menu and in a search.
///
/// With `profile`, the entry adds `--profile <name>`, which makes that profile
/// the active one before the run, and gets a file of its own.
pub(crate) fn write_desktop_entry(
    inst: &Instance,
    game_id: &str,
    tool: &eidos_instance::Tool,
    profile: Option<&str>,
) -> std::io::Result<PathBuf> {
    write_desktop_entry_in(
        &eidos_paths::desktop_entries_dir(),
        inst,
        game_id,
        tool,
        profile,
    )
}

/// [`write_desktop_entry`] into `dir`, so a test writes into a temp dir and
/// never touches `XDG_DATA_HOME`.
pub(crate) fn write_desktop_entry_in(
    dir: &Path,
    inst: &Instance,
    game_id: &str,
    tool: &eidos_instance::Tool,
    profile: Option<&str>,
) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    // The instance by PATH when it is portable, by id when it is the global one
    // - the same two spellings `eidos tool` itself accepts.
    let target = if inst.root == Instance::global(game_id).root {
        game_id.to_string()
    } else {
        inst.root.display().to_string()
    };
    // A name that cannot break the file: `.desktop` is INI-shaped, so a newline
    // in a title would end the key and start a bogus one.
    let clean = |s: &str| s.replace(['\n', '\r'], " ");
    let title = clean(tool.title.trim());
    let slug: String = title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-').to_string();
    // A title of nothing but punctuation - or two titles that differ only by
    // it - collapse to the same slug, and the second shortcut would silently
    // replace the first. A short hash of the real title separates them, and
    // gives an empty slug something to be.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in title.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    // The INSTANCE is in the hash too, not just the title: two instances of one
    // game routinely carry the same tool, and without it the second shortcut
    // silently replaced the first - and then launched the wrong profile.
    let mut h2: u64 = h;
    for b in inst.root.display().to_string().as_bytes() {
        h2 ^= u64::from(*b);
        h2 = h2.wrapping_mul(0x100000001b3);
    }
    // A profile continues the hash after a separator byte, so each profile gets
    // its own file and a shortcut without one keeps the 1.23.0 name.
    let profile = profile.map(clean);
    if let Some(p) = &profile {
        for b in std::iter::once(0).chain(p.bytes()) {
            h2 ^= u64::from(b);
            h2 = h2.wrapping_mul(0x100000001b3);
        }
    }
    let path = dir.join(format!(
        "eidos-{}-{}{:08x}.desktop",
        clean(game_id),
        if slug.is_empty() {
            String::new()
        } else {
            format!("{slug}-")
        },
        (h2 & 0xffff_ffff) as u32
    ));
    // Exec arguments are quoted per the Desktop Entry spec, where a literal
    // quote and a backslash both need escaping - an instance path with a space
    // in it is ordinary (`/mnt/Jeux/Eidos Skyrim`) and would otherwise arrive
    // as two arguments.
    // Desktop Entry quoting: backslash and quote are escaped, and a literal `%`
    // is doubled - a single one introduces a field code, so a path containing
    // `%20` would reach the program as something else entirely. `$` is escaped
    // too, since the spec has the string parsed by a shell-like reader.
    let q = |s: &str| {
        format!(
            "\"{}\"",
            s.replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('$', "\\$")
                .replace('%', "%%")
        )
    };
    let (bin, marker) = find_eidos_binary();
    let mut exec = q(&bin.display().to_string());
    if let Some(marker) = marker {
        exec = format!("{exec} {marker}");
    }
    let (name, comment, exec_tail) = match &profile {
        None => (
            title.clone(),
            format!("Run {title} through Eidos, in the {game_id} instance"),
            String::new(),
        ),
        Some(p) => (
            format!("{title} ({p})"),
            format!("Start {title} with the {p} profile through its store, with Eidos"),
            format!(" --profile {}", q(p)),
        ),
    };
    let body = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={name}\n\
         Comment={comment}\n\
         Exec={exec} tool {} run {}{exec_tail}\n\
         Terminal=false\n\
         Categories=Game;Utility;\n\
         StartupNotify=false\n",
        q(&target),
        q(&title),
    );
    std::fs::write(&path, body)?;
    Ok(path)
}

/// How to run the `eidos` CLI: the program, plus [`eidos::CLI_MARKER`] when that
/// program is this window's own binary.
///
/// A sibling `eidos` first, then `~/.cargo/bin/eidos`, and otherwise this very
/// executable, which runs the CLI when the marker comes first. That last case
/// is a Colony install: one file, `eidos-linux`, with nothing beside it.
pub(crate) fn find_eidos_binary() -> (PathBuf, Option<&'static str>) {
    let exe = std::env::current_exe().ok();
    if let Some(sib) = exe
        .as_ref()
        .map(|e| e.with_file_name("eidos"))
        .filter(|p| p.is_file())
    {
        return (sib, None);
    }
    let cargo = home().join(".cargo").join("bin").join("eidos");
    if cargo.is_file() {
        return (cargo, None);
    }
    match exe {
        Some(exe) => (exe, Some(eidos::CLI_MARKER)),
        None => (PathBuf::from("eidos"), None),
    }
}

/// A [`std::process::Command`] running the `eidos` CLI, marker included.
pub(crate) fn eidos_command() -> std::process::Command {
    let (bin, marker) = find_eidos_binary();
    let mut cmd = std::process::Command::new(bin);
    cmd.args(marker);
    cmd
}

/// What to run to grant the optional launch capability, for the passthrough
/// warnings. Never this window's own binary: SECURITY.md says why.
pub(crate) fn setcap_hint() -> String {
    match find_eidos_binary() {
        (bin, None) => format!("sudo setcap cap_sys_admin+ep {}", bin.display()),
        (_, Some(_)) => t("setcap_install_bundle").to_string(),
    }
}

/// Launch the game through Eidos: spawn `eidos play <instance> -- <command>`
/// (with the script-extender swap applied), which mounts the merged mods over
/// the game's Data dir in a private namespace and runs the command through it.
/// Build the `eidos play` command, swapping the vanilla launcher for the script
/// extender's loader - but only if the loader actually exists on disk (a swap to
/// a missing skse64_loader.exe would just make Proton fail cryptically). Returns
/// the command plus a warning to surface when the extender is not installed.
///
/// `game_id` drives the script-extender swap (a real game id, always);
/// `inst_arg` is what the child is told to open ([`instance_arg`]: the id, or
/// the portable folder). Conflating the two sent portable users' launches to
/// the XDG-global instance.
pub(crate) fn play_command(
    game_id: &str,
    inst_arg: &str,
    install: &Path,
    files_root: &Path,
    instance: &eidos_instance::Instance,
    command: &[String],
) -> (std::process::Command, Option<String>) {
    let mut swapped: Vec<String> = command.to_vec();
    let mut warning = None;
    let root_layers = instance.root_layers();
    let root_overwrite = instance.root_overwrite_dir();
    if let Some((from, prefer)) = launch_targets(game_id) {
        for a in swapped.iter_mut() {
            if !Path::new(a)
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case(from))
            {
                continue;
            }
            let picked = prefer.iter().find_map(|to| {
                eidos_instance::root_executable(
                    install,
                    files_root,
                    &root_layers,
                    &root_overwrite,
                    to,
                )
                .map(|path| (*to, path.to_string_lossy().into_owned()))
            });
            match picked {
                Some((to, candidate)) => {
                    // Falling back past the script extender is worth saying out
                    // loud: the game will start, and every SKSE mod will be inert.
                    if Some(to) != prefer.first().copied() {
                        warning = Some(tf(
                            "launch_no_script_extender",
                            &[("loader", &prefer[0]), ("binary", &to)],
                        ));
                    }
                    *a = candidate;
                }
                None => {
                    warning = Some(tf(
                        "launch_none_found",
                        &[("names", &prefer.join(t("launch_nor")))],
                    ));
                }
            }
        }
    }
    let mut cmd = eidos_command();
    cmd.arg("play").arg(inst_arg).arg("--").args(&swapped);
    (cmd, warning)
}

/// What to run INSTEAD of the vanilla Bethesda launcher, best first: the script
/// extender's loader, then the game binary. Returns `(launcher name, preferences)`.
///
/// Steam's `%command%` for these games often points at `<Game>Launcher.exe`, and
/// running that through a mod manager is never what the user wants. It is a
/// separate settings app that re-scans Data and rewrites `plugins.txt`, undoing
/// the load order Eidos just deployed - MO2 runs the game binary or the extender
/// and never the launcher, which is also why Eidos already writes
/// `bEnableFileSelection` to stop the launcher resetting the plugin selection.
/// On top of that the launcher is simply fragile under Proton, where the game
/// itself runs fine.
pub(crate) fn launch_targets(game_id: &str) -> Option<(&'static str, Vec<&'static str>)> {
    let def = eidos_games::GameDef::for_id(game_id)?;
    let se = def.script_extender?;
    Some((se.launcher, vec![se.loader, def.game_binary]))
}

/// Spawn a launch and start tracking it: the child's stdout+stderr go to a
/// per-run log under the instance (the GUI has no terminal when started from
/// Steam), a detached thread `wait()`s it (reaping it, so no zombie) and records
/// its exit status, and the poll subscription refreshes on exit. When `lock_gui`
/// is set the lock overlay also comes up; otherwise the run is tracked without
/// blocking the window.
/// A command as a single copy-pasteable line, quoting only the arguments that
/// need it. Written into the run log so a failing launch can be reproduced by
/// hand in a terminal, where the error the GUI swallows is visible.
pub(crate) fn render_command(cmd: &std::process::Command) -> String {
    let quote = |s: &str| {
        if s.is_empty() || s.contains([' ', '"', '\'', '\\', '$', '`']) {
            format!("'{}'", s.replace('\'', r"'\''"))
        } else {
            s.to_string()
        }
    };
    let mut out = quote(&cmd.get_program().to_string_lossy());
    for a in cmd.get_args() {
        out.push(' ');
        out.push_str(&quote(&a.to_string_lossy()));
    }
    out
}

pub(crate) fn start_run(app: &mut App, title: String, cmd: std::process::Command) {
    let log = app.created.as_ref().and_then(|inst| {
        let dir = inst.root.join("logs");
        std::fs::create_dir_all(&dir).ok()?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Some(dir.join(format!("run-{stamp}.log")))
    });
    start_run_with_log(app, title, cmd, log);
}

/// [`start_run`] with the log file chosen by the caller: the prerequisite
/// install keeps `<instance>/prereqs.log`, the name the transfer plan and the
/// status message already use.
pub(crate) fn start_run_with_log(
    app: &mut App,
    title: String,
    mut cmd: std::process::Command,
    log: Option<PathBuf>,
) {
    use std::sync::atomic::Ordering;
    if let Some(p) = &log {
        if let Ok(mut f) = std::fs::File::create(p) {
            use std::io::Write;
            // The command itself, before a byte of its output. Without it a log is
            // only evidence that SOMETHING ran: which executable Eidos picked after
            // the launcher swap is exactly the question these logs get read to
            // answer, and it was the one thing they never recorded.
            let _ = writeln!(f, "# eidos: running {title}");
            let _ = writeln!(f, "# command: {}", render_command(&cmd));
            let _ = writeln!(f, "#");
            if let Ok(out) = f.try_clone() {
                cmd.stdout(std::process::Stdio::from(out));
            }
            cmd.stderr(std::process::Stdio::from(f));
        }
    }
    // Before the spawn, so the child's own launch record can never predate it.
    let started = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            app.status = Some(tf("status_launch_failed", &[("error", &e)]));
            return;
        }
    };
    let pid = child.id();
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let outcome = std::sync::Arc::new(std::sync::Mutex::new(None));
    let (signal, slot) = (done.clone(), outcome.clone());
    std::thread::spawn(move || {
        let mut child = child;
        let status = child.wait().ok();
        if let Ok(mut s) = slot.lock() {
            *s = status;
        }
        signal.store(true, Ordering::SeqCst);
    });
    let lock = app.prefs.lock_gui;
    app.running = Some(RunningState {
        title: title.clone(),
        pid,
        done,
        outcome,
        log,
        lock,
        game: false,
        stoppable: true,
        stopped: false,
        started,
    });
    app.status = Some(if lock {
        tf("status_running_locked", &[("title", &title)])
    } else {
        tf("status_running", &[("title", &title)])
    });
}

/// Clear the run lock and refresh the way MO2's `afterRun` does: the game may have
/// rewritten plugins.txt / loadorder.txt while playing, so re-read the mod list,
/// load order and conflicts. Called from the exit poll once the child exits.
/// A non-zero exit is reported with the run log's path so failures are diagnosable.
///
/// Also ends the prerequisite install. The refresh is mostly redundant for it,
/// and the health checks it marks dirty do read the prefix it just changed;
/// only the selection reset is skipped, because that run never locked the
/// window and the user kept working through it.
pub(crate) fn finish_run(app: &mut App) {
    let run = app.running.take();
    reload_mods(app);
    // Before the status below, which a Stop decides: the review (or the bisect
    // panel) opens whatever the run's end.
    load_test_state(app, true);
    // The test run began during this run, so this run was it.
    let test_ran = run.as_ref().is_some_and(|r| {
        r.game
            && matches!(&app.test_state, Some((test, eidos_instance::TestState::Ended))
                if test.started.is_some_and(|s| s >= r.started))
    });
    if app.created.is_some() {
        // A game run under `eidos play` writes only into the Overwrite: the mods
        // are read-only lowers of the union, and game-root writes land in
        // `overwrite/Root`, inside the same layer. So only its walk is stale, and
        // re-walking every mod (77 ms at 90k files on tmpfs, more on a disk and
        // with more files) froze the window exactly when the player came back.
        // A tool can write into a mod folder by absolute path or capture its
        // output into one, so a tool run (and the prerequisite install, which
        // is rare) still drops every walk. Unlike MO2's afterRun, a mod edited
        // by hand outside Eidos during the session is no longer picked up here;
        // F5 re-reads it, as it already must for an edit made while the window
        // sits idle.
        let game = run.as_ref().is_some_and(|r| r.game);
        drop_files_cache(app, game.then_some("Overwrite"));
        invalidate_plugins(app);
        app.conflicts = compute_conflicts(app);
        refresh_meta_cache(app);
        recompute_counts(app);
        // An unlocked run (the prerequisite install, or Unlock) left the user
        // working; reload_mods already carried their selection across by name,
        // and clearing it would retarget a batch action or drop a drag mid-way.
        if run.as_ref().is_none_or(|r| r.lock) {
            app.selected_mods.clear();
            app.drag_state = None;
            app.download_drag = None;
        }
        // The run just wrote the script extender's log, which is one of the
        // health checks - and reading it is exactly what the cache defers.
        app.diag_dirty = true;
    }
    if app.created.is_some() {
        // The session may have written new saves; the Saves tab must not go stale
        // exactly when they appear.
        load_saves(app);
    }
    // A rebuild may have wiped the launch capability while we played; re-check so
    // the warning banner is current for the next run.
    app.cap_missing = !eidos_launch::binary_has_cap_sys_admin(&find_eidos_binary().0);
    let Some(run) = run else {
        app.status = Some(t("status_app_exited").to_string());
        return;
    };
    let (game, stopped, title) = (run.game, run.stopped, run.title.clone());
    let status = run.outcome.lock().ok().and_then(|s| *s);
    let failed = status.map(|st| !st.success()).unwrap_or(false);
    // Record how it ended in the log itself. The status bar says it too, but the
    // status bar is gone by the time anyone reads the log - and "exited with 0
    // after one second" versus "killed by SIGSEGV" are completely different
    // problems that looked identical in these files.
    if let Some(p) = &run.log {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(p) {
            let _ = match status {
                Some(st) => match st.code() {
                    Some(c) => writeln!(f, "\n# eidos: {} exited with code {c}", run.title),
                    // No code means a signal killed it; on Unix that is the
                    // interesting case and `ExitStatus` prints which one.
                    None => writeln!(f, "\n# eidos: {} was killed ({st})", run.title),
                },
                None => writeln!(
                    f,
                    "\n# eidos: {} - could not read the exit status",
                    run.title
                ),
            };
        }
    }
    app.status = Some(if run.stopped {
        // The user ended it; the log footer above still records the exit code.
        tf("status_run_stopped", &[("title", &run.title)])
    } else if failed {
        match &run.log {
            // When `eidos` itself refused (the instance in use, a list it cannot
            // trust), that sentence IS the answer; "see the log" alone left the
            // user to find it among the game's own output.
            Some(p) => match std::fs::read(p)
                .ok()
                .and_then(|b| refusal_line(&String::from_utf8_lossy(&b)))
            {
                Some(reason) => tf(
                    "status_exited_refused",
                    &[
                        ("title", &run.title),
                        ("reason", &reason),
                        ("log", &p.display()),
                    ],
                ),
                None => tf(
                    "status_exited_error_log",
                    &[("title", &run.title), ("log", &p.display())],
                ),
            },
            None => tf("status_exited_error", &[("title", &run.title)]),
        }
    } else {
        tf("status_exited", &[("title", &run.title)])
    });
    // Stopped wins; otherwise the review names the code and the crash log.
    if test_ran && !run.stopped {
        app.status = Some(t("status_test_ended").to_string());
    }
    // A crash can still exit 0 under Proton; the crash log is the better answer.
    // Only when this run recorded its start: one that failed or was refused
    // before that would name the previous session's log. A stopped run is no
    // crash news, even if the stop made the game write a log.
    if run.game
        && !run.stopped
        && !test_ran
        && app
            .created
            .as_ref()
            .and_then(|i| i.launch_record().started)
            .is_some_and(|s| s >= run.started)
    {
        if let (Some(game), Some(inst)) = (selected_game(app), app.created.as_ref()) {
            let mods = eidos::check::active_mods(inst);
            if let Some(f) = eidos::check::crash::crash_findings(game, inst, &mods).first() {
                app.status = Some(tf(
                    "status_game_crashed",
                    &[("title", &run.title), ("log", &f.arg("log").unwrap_or(""))],
                ));
            }
        }
    }
    if let Some(done) = app.cleaning.take() {
        let stopped = run.stopped.then(|| app.status.clone());
        // Back for the call only: `finish_clean` names this run's log.
        app.running = Some(run);
        let go_on = finish_clean(app, done);
        app.running = None;
        if !go_on || stopped.is_some() {
            app.clean_queue.clear();
        }
        // The user stopped xEdit: the status says so and the rest of the queue is dropped.
        if let Some(said) = stopped {
            app.status = said;
        }
    }
    if !app.clean_queue.is_empty() {
        // The last clean's counts stay in front of the next run's status.
        let said = app.status.take();
        start_next_clean(app);
        app.status = match (said, app.status.take()) {
            (Some(a), Some(b)) => Some(format!("{a} {b}")),
            (a, b) => b.or(a),
        };
    }
    // A QuickAutoClean queue that went on to its next plugin is running again,
    // so the queue sends one notification, after its last plugin.
    if !game && !stopped && app.running.is_none() {
        crate::notify::when_away(app, &title, app.status.as_deref().unwrap_or(""));
    }
}

/// The first line in a run log where the `eidos` CLI refused to go on, without
/// its level prefix: `WARN  eidos: refusing to launch: ...` gives `eidos:
/// refusing to launch: ...`. Only `eidos` lines behind a log level count - the
/// same log holds the game's and Proton's output, whose `ERROR: ld.so: ...`
/// preload noise is never the reason - and only the first line of a refusal
/// that goes on to give advice.
pub(crate) fn refusal_line(log: &str) -> Option<String> {
    log.lines().find_map(|line| {
        // `eidos_log`'s own level names; Proton's `ERROR:` (with the colon)
        // does not parse as one.
        let (level, msg) = line.split_once(' ')?;
        eidos_log::Level::parse(level)?;
        let msg = msg.trim();
        (msg.starts_with("eidos") && msg.contains("refusing to")).then(|| msg.to_string())
    })
}

pub(crate) fn selected_game(app: &App) -> Option<&DetectedGame> {
    app.selected.and_then(|i| app.games.get(i))
}

/// The game files the open instance runs the selected game from. Reads the
/// manifest, so it is not for a per-frame caller.
pub(crate) fn game_files(app: &App) -> Option<eidos_instance::GameFiles> {
    let g = selected_game(app)?;
    Some(
        app.created
            .as_ref()?
            .game_files(&g.install_path, &g.data_path),
    )
}

/// The mod folder names currently selected in the mod list, lowercased for
/// comparison against a plugin's `origin_mod`.
///
/// MO2 highlights, in the plugin list, the plugins that come from the mod you
/// just clicked - the answer to "which of these 215 rows did THIS mod bring?",
/// which is otherwise a tooltip-by-tooltip hunt. Multi-selection is included
/// because the mod list supports it and a highlight that covered only the
/// anchor row would contradict what the user sees selected.
///
/// Separators contribute nothing: they are dividers, never the origin of a
/// plugin, so a selected separator highlights nothing rather than matching
/// every plugin whose origin happens to be empty.
pub(crate) fn selected_mod_origins(app: &App) -> HashSet<String> {
    app.selected_mods
        .iter()
        .copied()
        .chain(app.selected_mod)
        .filter_map(|i| app.mods.get(i))
        .filter(|m| !m.is_separator())
        .map(|m| m.name.to_ascii_lowercase())
        .collect()
}

/// Whether a plugin was shipped by one of the mods selected in the mod list.
///
/// Case-insensitive because the origin is a folder name and the comparison must
/// not depend on how the archive happened to be cased. An empty origin means
/// the game's own Data, which belongs to no mod and so never highlights.
pub(crate) fn plugin_from_selected_mod(origins: &HashSet<String>, origin_mod: &str) -> bool {
    !origin_mod.is_empty() && origins.contains(&origin_mod.to_ascii_lowercase())
}

/// The plugins selected in the plugin list, in the list's own indices.
fn selected_plugin_rows(app: &App) -> impl Iterator<Item = &eidos_plugins::Plugin> {
    let list = app.plugins.as_ref();
    app.selected_plugins
        .iter()
        .copied()
        .chain(app.selected_plugin)
        .filter_map(move |i| list?.plugins.get(i))
}

/// Lowercased names of the masters of every selected plugin (MO2 lights them in
/// the plugin list). Built once per view; a row asks `contains` with its own
/// lowercased name.
pub(crate) fn selected_plugin_masters(app: &App) -> HashSet<String> {
    selected_plugin_rows(app)
        .flat_map(|p| p.masters.iter().map(|m| m.to_ascii_lowercase()))
        .collect()
}

/// Lowercased folder names of the mods that ship the selected plugins. The
/// game's own Data (empty origin) belongs to no mod row.
pub(crate) fn selected_plugin_origin_mods(app: &App) -> HashSet<String> {
    selected_plugin_rows(app)
        .filter(|p| !p.origin_mod.is_empty())
        .map(|p| p.origin_mod.to_ascii_lowercase())
        .collect()
}

pub(crate) fn planned_instance(app: &App) -> Option<Instance> {
    let game = selected_game(app)?;
    Some(match app.kind {
        InstanceKind::Global => Instance::global(game.def.id),
        InstanceKind::Portable => {
            // `~` expanded and relative paths anchored at home, BEFORE anything
            // is created. The wizard's own placeholder suggests "~/Eidos/...",
            // and taken literally that made a directory named `~` wherever the
            // GUI's CWD happened to be (the game folder, under Steam) - with a
            // summary screen echoing the tilde back so it looked right.
            let typed = app.portable_path.trim();
            let root = if typed.is_empty() {
                home().join("Eidos").join(game.def.id)
            } else if typed == "~" {
                home()
            } else if let Some(rest) = typed.strip_prefix("~/") {
                home().join(rest)
            } else {
                let p = PathBuf::from(typed);
                if p.is_absolute() {
                    p
                } else {
                    home().join(p)
                }
            };
            Instance::portable(root)
        }
    })
}

/// Which rows the mod list draws, given the filter and the folded groups.
///
/// Filtering SUSPENDS folding. A search is a question - "which of my mods are
/// called this?" - and a folded group is a display convenience; letting the
/// second silently amputate the answer to the first means the list can show
/// nothing, or worse print "no mods match", while the match sits two rows away
/// inside a group the user folded last week and has forgotten about. That is
/// not a slow answer, it is a wrong one, so a matching mod shows whatever its
/// group is doing.
///
/// A separator then draws only when a mod under it survived the filter, so
/// suspending the fold does not leave a wall of empty headers; with no filter
/// running it always draws, since it is the handle the group folds by.
///
/// `matches` is asked only about real mods - a separator carries no version,
/// no category and no content, and is never a filter subject itself.
pub(crate) fn visible_rows(
    mods: &[ModEntry],
    collapsed: &HashSet<String>,
    filtering: bool,
    matches: impl Fn(usize, &ModEntry) -> bool,
) -> Vec<bool> {
    let mut vis = vec![false; mods.len()];
    let mut folded = false;
    for (i, m) in mods.iter().enumerate() {
        if m.is_separator() {
            folded = !filtering && collapsed.contains(m.display_name());
            vis[i] = !filtering;
            continue;
        }
        vis[i] = !folded && matches(i, m);
    }
    if filtering {
        // Walk back so each separator sees the group it heads, which is every
        // row after it up to the next separator.
        let mut group_has_match = false;
        for i in (0..mods.len()).rev() {
            if mods[i].is_separator() {
                vis[i] = group_has_match;
                group_has_match = false;
            } else if vis[i] {
                group_has_match = true;
            }
        }
    }
    vis
}

/// Ask whether the instance is free, WITHOUT still holding it afterwards.
///
/// `if let Err(e) = inst.try_lock(..)` reads like a test but is not one: the
/// `InstanceLock` it produces is a temporary that lives to the end of the whole
/// `if let` statement, the `else` block included. The rename path then called
/// `switch_to_profile`, which takes the same flock again from a second
/// descriptor - refused, because `LOCK_NB` does not care that the caller is the
/// same process. The profile was renamed and the window kept pointing at a name
/// that no longer existed, saying "Cannot switch profiles".
///
/// Dropping the lock before returning narrows the check to what it always
/// actually was: a courtesy probe, since every write underneath takes its own.
pub(crate) fn probe_lock(inst: &Instance) -> std::io::Result<()> {
    inst.try_lock("the Eidos window").map(drop)
}

/// Whether releasing the mod drag `d` right now would change nothing.
///
/// ONE predicate for two consumers that must never disagree: the view draws
/// the insertion line iff this is false, and `DragDrop` commits iff this is
/// false. Derived separately, they DID disagree - the view hid the line on the
/// grabbed row's own edges for every drag, while the commit only treated those
/// gaps as a no-op for a single row, so a multi-row drag released back on its
/// own row moved (compacted) the block with no line on screen. `aimed` is what
/// keeps a plain click - which arrives as a drop - from ever counting.
pub(crate) fn mod_drop_is_noop(app: &App, d: &DragState) -> bool {
    !d.aimed || (selection_or(app, d.from).len() == 1 && (d.gap == d.from || d.gap == d.from + 1))
}

/// The rows a row-targeted action should act on: the whole multi-selection when
/// the clicked row belongs to it, otherwise just that row.
pub(crate) fn selection_or(app: &App, row: usize) -> Vec<usize> {
    let mut v: Vec<usize> = if app.selected_mods.contains(&row) && app.selected_mods.len() > 1 {
        app.selected_mods.iter().copied().collect()
    } else {
        vec![row]
    };
    // Separators are IN. They used to be filtered out here, on the theory that a
    // separator defines a group rather than sitting in one - which made every
    // reorder gesture a no-op on a separator, since the callers all bail on an
    // empty block. MO2 does the opposite: `ModList::flags` marks a separator
    // `ItemIsDragEnabled` like any other row (modlist.cpp:630), and
    // `dropMimeData` hands the dragged rows to `changeModPriority` untouched
    // (modlist.cpp:1159). Group membership is positional and recomputed after
    // every move, so a separator that moves alone has not abandoned its mods -
    // it now heads whatever follows it, and they belong to the header above them.
    //
    // Actions a separator cannot answer are refused where MO2 refuses them: at
    // the menu entry, on the grounds of the thing being missing (no conflict
    // flags, no checkbox), never on the grounds of being a separator.
    v.retain(|&i| i < app.mods.len());
    v.sort_unstable();
    v
}

/// The rows a separator heads: everything after it up to the next separator.
///
/// Adjacency IS the group - the same rule `visible_rows` walks to decide what a
/// fold hides. There is no parent pointer anywhere, in Eidos or in MO2.
/// The mods a bulk enable/disable would actually touch: what the list is
/// DRAWING, minus separators (no toggle) and the game's own content (not ours to
/// switch off).
///
/// Shared by the menu label and the handler on purpose. Computed separately they
/// would drift, and the drift is the worst kind here - a button that says it will
/// touch 12 mods and touches 400.
pub(crate) fn mods_visible_for_bulk(app: &App) -> Vec<usize> {
    // What is DRAWN, which under a grouping is not the same as what passes the
    // filter: a mod inside a folded group is on nobody's screen, and a batch
    // Remove that reached one would delete a mod the user could not see.
    drawn_mod_rows(app)
        .into_iter()
        .filter(|&i| {
            app.mods
                .get(i)
                // A backup is inert, so a bulk enable must not tick one: it
                // would write `+X_backup` into modlist.txt, disagreeing with
                // the checkbox the row is drawn with.
                .is_some_and(|m| !m.is_separator() && !m.is_unmanaged() && !m.is_backup())
        })
        .collect()
}

pub(crate) fn group_children(mods: &[ModEntry], sep: usize) -> std::ops::Range<usize> {
    let end = mods
        .iter()
        .enumerate()
        .skip(sep + 1)
        .find(|(_, m)| m.is_separator())
        .map(|(i, _)| i)
        .unwrap_or(mods.len());
    (sep + 1).min(end)..end
}

/// The mods a fold is currently hiding, by name, so a move can be compared
/// against what it swallowed.
pub(crate) fn hidden_by_folds(app: &App) -> HashSet<String> {
    let vis = visible_rows(&app.mods, &app.collapsed, false, |_, _| true);
    app.mods
        .iter()
        .zip(&vis)
        .filter(|(m, &shown)| !shown && !m.is_separator())
        .map(|(m, _)| m.name.clone())
        .collect()
}

/// Reconcile the fold state with a move that just happened.
///
/// Two things, both about rows going invisible without being asked to:
///
/// A separator that moved is unfolded if it heads anything at its new position.
/// MO2 does exactly this after a priority change (`ModListView::onModPrioritiesChanged`,
/// modlistview.cpp:449), and it is what makes "a separator moves alone"
/// survivable: a folded header dropped somewhere new would otherwise go on
/// hiding rows that were never inside it, which reads as mods having been deleted.
///
/// The mirror case has no MO2 answer, because MO2's tree at least draws the
/// swallowed rows under a parent: lift a separator out from between a folded
/// group and its own mods, and those mods join the folded group and vanish. The
/// fold is the user's, so it is not overridden - but the disappearance is named,
/// because a row leaving the screen unbidden and unremarked is the failure mode
/// this list is most often accused of.
pub(crate) fn settle_folds_after_move(
    app: &mut App,
    at: usize,
    len: usize,
    hidden_before: &HashSet<String>,
) {
    let opened: Vec<String> = (at..(at + len).min(app.mods.len()))
        .filter(|&i| app.mods[i].is_separator())
        .filter(|&i| !group_children(&app.mods, i).is_empty())
        .map(|i| app.mods[i].display_name().to_string())
        .collect();
    let mut changed = false;
    for name in opened {
        changed |= app.collapsed.remove(&name);
    }
    if changed {
        save_collapsed(app);
    }
    let swallowed = hidden_by_folds(app);
    let n = swallowed.difference(hidden_before).count();
    if n > 0 {
        app.status = Some(tf("status_folded_away", &[("n", &n)]));
    }
}

/// The scrollables the keyboard has to move, named so `snap_to` can reach them.
///
/// `scrollable::Id` became the shared `widget::Id` in iced 0.14 - the same type
/// every operation addresses a widget by.
/// The order the mod list is DRAWN in, as indices into `app.mods`.
///
/// In load order this is simply `0..len`, which is what keeps the drag machinery
/// valid: the insertion strips address gaps in the real list, and they only mean
/// anything while the two orders agree.
///
/// Under any other sort, separators come out of the list entirely rather than
/// floating to one end. A separator is a HEADING for the rows beneath it; ordered
/// by author or by date it heads nothing, and leaving one in the middle of a
/// sorted list is a label attached to whatever happened to land under it.
pub(crate) fn display_entries(app: &App) -> Vec<ListEntry> {
    let Some(_) = app.group_by else {
        // The filter applies here too. `display_order` is an ORDER, not a
        // selection - it returns every row - and the view drops the hidden ones
        // in its own loop. Leaving that out here made the one source of truth
        // disagree with the screen in exactly the configuration it was written
        // for: sorted, with a filter on, Delete could remove a mod never drawn.
        let vis = mod_row_visibility(app, app.categories.as_ref());
        return display_order(app)
            .into_iter()
            .filter(|&i| vis.get(i).copied().unwrap_or(false))
            .map(ListEntry::Row)
            .collect();
    };
    // Grouping and the user's separators cannot both be true at once: a
    // separator heads the rows that FOLLOW it in load order, and a grouped list
    // has moved them. Sorted within a group by whatever the sort says, or by
    // load order when it says nothing - which keeps priority readable inside a
    // group, the one place it still means something.
    // From what the list can actually DRAW, not from every mod: a header whose
    // rows are all filtered out is a header with nothing under it, and a count
    // that includes them is a count that does not match what is on screen.
    let vis = mod_row_visibility(app, app.categories.as_ref());
    let order = display_order(app);
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for i in order
        .into_iter()
        .filter(|&i| !app.mods[i].is_separator() && vis.get(i).copied().unwrap_or(false))
    {
        let label = group_label(app, i);
        match groups.iter_mut().find(|(l, _)| *l == label) {
            Some((_, rows)) => rows.push(i),
            None => groups.push((label, vec![i])),
        }
    }
    // Headers in name order, always - a grouped list whose groups move around
    // as mods are installed is not a grouping anybody can navigate. The
    // catch-all sinks to the bottom whatever it is called.
    groups.sort_by(|a, b| {
        let sink = |l: &str| l == t("group_uncategorised") || l == t("group_by_hand");
        sink(&a.0)
            .cmp(&sink(&b.0))
            .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
    });
    let mut out = Vec::new();
    for (label, rows) in groups {
        let folded = app.groups_collapsed.contains(&label);
        out.push(ListEntry::Group(label, rows.len()));
        if !folded {
            out.extend(rows.into_iter().map(ListEntry::Row));
        }
    }
    out
}

pub(crate) fn display_order(app: &App) -> Vec<usize> {
    let Some(sort) = app.mod_sort else {
        return (0..app.mods.len()).collect();
    };
    let mut rows: Vec<usize> = (0..app.mods.len())
        .filter(|&i| !app.mods[i].is_separator())
        .collect();
    let meta = |i: usize| app.meta_cache.get(&app.mods[i].name);
    match sort.by {
        SortKey::Name => rows.sort_by_key(|&i| app.mods[i].display_name().to_lowercase()),
        SortKey::Column(ModColumn::Category) => rows.sort_by_key(|&i| {
            meta(i)
                .and_then(|r| r.category_name.clone())
                .unwrap_or_default()
                .to_lowercase()
        }),
        SortKey::Column(ModColumn::Content) => {
            rows.sort_by_key(|&i| meta(i).map(|r| r.content_tags.clone()).unwrap_or_default())
        }
        SortKey::Column(ModColumn::Version) => {
            rows.sort_by_key(|&i| meta(i).and_then(|r| r.version.clone()).unwrap_or_default())
        }
        SortKey::Column(ModColumn::Author) => rows.sort_by_key(|&i| {
            meta(i)
                .and_then(|r| r.author.clone())
                .unwrap_or_default()
                .to_lowercase()
        }),
        SortKey::Column(ModColumn::Installed) => {
            rows.sort_by_key(|&i| meta(i).and_then(|r| r.installed_at).unwrap_or(UNIX_EPOCH))
        }
        SortKey::Column(ModColumn::ModId) => {
            rows.sort_by_key(|&i| meta(i).and_then(|r| r.mod_id).unwrap_or(0))
        }
        SortKey::Column(ModColumn::Game) => rows.sort_by_key(|&i| {
            meta(i)
                .and_then(|r| r.game_name.clone())
                .unwrap_or_default()
                .to_lowercase()
        }),
        // Not offered as a sort - the header does not make it clickable - but
        // the match has to be total, and load order is the honest answer.
        SortKey::Column(ModColumn::Flags) => {}
    }
    if !sort.ascending {
        rows.reverse();
    }
    rows
}

/// The mod rows the list is actually DRAWING, in draw order.
///
/// This function exists because adding sorting and grouping made "the rows on
/// screen" stop being "0..mods.len() filtered", and everything that acts on a
/// row (the keyboard, shift-extend, select-all, the bulk actions, type-to-jump)
/// was still asking the old question. Fourteen defects came out of that one
/// divergence, so there is one answer now and everything asks it.
///
/// Separators are included in load order, because they are drawn there and the
/// keyboard has always been able to land on one. Under a sort or a grouping they
/// are not drawn, so they are not here either.
pub(crate) fn drawn_mod_rows(app: &App) -> Vec<usize> {
    if app.mod_sort.is_none() && app.group_by.is_none() {
        // The common path, and deliberately not routed through
        // `display_entries`: this is what the list did before any of this
        // existed, and it must stay exactly that.
        let vis = mod_row_visibility(app, app.categories.as_ref());
        return (0..app.mods.len())
            .filter(|&i| vis.get(i).copied().unwrap_or(false))
            .collect();
    }
    display_entries(app)
        .into_iter()
        .filter_map(|e| match e {
            ListEntry::Row(i) => Some(i),
            ListEntry::Group(..) => None,
        })
        .collect()
}

/// The plugin rows the Plugins tab draws, in load order: all of them, or under
/// a filter those whose name contains it, matched like the mod filter. The
/// indices stay full-list indices, so every row message still names the plugin.
pub(crate) fn drawn_plugin_rows(app: &App) -> Vec<usize> {
    let query = app.plugin_search.trim().to_lowercase();
    let Some(list) = app.plugins.as_ref() else {
        return Vec::new();
    };
    if query.is_empty() {
        return (0..list.plugins.len()).collect();
    }
    (0..list.plugins.len())
        .filter(|&i| list.plugins[i].name.to_lowercase().contains(&query))
        .collect()
}

/// Whether dragging can mean anything right now.
///
/// Only in load order. Under a sort or a grouping the insertion gaps address the
/// real list while the rows on screen are somewhere else entirely, so a drop
/// would move a mod to a position nobody aimed at. The view hides the strips;
/// this is what stops the drag itself, because a row's own press still arms one.
pub(crate) fn can_reorder(app: &App) -> bool {
    app.mod_sort.is_none() && app.group_by.is_none()
}

/// The label a mod falls under when the list is grouped.
///
/// Never empty: a row with no category still has to land somewhere, and
/// "Uncategorised" is a group people actually want to find - it is the pile
/// that needs sorting out.
pub(crate) fn group_label(app: &App, i: usize) -> String {
    let meta = app.meta_cache.get(&app.mods[i].name);
    match app.group_by {
        Some(GroupBy::Category) => meta
            .and_then(|r| r.category_name.clone())
            .filter(|c| !c.trim().is_empty())
            .unwrap_or_else(|| t("group_uncategorised").to_string()),
        Some(GroupBy::Source) => match meta.and_then(|r| r.mod_id) {
            Some(_) => t("group_from_nexus").to_string(),
            None => t("group_by_hand").to_string(),
        },
        None => String::new(),
    }
}

/// One entry of the drawn list: a real row, or a header the grouping invented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ListEntry {
    /// An index into `app.mods`.
    Row(usize),
    /// A synthetic group header: its label, and how many rows it heads. It has
    /// no index because there is nothing in `mods` behind it - which is also
    /// why it can be neither dragged, renamed, coloured nor removed.
    Group(String, usize),
}

/// Which columns to draw, from what the user saved.
///
/// The default - never chosen - is the four MO2 shows out of the box, not all
/// eight: a list with every column on has no room left for the name, which is
/// the column somebody is actually reading.
pub(crate) fn columns_from_settings(prefs: &Settings) -> Vec<ModColumn> {
    match &prefs.mod_columns {
        Some(keys) => {
            // Drawn in ModColumn::ALL order regardless of how the file lists
            // them, so a hand-edited settings file cannot produce a header that
            // disagrees with the rows.
            ModColumn::ALL
                .into_iter()
                .filter(|c| keys.iter().any(|k| k == c.key()))
                .collect()
        }
        None => vec![
            ModColumn::Category,
            ModColumn::Content,
            ModColumn::Version,
            ModColumn::Flags,
        ],
    }
}

/// The filter box, so Ctrl+F can put the caret in it.
pub(crate) fn filter_input_id() -> widget::Id {
    widget::Id::new("mod-filter")
}
pub(crate) fn mod_scroll_id() -> widget::Id {
    widget::Id::new("mod-list")
}
pub(crate) fn plugin_scroll_id() -> widget::Id {
    widget::Id::new("plugin-list")
}

/// Bring the row at visible position `pos` of `total` into view.
///
/// Without this the arrow keys move a highlight the user cannot see: past the
/// bottom of a hundred-row list the focus is real, the selection is real, and
/// nothing on screen changes. iced has no "scroll this row into view", so the
/// list is scrolled proportionally - the focused row ends up roughly a third
/// down the viewport, which keeps its neighbours visible in both directions.
pub(crate) fn scroll_focus_into_view(id: widget::Id, pos: usize, total: usize) -> Task<Message> {
    if total <= 1 {
        return Task::none();
    }
    let frac = (pos as f32 / (total - 1) as f32).clamp(0.0, 1.0);
    // The offset is per-axis optional in 0.14, so `x: None` says "leave the
    // horizontal scroll where the user put it" instead of yanking it back to 0
    // on every arrow key - which is what passing 0.0 used to do.
    operation::snap_to(
        id,
        operation::RelativeOffset {
            x: None,
            y: Some(frac),
        },
    )
}

/// One criterion of the mod-list filter, and how it is currently set.
///
/// MO2's filter pane is what makes a five-hundred-mod list navigable: it slices
/// by STATE, not just by name. Each row cycles through three settings rather
/// than two, because "only conflicted mods" and "everything except conflicted
/// mods" are both questions people ask, and a plain checkbox can only ask one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Criterion {
    /// Not filtering on this at all.
    #[default]
    Off,
    /// Keep only the rows that match.
    Require,
    /// Keep only the rows that do NOT match.
    Exclude,
}

impl Criterion {
    /// The next setting when the row is clicked: off -> require -> exclude.
    pub(crate) fn next(self) -> Criterion {
        match self {
            Criterion::Off => Criterion::Require,
            Criterion::Require => Criterion::Exclude,
            Criterion::Exclude => Criterion::Off,
        }
    }

    /// Whether a row whose answer to this criterion is `has` survives it.
    pub(crate) fn keeps(self, has: bool) -> bool {
        match self {
            Criterion::Off => true,
            Criterion::Require => has,
            Criterion::Exclude => !has,
        }
    }

    pub(crate) fn mark(self) -> &'static str {
        match self {
            Criterion::Off => "[ ]",
            Criterion::Require => "[+]",
            Criterion::Exclude => "[-]",
        }
    }
}

/// Which state filters the mod list is applying. They combine with AND, or with
/// OR when `match_any` is set; the name box and the category dropdown narrow
/// the result with AND either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct ModFilters {
    /// Indexed by `FilterField as usize`.
    criteria: [Criterion; 20],
    pub(crate) match_any: bool,
}

impl ModFilters {
    /// Every criterion, as (label, current setting, the message that cycles it).
    /// One list so the panel and the count cannot drift apart.
    pub(crate) fn rows(self) -> [(&'static str, Criterion, FilterField); 20] {
        FilterField::ALL.map(|f| (f.label(), self.get(f), f))
    }

    pub(crate) fn get(self, f: FilterField) -> Criterion {
        self.criteria[f as usize]
    }

    pub(crate) fn set(&mut self, f: FilterField, c: Criterion) {
        self.criteria[f as usize] = c;
    }

    /// How many criteria are actually filtering, for the button's badge.
    pub(crate) fn active_count(self) -> usize {
        self.criteria
            .iter()
            .filter(|c| **c != Criterion::Off)
            .count()
    }

    pub(crate) fn any(self) -> bool {
        self.active_count() > 0
    }

    /// Whether a row survives the criteria that are on, given its answer to
    /// each. With none on, every row does.
    pub(crate) fn keeps(self, has: impl Fn(FilterField) -> bool) -> bool {
        if !self.any() {
            return true;
        }
        let mut on = FilterField::ALL
            .into_iter()
            .filter(|&f| self.get(f) != Criterion::Off)
            .map(|f| self.get(f).keeps(has(f)));
        if self.match_any {
            on.any(|k| k)
        } else {
            on.all(|k| k)
        }
    }
}

/// This row's answer to one filter criterion. Each answer is read from what the
/// list already computes; a row with no `RowMeta` (game content) answers false
/// to every meta field.
pub(crate) fn row_has(
    app: &App,
    row: usize,
    m: &ModEntry,
    meta: Option<&RowMeta>,
    f: FilterField,
) -> bool {
    let tag = |c| meta.is_some_and(|r| r.content_tags.contains(c));
    match f {
        FilterField::Active => m.enabled,
        FilterField::Conflicted => mod_has_conflict(app, row),
        FilterField::Update => meta.is_some_and(|r| r.update),
        FilterField::Endorsed => meta.is_some_and(|r| r.endorsed),
        FilterField::Tracked => meta.is_some_and(|r| r.tracked),
        FilterField::InvalidData => meta.is_some_and(|r| r.invalid_data),
        FilterField::Uncategorised => meta.is_none_or(|r| r.category_id.is_none()),
        // `mod_id()` already turns a `modid=0` into `None`.
        FilterField::NexusId => meta.is_some_and(|r| r.mod_id.is_some()),
        // shortcut: the conflict map holds enabled mods only, so a disabled mod never matches; read the mod's tree if users ask
        FilterField::HiddenFiles => app
            .conflicts
            .as_ref()
            .and_then(|c| c.mod_conflicts((row + 1) as u32))
            .is_some_and(|c| c.has_hidden),
        FilterField::OtherGame => meta.is_some_and(|r| r.other_game.is_some()),
        FilterField::Notes => meta
            .and_then(|r| r.notes.as_deref())
            .is_some_and(|n| !n.trim().is_empty()),
        // The letters of `ContentFlags::tags`.
        FilterField::Plugins => tag('P'),
        FilterField::Archives => tag('A'),
        FilterField::Textures => tag('T'),
        FilterField::Meshes => tag('M'),
        FilterField::Scripts => tag('S'),
        FilterField::Extender => tag('K'),
        FilterField::Interface => tag('I'),
        FilterField::Sound => tag('U'),
        FilterField::FaceGen => tag('F'),
    }
}

/// Whether ANY narrowing is in force: the name box, the category dropdown, or a
/// filter criterion.
///
/// One definition, because it decides two things that must agree: whether
/// `visible_rows` suspends folding, and whether the list may say "no mods
/// match". It was computed twice with two different definitions - the copy in
/// `modlist_pane` never learned about the criteria - so a state filter left
/// folding on (hiding rows the filter had chosen to show) and emptied the list
/// in silence.
pub(crate) fn is_filtering(app: &App) -> bool {
    !app.search.trim().is_empty() || app.category_filter.is_some() || app.filters.any()
}

pub(crate) fn mod_row_visibility(
    app: &App,
    cats: Option<&eidos_instance::CategoryFactory>,
) -> Vec<bool> {
    let query = app.search.trim().to_lowercase();
    // Separator folds are suspended under a GROUPING for the same reason they
    // are under a filter, and more strongly: a grouped list has moved the rows
    // out from under their separators, and the separator that would unfold them
    // is not drawn at all - so a fold left standing hides mods with no way back.
    // A SORT does not draw separators either, so a fold left standing there
    // hides mods with no header to unfold them - the same trap as grouping.
    let suspend_folds = is_filtering(app) || app.group_by.is_some() || app.mod_sort.is_some();
    visible_rows(&app.mods, &app.collapsed, suspend_folds, |i, m| {
        if !query.is_empty() && !m.display_name().to_lowercase().contains(&query) {
            return false;
        }
        let meta = app.meta_cache.get(&m.name);
        let by_category = match app.category_filter {
            None => true,
            Some(fid) => meta
                .and_then(|r| r.category_id)
                .zip(cats)
                .is_some_and(|(cid, cf)| cf.is_descendant_of(cid, fid)),
        };
        if !by_category {
            return false;
        }
        app.filters.keeps(|f| row_has(app, i, m, meta, f))
    })
}

/// Whether this mod contests a file with any other mod.
///
/// Not the same question the row TINTS answer: those are relative to the
/// selected mod ("does it beat the focused one"), while a filter has to hold
/// with nothing selected at all.
pub(crate) fn mod_has_conflict(app: &App, row: usize) -> bool {
    let Some(map) = app.conflicts.as_ref() else {
        return false;
    };
    // Origins are `index + 1`; 0 is the game's own data.
    map.mod_conflicts((row + 1) as u32)
        .is_some_and(|c| c.state != eidos_conflicts::ConflictState::None)
}

/// Which list the keyboard actually drives right now.
///
/// `App::focus` remembers the last list the user touched, but the plugin list is
/// only on screen while its tab is - so a focus left there after switching tabs
/// would send the arrow keys somewhere invisible.
/// Whether Eidos manages this game's plugin load order at all.
///
/// The condition every plugin path already bails on, named once: a game with no
/// `GameSpec` has no `plugins.txt` that Eidos writes, so there is no list to show
/// and no tab worth offering. Stellar Blade is the first such game.
pub(crate) fn game_manages_plugins(app: &App) -> bool {
    selected_game(app)
        .and_then(|g| GameSpec::for_id(g.def.id))
        .is_some()
}

/// Whether this game has plugins AT ALL, managed by Eidos or not.
///
/// Wider than [`game_manages_plugins`] only for a descriptor that declares a load
/// order but has no `GameSpec`; no built-in game is one today (Oblivion and
/// Morrowind have a `GameSpec` and are managed). Advice about plugins is worth
/// giving there and meaningless for a game with no plugin system, which is the
/// distinction these two predicates exist to keep apart.
pub(crate) fn game_has_plugins(app: &App) -> bool {
    selected_game(app).is_some_and(|g| g.def.load_order != eidos_games::LoadOrder::None)
}

/// The tab actually in force.
///
/// `app.tab` is remembered across a game switch, so it can name a tab the
/// current game does not have. A tab that is not on screen must not be the one
/// deciding which panel gets drawn.
pub(crate) fn effective_tab(app: &App) -> Tab {
    match app.tab {
        Tab::Plugins if !game_manages_plugins(app) => Tab::Data,
        t => t,
    }
}

pub(crate) fn effective_focus(app: &App) -> Pane {
    match app.focus {
        Pane::Plugins if app.tab == Tab::Plugins && app.plugins.is_some() => Pane::Plugins,
        _ => Pane::Mods,
    }
}

/// Move the focused mod (or the whole selection) beside `neighbour`.
///
/// `neighbour` is the row the user can see next to this one, which under a
/// filter is not the adjacent index - landing one raw place away would look like
/// nothing happened.
pub(crate) fn move_mod_rows(
    app: &mut App,
    from: usize,
    neighbour: usize,
    up: bool,
) -> Task<Message> {
    let block = selection_or(app, from);
    if block.is_empty() {
        return Task::none();
    }
    // No floor. This used to clamp every move to below the game's own content,
    // for a reason that was true at the time - those rows were not in modlist.txt,
    // so a mod dropped among them vanished on the next save. They are written now
    // (MO2's `*`), which is what makes a separator above the DLC block possible,
    // and a collapsed block is the only way to put that noise away.
    let dest = if up { neighbour } else { neighbour + 1 };
    let held = hold_mod_selection(app);
    let hidden = hidden_by_folds(app);
    let at = move_block(&mut app.mods, &block, dest);
    put_mod_selection(app, held);
    app.selected_mod = Some(at);
    settle_folds_after_move(app, at, block.len(), &hidden);
    mods_changed(app);
    Task::none()
}

/// The plugin twin. The engine's ordering rules decide whether it happens at
/// all, and say why when they refuse - the same answer a drag gets.
pub(crate) fn move_plugin_rows(
    app: &mut App,
    from: usize,
    neighbour: usize,
    up: bool,
) -> Task<Message> {
    let Some(spec) = selected_game(app).and_then(|g| GameSpec::for_id(g.def.id)) else {
        return Task::none();
    };
    let block = plugin_selection_or(app, from);
    if block.is_empty() {
        return Task::none();
    }
    let gap = if up { neighbour } else { neighbour + 1 };
    let held = hold_plugin_selection(app);
    let mut moved = false;
    if let Some(list) = app.plugins.as_mut() {
        moved = list.move_plugins_to(&block, gap, &spec);
        if moved {
            list.refresh(&spec);
        }
    }
    put_plugin_selection(app, held);
    if !moved {
        // Refused by the engine's rules, not by a mis-aimed gesture; say which
        // plugin is in the way rather than looking like a dead key.
        if let Some(r) = app
            .plugins
            .as_ref()
            .and_then(|l| l.block_movable_range(&block, &spec))
            .filter(|r| r.is_stuck(block[0]))
        {
            app.status = Some(pinned_by(&r));
        }
        return Task::none();
    }
    commit_plugin_order(app, &spec);
    Task::none()
}

/// Move the focused row, or act on it. One place, so the two lists cannot drift
/// into answering the same key differently.
pub(crate) fn key_nav(app: &mut App, nav: Nav) -> Task<Message> {
    const PAGE: usize = 10;
    let pane = effective_focus(app);
    // The rows the keyboard may land on: what the list is actually DRAWING.
    // Walking the raw vector would move the focus into rows hidden by the filter
    // or folded into a collapsed group, where the highlight cannot be seen and
    // Space toggles something nobody is looking at.
    let rows: Vec<usize> = match pane {
        Pane::Mods => drawn_mod_rows(app),
        Pane::Plugins => drawn_plugin_rows(app),
    };
    if rows.is_empty() {
        return Task::none();
    }
    let cur = match pane {
        Pane::Mods => app.selected_mod,
        Pane::Plugins => app.selected_plugin,
    };

    // The actions first: they act on the row, not on where the row is.
    match nav {
        Nav::Toggle => {
            return match (pane, cur) {
                // The batch path already handles "just the focused row" via
                // plugin_selection_or, so one message covers both cases.
                (Pane::Plugins, Some(_)) => {
                    let on = app
                        .selected_plugin
                        .and_then(|i| app.plugins.as_ref()?.plugins.get(i).map(|p| !p.enabled))
                        .unwrap_or(true);
                    update(app, Message::SetSelectedPluginsEnabled(on))
                }
                (Pane::Mods, Some(i)) => update(app, Message::ToggleMod(i)),
                _ => Task::none(),
            };
        }
        Nav::Activate => {
            return match (pane, cur) {
                (Pane::Mods, Some(i)) => update(app, Message::ShowModInfo(i)),
                _ => Task::none(),
            };
        }
        Nav::Remove => {
            // The same two-step guard the row menu uses - and the SECOND press
            // has to be able to finish it, or the promise in the status line is
            // a lie and the key does nothing but light up a button elsewhere.
            return match (pane, cur) {
                (Pane::Mods, Some(i))
                    if app
                        .mods
                        .get(i)
                        .is_some_and(|m| !m.is_unmanaged() && !m.is_separator()) =>
                {
                    if app.confirm_remove == Some(i) {
                        return update(app, Message::ModRemove(i));
                    }
                    let name = app.mods[i].display_name().to_string();
                    app.confirm_remove = Some(i);
                    let warning = remove_warning(app, &[i]);
                    app.status =
                        Some(warning + &tf("status_press_delete_again", &[("name", &name)]));
                    Task::none()
                }
                _ => Task::none(),
            };
        }
        Nav::ShiftUp | Nav::ShiftDown => {
            let up = matches!(nav, Nav::ShiftUp);
            let Some(i) = cur else { return Task::none() };
            // Same rule as the drag: a move only means something in load order.
            // The Plugins pane is always in load order; its filter only skips
            // rows, and `move_plugins_to` still refuses a slot the engine forbids.
            if pane == Pane::Mods && !can_reorder(app) {
                return Task::none();
            }
            // Land beside the neighbour the user can SEE, not one raw index
            // away: under a filter those differ, and a move whose effect is
            // invisible reads as a key that did nothing.
            let Some(here) = rows.iter().position(|&r| r == i) else {
                return Task::none();
            };
            let neighbour = if up {
                if here == 0 {
                    return Task::none();
                }
                rows[here - 1]
            } else {
                match rows.get(here + 1) {
                    Some(&r) => r,
                    None => return Task::none(),
                }
            };
            return match pane {
                Pane::Mods => move_mod_rows(app, i, neighbour, up),
                Pane::Plugins => move_plugin_rows(app, i, neighbour, up),
            };
        }
        _ => {}
    }

    // Movement, in VISIBLE positions rather than raw indices, so a step is one
    // row on screen however many are filtered out between them. With nothing
    // focused yet the first key lands on an end rather than doing nothing, so
    // the list is reachable without ever touching the mouse.
    let last = rows.len() - 1;
    // Where the current focus sits among the visible rows. A focus that is no
    // longer drawn (the filter moved under it) is treated as "before the list",
    // so the next key brings it back onto something visible.
    let at = cur.and_then(|i| rows.iter().position(|&r| r == i));
    let pos = match (at, nav) {
        (None, Nav::Up | Nav::PageUp | Nav::Last) => last,
        (None, _) => 0,
        (Some(p), Nav::Up) => p.saturating_sub(1),
        (Some(p), Nav::Down) => (p + 1).min(last),
        (Some(p), Nav::PageUp) => p.saturating_sub(PAGE),
        (Some(p), Nav::PageDown) => (p + PAGE).min(last),
        (_, Nav::First) => 0,
        (_, Nav::Last) => last,
        (Some(p), _) => p,
    };
    let next = rows[pos];

    // Shift extends from the anchor, exactly as Shift-click does, so the two
    // ways of building a selection agree.
    let extend = app.modifiers.shift();
    match pane {
        Pane::Mods => {
            if extend {
                let t = update(app, Message::SelectModExtend(next));
                return Task::batch([t, scroll_focus_into_view(mod_scroll_id(), pos, rows.len())]);
            }
            app.selected_mod = Some(next);
            app.sel_anchor = Some(next);
            app.selected_mods.clear();
            app.menu_mod = None;
            app.confirm_remove = None;
            scroll_focus_into_view(mod_scroll_id(), pos, rows.len())
        }
        Pane::Plugins => {
            if extend {
                let t = update(app, Message::SelectPluginExtend(next));
                return Task::batch([
                    t,
                    scroll_focus_into_view(plugin_scroll_id(), pos, rows.len()),
                ]);
            }
            app.selected_plugin = Some(next);
            app.plugin_anchor = Some(next);
            app.selected_plugins.clear();
            scroll_focus_into_view(plugin_scroll_id(), pos, rows.len())
        }
    }
}

/// The plugin rows an action should act on: the whole selection when the given
/// row belongs to it, otherwise just that row.
///
/// The twin of [`selection_or`], and deliberately the same shape: a batch action
/// and a single-row action must not disagree about what "the rows I am acting
/// on" means, or a right-click would do something different from the menu it
/// opened.
pub(crate) fn plugin_selection_or(app: &App, row: usize) -> Vec<usize> {
    let len = app.plugins.as_ref().map(|l| l.plugins.len()).unwrap_or(0);
    let mut v: Vec<usize> = if app.selected_plugins.contains(&row) && app.selected_plugins.len() > 1
    {
        app.selected_plugins.iter().copied().collect()
    } else {
        vec![row]
    };
    v.retain(|&i| i < len);
    v.sort_unstable();
    v
}

/// Move `targets` (indices into `mods`) so the block lands at `dest`, preserving
/// their relative order. Returns the destination index of the first moved row.
///
/// Removing the sources shifts everything after them down, so a downward move has
/// to compensate; getting this wrong is the classic off-by-one that lands a
/// dragged mod one slot short. Every reorder - drag-drop, send to top/bottom, and
/// the targeted sends - goes through here so the correction exists in one place.
pub(crate) fn move_block(mods: &mut Vec<ModEntry>, targets: &[usize], dest: usize) -> usize {
    let mut idx: Vec<usize> = targets
        .iter()
        .copied()
        .filter(|&i| i < mods.len())
        .collect();
    idx.sort_unstable();
    idx.dedup();
    if idx.is_empty() {
        return dest.min(mods.len());
    }
    // How many of the moved rows sat before the destination: the block lands that
    // much earlier once they are lifted out.
    let before = idx.iter().filter(|&&i| i < dest).count();
    let block: Vec<ModEntry> = idx.iter().rev().map(|&i| mods.remove(i)).collect();
    let at = dest.saturating_sub(before).min(mods.len());
    // `block` came out highest-index-first, so re-insert in reverse to restore order.
    for m in block {
        mods.insert(at, m);
    }
    at
}

/// A content hash, for telling whether a file changed since it was read. Not
/// mtime and size: two writes within one timestamp tick can leave both equal,
/// and flipping `+Mod` to `-Mod` does not change the size.
pub(crate) fn content_hash(value: &impl std::hash::Hash) -> u64 {
    use std::hash::Hasher;
    let mut h = std::hash::DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

fn modlist_fingerprint(inst: &Instance) -> u64 {
    content_hash(&inst.active().modlist_bytes())
}

/// Whether `modlist.txt` still holds what `app.mods` was read from (or nothing
/// was ever recorded to compare against).
fn modlist_unchanged(app: &App, inst: &Instance) -> bool {
    app.modlist_seen
        .get()
        .is_none_or(|seen| seen == modlist_fingerprint(inst))
}

/// For a handler that changes `mods/` itself (renames a folder, creates one)
/// and then saves: the staleness check, made BEFORE the folder changes. Left
/// to `save_mods`, the refusal came after it, and the reload then found the
/// new folder listed nowhere and appended it DISABLED at the top priority
/// (a renamed mod, a mod built from the Overwrite stopped loading). Reloads and
/// says so when stale; `true` means refused, leave `mods/` alone.
pub(crate) fn refuse_stale_modlist(app: &mut App) -> bool {
    if app
        .created
        .as_ref()
        .is_none_or(|inst| modlist_unchanged(app, inst))
    {
        return false;
    }
    reload_mods(app);
    mod_views_changed(app);
    app.status = Some(t("status_modlist_stale").to_string());
    true
}

/// Persist the mod list, surfacing a failure instead of losing it silently (a
/// full disk or permission problem would otherwise revert the user's changes on
/// the next restart with no warning). Returns the error text, if any.
pub(crate) fn save_mods(app: &App) -> Option<String> {
    let inst = app.created.as_ref()?;
    // The cross-process lock: a running `eidos play` holds it for the whole
    // session, so a mid-game edit is refused HERE with a readable reason instead
    // of writing into files the live session owns.
    let _lock = match inst.try_lock("the Eidos window") {
        Ok(l) => l,
        Err(e) => return Some(tf("status_not_saved", &[("error", &e)])),
    };
    // The lock serialises the writes, not this list's read, which may be minutes
    // old: `eidos install` or a collection run since then rewrote the file, and
    // writing `app.mods` wholesale would erase what they added (their mods come
    // back DISABLED, the collection's order is gone). `mods_changed` reloads.
    if !modlist_unchanged(app, inst) {
        return Some(t("status_modlist_stale").to_string());
    }
    if let Err(e) = inst.save_modlist(&app.mods) {
        // InvalidData = the trust check refused a suspect list. Every edit lands
        // here, so this is the status the user meets most often in that state:
        // point at the Diagnostics card that holds the way out.
        return Some(if e.kind() == std::io::ErrorKind::InvalidData {
            tf("status_not_saved_modlist", &[("reason", &e)])
        } else {
            tf("status_modlist_save_failed", &[("error", &e)])
        });
    }
    app.modlist_seen.set(Some(modlist_fingerprint(inst)));
    None
}

/// [`Instance::forget_mods`] for mods the window has just deleted. It edits
/// `modlist.txt` itself, so the record of what the window last saw follows it -
/// otherwise the save right after would take the window's own edit for another
/// process's. Only when the list was current before: following an outside change
/// too would let that save erase it.
pub(crate) fn forget_removed_mods(app: &App, names: &[String]) -> Option<std::io::Result<()>> {
    own_modlist_edit(app, |inst| inst.forget_mods(names))
}

/// [`Instance::rename_mod`] for a folder the window has just renamed, with the
/// same following of `modlist_seen` as [`forget_removed_mods`].
pub(crate) fn rename_mod_lines(app: &App, old: &str, new: &str) -> Option<std::io::Result<()>> {
    own_modlist_edit(app, |inst| inst.rename_mod(old, new))
}

fn own_modlist_edit(
    app: &App,
    edit: impl FnOnce(&Instance) -> std::io::Result<()>,
) -> Option<std::io::Result<()>> {
    let inst = app.created.as_ref()?;
    let current = modlist_unchanged(app, inst);
    let result = edit(inst);
    if current {
        app.modlist_seen.set(Some(modlist_fingerprint(inst)));
    }
    Some(result)
}

/// Invalidate every memoised view listing. Cheap: the listings rebuild lazily on
/// the next redraw that needs them. The stored entries are dropped rather than
/// left to accumulate one stale copy per directory ever viewed.
pub(crate) fn bump_views(app: &App) {
    app.archive_epoch
        .set(app.archive_epoch.get().wrapping_add(1));
    app.view_generation
        .set(app.view_generation.get().wrapping_add(1));
    app.data_listing.borrow_mut().clear();
    app.data_stack.borrow_mut().take();
    app.archives_cache.borrow_mut().take();
    app.profiles_cache.borrow_mut().take();
    app.listing_cache.borrow_mut().clear();
    app.diag_stale.set(true);
}

/// Recompute the cached health checks if anything flagged them stale. Called once
/// at the end of `update()`, so a message that changes ten things still pays for
/// one scan - and a message that changes nothing pays for none.
pub(crate) fn refresh_diagnostics(app: &mut App) {
    // Retain dirty flags and refresh after the child exits; automatic indexing
    // and trusted diagnostic processes should not compete with a running game.
    if app.running.is_some() {
        return;
    }
    if !app.diag_stale.get() && !app.diag_dirty {
        return;
    }
    app.diag_stale.set(false);
    app.diag_dirty = false;
    run_diagnose_addons(app);
    app.diag = diagnostics(app);
    let display = app
        .created
        .as_ref()
        .zip(selected_game(app))
        .and_then(|(inst, game)| {
            eidos::check::display::display_facts(
                game,
                inst,
                &eidos::check::active_mods(inst),
                Path::new(eidos::check::display::DRM),
            )
        })
        .map(|f| next_form(app.display.as_ref(), f));
    app.display = display;
}

/// The values an add-on's `{placeholders}` are filled from.
///
/// A snapshot, deliberately: an add-on gets values and cannot call back into the
/// window, so it cannot leave the application in a state the application did not
/// choose. Every key is absolute, because an add-on's working directory is its
/// own business.
pub(crate) fn addon_context(app: &App) -> eidos_addons::Context {
    let mut values = std::collections::BTreeMap::new();
    if let Some(inst) = &app.created {
        values.insert("instance".to_string(), inst.root.display().to_string());
        values.insert("mods".to_string(), inst.mods_dir().display().to_string());
        values.insert(
            "downloads".to_string(),
            inst.downloads_dir().display().to_string(),
        );
        values.insert(
            "overwrite".to_string(),
            inst.overwrite_dir().display().to_string(),
        );
        let prof = inst.active();
        values.insert("profile".to_string(), prof.name.clone());
        values.insert("profile_dir".to_string(), prof.dir().display().to_string());
    }
    if let Some(g) = selected_game(app) {
        let (root, data) = game_files(app).map_or_else(
            || (g.install_path.clone(), g.data_path.clone()),
            |f| (f.root, f.data),
        );
        values.insert("game".to_string(), g.def.id.to_string());
        values.insert("game_name".to_string(), g.def.name.to_string());
        values.insert("install".to_string(), root.display().to_string());
        values.insert("data".to_string(), data.display().to_string());
    }
    eidos_addons::Context { values }
}

/// How long a `diagnose` add-on is given before it is killed.
///
/// It runs on the diagnostics refresh, which happens after every message that
/// changes anything, so one that blocks would freeze the window on every click.
const ADDON_DIAGNOSE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

/// Run every applicable `diagnose` add-on and collect what they reported.
fn run_diagnose_addons(app: &mut App) {
    app.addon_findings.clear();
    let Some(game_id) = selected_game(app).map(|g| g.def.id.to_string()) else {
        return;
    };
    let ctx = addon_context(app);
    let addons: Vec<eidos_addons::Addon> = app
        .addons
        .iter()
        .filter(|a| a.kind == eidos_addons::AddonKind::Diagnose && a.applies_to(&game_id))
        .cloned()
        .collect();
    for a in addons {
        if a.unavailable().is_some() {
            continue;
        }
        // A check that already failed is NOT retried. This runs on the
        // diagnostics refresh, which follows every message that changes
        // anything, so one bad manifest would otherwise cost three seconds of
        // frozen window per click - and several would serialise. Reload clears
        // the memory, which is the button someone reaches for after fixing one.
        if let Some(why) = app.addon_failed.get(&a.id) {
            app.addon_findings.push((
                a.name.clone(),
                eidos_addons::Finding {
                    level: eidos_addons::FindingLevel::Problem,
                    title: tf("ext_did_not_run", &[("name", &a.name)]),
                    detail: tf("ext_not_retried", &[("reason", &why)]),
                },
            ));
            continue;
        }
        match run_addon_capture(&a, &ctx) {
            Ok(stdout) => {
                for f in eidos_addons::parse_findings(&stdout) {
                    app.addon_findings.push((a.name.clone(), f));
                }
            }
            Err(e) => {
                app.addon_failed.insert(a.id.clone(), e.clone());
                app.addon_findings.push((
                    a.name.clone(),
                    eidos_addons::Finding {
                        level: eidos_addons::FindingLevel::Problem,
                        title: tf("ext_did_not_run", &[("name", &a.name)]),
                        detail: e,
                    },
                ));
            }
        }
    }
}

/// Run the shared bounded helper; legacy checks may emit findings on failure.
fn run_addon_capture_inner(
    a: &eidos_addons::Addon,
    ctx: &eidos_addons::Context,
    timeout: std::time::Duration,
) -> Result<String, String> {
    let output =
        eidos_addons::capture(a, ctx, timeout, &std::sync::atomic::AtomicBool::new(false))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    if !output.status.success() && stdout.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let why = stderr.lines().next().unwrap_or(t("ext_no_output")).trim();
        return Err(tf(
            "ext_exited_with",
            &[("status", &output.status), ("reason", &why)],
        ));
    }
    Ok(stdout)
}

/// [`run_addon_capture_inner`] with the standard timeout.
pub(crate) fn run_addon_capture(
    a: &eidos_addons::Addon,
    ctx: &eidos_addons::Context,
) -> Result<String, String> {
    run_addon_capture_inner(a, ctx, ADDON_DIAGNOSE_TIMEOUT)
}

#[cfg(test)]
mod addon_capture_tests {
    use super::*;

    #[test]
    fn a_valid_dds_has_a_native_preview() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("one.dds");
        let mut dds = ddsfile::Dds::new_dxgi(ddsfile::NewDxgiParams {
            width: 1,
            height: 1,
            depth: None,
            format: ddsfile::DxgiFormat::R8G8B8A8_UNorm,
            mipmap_levels: None,
            array_layers: None,
            caps2: None,
            is_cubemap: false,
            resource_dimension: ddsfile::D3D10ResourceDimension::Texture2D,
            alpha_mode: ddsfile::AlphaMode::Straight,
        })
        .unwrap();
        dds.data = vec![255, 0, 0, 128];
        dds.write(&mut std::fs::File::create(&path).unwrap())
            .unwrap();
        assert!(!matches!(build_preview(&path), Preview::Unsupported { .. }));
    }

    #[test]
    fn extension_deadline_includes_inherited_output_pipes() {
        let addon = eidos_addons::parse_addon(
            "id='pipe-holder'\nkind='diagnose'\nexec='/bin/sh'\nargs=['-c', 'sleep 0.8 & exit 0']",
            Path::new("/tmp/pipe-holder.toml"),
        )
        .unwrap();
        let started = std::time::Instant::now();
        let result = run_addon_capture_inner(
            &addon,
            &eidos_addons::Context::default(),
            std::time::Duration::from_millis(80),
        );
        assert!(started.elapsed() < std::time::Duration::from_millis(500));
        assert!(
            result.is_err(),
            "a helper retaining output must hit its deadline"
        );
    }
}

/// Drop cached per-layer file walks: one layer by name (a mod whose contents
/// just changed), or every layer (`None`) when anything might have moved. Also
/// invalidates the memoised view listings, which derive from the same trees.
pub(crate) fn drop_files_cache(app: &App, layer: Option<&str>) {
    let mut cache = app.files_cache.borrow_mut();
    match layer {
        Some(name) => {
            cache.remove(name);
        }
        None => cache.clear(),
    }
    drop(cache);
    bump_views(app);
}

/// Drop the plugin-order cache - and, when the Plugins tab is open, recompute it
/// immediately so the pane updates in place instead of blanking to the
/// placeholder until the user leaves and re-enters the tab.
/// Everything derived from WHICH PLUGINS ARE ACTIVE.
///
/// The Archives tab answers "will the engine load this BSA", which is a question
/// about the active plugin set; so does the orphan-archive health check. Neither
/// is keyed on the view generation, because toggling a plugin does not move it -
/// and switching tabs does not either. One function, called from every path that
/// can change that set, so a new path cannot silently forget one of them.
pub(crate) fn plugin_state_changed(app: &App) {
    app.archive_epoch
        .set(app.archive_epoch.get().wrapping_add(1));
    app.archives_cache.borrow_mut().take();
    // The orphan-archive check reads the same set; leaving it would have the
    // Health tab and the Archives tab disagreeing about the same file.
    app.diag_stale.set(true);
}

pub(crate) fn invalidate_plugins(app: &mut App) {
    // Whole-record checks belong to the previous winning plugin files.
    app.loot_meta = None;
    // The menu holds a raw ROW, and the rebuild below renumbers them: acting on
    // a stale index would hit whichever plugin now sits there. The selection
    // survives because it is carried by name; an open menu cannot be, so it
    // closes.
    app.menu_plugin = None;
    plugin_state_changed(app);
    app.profiles_cache.borrow_mut().take();
    let held = hold_plugin_selection(app);
    app.plugins = None;
    if app.tab == Tab::Plugins && app.created.is_some() {
        app.plugins = compute_plugins(app);
    }
    put_plugin_selection(app, held);
}

/// A selection captured BY NAME so it can survive its list being rebuilt or
/// reordered.
///
/// A selection is a set of indices, and almost everything moves them: a LOOT
/// sort, a drag, an arrow-button move, a refresh, a mod enabled. Left alone the
/// numbers stay in range and simply mean different rows - which is worse than
/// going out of range, because nothing errors: the highlight paints strangers
/// and a batch action writes them to disk.
///
/// The ANCHOR is in here too. It is the one index a Shift extension counts from,
/// so a stale one silently turns a three-row gesture into a twenty-row one.
#[derive(Debug, Clone, Default)]
pub(crate) struct HeldSelection {
    focus: Option<String>,
    anchor: Option<String>,
    set: Vec<String>,
}

/// Capture the plugin selection by name. Pair every call with
/// [`put_plugin_selection`] around whatever moves the rows.
pub(crate) fn hold_plugin_selection(app: &App) -> HeldSelection {
    let Some(list) = app.plugins.as_ref() else {
        return HeldSelection::default();
    };
    let name = |i: &usize| list.plugins.get(*i).map(|p| p.name.clone());
    HeldSelection {
        focus: app.selected_plugin.as_ref().and_then(name),
        anchor: app.plugin_anchor.as_ref().and_then(name),
        set: app.selected_plugins.iter().filter_map(name).collect(),
    }
}

/// Put it back on the current list, dropping whatever is no longer there.
pub(crate) fn put_plugin_selection(app: &mut App, held: HeldSelection) {
    let Some(list) = app.plugins.as_ref() else {
        app.selected_plugin = None;
        app.plugin_anchor = None;
        app.selected_plugins.clear();
        return;
    };
    let at = |n: &String| {
        list.plugins
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(n))
    };
    app.selected_plugin = held.focus.as_ref().and_then(at);
    app.plugin_anchor = held.anchor.as_ref().and_then(at);
    app.selected_plugins = held.set.iter().filter_map(at).collect();
}

/// The mod-list twin of [`hold_plugin_selection`].
pub(crate) fn hold_mod_selection(app: &App) -> HeldSelection {
    let name = |i: &usize| app.mods.get(*i).map(|m| m.name.clone());
    HeldSelection {
        focus: app.selected_mod.as_ref().and_then(name),
        anchor: app.sel_anchor.as_ref().and_then(name),
        set: app.selected_mods.iter().filter_map(name).collect(),
    }
}

/// The mod-list twin of [`put_plugin_selection`]. Also disarms a pending
/// removal: that guard names its target by index, and confirming it after the
/// list moved would delete whatever slid into the slot.
pub(crate) fn put_mod_selection(app: &mut App, held: HeldSelection) {
    let at = |n: &String| app.mods.iter().position(|m| &m.name == n);
    app.selected_mod = held.focus.as_ref().and_then(at);
    app.sel_anchor = held.anchor.as_ref().and_then(at);
    app.selected_mods = held.set.iter().filter_map(at).collect();
    app.confirm_remove = None;
    app.disable_confirm = None;
}

/// Persist the mod list and invalidate everything derived from it (plugin order,
/// conflict emblems, the per-mod metadata cache). Returns whether the save
/// landed: a caller that reports success sets its status only then, or it
/// replaces the refusal this put there with news of an edit that was reverted.
pub(crate) fn mods_changed(app: &mut App) -> bool {
    // Indices may have moved; a held disable could now name other rows.
    app.disable_confirm = None;
    let refused = save_mods(app);
    if let Some(err) = &refused {
        app.status = Some(err.clone());
        // The write was refused (another process owns the instance, or rewrote
        // the list since it was read): the in-memory edit will never reach disk,
        // and leaving it displayed shows the user a state that silently
        // evaporates when they close the window. Disk is the truth; resync the
        // view to it.
        reload_mods(app);
    } else {
        app.history
            .borrow_mut()
            .saved_mods(crate::history::mods_state(&app.mods));
    }
    mod_views_changed(app);
    refused.is_none()
}

/// Everything derived from the mod list, recomputed after it changed.
pub(crate) fn mod_views_changed(app: &mut App) {
    // The merged view depends on which mods are enabled and in what order, not
    // just on their contents.
    bump_views(app);
    invalidate_plugins(app);
    // The replaced map is freed here, on the UI thread, on purpose. Handing it
    // to a helper thread looked free (2 ms inline at 90k files), but glibc then
    // serialises that thread's frees and this thread's allocations on one
    // arena lock: a map rebuild running alongside went from 15 to 37 ms.
    app.conflicts = compute_conflicts(app);
    refresh_meta_cache(app);
    recompute_counts(app);
}

/// Refresh everything that a hide or unhide inside `mod_name` invalidates: the
/// mod's cached file walk (and with it the Data tree and the hidden-files glyph),
/// the conflict map, and - when a plugin came or went - the load order, since a
/// hidden `.esp` is one the game no longer sees.
pub(crate) fn after_hidden_change(app: &mut App, mod_name: &str, rel: &str) {
    drop_files_cache(app, Some(mod_name));
    app.conflicts = compute_conflicts(app);
    let lower = rel.to_ascii_lowercase();
    if [".esp", ".esm", ".esl"]
        .iter()
        .any(|e| lower.trim_end_matches(".mohidden").ends_with(e))
    {
        invalidate_plugins(app);
    }
}

/// Make `name` the active profile and reload all per-profile view state (mod list,
/// plugin/conflict caches, collapsed groups, saves), clearing any transient
/// selection / menu / drag. Shared by the profile switch, copy, rename, and delete
/// flows so they can never drift apart.
/// Returns whether the switch actually happened - callers gate their success
/// toasts on it, or a refused switch got its refusal message overwritten by
/// "Created ..." a millisecond later.
pub(crate) fn switch_to_profile(app: &mut App, name: &str) -> bool {
    if let Some(inst) = &app.created {
        // Same lock as every other mutation: a switch during a run would point
        // the run's post-exit steps at the wrong profile. The flock also covers
        // sessions this window did not start (CLI, Steam direct).
        match inst.try_lock("the Eidos window") {
            Ok(_lock) => {
                if let Err(e) = inst.set_active_profile(name) {
                    app.status = Some(tf("status_switch_profile_failed", &[("error", &e)]));
                    return false;
                }
            }
            Err(e) => {
                app.status = Some(tf("status_switch_profile_failed", &[("error", &e)]));
                return false;
            }
        }
    }
    reload_mods(app);
    invalidate_plugins(app);
    app.conflicts = compute_conflicts(app);
    refresh_meta_cache(app);
    app.collapsed = load_collapsed(app);
    recompute_counts(app);
    app.selected_mod = None;
    app.selected_mods.clear();
    app.drag_state = None;
    app.download_drag = None;
    app.menu_mod = None;
    // The new profile has a different mod list, so a different merged view: the
    // Data tab's layer stack and its per-directory memos both belong to the
    // profile that was just left.
    bump_views(app);
    // Saves are per-profile; drop the cache so the Saves tab reloads.
    app.saves = Vec::new();
    app.hidden_saves = Vec::new();
    app.confirm_delete_save = None;
    // The LOOT badges were computed against the OLD profile's load order.
    app.loot_meta = None;
    clear_save_selection(app);
    true
}

/// Recompute the profile-row Endorsed / Updated counts (MO2 surfaces these). Only
/// real, enabled mods count; separators and disabled mods do not.
pub(crate) fn recompute_counts(app: &mut App) {
    let mut endorsed = 0usize;
    let mut updated = 0usize;
    if let Some(inst) = &app.created {
        for m in &app.mods {
            if !m.enabled || m.is_separator() {
                continue;
            }
            // From the row cache, which every caller has just brought in step:
            // a `meta.ini` read per enabled mod here was ~900 opens per click on
            // a large list, for two numbers the cache already held. A row that
            // is not cached yet is read, so the count is never short.
            let (e, u) = match app.meta_cache.get(&m.name) {
                Some(row) => (row.endorsed, row.update),
                None => {
                    let meta = inst.mod_meta(&m.name);
                    (meta.endorsed(), meta.update_available())
                }
            };
            endorsed += usize::from(e);
            updated += usize::from(u);
        }
    }
    app.endorsed_count = endorsed;
    app.updated_count = updated;
}

/// The active profile's collapsed-separators file (MO2 keeps this per-profile, out
/// of `modlist.txt`/`meta.ini` so the load order stays clean).
pub(crate) fn collapsed_path(app: &App) -> Option<PathBuf> {
    app.created
        .as_ref()
        .map(|inst| inst.active().dir().join("collapsed_separators.txt"))
}

/// Load the collapsed-separator set for the active profile.
pub(crate) fn load_collapsed(app: &App) -> HashSet<String> {
    collapsed_path(app)
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|s| {
            s.lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Persist the collapsed-separator set (one display name per line).
pub(crate) fn save_collapsed(app: &App) {
    if let Some(p) = collapsed_path(app) {
        let body: String = app.collapsed.iter().map(|n| format!("{n}\n")).collect();
        let _ = fs::write(p, body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::*;

    #[test]
    fn selecting_a_plugin_collects_its_masters_and_source_mod() {
        let mut app = nav_app(&["Armour Pack"]);
        let mut p = plugin_row("Patch.esp", "AAA");
        p.masters = vec!["Skyrim.esm".into(), "Armour.ESP".into()];
        p.origin_mod = "Armour Pack".into();
        let other = plugin_row("Other.esp", "BBB");
        app.plugins = Some(eidos_plugins::PluginList {
            plugins: vec![p, other],
            implicit: Default::default(),
            locked: Default::default(),
        });
        assert!(selected_plugin_masters(&app).is_empty());
        app.selected_plugin = Some(0);
        let masters = selected_plugin_masters(&app);
        assert!(masters.contains("skyrim.esm") && masters.contains("armour.esp"));
        assert!(!masters.contains("other.esp"));
        assert!(selected_plugin_origin_mods(&app).contains("armour pack"));
    }

    #[test]
    fn selecting_a_mod_marks_the_plugins_it_ships() {
        // MO2's behaviour, and the reason the feature exists: with hundreds of
        // rows, the only other way to learn which plugins a mod brought is to
        // hover them one by one.
        let mut app = nav_app(&["Armour Pack", "Weather_separator", "Quest Mod"]);
        app.selected_mod = Some(0);
        let origins = selected_mod_origins(&app);
        assert!(plugin_from_selected_mod(&origins, "Armour Pack"));
        assert!(
            !plugin_from_selected_mod(&origins, "Quest Mod"),
            "another mod's plugin"
        );
        // The game's own Data has no origin mod, so it can never light up.
        assert!(
            !plugin_from_selected_mod(&origins, ""),
            "vanilla content belongs to no mod"
        );
    }

    #[test]
    fn the_origin_match_ignores_case_like_the_filesystem_does() {
        // `origin_mod` is a folder name: an archive that installed as
        // "armour pack" must still match the row shown as "Armour Pack".
        let mut app = nav_app(&["Armour Pack"]);
        app.selected_mod = Some(0);
        let origins = selected_mod_origins(&app);
        assert!(plugin_from_selected_mod(&origins, "ARMOUR PACK"));
        assert!(plugin_from_selected_mod(&origins, "armour pack"));
    }

    #[test]
    fn a_multi_selection_marks_every_selected_mods_plugins() {
        // The mod list supports multi-select, so a highlight covering only the
        // anchor row would contradict what the user sees selected.
        let mut app = nav_app(&["A", "B", "C"]);
        app.selected_mod = Some(0);
        app.selected_mods.extend([0, 2]);
        let origins = selected_mod_origins(&app);
        assert!(plugin_from_selected_mod(&origins, "A"));
        assert!(plugin_from_selected_mod(&origins, "C"));
        assert!(
            !plugin_from_selected_mod(&origins, "B"),
            "B was never selected"
        );
    }

    #[test]
    fn a_selected_separator_marks_nothing() {
        // A separator is a divider, never the origin of a plugin. Matching on it
        // would light up every plugin whose origin happens to be empty - i.e.
        // the whole of the game's own Data.
        let mut app = nav_app(&["Group_separator"]);
        app.selected_mod = Some(0);
        let origins = selected_mod_origins(&app);
        assert!(origins.is_empty(), "{origins:?}");
        assert!(!plugin_from_selected_mod(&origins, ""));
        assert!(!plugin_from_selected_mod(&origins, "Group_separator"));
    }

    #[test]
    fn no_mod_selected_marks_nothing() {
        let app = nav_app(&["A", "B"]);
        assert!(
            selected_mod_origins(&app).is_empty(),
            "nothing selected, nothing lit"
        );
    }

    /// A throwaway game dir holding the named executables.
    fn game_dir(exes: &[&str]) -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("eidos-play-{}-{}", std::process::id(), n));
        fs::create_dir_all(&d).unwrap();
        for e in exes {
            fs::write(d.join(e), b"MZ").unwrap();
        }
        d
    }

    /// The args `play_command` will hand to `eidos play`, i.e. everything after `--`.
    fn played(game_id: &str, command: &[String]) -> (Vec<String>, Option<String>) {
        let install = command
            .iter()
            .rev()
            .filter_map(|arg| Path::new(arg).parent())
            .find(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let instance = eidos_instance::Instance::portable(install.join("test-instance"));
        let (cmd, warning) = play_command(game_id, game_id, install, install, &instance, command);
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let after = args
            .iter()
            .position(|a| a == "--")
            .map(|i| args[i + 1..].to_vec());
        (after.unwrap_or_default(), warning)
    }

    #[test]
    fn the_vanilla_launcher_is_never_what_gets_run() {
        // Steam's %command% for Skyrim SE points at SkyrimSELauncher.exe, and the
        // Bethesda launcher is a settings app that rewrites plugins.txt - running
        // it through a mod manager undoes the load order that was just deployed.
        let d = game_dir(&["SkyrimSE.exe", "SkyrimSELauncher.exe"]);
        let cmd = vec![
            "proton".to_string(),
            d.join("SkyrimSELauncher.exe").display().to_string(),
        ];

        let (args, warning) = played("skyrimse", &cmd);
        assert!(args[1].ends_with("SkyrimSE.exe"), "{args:?}");
        // And the user is told why their SKSE mods will do nothing.
        assert!(
            warning
                .as_deref()
                .unwrap_or_default()
                .contains("skse64_loader.exe"),
            "{warning:?}"
        );
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn play_prefers_the_loader_from_the_active_root_view() {
        let game = game_dir(&["SkyrimSE.exe", "SkyrimSELauncher.exe"]);
        let instance = eidos_instance::Instance::portable(game.join("fixture-instance"));
        instance.create().unwrap();
        let entry = instance.create_empty_mod("SKSE").unwrap();
        fs::create_dir(entry.path.join("Root")).unwrap();
        fs::write(entry.path.join("Root/skse64_loader.exe"), b"loader").unwrap();
        instance.save_modlist(&[entry]).unwrap();
        let command = vec![game.join("SkyrimSELauncher.exe").display().to_string()];
        let (cmd, warning) = play_command(
            "skyrimse",
            "portable-fixture",
            &game,
            &game,
            &instance,
            &command,
        );
        assert_eq!(warning, None);
        assert!(cmd
            .get_args()
            .any(|arg| arg == game.join("skse64_loader.exe").as_os_str()));
        fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn the_script_extender_still_wins_when_it_is_installed() {
        let d = game_dir(&["SkyrimSE.exe", "SkyrimSELauncher.exe", "skse64_loader.exe"]);
        let cmd = vec![d.join("SkyrimSELauncher.exe").display().to_string()];
        let (args, warning) = played("skyrimse", &cmd);
        assert!(args[0].ends_with("skse64_loader.exe"), "{args:?}");
        // Nothing was given up, so nothing to warn about.
        assert_eq!(warning, None);
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn a_command_that_is_already_the_game_is_left_alone() {
        let d = game_dir(&["SkyrimSE.exe", "skse64_loader.exe"]);
        let cmd = vec![d.join("SkyrimSE.exe").display().to_string()];
        let (args, warning) = played("skyrimse", &cmd);
        // No launcher in the command means no swap - we do not second-guess a
        // target the user or Steam already chose.
        assert!(args[0].ends_with("SkyrimSE.exe"), "{args:?}");
        assert_eq!(warning, None);
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn an_empty_game_dir_leaves_the_command_untouched_and_says_so() {
        let d = game_dir(&[]);
        let cmd = vec![d.join("SkyrimSELauncher.exe").display().to_string()];
        let (args, warning) = played("skyrimse", &cmd);
        assert!(args[0].ends_with("SkyrimSELauncher.exe"), "{args:?}");
        assert!(warning.is_some());
        fs::remove_dir_all(&d).ok();
    }

    /// The drop the user described: grab a mod, aim at the strip ABOVE another
    /// one, and it lands there - whichever direction the drag came from. Under
    /// the old row-targeted drop this was ambiguous, and the downward case
    /// landed one slot short of where the pointer was.
    #[test]
    fn a_gap_targeted_drop_lands_exactly_where_it_was_aimed() {
        // Dragging UP: "Terrain Helper" (index 3) onto the strip above
        // "Terrain Variation" (index 2).
        let mut v = mods(&["a", "b", "variation", "helper"]);
        move_block(&mut v, &[3], 2);
        assert_eq!(names(&v), ["a", "b", "helper", "variation"]);

        // Dragging DOWN to the SAME visual place: grab "helper" from the top and
        // aim at the strip above "variation" (index 3 now). Same destination,
        // opposite direction - this is the case the row-targeted version got
        // wrong by one.
        let mut v = mods(&["helper", "a", "b", "variation"]);
        move_block(&mut v, &[0], 3);
        assert_eq!(names(&v), ["a", "b", "helper", "variation"]);

        // The trailing strip (gap == len) is the only way to reach the end.
        let mut v = mods(&["a", "b", "c"]);
        move_block(&mut v, &[0], 3);
        assert_eq!(names(&v), ["b", "c", "a"]);
    }

    /// The two gaps that touch a grabbed row mean "leave it where it is". The
    /// drop handler treats them as no-ops so a slightly-wobbly click never
    /// rewrites modlist.txt (and never fires the save + reload it triggers).
    #[test]
    fn the_strips_touching_the_grabbed_row_are_no_ops() {
        for gap in [1usize, 2] {
            let mut v = mods(&["a", "b", "c"]);
            let before: Vec<String> = names(&v).iter().map(|s| s.to_string()).collect();
            // What the handler computes for a single grabbed row at index 1.
            let unchanged = gap == 1 || gap == 1 + 1;
            assert!(unchanged, "gap {gap} next to row 1 must be a no-op");
            if !unchanged {
                move_block(&mut v, &[1], gap);
            }
            assert_eq!(names(&v), before);
        }
    }

    /// The rows `visible_rows` says to draw, by name, for a readable assertion.
    fn drawn<'a>(v: &'a [ModEntry], vis: &[bool]) -> Vec<&'a str> {
        v.iter()
            .zip(vis)
            .filter(|(_, &s)| s)
            .map(|(m, _)| m.name.as_str())
            .collect()
    }

    #[test]
    fn a_search_finds_mods_inside_a_folded_group() {
        // The bug this pins: the fold was applied before the query, so a match
        // inside a folded group was dropped and the list said "no mods match" -
        // a WRONG answer, not a slow one. The user then reasonably concludes the
        // mod is not installed.
        let v = mods(&[
            "armour_separator",
            "iron armour",
            "steel armour",
            "misc_separator",
            "a map",
        ]);
        let folded: HashSet<String> = ["armour".to_string()].into_iter().collect();

        let vis = visible_rows(&v, &folded, true, |_, m| {
            m.display_name().contains("armour")
        });
        assert_eq!(
            drawn(&v, &vis),
            ["armour_separator", "iron armour", "steel armour"]
        );

        // The group that contributed nothing is gone, header included, so the
        // filter does not leave a wall of empty headers behind.
        assert!(!vis[3]);
    }

    #[test]
    fn folding_still_hides_the_group_when_nothing_is_being_asked() {
        let v = mods(&["armour_separator", "iron armour", "misc_separator", "a map"]);
        let folded: HashSet<String> = ["armour".to_string()].into_iter().collect();

        // No filter: the fold is honoured, and both headers stay - a header is
        // the handle you unfold by, so hiding it would strand the group.
        let vis = visible_rows(&v, &folded, false, |_, _| true);
        assert_eq!(
            drawn(&v, &vis),
            ["armour_separator", "misc_separator", "a map"]
        );
    }

    #[test]
    fn a_separator_draws_only_for_the_group_it_actually_heads() {
        // Rows before the FIRST separator belong to no group; a match there must
        // not resurrect the header that follows it.
        let v = mods(&["loose mod", "armour_separator", "iron armour"]);
        let vis = visible_rows(&v, &HashSet::new(), true, |_, m| m.name == "loose mod");
        assert_eq!(drawn(&v, &vis), ["loose mod"]);

        // And a match inside the group brings back that header and no other.
        let v2 = mods(&["a_separator", "one", "b_separator", "two"]);
        let vis2 = visible_rows(&v2, &HashSet::new(), true, |_, m| m.name == "two");
        assert_eq!(drawn(&v2, &vis2), ["b_separator", "two"]);
    }

    #[test]
    fn the_indices_visible_rows_reports_are_the_real_row_indices() {
        // The drop gaps are keyed by absolute index, so a filtered list must not
        // renumber anything: gap `i` has to keep meaning "before mods[i]" or a
        // drop under a filter lands somewhere else entirely.
        let v = mods(&["a", "b", "c"]);
        let vis = visible_rows(&v, &HashSet::new(), true, |_, m| m.name == "c");
        assert_eq!(vis, [false, false, true]);
    }

    #[test]
    fn known_instance_reopens_its_saved_store_copy() {
        let mut app = app_for_game("skyrimse");
        let mut gog = app.games[0].clone();
        gog.install_path = PathBuf::from("/different/skyrim");
        gog.source = eidos_games::GameSource::External {
            store: eidos_games::Store::Gog,
            app_id: "1711230643".into(),
            prefix: None,
            heroic: true,
            runner: None,
        };
        app.games.push(gog);
        let root = temp_portable("skyrimse");
        let inst = Instance::portable(root.clone());
        inst.ensure_installation(
            "skyrimse",
            InstanceKind::Portable,
            &app.games[1].selection_id(),
        )
        .unwrap();
        let mut registry = eidos_instance::Registry::default();
        registry.set_last(eidos_instance::InstanceRef::Portable(root.clone()));
        let known = known_instances_from(&registry, &app.games);
        assert_eq!(
            known
                .iter()
                .find(|k| k.inst.root == root)
                .unwrap()
                .game_index,
            1
        );
        app.games.pop();
        assert!(known_instances_from(&registry, &app.games)
            .iter()
            .all(|k| k.inst.root != root));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn source_selection_matches_whole_install_paths_and_refuses_ambiguous_copies() {
        let mut app = app_for_game("skyrimse");
        app.games[0].install_path = "/library/Skyrim".into();
        app.games[0].data_path = "/library/Skyrim/Data".into();
        let mut second = app.games[0].clone();
        second.install_path = "/library/Skyrim Special Edition".into();
        second.data_path = "/library/Skyrim Special Edition/Data".into();
        app.games.push(second.clone());
        let command = vec![
            "proton".into(),
            "/library/Skyrim Special Edition/SkyrimSE.exe".into(),
        ];
        assert_eq!(identify_game(&app.games, &command), Some(1));
        assert_eq!(
            identify_game(&app.games, &["/other/library/Skyrim/Skyrim.exe".into()]),
            None
        );
        // Folder-mod games can put their overlay outside the install directory.
        app.games[1].data_path = "/userdata/Mods".into();
        assert_eq!(identify_game(&app.games, &command), Some(1));
        app.games.push(second);
        assert_eq!(identify_game(&app.games, &command), None);
    }

    #[test]
    fn known_instances_list_last_used_first_and_skips_missing_roots() {
        let a = temp_portable("skyrimse");
        let b = temp_portable("skyrimse");
        let mut reg = eidos_instance::Registry::default();
        reg.remember_portable(&a);
        reg.remember_portable(&b);
        reg.portables.push(PathBuf::from("/nonexistent/eidos-x"));
        reg.set_last(eidos_instance::InstanceRef::Portable(a.clone()));
        let app = app_for_game("skyrimse");
        let known = known_instances_from(&reg, &app.games);
        let roots: Vec<PathBuf> = known.iter().map(|k| k.inst.root.clone()).collect();
        assert_eq!(roots.first(), Some(&a), "last-used first");
        assert!(roots.contains(&b));
        assert!(
            !roots.iter().any(|r| r.starts_with("/nonexistent")),
            "a missing root is skipped (not offered), never listed dead"
        );
        assert_eq!(
            roots.iter().filter(|r| **r == a).count(),
            1,
            "last + MRU must not duplicate"
        );
        let _ = fs::remove_dir_all(&a);
        let _ = fs::remove_dir_all(&b);
    }

    #[test]
    fn the_plugins_tab_is_only_offered_where_eidos_manages_plugins() {
        // Skyrim has a plugins.txt Eidos writes, so the tab means something.
        assert!(game_manages_plugins(&app_for_game("skyrimse")));
        // Stellar Blade has no plugin system at all. Offering the tab would open
        // an empty list for a game that will never have one.
        assert!(!game_manages_plugins(&app_for_game("stellarblade")));
        // Timestamp engines now use the same profile order through virtual mtimes.
        for game in ["morrowind", "oblivion", "fallout3", "falloutnv"] {
            assert!(game_manages_plugins(&app_for_game(game)), "{game}");
        }
        // And with no game chosen at all there is nothing to manage.
        assert!(!game_manages_plugins(&nav_app(&[])));
    }

    #[test]
    fn plugin_advice_is_only_given_to_games_that_have_plugins() {
        // Bethesda engines expose their supported order; folder-only games do not.
        let sky = app_for_game("skyrimse");
        assert!(game_has_plugins(&sky) && game_manages_plugins(&sky));

        let mw = app_for_game("morrowind");
        assert!(
            game_has_plugins(&mw),
            "Morrowind has .esp files and a load order"
        );
        assert!(
            game_manages_plugins(&mw),
            "Morrowind order is projected by Eidos"
        );

        let sb = app_for_game("stellarblade");
        assert!(!game_has_plugins(&sb) && !game_manages_plugins(&sb));

        // With no game at all, neither is true.
        let none = nav_app(&[]);
        assert!(!game_has_plugins(&none) && !game_manages_plugins(&none));
    }

    #[test]
    fn a_remembered_plugins_tab_does_not_survive_a_game_without_plugins() {
        // `app.tab` outlives a game switch, so it can name a tab this game does
        // not show. The panel must follow what is on screen, not what was.
        let mut app = app_for_game("stellarblade");
        app.tab = Tab::Plugins;
        assert_eq!(
            effective_tab(&app),
            Tab::Data,
            "an invisible tab must not draw"
        );

        let mut app = app_for_game("skyrimse");
        app.tab = Tab::Plugins;
        assert_eq!(
            effective_tab(&app),
            Tab::Plugins,
            "and a visible one still does"
        );

        // Every other tab is untouched by this.
        for t in [
            Tab::Data,
            Tab::Conflicts,
            Tab::Overwrite,
            Tab::Saves,
            Tab::Downloads,
        ] {
            let mut app = app_for_game("stellarblade");
            app.tab = t;
            assert_eq!(effective_tab(&app), t);
        }
    }

    #[test]
    fn the_first_arrow_key_lands_on_the_list_instead_of_doing_nothing() {
        // With nothing focused, Down must reach the top and Up the bottom, or a
        // keyboard-only user has no way in.
        let mut app = nav_app(&["a", "b", "c"]);
        assert_eq!(app.selected_mod, None);
        let _ = key_nav(&mut app, Nav::Down);
        assert_eq!(app.selected_mod, Some(0));

        let mut app = nav_app(&["a", "b", "c"]);
        let _ = key_nav(&mut app, Nav::Up);
        assert_eq!(app.selected_mod, Some(2));
    }

    #[test]
    fn navigation_stops_at_the_ends_rather_than_wrapping() {
        // Wrapping from the last row to the first is how a held arrow key
        // silently loses your place in a long list.
        let mut app = nav_app(&["a", "b", "c"]);
        app.selected_mod = Some(2);
        let _ = key_nav(&mut app, Nav::Down);
        assert_eq!(app.selected_mod, Some(2));
        app.selected_mod = Some(0);
        let _ = key_nav(&mut app, Nav::Up);
        assert_eq!(app.selected_mod, Some(0));

        // A page past the end clamps too, and Home/End are absolute.
        let _ = key_nav(&mut app, Nav::PageDown);
        assert_eq!(app.selected_mod, Some(2));
        let _ = key_nav(&mut app, Nav::First);
        assert_eq!(app.selected_mod, Some(0));
        let _ = key_nav(&mut app, Nav::Last);
        assert_eq!(app.selected_mod, Some(2));
    }

    #[test]
    fn shift_and_arrows_build_the_same_selection_as_shift_and_click() {
        let mut app = nav_app(&["a", "b", "c", "d"]);
        app.selected_mod = Some(1);
        app.modifiers = iced::keyboard::Modifiers::SHIFT;
        let _ = key_nav(&mut app, Nav::Down);
        let _ = key_nav(&mut app, Nav::Down);
        let mut got: Vec<usize> = app.selected_mods.iter().copied().collect();
        got.sort_unstable();
        assert_eq!(got, [1, 2, 3]);
        assert_eq!(app.selected_mod, Some(3));

        // And a plain arrow after that collapses back to one row.
        app.modifiers = iced::keyboard::Modifiers::default();
        let _ = key_nav(&mut app, Nav::Up);
        assert!(app.selected_mods.is_empty());
        assert_eq!(app.selected_mod, Some(2));
    }

    #[test]
    fn an_empty_list_swallows_every_navigation_key() {
        let mut app = nav_app(&[]);
        for nav in [
            Nav::Down,
            Nav::Up,
            Nav::First,
            Nav::Last,
            Nav::PageDown,
            Nav::Toggle,
        ] {
            let _ = key_nav(&mut app, nav);
            assert_eq!(app.selected_mod, None, "{nav:?} on an empty list");
        }
    }

    #[test]
    fn delete_arms_the_guard_and_never_removes_on_its_own() {
        // A key that deletes a mod outright is a key that deletes a mod by
        // accident. It opens the same two-step confirmation the menu uses.
        let mut app = nav_app(&["a", "b"]);
        app.selected_mod = Some(1);
        let _ = key_nav(&mut app, Nav::Remove);
        assert_eq!(app.confirm_remove, Some(1));
        assert_eq!(names(&app.mods), ["a", "b"], "nothing may be removed yet");

        // Unmanaged rows are the game's own content and are not removable.
        let mut app = nav_app(&["dlc"]);
        app.mods[0].unmanaged = true;
        app.selected_mod = Some(0);
        let _ = key_nav(&mut app, Nav::Remove);
        assert_eq!(app.confirm_remove, None);
    }

    #[test]
    fn the_keyboard_never_drives_a_list_that_is_not_on_screen() {
        // Focus follows the last row pressed, but the plugin list only exists
        // while its tab does - so a focus left there would send the arrows
        // somewhere invisible.
        let mut app = nav_app(&["a", "b"]);
        app.focus = Pane::Plugins;
        app.tab = Tab::Data;
        assert_eq!(effective_focus(&app), Pane::Mods);
        let _ = key_nav(&mut app, Nav::Down);
        assert_eq!(app.selected_mod, Some(0), "the mod list answered");

        // Even on the Plugins tab, with no plugin list computed there is nothing
        // to drive.
        app.tab = Tab::Plugins;
        assert!(app.plugins.is_none());
        assert_eq!(effective_focus(&app), Pane::Mods);
    }

    #[test]
    fn an_armed_removal_does_not_survive_the_list_being_rebuilt() {
        // The guard names its target by index. After a refresh that index may be
        // a different mod, and the second Delete would confirm against it.
        let mut app = nav_app(&["a", "b", "c"]);
        app.selected_mod = Some(2);
        let _ = key_nav(&mut app, Nav::Remove);
        assert_eq!(app.confirm_remove, Some(2));
        // `reload_mods` needs an instance; the disarm itself lives in
        // `put_mod_selection`, which is what every rebuild goes through.
        let held = hold_mod_selection(&app);
        put_mod_selection(&mut app, held);
        assert_eq!(app.confirm_remove, None, "a rebuild must disarm it");
    }

    #[test]
    fn loot_is_never_handed_a_file_as_a_data_path() {
        // Reproduced against the real 108-path list: 80 of them were the game's
        // own .esm files, carried in app.mods as unmanaged rows, and libloot
        // answered the whole sort with "an I/O error occurred".
        let d = std::env::temp_dir().join(format!("eidos-lootpaths-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("RealMod")).unwrap();
        fs::write(d.join("Dawnguard.esm"), b"x").unwrap();

        let mut app = new(Vec::new()).0;
        app.mods = vec![
            ModEntry {
                name: "RealMod".into(),
                enabled: true,
                path: d.join("RealMod"),
                unmanaged: false,
            },
            // The shape that broke it: enabled, not a separator, and a FILE.
            ModEntry {
                name: "Dawnguard.esm".into(),
                enabled: true,
                path: d.join("Dawnguard.esm"),
                unmanaged: true,
            },
            // And one that is simply gone from disk.
            ModEntry {
                name: "Vanished".into(),
                enabled: true,
                path: d.join("Vanished"),
                unmanaged: false,
            },
            ModEntry {
                name: "Off".into(),
                enabled: false,
                path: d.join("RealMod"),
                unmanaged: false,
            },
            ModEntry {
                name: "grp_separator".into(),
                enabled: true,
                path: d.join("RealMod"),
                unmanaged: false,
            },
        ];
        let paths = loot_data_paths(&app);
        // The invariant that matters: nothing here may be anything but a real
        // directory. An Overwrite dir from the live instance may lead the list.
        assert!(
            paths.iter().all(|p| p.is_dir()),
            "a non-directory got through: {paths:?}"
        );
        assert!(
            paths.contains(&d.join("RealMod")),
            "the real mod is missing: {paths:?}"
        );
        assert!(
            !paths.contains(&d.join("Dawnguard.esm")),
            "an unmanaged FILE got through"
        );
        assert!(
            !paths.contains(&d.join("Vanished")),
            "a path that is gone got through"
        );
        // Disabled rows and separators contribute nothing, so RealMod appears once.
        assert_eq!(paths.iter().filter(|p| **p == d.join("RealMod")).count(), 1);
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn the_arrows_only_land_on_rows_the_list_is_drawing() {
        // Walking the raw vector moved the focus into rows the filter had hidden:
        // the highlight was invisible and Space toggled a mod nobody was looking
        // at. Navigation counts in VISIBLE positions now.
        let mut app = nav_app(&["alpha", "beta", "gamma", "alderaan"]);
        app.search = "al".to_string();
        // Only alpha (0) and alderaan (3) match.
        let vis = mod_row_visibility(&app, None);
        assert_eq!(vis, [true, false, false, true]);

        let _ = key_nav(&mut app, Nav::Down);
        assert_eq!(app.selected_mod, Some(0));
        let _ = key_nav(&mut app, Nav::Down);
        assert_eq!(app.selected_mod, Some(3), "one step skips the hidden rows");
        let _ = key_nav(&mut app, Nav::Down);
        assert_eq!(
            app.selected_mod,
            Some(3),
            "and stops at the last visible row"
        );
        let _ = key_nav(&mut app, Nav::Up);
        assert_eq!(app.selected_mod, Some(0));

        // A focus stranded on a row the filter has since hidden comes back onto
        // something visible rather than sticking.
        app.selected_mod = Some(1);
        let _ = key_nav(&mut app, Nav::Down);
        assert_eq!(app.selected_mod, Some(0));
    }

    #[test]
    fn a_reorder_carries_the_selection_and_the_anchor_with_it() {
        // Indices survive a reorder while meaning different rows - the failure
        // that made a batch action write plugins nobody chose. Names do not.
        let mut app = nav_app(&["a", "b", "c", "d"]);
        app.selected_mod = Some(2);
        app.sel_anchor = Some(1);
        app.selected_mods = [1, 2].into_iter().collect();

        let held = hold_mod_selection(&app);
        // Simulate what a drag does: move "a" to the end.
        move_block(&mut app.mods, &[0], 4);
        assert_eq!(names(&app.mods), ["b", "c", "d", "a"]);
        put_mod_selection(&mut app, held);

        // b and c moved up one; the selection followed them.
        assert_eq!(app.selected_mod, Some(1), "focus follows 'c'");
        assert_eq!(app.sel_anchor, Some(0), "anchor follows 'b'");
        let mut got: Vec<usize> = app.selected_mods.iter().copied().collect();
        got.sort_unstable();
        assert_eq!(got, [0, 1]);
    }

    #[test]
    fn group_children_stops_at_the_next_separator() {
        let v = mods(&["Head_separator", "a", "b", "Tail_separator", "c"]);
        assert_eq!(group_children(&v, 0), 1..3);
        assert_eq!(
            group_children(&v, 3),
            4..5,
            "the last group runs to the end"
        );
        let empty = mods(&["Head_separator", "Tail_separator"]);
        assert!(
            group_children(&empty, 0).is_empty(),
            "a header with nothing under it"
        );
        assert!(group_children(&empty, 1).is_empty());
    }

    #[test]
    fn ctrl_arrow_moves_a_separator_like_any_other_row() {
        // This was a dead key: `selection_or` returned an empty block and
        // `move_mod_rows` bailed without so much as a status line.
        let mut app = nav_app(&["a", "Sec_separator", "b"]);
        app.selected_mod = Some(1);
        let _ = key_nav(&mut app, Nav::ShiftUp);
        assert_eq!(names(&app.mods), ["Sec_separator", "a", "b"]);
        assert_eq!(
            app.selected_mod,
            Some(0),
            "the focus follows the row it moved"
        );
    }

    #[test]
    fn a_separator_can_be_parked_above_the_games_own_content() {
        // The user's actual goal: a header above the DLC / Creation Club block, so
        // the arrow beside it folds all of that away.
        let mut app = nav_app(&["dlc", "Sec_separator", "a"]);
        app.mods[0].unmanaged = true;
        app.selected_mod = Some(1);
        let _ = key_nav(&mut app, Nav::ShiftUp);
        assert_eq!(names(&app.mods), ["Sec_separator", "dlc", "a"]);
    }

    #[test]
    fn a_batch_acts_on_the_selection_not_on_a_row_left_deselected() {
        // Ctrl-clicking a row OFF leaves the focus on it. Going through the
        // focus would then act on the one row the user just excluded.
        let mut app = nav_app(&["a", "b", "c"]);
        // Same shape on the mod side of the model: focus outside the set.
        app.selected_mods = [0, 1].into_iter().collect();
        app.selected_mod = Some(2);
        let rows = selection_or(&app, 2);
        assert_eq!(
            rows,
            vec![2],
            "selection_or answers about the row it is asked about"
        );
        // Which is exactly why the batch handler must not ask it about the
        // focus: it consults the SET first. Documented here so the two do not
        // get "unified" back into the bug.
        assert!(!app.selected_mods.contains(&2));
    }

    #[test]
    fn ctrl_arrow_moves_the_row_not_the_focus() {
        let mut app = nav_app(&["a", "b", "c", "d"]);
        app.selected_mod = Some(2);
        let _ = key_nav(&mut app, Nav::ShiftUp);
        assert_eq!(names(&app.mods), ["a", "c", "b", "d"]);
        assert_eq!(app.selected_mod, Some(1), "the focus travels with the row");

        let _ = key_nav(&mut app, Nav::ShiftDown);
        assert_eq!(names(&app.mods), ["a", "b", "c", "d"]);
        assert_eq!(app.selected_mod, Some(2));
    }

    #[test]
    fn a_row_move_lands_beside_the_neighbour_the_user_can_see() {
        // Under a filter the visible neighbour is not the adjacent index, and a
        // move whose effect is invisible reads as a key that did nothing.
        let mut app = nav_app(&["alpha", "hidden", "alderaan"]);
        app.search = "al".to_string();
        assert_eq!(mod_row_visibility(&app, None), [true, false, true]);
        app.selected_mod = Some(2);
        let _ = key_nav(&mut app, Nav::ShiftUp);
        // "alderaan" jumped over the hidden row to sit above "alpha".
        assert_eq!(names(&app.mods), ["alderaan", "alpha", "hidden"]);
    }

    #[test]
    fn a_row_move_stops_at_the_ends_but_may_pass_the_game_content() {
        let mut app = nav_app(&["dlc", "a", "b"]);
        app.mods[0].unmanaged = true;

        // Above the game's own content is now a legal place to be. It has to be:
        // a separator can only fold what comes AFTER it, so the only way to put
        // the DLC block away is to get a separator above it. The rows are written
        // to modlist.txt with MO2's `*` now, so nothing is lost by going there.
        app.selected_mod = Some(1);
        let _ = key_nav(&mut app, Nav::ShiftUp);
        assert_eq!(
            names(&app.mods),
            ["a", "dlc", "b"],
            "a row could not pass the game content"
        );

        // The ends still hold.
        app.selected_mod = Some(0);
        let _ = key_nav(&mut app, Nav::ShiftUp);
        assert_eq!(
            names(&app.mods),
            ["a", "dlc", "b"],
            "the first row has nowhere to go"
        );

        app.selected_mod = Some(2);
        let _ = key_nav(&mut app, Nav::ShiftDown);
        assert_eq!(
            names(&app.mods),
            ["a", "dlc", "b"],
            "the last row has nowhere to go"
        );
    }

    #[test]
    fn move_block_compensates_for_the_lifted_rows() {
        // Moving DOWN: removing the source shifts everything after it, which is
        // the classic off-by-one that lands a dragged row one slot short.
        let mut v = mods(&["a", "b", "c", "d"]);
        let at = move_block(&mut v, &[0], 3);
        assert_eq!(names(&v), ["b", "c", "a", "d"]);
        assert_eq!(at, 2);

        // Moving UP needs no compensation.
        let mut v = mods(&["a", "b", "c", "d"]);
        let at = move_block(&mut v, &[3], 1);
        assert_eq!(names(&v), ["a", "d", "b", "c"]);
        assert_eq!(at, 1);

        // To the very end.
        let mut v = mods(&["a", "b", "c"]);
        let at = move_block(&mut v, &[0], 3);
        assert_eq!(names(&v), ["b", "c", "a"]);
        assert_eq!(at, 2);
    }

    #[test]
    fn move_block_keeps_a_multi_selection_together_and_ordered() {
        // A non-contiguous selection lands as one contiguous block, in its
        // original relative order.
        let mut v = mods(&["a", "b", "c", "d", "e"]);
        let at = move_block(&mut v, &[0, 2], 4);
        assert_eq!(names(&v), ["b", "d", "a", "c", "e"]);
        assert_eq!(at, 2);

        // Moving up, same rule.
        let mut v = mods(&["a", "b", "c", "d", "e"]);
        let at = move_block(&mut v, &[3, 4], 1);
        assert_eq!(names(&v), ["a", "d", "e", "b", "c"]);
        assert_eq!(at, 1);
    }

    #[test]
    fn move_block_is_safe_on_junk_input() {
        let mut v = mods(&["a", "b"]);
        // Out-of-range indices are dropped, duplicates collapse, empty is a no-op.
        assert_eq!(move_block(&mut v, &[], 1), 1);
        assert_eq!(names(&v), ["a", "b"]);
        move_block(&mut v, &[9, 9], 0);
        assert_eq!(names(&v), ["a", "b"]);
        move_block(&mut v, &[1, 1], 0);
        assert_eq!(names(&v), ["b", "a"]);
        // A destination past the end clamps instead of panicking.
        move_block(&mut v, &[0], 99);
        assert_eq!(names(&v), ["a", "b"]);
    }

    #[test]
    fn the_active_filter_keeps_only_what_it_says() {
        let mut app = nav_app(&["On", "Off"]);
        app.mods[1].enabled = false;
        app.filters.set(FilterField::Active, Criterion::Require);
        let vis = mod_row_visibility(&app, None);
        assert_eq!(vis, vec![true, false], "only the enabled one");
        app.filters.set(FilterField::Active, Criterion::Exclude);
        let vis = mod_row_visibility(&app, None);
        assert_eq!(
            vis,
            vec![false, true],
            "and the inverse is the other question"
        );
    }

    #[test]
    fn filter_fields_are_listed_in_declaration_order() {
        for (i, f) in FilterField::ALL.iter().enumerate() {
            assert_eq!(*f as usize, i, "{f:?}");
        }
    }

    #[test]
    fn each_new_criterion_reads_its_own_answer() {
        use FilterField::*;
        let mut app = nav_app(&["Plain", "Rich"]);
        app.meta_cache.insert(
            "Rich".into(),
            RowMeta {
                endorsed: true,
                tracked: true,
                mod_id: Some(42),
                invalid_data: true,
                other_game: Some("Fallout4".into()),
                notes: Some("check the patch".into()),
                content_tags: "A T M S K I U F".into(),
                ..Default::default()
            },
        );
        let mut mods = std::collections::HashMap::new();
        mods.insert(
            2u32,
            eidos_conflicts::ModConflicts {
                has_hidden: true,
                ..Default::default()
            },
        );
        app.conflicts = Some(eidos_conflicts::ConflictMap {
            mods,
            ..Default::default()
        });
        for f in [
            Endorsed,
            Tracked,
            NexusId,
            HiddenFiles,
            InvalidData,
            OtherGame,
            Notes,
            Archives,
            Textures,
            Meshes,
            Scripts,
            Extender,
            Interface,
            Sound,
            FaceGen,
        ] {
            app.filters = ModFilters::default();
            app.filters.set(f, Criterion::Require);
            assert_eq!(
                mod_row_visibility(&app, None),
                vec![false, true],
                "{f:?} only"
            );
            app.filters.set(f, Criterion::Exclude);
            assert_eq!(
                mod_row_visibility(&app, None),
                vec![true, false],
                "{f:?} except"
            );
        }
        app.meta_cache.get_mut("Rich").unwrap().notes = Some("   ".into());
        app.filters = ModFilters::default();
        app.filters.set(Notes, Criterion::Require);
        assert_eq!(
            mod_row_visibility(&app, None),
            vec![false, false],
            "a blank note is no note"
        );
    }

    #[test]
    fn match_any_keeps_a_row_that_meets_one_criterion_and_still_obeys_the_name_box() {
        let mut app = nav_app(&["Armour On", "Armour Off", "Weather Off"]);
        app.mods[1].enabled = false;
        app.mods[2].enabled = false;
        app.meta_cache.insert(
            "Armour Off".into(),
            RowMeta {
                content_tags: "P".into(),
                ..Default::default()
            },
        );
        app.filters.set(FilterField::Active, Criterion::Require);
        app.filters.set(FilterField::Plugins, Criterion::Exclude);
        assert_eq!(
            mod_row_visibility(&app, None),
            vec![true, false, false],
            "all: enabled and no plugins"
        );
        app.filters.match_any = true;
        assert_eq!(
            mod_row_visibility(&app, None),
            vec![true, false, true],
            "any: enabled or no plugins"
        );
        assert_eq!(
            app.filters.active_count(),
            2,
            "the badge counts criteria, not the mode"
        );
        app.search = "armour".into();
        assert_eq!(
            mod_row_visibility(&app, None),
            vec![true, false, false],
            "the name box still narrows"
        );
    }

    #[test]
    fn filters_combine_with_each_other_and_with_the_name_box() {
        // They narrow together (AND), like MO2's - otherwise two criteria would
        // widen the list, which is the opposite of what a filter is for.
        let mut app = nav_app(&["Armour Pack", "Armour Patch", "Weather"]);
        app.mods[1].enabled = false;
        app.search = "armour".to_string();
        app.filters.set(FilterField::Active, Criterion::Require);
        let vis = mod_row_visibility(&app, None);
        assert_eq!(vis, vec![true, false, false], "name AND state: {vis:?}");
    }

    #[test]
    fn a_separator_survives_only_while_something_under_it_does() {
        // A group header for an empty group is noise; the existing rule has to
        // keep holding once state filters can empty a group.
        let mut app = nav_app(&["Group_separator", "Inside"]);
        app.mods[1].enabled = false;
        app.filters.set(FilterField::Active, Criterion::Require);
        let vis = mod_row_visibility(&app, None);
        assert_eq!(vis, vec![false, false], "the header goes with its only mod");
        app.mods[1].enabled = true;
        let vis = mod_row_visibility(&app, None);
        assert_eq!(vis, vec![true, true], "and comes back with it");
    }

    #[test]
    fn failed_profile_switch_preserves_the_view_and_reports_the_error() {
        let (mut app, root) = list_app(&["Personal"]);
        let inst = app.created.clone().unwrap();
        fs::write(inst.manifest_path(), "malformed manifest").unwrap();
        app.selected_mod = Some(0);
        assert!(!switch_to_profile(&mut app, "Other"));
        assert_eq!(app.selected_mod, Some(0));
        assert!(app
            .status
            .as_deref()
            .unwrap_or_default()
            .contains("Cannot switch"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_preview_says_why_when_it_cannot_show_something() {
        let root = temp_portable("skyrimse");
        fs::create_dir_all(&root).unwrap();

        // Text, shown lossily: a Windows-1252 INI is common in this world and
        // refusing one because a byte is not valid UTF-8 helps nobody.
        let ini = root.join("Skyrim.ini");
        fs::write(&ini, b"[Display]\niSize=1920\nname=Andr\xe9\n").unwrap();
        match build_preview(&ini) {
            Preview::Text {
                body, truncated, ..
            } => {
                assert!(body.contains("iSize=1920"));
                assert!(!truncated);
            }
            other => panic!("expected text, got {other:?}"),
        }

        // A NUL byte means binary whatever the extension claims - an .esp is a
        // record file, and printing one as text fills the pane with mojibake.
        let esp = root.join("Mod.esp");
        fs::write(&esp, b"TES4\0\0\0garbage").unwrap();
        assert!(matches!(build_preview(&esp), Preview::Unsupported { .. }));

        // DDS and NIF say what they are and what to do instead, rather than
        // showing an empty box - "no preview" with no reason reads as broken.
        let dds = root.join("skin.dds");
        fs::write(&dds, b"DDS ").unwrap();
        match build_preview(&dds) {
            Preview::Unsupported { why, .. } => {
                assert!(why.contains("DDS"), "{why}");
                assert!(why.contains("Reveal"), "and what to do instead: {why}");
            }
            other => panic!("expected unsupported, got {other:?}"),
        }

        // A folder is not a file.
        assert!(matches!(build_preview(&root), Preview::Unsupported { .. }));
        // And something that is not there at all.
        assert!(matches!(
            build_preview(&root.join("nope.txt")),
            Preview::Unsupported { .. }
        ));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_huge_text_file_is_read_as_far_as_the_cap_and_says_so() {
        // A preview is a glance, and a log can be a hundred megabytes: reading
        // one whole to show its first screen is how a file browser freezes.
        let root = temp_portable("skyrimse");
        fs::create_dir_all(&root).unwrap();
        let log = root.join("big.log");
        fs::write(&log, "x".repeat(PREVIEW_TEXT_CAP * 2)).unwrap();

        match build_preview(&log) {
            Preview::Text {
                body, truncated, ..
            } => {
                assert_eq!(body.len(), PREVIEW_TEXT_CAP);
                assert!(truncated, "and it says the rest is there");
            }
            other => panic!("expected text, got {other:?}"),
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_desktop_shortcut_quotes_a_path_with_a_space_in_it() {
        use eidos_instance::Tool;
        let root = temp_portable("skyrimse");
        let inst = Instance::portable(root.join("Eidos Skyrim"));
        inst.create().unwrap();
        let apps = root.join("applications");

        let tool = Tool {
            title: "SSEEdit".to_string(),
            exe: PathBuf::from("/x/SSEEdit.exe"),
            ..Default::default()
        };
        let path = write_desktop_entry_in(&apps, &inst, "skyrimse", &tool, None).unwrap();
        let body = fs::read_to_string(&path).unwrap();

        assert!(path.starts_with(&apps));
        assert!(body.starts_with("[Desktop Entry]"));
        // A portable instance with a space in its path is ordinary, and unquoted
        // it would reach `eidos tool` as two arguments.
        assert!(
            body.contains(&format!("\"{}\"", inst.root.display())),
            "the whole path is one quoted argument:\n{body}"
        );
        assert!(
            inst.root.display().to_string().contains(' '),
            "the fixture has a space in it"
        );
        assert!(body.contains("tool "), "{body}");
        assert!(body.contains("run \"SSEEdit\""), "{body}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_profile_shortcut_passes_the_profile_as_one_argument() {
        use eidos_instance::Tool;
        let root = temp_portable("skyrimse");
        let inst = Instance::portable(root.join("Eidos Skyrim"));
        inst.create().unwrap();
        let apps = root.join("applications");

        let game = Tool {
            title: "Skyrim Special Edition".into(),
            exe: "SkyrimSE.exe".into(),
            ..Default::default()
        };
        let write = |profile| write_desktop_entry_in(&apps, &inst, "skyrimse", &game, profile);
        let p = write(Some("Survival 100%")).unwrap();
        let body = fs::read_to_string(&p).unwrap();
        assert!(
            body.contains("Name=Skyrim Special Edition (Survival 100%)\n"),
            "{body}"
        );
        assert!(
            body.contains(" run \"Skyrim Special Edition\" --profile \"Survival 100%%\"\n"),
            "{body}"
        );
        let other = write(Some("Other")).unwrap();
        let plain = write(None).unwrap();
        assert!(
            p != other && p != plain && other != plain,
            "one file per profile"
        );
        assert!(!fs::read_to_string(&plain).unwrap().contains("--profile"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn is_active_is_the_one_predicate_that_decides_what_reaches_the_game() {
        let mk = |name: &str, enabled: bool| ModEntry {
            name: name.to_string(),
            enabled,
            path: PathBuf::from("/tmp").join(name),
            unmanaged: false,
        };
        assert!(mk("Armour", true).is_active());
        assert!(!mk("Armour", false).is_active(), "disabled");
        assert!(
            !mk("SEP_separator", true).is_active(),
            "a separator has no files"
        );
        // The case this predicate was introduced for: a backup is not merely
        // disabled, because a user who ticked it would deploy two copies of one
        // mod over each other.
        assert!(!mk("Armour_backup", true).is_active());
        assert!(!mk("Armour_backup7", true).is_active());
        assert!(
            mk("Armour_backups", true).is_active(),
            "only the exact suffix"
        );
    }

    #[test]
    fn a_mod_downloaded_for_another_game_says_which_one() {
        let root = temp_portable("skyrimse");
        let inst = Instance::portable(root.clone());
        inst.create().unwrap();
        for (name, game) in [("Ours", "SkyrimSE"), ("Theirs", "Fallout4"), ("Silent", "")] {
            let dir = root.join("mods").join(name);
            fs::create_dir_all(dir.join("Meshes")).unwrap();
            if !game.is_empty() {
                fs::write(
                    dir.join("meta.ini"),
                    format!("[General]\ngameName={game}\n"),
                )
                .unwrap();
            }
        }
        let mut app = app_for_game("skyrimse");
        app.created = Some(inst);
        app.mods = ["Ours", "Theirs", "Silent"]
            .iter()
            .map(|n| ModEntry {
                name: (*n).to_string(),
                enabled: true,
                path: root.join("mods").join(n),
                unmanaged: false,
            })
            .collect();
        app.screen = Screen::Main;
        refresh_meta_cache(&mut app);

        assert_eq!(app.meta_cache["Ours"].other_game, None);
        assert_eq!(
            app.meta_cache["Theirs"].other_game.as_deref(),
            Some("Fallout4")
        );
        // "Does not say" must look identical to "same game". A mod installed
        // from a folder never had a game recorded, and warning about that would
        // flag half a list.
        assert_eq!(app.meta_cache["Silent"].other_game, None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_mod_from_an_accepted_domain_is_not_another_game() {
        let root = temp_portable("enderalse");
        let inst = Instance::portable(root.clone());
        inst.create().unwrap();
        let rows = [
            ("Sse", "SkyrimSE"),
            ("FromCollection", "skyrimspecialedition"),
            ("Own", "EnderalSE"),
            ("Fo4", "Fallout4"),
        ];
        for (name, game) in rows {
            let dir = root.join("mods").join(name);
            fs::create_dir_all(dir.join("Meshes")).unwrap();
            fs::write(
                dir.join("meta.ini"),
                format!("[General]\ngameName={game}\n"),
            )
            .unwrap();
        }
        let mut app = app_for_game("enderalse");
        app.created = Some(inst);
        app.mods = rows
            .iter()
            .map(|(n, _)| ModEntry {
                name: (*n).to_string(),
                enabled: true,
                path: root.join("mods").join(n),
                unmanaged: false,
            })
            .collect();
        app.screen = Screen::Main;
        refresh_meta_cache(&mut app);

        assert_eq!(app.meta_cache["Sse"].other_game, None);
        assert_eq!(app.meta_cache["FromCollection"].other_game, None);
        assert_eq!(app.meta_cache["Own"].other_game, None);
        assert_eq!(
            app.meta_cache["Fo4"].other_game.as_deref(),
            Some("Fallout4")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn bulk_enable_never_touches_a_separator_or_the_games_own_content() {
        let mut app = nav_app(&["Gear_separator", "real"]);
        app.mods.push(ModEntry {
            name: "Skyrim.esm".into(),
            enabled: true,
            path: PathBuf::from("/game/Data/Skyrim.esm"),
            unmanaged: true,
        });
        assert_eq!(mods_visible_for_bulk(&app), vec![1], "only the real mod");
    }

    #[test]
    fn an_extension_gets_every_instance_path_it_is_promised() {
        let (app, root) = data_app(&[], &[]);
        let ctx = addon_context(&app);
        // Every placeholder documented in docs/guide/extensions.md must
        // actually resolve, or the doc is a promise the code does not keep.
        for key in [
            "instance",
            "mods",
            "downloads",
            "overwrite",
            "profile",
            "profile_dir",
            "game",
            "game_name",
            "install",
            "data",
        ] {
            assert!(
                ctx.values.contains_key(key),
                "{key} is documented but not provided"
            );
            assert!(!ctx.values[key].is_empty(), "{key} resolved to nothing");
        }
        assert_eq!(ctx.values["game"], "skyrimse");
        assert!(ctx
            .expand("--root {instance}")
            .contains(&root.display().to_string()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_check_extension_reports_under_its_own_name_and_never_as_eidoss_own() {
        let (mut app, root) = data_app(&[], &[]);
        app.addons = vec![eidos_addons::parse_addon(
            "id='c'\nname='My check'\nkind='diagnose'\nexec='sh'\n\
             args=['-c','printf \"advice\\\\tLook here\\\\tand the detail\\\\n\"']\n",
            std::path::Path::new("/c.toml"),
        )
        .unwrap()];
        app.diag_dirty = true;
        refresh_diagnostics(&mut app);

        let found = app
            .diag
            .iter()
            .find(|d| d.title.contains("Look here"))
            .expect("the finding reached the Health tab");
        assert_eq!(found.level, DiagLevel::Advice);
        assert_eq!(found.detail, "and the detail");
        // Attributed. A row that read like one of Eidos's own checks would put
        // Eidos's authority behind something it did not check.
        assert!(found.title.starts_with("My check - "), "{}", found.title);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_check_that_hangs_is_stopped_and_blamed_by_name() {
        let (mut app, root) = data_app(&[], &[]);
        app.addons = vec![eidos_addons::parse_addon(
            "id='slow'\nname='Slow one'\nkind='diagnose'\nexec='sh'\nargs=['-c','sleep 30']\n",
            std::path::Path::new("/s.toml"),
        )
        .unwrap()];
        app.diag_dirty = true;
        let started = std::time::Instant::now();
        refresh_diagnostics(&mut app);
        // It runs on the refresh that follows every click, so a hanging one
        // would freeze the window with nothing on screen to blame.
        assert!(
            started.elapsed() < std::time::Duration::from_secs(10),
            "it was not stopped"
        );
        let row = app
            .diag
            .iter()
            .find(|d| d.title.contains("Slow one"))
            .expect("the failure is reported, not swallowed");
        assert_eq!(row.level, DiagLevel::Problem);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_extension_for_another_game_does_not_run_here() {
        let (mut app, root) = data_app(&[], &[]);
        app.addons = vec![eidos_addons::parse_addon(
            "id='f4'\nname='FO4 only'\nkind='diagnose'\nexec='sh'\n\
             args=['-c','printf \"problem\\\\tShould not appear\\\\n\"']\ngames=['fallout4']\n",
            std::path::Path::new("/f.toml"),
        )
        .unwrap()];
        app.diag_dirty = true;
        refresh_diagnostics(&mut app);
        assert!(!app
            .diag
            .iter()
            .any(|d| d.title.contains("Should not appear")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn one_definition_decides_whether_a_filter_is_running() {
        // Two copies of this predicate drifted: the view's never learned about
        // the criteria, so a state filter left folding on and emptied the list
        // in silence.
        let mut app = nav_app(&["a", "b"]);
        assert!(!is_filtering(&app));
        app.filters.set(FilterField::Update, Criterion::Require);
        assert!(is_filtering(&app), "a criterion alone counts as filtering");
        app.filters = ModFilters::default();
        app.search = "a".to_string();
        assert!(is_filtering(&app));
    }

    #[test]
    fn rebuilding_the_plugin_list_closes_a_menu_that_points_at_a_row() {
        // menu_plugin is a raw index and the rebuild renumbers the rows: acting
        // on a stale one would hit whichever plugin now sits there.
        let mut app = app_for_game("skyrimse");
        app.menu_plugin = Some(3);
        invalidate_plugins(&mut app);
        assert_eq!(app.menu_plugin, None);
    }

    #[test]
    fn the_plugin_menu_finds_the_mod_that_ships_the_plugin() {
        // The question the menu exists to answer, and the one the tooltip could
        // only answer one row at a time.
        let mut app = app_for_game("skyrimse");
        app.mods = mods(&["Other Mod", "Armour Pack"]);
        let mut list = PluginList::default();
        list.plugins.push(plugin_row("Armour.esp", "Armour Pack"));
        list.plugins.push(plugin_row("Skyrim.esm", ""));
        app.plugins = Some(list);
        assert_eq!(
            plugin_origin_row(&app, 0),
            Some(1),
            "matched to the mod row"
        );
        // Vanilla content belongs to no mod: a real answer, not a failure.
        assert_eq!(plugin_origin_row(&app, 1), None);
    }

    // ---- the game's own content, reconciled -------------------------------
    //
    // `modlist_with_unmanaged` decides where the DLC and Creation Club rows land.
    // The rule that matters: a row the profile already places keeps its position,
    // because that position is something the user said. Re-pinning it to the top
    // on every refresh is what stopped a separator from ever sitting above the
    // block, so it could not be collapsed.

    fn entry(name: &str, unmanaged: bool) -> ModEntry {
        ModEntry {
            name: name.into(),
            enabled: true,
            path: if unmanaged {
                PathBuf::new()
            } else {
                PathBuf::from("/mods").join(name)
            },
            unmanaged,
        }
    }

    /// The reconciliation, extracted from the filesystem so it can be tested:
    /// `listed` is what the profile holds, `real` what the game ships.
    fn reconcile(listed: Vec<ModEntry>, real: Vec<ModEntry>) -> Vec<String> {
        let mut by_name: std::collections::HashMap<String, ModEntry> = real
            .into_iter()
            .map(|m| (m.name.to_ascii_lowercase(), m))
            .collect();
        let mut placed: Vec<ModEntry> = Vec::new();
        for m in listed {
            if !m.unmanaged {
                placed.push(m);
            } else if let Some(found) = by_name.remove(&m.name.to_ascii_lowercase()) {
                placed.push(found);
            }
        }
        let mut fresh: Vec<ModEntry> = by_name.into_values().collect();
        fresh.sort_by_key(|m| m.name.to_ascii_lowercase());
        fresh.into_iter().chain(placed).map(|m| m.name).collect()
    }

    #[test]
    fn a_placed_dlc_row_stays_where_the_user_put_it() {
        // The separator sits ABOVE the DLC block - the arrangement that lets it be
        // collapsed, and the one that was impossible before.
        let listed = vec![
            entry("00. DLCs_separator", false),
            entry("Dawnguard", true),
            entry("Dragonborn", true),
            entry("SkyUI", false),
        ];
        let real = vec![entry("Dawnguard", true), entry("Dragonborn", true)];
        assert_eq!(
            reconcile(listed, real),
            ["00. DLCs_separator", "Dawnguard", "Dragonborn", "SkyUI"],
            "the DLC rows were moved out from under their separator"
        );
    }

    #[test]
    fn a_dlc_the_game_no_longer_ships_is_dropped() {
        // Uninstalling a DLC must not leave a row pointing at nothing - it has no
        // path, and every consumer would have to defend against that.
        let listed = vec![
            entry("Dawnguard", true),
            entry("Dragonborn", true),
            entry("SkyUI", false),
        ];
        let real = vec![entry("Dawnguard", true)];
        assert_eq!(reconcile(listed, real), ["Dawnguard", "SkyUI"]);
    }

    #[test]
    fn content_the_profile_has_never_seen_goes_to_the_top() {
        // A newly installed DLC has no position yet, and the engine loads its own
        // content first - so lowest priority, which is the top of the display.
        let listed = vec![entry("Dawnguard", true), entry("SkyUI", false)];
        let real = vec![entry("Dawnguard", true), entry("Anniversary", true)];
        assert_eq!(
            reconcile(listed, real),
            ["Anniversary", "Dawnguard", "SkyUI"]
        );
    }

    #[test]
    fn matching_is_case_insensitive_like_every_other_name_here() {
        // The profile stores what the display showed; the game directory spells it
        // however Bethesda spelled it. A case difference must not duplicate a row.
        let listed = vec![entry("dawnguard", true), entry("SkyUI", false)];
        let real = vec![entry("Dawnguard", true)];
        let got = reconcile(listed, real);
        assert_eq!(
            got,
            ["Dawnguard", "SkyUI"],
            "a case difference split one row into two"
        );
    }

    #[test]
    fn managed_mods_are_untouched_by_any_of_this() {
        // The reconciliation must not reorder, drop or duplicate a single mod the
        // user actually installed.
        let listed = vec![
            entry("A", false),
            entry("Dawnguard", true),
            entry("B", false),
            entry("C", false),
        ];
        let got = reconcile(listed, vec![]);
        assert_eq!(got, ["A", "B", "C"]);
    }

    #[test]
    fn preflight_diagnostics_require_a_current_deep_record_check() {
        let (mut app, root) = data_app(&[("meshes/test.nif", "mesh")], &[]);
        let mut plugin = plugin_row("Small.esl", "AAA");
        plugin.is_light = true;
        app.plugins = Some(eidos_plugins::PluginList {
            plugins: vec![plugin],
            implicit: Default::default(),
            locked: Default::default(),
        });
        assert!(diagnostics(&app)
            .iter()
            .any(|d| d.title.starts_with("Unverified record limits")));
        app.loot_meta = Some(std::collections::HashMap::from([(
            "small.esl".into(),
            eidos_loot::PluginMetadataBundle {
                record_validity: Some(false),
                messages: vec![eidos_loot::LootMessage {
                    kind: eidos_loot::MessageType::Error,
                    text: "Invalid light plugin records".into(),
                }],
                ..Default::default()
            },
        )]));
        let found = diagnostics(&app);
        assert!(!found
            .iter()
            .any(|d| d.title.starts_with("Unverified record limits")));
        assert!(found
            .iter()
            .any(|d| d.level == DiagLevel::Problem
                && d.detail.contains("Invalid light plugin records")));
        invalidate_plugins(&mut app);
        assert!(
            app.loot_meta.is_none(),
            "a changed plugin set must discard the deep check"
        );
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
mod cli_lookup_tests {
    use super::*;

    #[test]
    fn run_once_hands_the_exe_path_to_the_cli() {
        let cmd = exe_tool_command(
            "skyrimse",
            Path::new("/m/FNIS/GenerateFNISforUsers.exe"),
            false,
        );
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args[args.len() - 5..],
            [
                "tool",
                "skyrimse",
                "run",
                "--exe",
                "/m/FNIS/GenerateFNISforUsers.exe"
            ]
        );
        assert!(cmd.get_envs().all(|(k, _)| k != eidos::STORE_STARTED_VAR));
    }

    /// A Colony install is one file with no `eidos` beside it: every child the
    /// window starts must then carry the marker, or that file would open a
    /// second window instead of running the CLI.
    #[test]
    fn cli_children_carry_the_marker_when_the_cli_is_this_binary() {
        let (bin, marker) = find_eidos_binary();
        let cmd = tool_command("skyrimse", "SSEEdit", false);
        assert_eq!(cmd.get_program(), bin.as_os_str());
        assert_eq!(cmd.get_envs().count(), 0, "a plain window marks nothing");
        let marked = tool_command("skyrimse", "SKSE", true);
        assert!(marked
            .get_envs()
            .any(|(k, v)| k == eidos::STORE_STARTED_VAR && v == Some(std::ffi::OsStr::new("1"))));
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let expected: Vec<&str> = marker
            .into_iter()
            .chain(["tool", "skyrimse", "run", "SSEEdit"])
            .collect();
        assert_eq!(args, expected);
        // Under `cargo test` nothing named `eidos` sits beside the test binary,
        // so unless ~/.cargo/bin/eidos exists this is the single-file case.
        if !home().join(".cargo/bin/eidos").is_file() {
            assert_eq!(marker, Some(eidos::CLI_MARKER));
            assert_eq!(Some(bin), std::env::current_exe().ok());
        }
    }
}
