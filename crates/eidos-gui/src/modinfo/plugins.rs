//! The Plugins tab: building the list, LOOT data, writing the load order and
//! the panel.

use super::*;

/// Compute the ESP/ESM load order for the Plugins tab: discover from the selected
/// game's Data plus the enabled mods, preserve any existing prefix order, and
/// validate. `None` if there is no game with a plugin system.
pub(crate) fn compute_plugins(app: &App) -> Option<PluginList> {
    let game = selected_game(app)?;
    let spec = game.plugin_spec()?;
    let data = game_files(app).map_or_else(|| game.data_path.clone(), |f| f.data);
    let mut sources: Vec<(String, PathBuf)> = vec![(String::new(), data)];
    // app.mods is MO2 display order (lowest priority first) = the ascending order
    // plugin discovery wants, so feed it through as-is. Unmanaged rows (DLC and
    // Creation Club) are not layers: their `path` is one `.esm` FILE inside Data,
    // which is already the first source, and the mount drops them the same way.
    let enabled = app
        .mods
        .iter()
        .filter(|m| m.is_active() && !m.is_unmanaged());
    sources.extend(enabled.map(|m| (m.name.clone(), m.path.clone())));
    // The Overwrite layer is a plugin source too (a cleaned/generated .esp lands
    // there) - the launch path includes it, so the GUI must agree.
    if let Some(inst) = app.created.as_ref() {
        sources.push(("overwrite".to_string(), inst.overwrite_dir()));
    }

    let mut list = PluginList::discover(&sources, &spec);
    if let Some(inst) = app.created.as_ref() {
        // Plugins only live at the root, so ONE merged root listing answers for
        // all of them. This runs on every mod toggle (via `diagnostics`), and it
        // is the launch path's own helper, so the tab and the game cannot
        // disagree about which plugin is visible.
        let root = eidos_instance::root_listing(
            sources
                .iter()
                .rev()
                .skip(1)
                .map(|(_, path)| path.clone())
                .collect(),
            inst.overwrite_dir(),
        );
        list.plugins.retain(|plugin| {
            root.get(&plugin.name.to_ascii_lowercase())
                .is_some_and(|path| path.is_file())
        });
        if spec.loads_plugin_inis() {
            for plugin in &mut list.plugins {
                let key = std::path::Path::new(&plugin.name)
                    .with_extension("ini")
                    .to_string_lossy()
                    .to_ascii_lowercase();
                plugin.ini = root.get(&key).filter(|path| path.is_file()).cloned();
            }
        }
    }

    // Recorded BEFORE the state is read, for the same reason as `reload_mods`:
    // a write in between may refuse the next edit, never let a stale list over.
    if let Some(inst) = app.created.as_ref() {
        app.plugins_seen
            .set(Some(plugin_state_fingerprint(&inst.active(), &spec)));
    }
    // The load order is per-profile: read the active profile's own copy once it
    // has one, and otherwise the prefix's (which the profile adopts on first
    // launch). Same primitive as the launch path, so for PlainList games this also
    // keeps "in loadorder.txt but not plugins.txt" DISABLED instead of silently
    // re-enabling plugins the user turned off.
    let profile_state = app
        .created
        .as_ref()
        .map(|i| i.active())
        .filter(|p| p.has_plugin_state())
        .map(|p| p.plugins_state_dir());
    match profile_state {
        Some(dir) => list.apply_prefix_state(&dir, &spec),
        None => {
            if let Some(dir) = game.plugin_state_dir() {
                list.apply_prefix_state(&dir, &spec);
            }
        }
    }
    // The pins are the user's, so they load from the profile and outlive any
    // rediscovery of the plugins themselves.
    if let Some(inst) = app.created.as_ref() {
        list.locked = inst.active().read_locked_order();
    }
    list.refresh(&spec);
    app.history
        .borrow_mut()
        .seen_plugins(crate::history::plugins_state(&list));
    Some(list)
}

/// Persist the plugin load order: into the active profile's plugins dir (the
/// single source of truth, bind-mounted over the prefix at launch) AND a shadow
/// copy into the prefix for external tools reading it outside Eidos.
/// The trees LOOT must look at besides the game's own `Data`, highest priority
/// first with Overwrite ahead of all - the union's own precedence.
///
/// Two filters, both of which cost a sort when they are missing:
///
/// UNMANAGED rows are the game's DLC and Creation Club content. `app.mods`
/// carries them so the list can show them, but their `path` is a single `.esm`
/// FILE inside the game's Data directory, not a directory. Offered to libloot as
/// data paths, eighty files it is asked to scan as folders, every sort died with
/// "libloot: an I/O error occurred" and no hint as to which path was at fault.
/// They also need no offering: they are already in the Data dir LOOT reads.
///
/// And anything no longer on disk - a mod folder deleted since the list was
/// read - for the same reason: libloot reports the failure without naming it, so
/// one stale row would take the whole sort down.
pub(crate) fn loot_data_paths(app: &App) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(inst) = app.created.as_ref() {
        dirs.push(inst.overwrite_dir());
    }
    dirs.extend(
        app.mods
            .iter()
            .rev()
            .filter(|m| m.is_active() && !m.is_unmanaged())
            .map(|m| m.path.clone()),
    );
    dirs.retain(|p| p.is_dir());
    dirs
}

/// Why a plugin will not move, in the terms a modder already thinks in.
///
/// A plugin must load after every one of its masters and before anything that
/// declares IT as a master, so a plugin caught between the two has exactly one
/// legal slot. Naming both sides is the difference between "the drag is broken"
/// and "of course, EX2 needs EX1".
pub(crate) fn pinned_by(range: &MovableRange) -> String {
    match (&range.after, &range.before) {
        (Some(a), Some(b)) => tf("plugin_held_between", &[("after", &a), ("before", &b)]),
        (Some(a), None) => tf("plugin_held_after", &[("after", &a)]),
        (None, Some(b)) => tf("plugin_held_before", &[("before", &b)]),
        (None, None) => t("plugin_held_engine").to_string(),
    }
}

/// Persist the load order after a user-driven change, and say so if disk refused.
///
/// A refused write means the in-memory order never landed. Keeping it would let a
/// LATER successful write commit this stale list over whatever a running session
/// wrote meanwhile, so the list is re-read instead: disk is the truth.
pub(crate) fn commit_plugin_order(app: &mut App, spec: &GameSpec) {
    plugin_state_changed(app);
    let written = app
        .plugins
        .as_ref()
        .map(|list| write_plugin_state(app, list, spec))
        .transpose();
    if let Err(e) = written {
        app.status = Some(tf("status_load_order_write_failed", &[("error", &e)]));
        app.plugins = compute_plugins(app);
    }
}

/// A hash of the profile's own plugin state - the files `compute_plugins` reads
/// and `write_plugin_state` rewrites. Not the prefix shadow: other tools write
/// that, and it is never read while the profile owns a state.
fn plugin_state_fingerprint(prof: &eidos_instance::Profile, spec: &GameSpec) -> u64 {
    let dir = prof.plugins_state_dir();
    let read = |path: Option<PathBuf>| path.and_then(|p| std::fs::read(p).ok());
    content_hash(&[
        read(eidos_plugins::newest_variant(&dir, spec.active_file())),
        read(eidos_plugins::newest_variant(&dir, "loadorder.txt")),
        read(Some(prof.locked_order_path())),
    ])
}

pub(crate) fn write_plugin_state(
    app: &App,
    list: &PluginList,
    spec: &GameSpec,
) -> std::io::Result<()> {
    let selected_spec = selected_game(app).and_then(|game| game.plugin_spec());
    let spec = selected_spec.as_ref().unwrap_or(spec);
    // Cross-process lock: a running session owns these files (the plugins dir is
    // bind-mounted into it); a mid-game reorder must refuse, not corrupt.
    let _lock = app
        .created
        .as_ref()
        .map(|inst| inst.try_lock("the Eidos window"))
        .transpose()?;
    if let Some(inst) = app.created.as_ref() {
        let prof = inst.active();
        // `list` was read when the tab was opened, perhaps long ago. Since then
        // `eidos sort`, `eidos collection` or a session another window started
        // may have rewritten the profile's order, and writing `list` over it
        // would revert that silently - then snapshot the revert, so not even the
        // damage card could tell. Both callers re-read the list on Err. Checked
        // before the seed below, which would itself change the files.
        let unchanged = app
            .plugins_seen
            .get()
            .is_none_or(|seen| seen == plugin_state_fingerprint(&prof, spec));
        if !unchanged {
            app.history.borrow_mut().clear();
            return Err(std::io::Error::other(t("plugin_order_changed_elsewhere")));
        }
        // Adopt the game's state first, as launch and sort do, failing closed.
        // Writing into an unseeded profile built Morrowind.ini from nothing: a
        // `[Game Files]`-only stub that every later launch deployed in place of
        // the real INI, since the seed never replaces a file the profile owns.
        if let Some(dir) = selected_game(app).and_then(|g| g.plugin_state_dir()) {
            prof.seed_plugin_state(&dir, spec)?;
        }
        // A deliberate GUI edit is the user speaking: it must not trip the
        // "session damaged the active set" card, so the snapshot follows it -
        // EXCEPT while damage is currently flagged, where refreshing would
        // destroy the only copy that can still restore the pre-damage state.
        let damage_flagged = prof.plugin_loss_since_snapshot(spec).is_some();
        list.write_load_order(&prof.plugins_state_dir(), spec)?;
        prof.write_locked_order(&list.locked)?;
        if !damage_flagged {
            let _ = prof.snapshot_plugin_state();
        }
        app.plugins_seen
            .set(Some(plugin_state_fingerprint(&prof, spec)));
        app.history
            .borrow_mut()
            .saved_plugins(crate::history::plugins_state(list));
    }
    if spec.mechanism != eidos_plugins::LoadOrderMechanism::Timestamp {
        if let Some(dir) = selected_game(app).and_then(|g| g.plugin_state_dir()) {
            list.write_load_order(&dir, spec)?;
        }
    }
    Ok(())
}

/// "full 231/254, light 512/4096": one part per index space the game has.
pub(crate) fn slots_text(usage: &eidos_plugins::SlotUsage) -> String {
    let part = |key: &str, (n, cap): (u32, u32)| tf(key, &[("n", &n), ("cap", &cap)]);
    let mut parts = vec![part("plugins_slots_full", usage.full)];
    parts.extend(usage.light.map(|u| part("plugins_slots_light", u)));
    parts.extend(usage.medium.map(|u| part("plugins_slots_medium", u)));
    parts.join(", ")
}

pub(crate) fn plugins_panel<'a>(app: &App) -> Element<'a, Message> {
    let Some(list) = &app.plugins else {
        return Column::new()
            .spacing(4)
            .push(text(t("plugins_heading")).size(sz(13)))
            .push(text(t("plugins_open_instance")).size(sz(12)))
            .into();
    };

    let active = list.plugins.iter().filter(|p| p.enabled).count();
    let missing = list.missing_masters();

    // Top row: the plugin count plus a "Sort with LOOT" action (MO2's Sort button),
    // shown only for games LOOT can sort.
    let loot_ok = selected_game(app)
        .map(|g| eidos_loot::is_supported(g.def.id))
        .unwrap_or(false);
    let mut top = Row::new().spacing(8).align_y(iced::Alignment::Center).push(
        text(tf(
            "plugins_count",
            &[("n", &list.plugins.len()), ("active", &active)],
        ))
        .size(sz(12)),
    );
    if let Some(spec) = selected_game(app).and_then(|g| g.plugin_spec()) {
        let usage = list.slot_usage(&spec);
        let full = [Some(usage.full), usage.light, usage.medium]
            .into_iter()
            .flatten()
            .any(|(n, cap)| n >= cap);
        top = top.push(text(slots_text(&usage)).size(sz(12)).style(move |_| {
            iced::widget::text::Style {
                color: full.then(|| pal().warning),
            }
        }));
    }
    if loot_ok {
        // No `on_press` while a sort runs, nor while a run is tracked: the button
        // greys itself. That is the only sign of work a multi-second masterlist
        // download otherwise gives, and the only sign that a session still holds
        // the load-order files - the handler refused both cases already, but a
        // live-looking button that answers with a status line reads as broken.
        let busy = app.sorting || app.running.is_some();
        let label = if app.sorting {
            t("plugins_sorting")
        } else if app.running.is_some() {
            t("plugins_sort_running")
        } else {
            t("plugins_sort")
        };
        let mut b = button(text(label).size(sz(11)))
            .padding([3, 8])
            .style(button::secondary);
        if !busy {
            b = b.on_press(Message::SortPlugins);
        }
        top = top.push(b);
    }
    // Batch enable/disable, shown only once a selection exists so the toolbar
    // does not offer an action with no subject.
    let picked = if app.selected_plugins.len() > 1 {
        app.selected_plugins.len()
    } else {
        usize::from(app.selected_plugin.is_some())
    };
    if picked > 0 {
        top = top
            .push(text(tf("plugins_n_selected", &[("n", &picked)])).size(sz(11)))
            .push(
                button(text(t("mod_menu_enable")).size(sz(11)))
                    .padding([3, 8])
                    .on_press(Message::SetSelectedPluginsEnabled(true))
                    .style(button::secondary),
            )
            .push(
                button(text(t("mod_menu_disable")).size(sz(11)))
                    .padding([3, 8])
                    .on_press(Message::SetSelectedPluginsEnabled(false))
                    .style(button::secondary),
            );
    }
    let mut head = Column::new().spacing(2).push(top);
    // Shown in the notice slot below, between drags.
    let mut notices: Vec<String> = Vec::new();
    if !missing.is_empty() {
        notices.push(tf("plugins_missing_masters", &[("n", &missing.len())]));
    }

    // A pin the engine had to overrule. Silence here would leave the user
    // believing a slot is held when it is not, so it is said out loud.
    let violated = list.violated_locks();
    if !violated.is_empty() {
        let names: Vec<&str> = violated
            .iter()
            .map(|(n, _, _)| n.as_str())
            .take(3)
            .collect();
        let more = violated.len().saturating_sub(names.len());
        let tail = if more > 0 {
            format!(" {}", tf("plugins_and_more", &[("n", &more)]))
        } else {
            String::new()
        };
        notices.push(tf(
            "plugins_pins_violated",
            &[
                ("n", &violated.len()),
                ("names", &names.join(", ")),
                ("tail", &tail),
            ],
        ));
    }

    // The column set is constant per game, so the rows never shift.
    let show_ini = selected_game(app)
        .and_then(|g| GameSpec::for_id(g.def.id))
        .is_some_and(|s| s.loads_plugin_inis());
    let mut header = Row::new()
        .spacing(6)
        .push(
            text(t("plugins_col_index"))
                .size(sz(11))
                .width(Length::Fixed(scaled(52.0))),
        )
        .push(
            text(t("plugins_col_on"))
                .size(sz(11))
                .width(Length::Fixed(scaled(28.0))),
        )
        .push(
            text(t("plugins_col_plugin"))
                .size(sz(11))
                .width(Length::Fill),
        )
        .push(
            text(t("plugins_col_type"))
                .size(sz(11))
                .width(Length::Fixed(scaled(36.0))),
        );
    if show_ini {
        header = header.push(
            text(t("plugins_col_ini"))
                .size(sz(11))
                .width(Length::Fixed(scaled(28.0))),
        );
    }
    let header = header
        .push(text("LOOT").size(sz(11)).width(Length::Fixed(scaled(48.0))))
        .push(
            text(t("plugins_col_pin"))
                .size(sz(11))
                .width(Length::Fixed(scaled(26.0))),
        )
        .padding(scrollbar_gutter());

    // Base-game masters are implicit/always-on; show them as forced, not togglable.
    let spec = selected_game(app).and_then(|g| GameSpec::for_id(g.def.id));
    // Computed once for the whole list, not per row: the mod selection does not
    // change while the panel is being drawn, and lowercasing 215 folder names
    // per plugin would be work proportional to mods x plugins.
    let selected_origins = selected_mod_origins(app);
    let masters = selected_plugin_masters(app);
    // No spacing: the insertion strips are the spacing, exactly as in the mod
    // list, so the layout does not shift the instant a drag begins.
    let mut rows = Column::new().padding(scrollbar_gutter());
    // One entry per drawn row, feeding the strip over the scrollbar: a highlight
    // is useless if the plugin it marks is forty rows out of sight.
    let mut marks: Vec<Option<Color>> = Vec::new();
    let total = list.plugins.len();
    // Under a filter the gaps between drawn rows are not gaps of the load
    // order, so no strip is a target and no row aims: that would need every gap
    // remapped to the full list. `PluginDragStart` refuses to arm one as well.
    let filtering = !app.plugin_search.trim().is_empty();
    let drag = app.plugin_drag.as_ref().filter(|_| !filtering);
    // The line draws iff releasing here would move the block - the exact
    // refusal move_plugins_to applies: only a CONTIGUOUS block treats its own
    // interior gaps as "already here". A non-contiguous selection is compacted
    // by ANY drop, its own rows' gaps included, and hiding the line there let a
    // release commit a move no indicator ever announced. `aimed` keeps a plain
    // click from flashing a line at the grabbed row's own gap.
    let live_gap = drag
        .filter(|d| {
            let (lo, hi) = (
                d.block.first().copied().unwrap_or(d.from),
                d.block.last().copied().unwrap_or(d.from),
            );
            let contiguous = hi - lo + 1 == d.block.len();
            d.aimed && !(contiguous && d.gap >= lo && d.gap <= hi + 1)
        })
        .map(|d| d.gap);
    // A strip is a target only inside the range the engine allows this plugin,
    // so an illegal slot cannot be aimed at in the first place. That is strictly
    // better than MO2, which accepts the drop and clamps it afterwards
    // (pluginlist.cpp:1940-2016) - the user there has no way to know why the row
    // did not go where they put it.
    let legal = |gap: usize| {
        drag.is_some_and(|d| {
            gap >= d.range.lo && gap <= d.range.hi && !d.range.blocked.contains(&gap)
        })
    };
    // Said once, above the list, while the drag is live: the boundary is visible
    // as a place the line stops, and this explains what is stopping it.
    let notices = drag
        .map(|d| {
            if d.range.is_stuck(d.block.first().copied().unwrap_or(d.from)) {
                pinned_by(&d.range)
            } else {
                match (&d.range.after, &d.range.before) {
                    (Some(a), Some(b)) => {
                        tf("plugin_drag_between", &[("after", &a), ("before", &b)])
                    }
                    (Some(a), None) => tf("plugin_drag_after", &[("after", &a)]),
                    (None, Some(b)) => tf("plugin_drag_before", &[("before", &b)]),
                    (None, None) => t("plugin_drag_free").to_string(),
                }
            }
        })
        .map_or(notices, |h| vec![h]);
    // ALWAYS in the flow at a fixed two lines, like the mod list's legend: a
    // line that appeared on press moved every row under a still pointer, the
    // row that slid under it aimed the drag, and a plain click moved the plugin
    // (#120). The missing-master and broken-pin lines share it for the same
    // reason, since a checkbox or pin click makes them come and go. Two lines
    // let a hint naming two plugins wrap instead of losing the second name;
    // anything past them is clipped rather than allowed to grow the slot.
    head = head.push(
        container(
            notices
                .into_iter()
                .fold(Column::new(), |c, n| c.push(text(n).size(sz(11)))),
        )
        .height(Length::Fixed(scaled(30.0)))
        .clip(true),
    );
    let dragging = drag.is_some();
    for i in drawn_plugin_rows(app) {
        let p = &list.plugins[i];
        let idx = p.index.clone().unwrap_or_else(|| "--".to_string());
        let kind = plugin_kind(p);
        let is_primary = spec
            .as_ref()
            .map(|s| {
                s.primary_plugins
                    .iter()
                    .any(|pp| pp.eq_ignore_ascii_case(&p.name))
            })
            .unwrap_or(false);
        // Creation Club content is loaded by the engine from the .ccc file, so
        // it is as immovable and as un-togglable as a base-game master - and has
        // to look it, or the row invites clicks that can do nothing.
        let engine_owned = is_primary || list.implicit.contains(&p.name.to_ascii_lowercase());
        // MO2-style checkbox. A checkbox with no `on_toggle` renders disabled/greyed,
        // which is exactly the look for the non-togglable cases.
        let toggle: Element<'a, Message> = if engine_owned {
            // A forced game master: always on, never togglable (checked + greyed).
            checkbox(true).size(sz(15)).into()
        } else if p.force_disabled {
            // An .esl on a no-light engine: can never load (unchecked + greyed).
            checkbox(false).size(sz(15)).into()
        } else {
            checkbox(p.enabled)
                .on_toggle(move |_| Message::TogglePlugin(i))
                .size(sz(15))
                .into()
        };
        // Manual reorder (MO2 lets the load order be moved by hand, not only
        // The pin (MO2's locked order). A primary master is already nailed to the
        // top by the engine, so offering to pin it would be theatre.
        let locked = list.is_locked(i);
        let pin: Element<'a, Message> = if engine_owned {
            text("").width(Length::Fixed(scaled(26.0))).into()
        } else {
            button(text(if locked { "[*]" } else { "[ ]" }).size(sz(10)))
                .padding([0, 3])
                .style(button::text)
                .on_press(Message::TogglePluginLock(i))
                .into()
        };
        // MO2 puts exactly this behind a hover (pluginlist.cpp tooltipData:
        // Origin, Masters, Missing Masters). It is the information that explains
        // why a plugin will not move, and it is far too wide to be a column -
        // these plugins carry five to nine masters each.
        let mut tip = if p.origin_mod.is_empty() {
            t("plugin_tip_origin_game").to_string()
        } else {
            tf("plugin_tip_origin", &[("name", &p.origin_mod)])
        };
        for l in author_version_lines(p) {
            tip.push('\n');
            tip.push_str(&l);
        }
        if engine_owned {
            tip.push('\n');
            tip.push_str(t("plugin_tip_engine_owned"));
        }
        if p.is_dummy {
            tip.push('\n');
            tip.push_str(t("plugin_tip_dummy"));
        }
        let archives = plugin_archives(app, &p.name);
        if !archives.is_empty() {
            tip.push('\n');
            tip.push_str(&tf(
                "plugin_tip_archives",
                &[("list", &archives.join(", "))],
            ));
        }
        if !p.masters.is_empty() {
            let present: Vec<&str> = p
                .masters
                .iter()
                .filter(|m| list.plugins.iter().any(|q| q.name.eq_ignore_ascii_case(m)))
                .map(|m| m.as_str())
                .collect();
            let absent: Vec<&str> = p
                .masters
                .iter()
                .filter(|m| !list.plugins.iter().any(|q| q.name.eq_ignore_ascii_case(m)))
                .map(|m| m.as_str())
                .collect();
            if !present.is_empty() {
                tip.push('\n');
                tip.push_str(&tf("plugin_tip_masters", &[("list", &present.join(", "))]));
            }
            if !absent.is_empty() {
                tip.push('\n');
                tip.push_str(&tf(
                    "plugin_tip_missing_masters",
                    &[("list", &absent.join(", "))],
                ));
            }
            tip.push('\n');
            tip.push_str(t("plugin_tip_after_masters"));
        }
        if let Some(l) = description_line(p) {
            tip.push('\n');
            tip.push_str(&l);
        }
        if let Some(ini) = &p.ini {
            tip.push('\n');
            tip.push_str(&tf(
                "plugin_tip_ini",
                &[(
                    "ini",
                    &ini.file_name()
                        .map(|n| n.to_string_lossy())
                        .unwrap_or_default(),
                )],
            ));
        }
        // The LOOT verdicts from the last sort - MO2's plugin flags: a compact
        // badge in its own column, the detail folded into the hover the row
        // already carries. Absent until a sort has run, exactly like MO2.
        let bundle = app
            .loot_meta
            .as_ref()
            .and_then(|m| m.get(&p.name.to_ascii_lowercase()));
        if let Some(b) = bundle {
            for msg in b.messages.iter().take(3) {
                tip.push_str(&format!(
                    "\nLOOT {}: {}",
                    loot_severity_label(msg.kind),
                    msg.text
                ));
            }
            if b.messages.len() > 3 {
                tip.push('\n');
                tip.push_str(&tf(
                    "plugin_tip_more_loot",
                    &[("n", &(b.messages.len() - 3))],
                ));
            }
            for d in &b.dirty_info {
                tip.push('\n');
                tip.push_str(&tf(
                    "plugin_tip_dirty",
                    &[
                        ("util", &d.cleaning_utility),
                        ("itm", &d.itm_count),
                        ("refs", &d.deleted_reference_count),
                    ],
                ));
            }
            if b.light_candidate {
                tip.push('\n');
                tip.push_str(t("plugin_tip_light_candidate"));
            }
            if !b.bash_tags.is_empty() {
                tip.push_str(&format!("\nBash Tags: {}", b.bash_tags.join(", ")));
            }
        }
        // Worst thing first: a dirty plugin needs an action (xEdit QAC), which
        // outranks reading a message.
        let loot_badge = match bundle {
            Some(b) if b.needs_cleaning() => t("loot_badge_dirty"),
            Some(b) => match b.highest_severity() {
                Some(eidos_loot::MessageType::Error) => t("loot_badge_error"),
                Some(eidos_loot::MessageType::Warn) => t("loot_badge_warn"),
                Some(eidos_loot::MessageType::Say) => t("loot_badge_note"),
                None if !b.bash_tags.is_empty() => t("loot_badge_tags"),
                None => "",
            },
            None => "",
        };
        let name_cell = tooltip(
            text(p.name.clone()).size(sz(12)).width(Length::Fill),
            container(text(tip).size(sz(11)))
                .padding(6)
                .style(|t: &Theme| container::Style {
                    background: Some(Background::Color(
                        t.extended_palette().background.weak.color,
                    )),
                    ..Default::default()
                }),
            tooltip::Position::FollowCursor,
        )
        .gap(4);
        let mut row = Row::new()
            .spacing(6)
            .align_y(iced::Alignment::Center)
            .push(text(idx).size(sz(11)).width(Length::Fixed(scaled(52.0))))
            .push(container(toggle).width(Length::Fixed(scaled(28.0))))
            .push(container(name_cell).width(Length::Fill))
            .push(text(kind).size(sz(10)).width(Length::Fixed(scaled(36.0))));
        if show_ini {
            let cell: Element<'a, Message> = match &p.ini {
                Some(path) => button(text(t("plugins_col_ini")).size(sz(10)))
                    .padding(0)
                    .style(button::text)
                    .on_press(Message::PreviewFile(path.clone()))
                    .into(),
                None => text("").size(sz(10)).into(),
            };
            row = row.push(container(cell).width(Length::Fixed(scaled(28.0))));
        }
        let row = row
            .push(
                text(loot_badge)
                    .size(sz(10))
                    .width(Length::Fixed(scaled(48.0))),
            )
            .push(container(pin).width(Length::Fixed(scaled(26.0))));
        // Grabbing the row arms the drag AND selects it, the same press doing
        // both exactly as in the mod list; hovering it during a drag means
        // "insert above me".
        let selected = app.selected_plugin == Some(i) || app.selected_plugins.contains(&i);
        // Highlight the plugins the SELECTED MOD ships, as MO2 does: with two
        // hundred rows, "which of these came from the mod I just clicked" is
        // otherwise a tooltip-by-tooltip hunt. The plugin's own selection still
        // outranks it - that row is where the user's focus is, and losing its
        // marker to a colour describing a relationship would be a step back.
        let tint = plugin_tint(&selected_origins, &masters, p);
        // Same padding as `striped`, or a selected row would be a different
        // height from its neighbours and the list would twitch as focus moves.
        let painted: Element<'a, Message> = if selected || tint.is_some() {
            let bg = if selected {
                sel_bg()
            } else {
                tint.unwrap_or_else(origin_bg)
            };
            container(row)
                .width(Length::Fill)
                .padding(2)
                .style(move |_t: &Theme| container::Style {
                    background: Some(Background::Color(bg)),
                    text_color: selected.then(sel_fg),
                    ..Default::default()
                })
                .into()
        } else {
            striped(row.into(), i % 2 == 0)
        };
        // `on_enter` only during a plugin drag, as on the mod rows: without
        // one it does nothing, and each row crossed was a window rebuild.
        let grab = mouse_area(painted)
            .on_right_press(Message::OpenPluginMenu(i))
            .on_press(Message::SelectPlugin(i));
        let grab = if dragging {
            grab.on_enter(Message::PluginDragOverGap(i))
        } else {
            grab
        };
        let grab = if filtering {
            grab
        } else {
            grab.on_release(Message::PluginDragDrop)
        };
        rows = rows.push(drop_gap(
            i,
            live_gap == Some(i),
            dragging && legal(i),
            Message::PluginDragOverGap,
            Message::PluginDragDrop,
        ));
        rows = rows.push(grab);
        marks.push(tint);
    }
    // The trailing strip: hovering a row always means "above it", so this is the
    // only way to aim at the end of the load order.
    if total > 0 {
        rows = rows.push(drop_gap(
            total,
            live_gap == Some(total),
            dragging && legal(total),
            Message::PluginDragOverGap,
            Message::PluginDragDrop,
        ));
    }

    // Same as the mod list: the global release listener decides, and nothing
    // here second-guesses it. `on_exit` cancelled a drag that merely left the
    // bounds - the gesture that reaches an earlier row - and `on_release` raced
    // the listener to cancel what it was about to drop.
    let list_area = mouse_area(scrollable(rows).id(plugin_scroll_id()).height(Length::Fill));
    // Stacked over the scrollbar rather than beside it: in the flow, a strip
    // shifts the whole list sideways for what is meant to be a hint. Nothing in
    // it handles events, so the scrollbar keeps the pointer. Always drawn, like
    // the mod list's: the strip takes no width when there is nothing to mark, so
    // there was never anything for a switch to save.
    let list_area = Stack::new().push(list_area).push(
        Row::new()
            .push(Space::new().width(Length::Fill))
            .push(scroll_marks(&marks)),
    );

    let filter = text_input(t("plugins_filter_placeholder"), &app.plugin_search)
        .on_input(Message::PluginSearchChanged)
        .padding(5)
        .size(sz(12));

    Column::new()
        .spacing(6)
        .push(filter)
        .push(head)
        .push(header)
        .push(list_area)
        .into()
}

/// The Type column label. Light outranks medium, as in the engine's index scheme.
fn plugin_kind(p: &eidos_plugins::Plugin) -> &'static str {
    if p.is_light {
        "ESL"
    } else if p.is_medium {
        "ESH"
    } else if p.loads_as_master() {
        "ESM"
    } else {
        "esp"
    }
}

/// Archives the last archive plan loads on behalf of this plugin.
fn plugin_archives<'a>(app: &'a App, plugin: &str) -> Vec<&'a str> {
    app.archive_plan.as_ref().map_or_else(Vec::new, |plan| {
        plan.archives
            .iter()
            .filter(|a| {
                a.plugin
                    .as_deref()
                    .is_some_and(|n| n.eq_ignore_ascii_case(plugin))
            })
            .map(|a| a.name.as_str())
            .collect()
    })
}

/// A plugin row's tint under its own selection colour, in MO2's order: the
/// selected mod's plugins, then the selected plugins' masters. Both sets are
/// built once per view.
pub(crate) fn plugin_tint(
    origins: &HashSet<String>,
    masters: &HashSet<String>,
    p: &eidos_plugins::Plugin,
) -> Option<Color> {
    if plugin_from_selected_mod(origins, &p.origin_mod) {
        Some(origin_bg())
    } else if !masters.is_empty() && masters.contains(&p.name.to_ascii_lowercase()) {
        Some(master_bg())
    } else {
        None
    }
}

fn author_version_lines(p: &eidos_plugins::Plugin) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(a) = &p.author {
        out.push(tf("plugin_tip_author", &[("name", a)]));
    }
    match (p.header_version, p.form_version) {
        (Some(h), Some(f)) => out.push(tf(
            "plugin_tip_versions",
            &[("header", &format!("{h:.2}")), ("form", &f)],
        )),
        (Some(h), None) => out.push(tf(
            "plugin_tip_header_version",
            &[("header", &format!("{h:.2}"))],
        )),
        _ => {}
    }
    out
}

fn description_line(p: &eidos_plugins::Plugin) -> Option<String> {
    let d = p.description.as_deref()?;
    let mut text: String = d.chars().take(300).collect();
    if d.chars().count() > 300 {
        text.push_str("...");
    }
    Some(tf("plugin_tip_description", &[("text", &text)]))
}

/// Author, versions and description lines of a plugin's hover, in order.
#[cfg(test)]
pub(crate) fn header_tip_lines(p: &eidos_plugins::Plugin) -> Vec<String> {
    let mut v = author_version_lines(p);
    v.extend(description_line(p));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::plugin_row;

    #[test]
    fn header_tip_names_author_versions_and_cuts_a_long_description() {
        let _look = crate::test_support::look_lock();
        let mut p = plugin_row("A.esp", "Mod");
        p.author = Some("Zo\u{eb}".into());
        p.header_version = Some(1.71);
        p.form_version = Some(44);
        p.description = Some(format!("{}\u{e9}", "x".repeat(299)) + &"y".repeat(100));
        let lines = header_tip_lines(&p);
        assert_eq!(lines[0], tf("plugin_tip_author", &[("name", &"Zo\u{eb}")]));
        assert_eq!(
            lines[1],
            tf("plugin_tip_versions", &[("header", &"1.71"), ("form", &44)])
        );
        assert!(
            lines[2].contains(&format!("{}\u{e9}...", "x".repeat(299))) && !lines[2].contains('y')
        );
        p.form_version = None;
        p.author = None;
        p.description = None;
        assert_eq!(
            header_tip_lines(&p),
            [tf("plugin_tip_header_version", &[("header", &"1.71")])]
        );
    }
    use eidos_gamefeatures::archives::{ArchiveActivation, ArchivePlan};

    #[test]
    fn slots_text_names_each_space() {
        let _look = crate::test_support::look_lock();
        let u = eidos_plugins::SlotUsage {
            full: (231, 254),
            light: Some((512, 4096)),
            medium: None,
        };
        assert_eq!(slots_text(&u), "full 231/254, light 512/4096");
    }

    #[test]
    fn selecting_a_plugin_paints_its_masters_and_the_mod_that_ships_it() {
        let _look = crate::test_support::look_lock();
        let mut app = crate::test_support::nav_app(&["Armour Pack", "Base Mod"]);
        let mut patch = plugin_row("Patch.esp", "Armour Pack");
        patch.masters = vec!["BASE.esm".into()];
        app.plugins = Some(eidos_plugins::PluginList {
            plugins: vec![
                plugin_row("Base.esm", "Base Mod"),
                patch,
                plugin_row("Unrelated.esp", ""),
            ],
            implicit: Default::default(),
            locked: Default::default(),
        });
        app.selected_plugin = Some(1);
        let masters = selected_plugin_masters(&app);
        let origins = selected_mod_origins(&app);
        let list = app.plugins.as_ref().unwrap();
        let tint =
            |origins: &HashSet<String>, i: usize| plugin_tint(origins, &masters, &list.plugins[i]);
        assert_eq!(tint(&origins, 0), Some(master_bg()), "the master row");
        assert_eq!(tint(&origins, 2), None, "an unrelated row");
        let shipped = selected_plugin_origin_mods(&app);
        assert_eq!(mod_row_tint(&app, 0, &shipped), Some(origin_bg()));
        assert_eq!(mod_row_tint(&app, 1, &shipped), None);
        // A master that the selected mod ships takes the origin tint, as in MO2.
        app.selected_mod = Some(1);
        assert_eq!(tint(&selected_mod_origins(&app), 0), Some(origin_bg()));
    }

    #[test]
    fn medium_plugin_is_labelled_esh() {
        let mut p = plugin_row("Medium.esp", "A");
        assert_eq!(plugin_kind(&p), "esp");
        p.is_medium = true;
        assert_eq!(plugin_kind(&p), "ESH");
        p.is_light = true;
        assert_eq!(plugin_kind(&p), "ESL");
    }

    #[test]
    fn archives_come_from_the_plan_not_the_name() {
        let mut app = crate::test_support::nav_app(&[]);
        let act = |name: &str, plugin: Option<&str>| ArchiveActivation {
            name: name.into(),
            plugin: plugin.map(Into::into),
            order_uncertain: false,
        };
        app.archive_plan = Some(ArchivePlan {
            archives: vec![
                act("Mine.bsa", Some("MINE.esp")),
                act("Other.bsa", Some("other.esp")),
                act("Mine - Extra.bsa", None),
            ],
            diagnostics: vec![],
        });
        assert_eq!(plugin_archives(&app, "mine.esp"), ["Mine.bsa"]);
        app.archive_plan = None;
        assert!(plugin_archives(&app, "mine.esp").is_empty());
    }
}
