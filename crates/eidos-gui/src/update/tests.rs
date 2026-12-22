use super::*;
use crate::test_support::*;

#[test]
fn source_selection_rechecks_the_known_instances_current_manifest() {
    let root = temp_portable("skyrimse");
    let mut app = app_for_game("skyrimse");
    let mut second = app.games[0].clone();
    second.install_path = "/second/skyrim".into();
    app.games.push(second);
    let inst = Instance::portable(root.clone());
    app.known = vec![KnownInstance {
        label: "portable".into(),
        inst: inst.clone(),
        game_index: 0,
        portable: true,
    }];
    inst.ensure_installation(
        "skyrimse",
        InstanceKind::Portable,
        &app.games[1].selection_id(),
    )
    .unwrap();
    let _ = update_inner(&mut app, Message::OpenKnown(0));
    assert_eq!(app.selected, Some(1));
    eidos_instance::Manifest::new("fallout4", InstanceKind::Portable)
        .write(&inst.manifest_path())
        .unwrap();
    assert_eq!(instance_game_index(&app.games, &inst, "skyrimse"), None);
    app.created = None;
    app.screen = Screen::Welcome;
    let _ = update_inner(&mut app, Message::OpenKnown(0));
    assert!(app.created.is_none());
    assert_eq!(inst.read_manifest().unwrap().game_id, "fallout4");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn reopening_an_instance_takes_its_kind_from_its_manifest() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    let mut app = app_for_game("skyrimse");
    app.known = vec![KnownInstance {
        label: "portable".into(),
        inst: inst.clone(),
        game_index: 0,
        portable: true,
    }];
    // The welcome screen's default, which the status bar used to show for
    // every reopened instance.
    assert_eq!(app.kind, InstanceKind::Global);
    let _ = update_inner(&mut app, Message::OpenKnown(0));
    assert!(app.created.is_some());
    assert_eq!(app.kind, InstanceKind::Portable);

    // The start-up path (last-used instance, EIDOS_INSTANCE, a store launch)
    // never goes through the welcome screen either.
    let mut app = app_for_game("skyrimse");
    crate::state::open_existing(&mut app, 0, inst);
    assert_eq!(app.kind, InstanceKind::Portable);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn extension_picker_rejects_stale_requests_targets_and_views_before_starting_a_helper() {
    let (mut app, root) = data_app(&[], &[]);
    let path = root.join("example.txt");
    fs::write(&path, "example").unwrap();
    let original = update::collection_target(&app);
    let epoch = app.archive_epoch.get();
    for mismatch in 0..3 {
        app.extension_picker = 7;
        let mut target = original.clone();
        if mismatch == 1 {
            target.as_mut().unwrap().profile = "another profile".into();
        }
        let _ = update_inner(
            &mut app,
            Message::ExtensionFilePicked {
                request: if mismatch == 0 { 6 } else { 7 },
                target,
                epoch: if mismatch == 2 {
                    epoch.wrapping_sub(1)
                } else {
                    epoch
                },
                operation: eidos_addons::protocol::Operation::Preview,
                path: Some(path.clone()),
            },
        );
        assert!(
            app.preview_pending.is_none(),
            "started a stale helper: mismatch {mismatch}"
        );
    }
    let _ = update_inner(
        &mut app,
        Message::ExtensionFilePicked {
            request: 7,
            target: original,
            epoch,
            operation: eidos_addons::protocol::Operation::Preview,
            path: Some(path),
        },
    );
    assert!(app.preview_pending.is_some());
    let _ = update_inner(&mut app, Message::ClosePreview);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn open_known_switches_to_the_chosen_portable_instance() {
    // The reported gap: a portable instance existed on disk but nothing
    // could ever OPEN it again. The welcome list entry must actually open.
    let root = temp_portable("skyrimse");
    let mut app = app_for_game("skyrimse");
    app.screen = Screen::Welcome;
    app.known = vec![KnownInstance {
        label: "Skyrim SE - portable".into(),
        inst: Instance::portable(root.clone()),
        game_index: 0,
        portable: true,
    }];
    let _ = update_inner(&mut app, Message::OpenKnown(0));
    assert_eq!(
        app.created.as_ref().map(|i| i.root.clone()),
        Some(root.clone())
    );
    assert!(
        matches!(app.screen, Screen::Main),
        "opening must land on the main screen"
    );
    assert_eq!(app.selected, Some(0));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn open_known_on_a_missing_root_says_so_instead_of_wedging() {
    let mut app = app_for_game("skyrimse");
    app.screen = Screen::Welcome;
    app.known = vec![KnownInstance {
        label: "gone".into(),
        inst: Instance::portable(PathBuf::from("/nonexistent/eidos-test-root")),
        game_index: 0,
        portable: true,
    }];
    let _ = update_inner(&mut app, Message::OpenKnown(0));
    assert!(app.created.is_none(), "a dead root must not fake an open");
    assert!(matches!(app.screen, Screen::Welcome));
    assert!(
        app.status
            .as_deref()
            .unwrap_or("")
            .contains("not reachable"),
        "the skip must be said, not silent: {:?}",
        app.status
    );
}

#[test]
fn finish_refuses_to_relabel_a_foreign_portable_folder() {
    // ensure_manifest keeps an existing manifest, so before this check a
    // fallout4 folder adopted under a skyrimse wizard kept its old game id
    // while everything else treated it as Skyrim - a silent mislabel.
    let root = temp_portable("fallout4");
    let mut app = app_for_game("skyrimse");
    app.screen = Screen::Summary;
    app.kind = InstanceKind::Portable;
    app.name = "Mine".into();
    app.portable_path = root.display().to_string();
    let _ = update_inner(&mut app, Message::Finish);
    assert!(app.created.is_none(), "adoption must refuse, not relabel");
    assert!(
        app.error.as_deref().unwrap_or("").contains("fallout4"),
        "the refusal must name the folder's real game: {:?}",
        app.error
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn finish_refuses_a_root_inside_the_game_install() {
    // The MO2-veteran reflex: put the manager in the game folder. Steam
    // owns that tree and Eidos mounts over it - the wizard must say no.
    let mut app = app_for_game("skyrimse");
    app.screen = Screen::Summary;
    app.kind = InstanceKind::Portable;
    app.name = "Mine".into();
    // app_for_game's install_path is /nowhere.
    app.portable_path = "/nowhere/Eidos".into();
    let _ = update_inner(&mut app, Message::Finish);
    assert!(
        app.created.is_none(),
        "an instance inside the install must not be created"
    );
    assert!(
        app.error.as_deref().unwrap_or("").contains("own folder"),
        "the refusal must explain itself: {:?}",
        app.error
    );
    assert!(
        !Path::new("/nowhere/Eidos").exists(),
        "nothing may be created on refusal"
    );
}

#[test]
fn finish_adopts_a_matching_portable_folder() {
    let root = temp_portable("skyrimse");
    fs::create_dir_all(root.join("mods/Existing Mod")).unwrap();
    let mut app = app_for_game("skyrimse");
    app.screen = Screen::Summary;
    app.kind = InstanceKind::Portable;
    app.name = "Mine".into();
    app.portable_path = root.display().to_string();
    let _ = update_inner(&mut app, Message::Finish);
    assert_eq!(
        app.created.as_ref().map(|i| i.root.clone()),
        Some(root.clone())
    );
    assert!(matches!(app.screen, Screen::Main));
    assert!(
        app.mods.iter().any(|m| m.name == "Existing Mod"),
        "adoption must see the folder's own mods"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_wizard_adopts_a_new_list_folder_and_leaves_an_existing_instance_alone() {
    let finish = |root: &Path| {
        let mut app = app_for_game("skyrimse");
        app.games[0].install_path = root.join("store");
        app.screen = Screen::Summary;
        app.kind = InstanceKind::Portable;
        app.name = "List".into();
        app.portable_path = root.display().to_string();
        let _ = update_inner(&mut app, Message::Finish);
        app
    };
    let game_in = |root: &Path, folder: &str| {
        fs::create_dir_all(root.join(folder)).unwrap();
        fs::write(root.join(folder).join("SkyrimSE.exe"), b"x").unwrap();
    };
    let fresh = std::env::temp_dir().join(format!("eidos-list-fresh-{}", std::process::id()));
    let _ = fs::remove_dir_all(&fresh);
    game_in(&fresh, "Stock Game");
    game_in(&fresh, "store");
    let app = finish(&fresh);
    assert_eq!(
        Instance::portable(fresh.clone())
            .read_manifest()
            .unwrap()
            .base_game
            .as_deref(),
        Some("Stock Game")
    );
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_adopted_stock_game", &[("folder", &"Stock Game")]).as_str())
    );
    let known = temp_portable("skyrimse");
    game_in(&known, "Stock Game");
    game_in(&known, "store");
    let app = finish(&known);
    assert!(app.created.is_some(), "the existing instance opens");
    assert_eq!(
        Instance::portable(known.clone())
            .read_manifest()
            .unwrap()
            .base_game,
        None
    );
    let _ = (fs::remove_dir_all(fresh), fs::remove_dir_all(known));
}

#[test]
fn switching_instance_drops_the_previous_games_merged_view() {
    // The Data tab is memoised per directory against `view_generation`, so a
    // switch that does not bump it answers every already-listed directory out
    // of the OLD instance. Going from Skyrim to a game with no mods at all
    // still drew Skyrim's merged tree, `[skyrimse]` provenance and all.
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "eidos-switch-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));

    let mut app = app_for_game("stellarblade");
    app.kind = InstanceKind::Portable;
    app.portable_path = root.to_string_lossy().into_owned();

    // Stand in for what browsing the previous instance's Data tab leaves behind.
    app.data_listing.borrow_mut().insert(
        String::new(),
        (
            app.view_generation.get(),
            std::rc::Rc::new(vec![DataRow {
                name: "SKSE".into(),
                source: "[skyrimse]".into(),
                is_dir: true,
                real: PathBuf::from("/old/SKSE"),
                size: None,
                mtime: None,
                conflicted: false,
                also_in: Vec::new(),
            }]),
        ),
    );
    app.listing_cache.borrow_mut().insert(
        PathBuf::from("/old"),
        (
            app.view_generation.get(),
            std::rc::Rc::new(vec!["stale".to_string()]),
        ),
    );
    app.files_cache
        .borrow_mut()
        .insert("OldMod".into(), (vec!["a.esp".into()], false).into());
    // The walks are keyed by layer name with no instance in the key, so the
    // old instance's game layer answers for the new one's unless it is gone
    // BEFORE the new conflict map is built.
    app.files_cache.borrow_mut().insert(
        "[stellarblade]".into(),
        (vec!["stale.esp".into()], false).into(),
    );
    app.data_expanded.insert("meshes".to_string());

    let _ = update(&mut app, Message::Finish);
    assert!(app.created.is_some(), "the instance was created");

    assert!(
        app.data_listing.borrow().is_empty(),
        "the merged listing survived the switch"
    );
    assert!(
        app.listing_cache.borrow().is_empty(),
        "a directory listing survived the switch"
    );
    assert!(
        !app.files_cache.borrow().contains_key("OldMod"),
        "a mod's file list survived the switch"
    );
    assert!(
        app.conflicts
            .as_ref()
            .is_some_and(|c| !c.files.contains_key("stale.esp")),
        "the new map was built from the old instance's walk"
    );
    // And the walks the new map was just built from are kept, or the first
    // toggle walks every layer again on the UI thread.
    assert!(
        app.files_cache.borrow().contains_key("[stellarblade]"),
        "the fresh walk was thrown away"
    );
    assert!(
        app.data_expanded.is_empty(),
        "expanded paths from the old game survived"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn releasing_outside_the_list_still_drops_where_you_aimed() {
    // The bug this replaces: cancelling on pointer EXIT meant dragging up
    // past the header - the only way to reach an earlier row - dropped the
    // mod and cleared the selection every time. Leaving and letting go are
    // indistinguishable to `on_exit`, so the release is caught globally.
    let mut app = nav_app(&["a", "b", "c", "d"]);
    let _ = update(&mut app, Message::DragStart(3));
    let _ = update(&mut app, Message::DragOverGap(1));
    assert!(
        app.drag_state.is_some_and(|d| d.aimed),
        "the gap was aimed at"
    );

    // Released with the pointer anywhere at all.
    let _ = update(&mut app, Message::PointerReleased);
    assert!(app.drag_state.is_none(), "the drag ended");
    assert_eq!(
        names(&app.mods),
        vec!["a", "d", "b", "c"],
        "it moved where it aimed"
    );
}

#[test]
fn a_long_drag_still_drops_after_the_list_has_scrolled_under_it() {
    // The bug: dragging a block far enough that the auto-scroll took over
    // put the pointer on a scroll band, which is not a drop strip. A second
    // release handler on the list then cancelled the drag before the global
    // one could commit it, so a long drag never landed. One handler decides
    // now, and it only ever looks at where the drag was AIMED.
    let mut app = nav_app(&["a", "b", "c", "d", "e"]);
    app.selected_mods = [3usize, 4].into_iter().collect();
    let _ = update(&mut app, Message::DragStart(3));
    let _ = update(&mut app, Message::DragOverGap(0));

    // The list scrolls under the pointer; the aim does not change.
    let _ = update(&mut app, Message::DragScrollEdge(Some(ScrollEdge::Up)));
    let _ = update(&mut app, Message::DragScrollTick);
    assert!(
        app.drag_state.is_some_and(|d| d.aimed),
        "the scroll disarmed the drag"
    );

    let _ = update(&mut app, Message::PointerReleased);
    assert_eq!(
        names(&app.mods),
        vec!["d", "e", "a", "b", "c"],
        "the block did not land"
    );
    assert!(
        app.drag_scroll.is_none(),
        "the scroll timer outlived the drag"
    );
}

#[test]
fn a_release_that_aimed_at_nothing_is_a_click_not_a_move() {
    // A plain click arms a drag too. Releasing it must not reorder anything.
    let mut app = nav_app(&["a", "b", "c"]);
    let _ = update(&mut app, Message::DragStart(2));
    let _ = update(&mut app, Message::PointerReleased);
    assert!(app.drag_state.is_none());
    assert_eq!(names(&app.mods), vec!["a", "b", "c"], "a click moved a row");
}

#[test]
fn the_auto_scroll_only_runs_while_a_drag_does() {
    let mut app = nav_app(&["a", "b", "c"]);
    // No drag: entering a band cannot start anything. The bands are not even
    // rendered then, but a stale message must not be enough on its own.
    let _ = update(&mut app, Message::DragScrollEdge(Some(ScrollEdge::Up)));
    assert!(app.drag_scroll.is_none());

    let _ = update(&mut app, Message::DragStart(0));
    let _ = update(&mut app, Message::DragScrollEdge(Some(ScrollEdge::Down)));
    assert_eq!(app.drag_scroll, Some(ScrollEdge::Down));

    // Ending the drag stops it, so no timer outlives the gesture.
    let _ = update(&mut app, Message::PointerReleased);
    assert!(app.drag_scroll.is_none());
}

#[test]
fn the_auto_scroll_speeds_up_toward_the_edge() {
    // Depth 0 is the inner lip of the band, 1.0 hard against the edge of the
    // list. The point of the range: one speed can creep to the row just off
    // screen OR cross a 250-mod list, never both.
    let mut app = nav_app(&["a", "b", "c"]);
    let _ = update(&mut app, Message::DragStart(0));
    let _ = update(&mut app, Message::DragScrollEdge(Some(ScrollEdge::Down)));
    // Entering starts mid-range rather than at full speed, since `on_move`
    // has not fired yet and a lurch is worse than a slow start.
    assert!((app.drag_scroll_depth - 0.5).abs() < f32::EPSILON);

    let _ = update(&mut app, Message::DragScrollDepth(0.0));
    assert_eq!(app.drag_scroll_depth, 0.0);
    let _ = update(&mut app, Message::DragScrollDepth(1.0));
    assert_eq!(app.drag_scroll_depth, 1.0);

    // Out-of-range values are clamped, not trusted: the depth comes from a
    // pointer position divided by a height, and both can surprise.
    let _ = update(&mut app, Message::DragScrollDepth(4.2));
    assert_eq!(app.drag_scroll_depth, 1.0);
    let _ = update(&mut app, Message::DragScrollDepth(-1.0));
    assert_eq!(app.drag_scroll_depth, 0.0);
}

#[test]
fn the_slow_end_is_still_slower_than_the_fast_end() {
    // Guards the constants against being edited into each other's order,
    // which would make the band feel arbitrary rather than aimable.
    const {
        assert!(DRAG_SCROLL_SLOW_PX > 0.0, "the shallow end must still move");
        assert!(
            DRAG_SCROLL_FAST_PX > DRAG_SCROLL_SLOW_PX * 2.0,
            "the range is too narrow to be worth having"
        );
    }
}

#[test]
fn a_tick_without_a_drag_does_nothing_and_disarms() {
    // The shape that broke this before: the scroll must never act on state
    // it kept about the list. A tick with no drag behind it does nothing at
    // all rather than moving the view somewhere it remembered.
    let mut app = nav_app(&["a", "b", "c"]);
    app.drag_scroll = Some(ScrollEdge::Up);
    let _ = update(&mut app, Message::DragScrollTick);
    assert!(
        app.drag_scroll.is_none(),
        "a tick with no drag left the edge armed"
    );
}

#[test]
fn a_press_alone_is_not_yet_a_drag() {
    // What the auto-scroll bands key off. `DragStart` fires on PRESS, so
    // keying them off "a drag exists" put them under the pointer on every
    // click - and a `mouse_area` laid out beneath a stationary cursor
    // publishes `on_enter` at once, which is what launched the list.
    let mut app = nav_app(&["a", "b", "c"]);
    let _ = update(&mut app, Message::DragStart(1));
    assert!(app.drag_state.is_some(), "the press armed a drag");
    assert!(
        !app.drag_state.is_some_and(|d| d.aimed),
        "but nothing is aimed at yet"
    );

    let _ = update(&mut app, Message::DragOverGap(0));
    assert!(
        app.drag_state.is_some_and(|d| d.aimed),
        "crossing a gap is a real drag"
    );
}

#[test]
fn typing_in_a_field_takes_the_navigation_keys_away_from_the_list() {
    // iced's on_key_press is a global subscription and cannot see which
    // widget holds the caret, so a space typed into the filter box would
    // otherwise toggle a mod.
    let mut app = nav_app(&["a", "b", "c"]);
    app.selected_mod = Some(0);
    let _ = update(&mut app, Message::SearchChanged("te".to_string()));
    assert!(app.typing);

    // Pressing a row hands it straight back.
    let _ = update(&mut app, Message::SelectMod(1));
    assert!(!app.typing);
    // As does Escape, which is the way out when the pointer is not involved.
    let _ = update(&mut app, Message::SearchChanged("te".to_string()));
    let _ = update(&mut app, Message::ClearSelection);
    assert!(!app.typing);
}

#[test]
fn every_main_screen_field_hands_the_keyboard_over() {
    // A field that forgets to do this is invisible until someone types a
    // space into it and a mod turns off.
    for msg in [
        Message::SearchChanged("x".into()),
        Message::PluginSearchChanged("x".into()),
        Message::RenameChanged("x".into()),
        Message::NotesChanged("x".into()),
        Message::OverwriteToModName("x".into()),
        Message::SendToPriorityChanged("x".into()),
        Message::ProfileRenameChanged("x".into()),
        Message::ProfileCopyChanged("x".into()),
        Message::PickerNameChanged("x".into()),
    ] {
        let mut app = nav_app(&["a"]);
        let label = format!("{msg:?}");
        let _ = update(&mut app, msg);
        assert!(app.typing, "{label} did not claim the keyboard");
    }
}

#[test]
fn the_plugin_filter_takes_hidden_rows_from_the_keyboard_and_the_selection() {
    // A row the filter hides is a highlight nobody can see: the arrows skip it,
    // and a batch button must not act on it.
    let mut app = nav_app(&[]);
    let mut list = eidos_plugins::PluginList::default();
    for name in ["Alpha.esp", "Gamma.esp", "Beta.esp", "Gate.esp"] {
        list.plugins.push(crate::test_support::plugin_row(name, ""));
    }
    app.plugins = Some(list);
    app.tab = Tab::Plugins;
    app.focus = Pane::Plugins;
    app.selected_plugins = [1, 2].into();
    app.selected_plugin = Some(2);
    app.plugin_anchor = Some(2);
    let _ = update(&mut app, Message::PluginSearchChanged("GA".into()));
    assert_eq!(drawn_plugin_rows(&app), [1, 3]);
    assert_eq!(app.selected_plugins, [1].into());
    assert_eq!(app.selected_plugin, None);
    assert_eq!(app.plugin_anchor, None);
    let _ = key_nav(&mut app, Nav::Down);
    assert_eq!(app.selected_plugin, Some(1));
    let _ = key_nav(&mut app, Nav::Down);
    assert_eq!(app.selected_plugin, Some(3));
    // A Shift run skips Beta.esp, hidden between the two drawn rows.
    let _ = update(&mut app, Message::SelectPluginExtend(1));
    assert_eq!(app.selected_plugins, [1, 3].into());
    // Ctrl+A takes what is drawn, not the hidden Alpha.esp and Beta.esp.
    app.selected_plugins.clear();
    app.selected_plugin = None;
    let _ = update(&mut app, Message::SelectAllInFocus);
    assert_eq!(app.selected_plugins, [1, 3].into());
    assert_eq!(app.selected_plugin, Some(1));
}

#[test]
fn the_keyboard_leaves_the_games_own_content_alone() {
    // Unmanaged rows are not in modlist.txt, so a flipped flag is lost on
    // the next save - which reads as the key having done nothing.
    let mut app = nav_app(&["dlc", "mod"]);
    app.mods[0].unmanaged = true;
    app.selected_mod = Some(0);
    let before = app.mods[0].enabled;
    let _ = update(&mut app, Message::ToggleMod(0));
    assert_eq!(
        app.mods[0].enabled, before,
        "unmanaged content is not togglable"
    );

    // And Delete refuses it outright.
    let _ = key_nav(&mut app, Nav::Remove);
    assert_eq!(app.confirm_remove, None);
}

#[test]
fn delete_twice_actually_removes_and_escape_calls_it_off() {
    // The first version armed a guard the keyboard could not confirm, while
    // telling the user to press Delete again. The promise has to be true.
    let mut app = nav_app(&["a", "b"]);
    app.selected_mod = Some(1);
    let _ = key_nav(&mut app, Nav::Remove);
    assert_eq!(app.confirm_remove, Some(1));
    assert!(app
        .status
        .as_deref()
        .unwrap_or_default()
        .contains("Delete again"));

    // Escape is the advertised way out.
    let _ = update(&mut app, Message::ClearSelection);
    assert_eq!(app.confirm_remove, None);
}

#[test]
fn a_click_on_a_selected_row_does_not_reorder_the_list() {
    // A press arms a drag, so a plain click arrives as a drop. With a
    // multi-row selection there is no "own edge" to recognise it by, and
    // committing would COMPACT a non-contiguous set and save that.
    let mut app = nav_app(&["a", "b", "c", "d", "e"]);
    app.selected_mods = [0, 2, 4].into_iter().collect();
    app.selected_mod = Some(2);
    let _ = update(&mut app, Message::DragStart(2));
    assert!(
        app.drag_state.is_some_and(|d| !d.aimed),
        "a press has aimed at nothing yet"
    );
    let _ = update(&mut app, Message::DragDrop);
    assert_eq!(
        names(&app.mods),
        ["a", "b", "c", "d", "e"],
        "a click moved rows"
    );

    // Actually aiming somewhere still works.
    let _ = update(&mut app, Message::DragStart(2));
    let _ = update(&mut app, Message::DragOverGap(0));
    assert!(app.drag_state.is_some_and(|d| d.aimed));
}

/// The indices of a selection, sorted, for a readable assertion.
fn sel(app: &App) -> Vec<usize> {
    let mut v: Vec<usize> = app.selected_mods.iter().copied().collect();
    v.sort_unstable();
    v
}

#[test]
fn a_separator_dragged_alone_leaves_its_mods_behind() {
    // MO2's behaviour, and the whole point of the fix: `dropMimeData` hands
    // exactly the dragged rows to `changeModPriority` (modlist.cpp:1159),
    // gathering no children. The mods left behind are not orphaned - they now
    // belong to whatever header is above them, because membership is nothing
    // but adjacency.
    let mut app = nav_app(&["Head_separator", "a", "b", "Tail_separator", "c"]);
    let _ = update(&mut app, Message::DragStart(0));
    let _ = update(&mut app, Message::DragOverGap(4));
    let _ = update(&mut app, Message::DragDrop);
    assert_eq!(
        names(&app.mods),
        ["a", "b", "Tail_separator", "Head_separator", "c"]
    );
}

#[test]
fn a_folded_separator_still_moves_alone_and_comes_back_open() {
    // MO2 force-expands a separator whose priority just changed
    // (ModListView::onModPrioritiesChanged, modlistview.cpp:449). Without it a
    // folded header dropped somewhere new goes on hiding rows that were never
    // inside it, which reads as mods having been deleted.
    let mut app = nav_app(&["Head_separator", "a", "Tail_separator", "b"]);
    app.collapsed.insert("Head".to_string());
    let _ = update(&mut app, Message::DragStart(0));
    let _ = update(&mut app, Message::DragOverGap(3));
    let _ = update(&mut app, Message::DragDrop);
    assert_eq!(
        names(&app.mods),
        ["a", "Tail_separator", "Head_separator", "b"]
    );
    assert!(
        !app.collapsed.contains("Head"),
        "a header that now hides rows must be open"
    );

    // Landing with nothing under it hides nothing, so the fold is left alone -
    // the user's choice is only overridden where keeping it would mislead.
    let mut app = nav_app(&["a", "Head_separator", "b"]);
    app.collapsed.insert("Head".to_string());
    let _ = update(&mut app, Message::DragStart(1));
    let _ = update(&mut app, Message::DragOverGap(3));
    let _ = update(&mut app, Message::DragDrop);
    assert_eq!(names(&app.mods), ["a", "b", "Head_separator"]);
    assert!(
        app.collapsed.contains("Head"),
        "nothing is hidden, so nothing was unfolded"
    );
}

#[test]
fn mods_swallowed_by_a_folded_neighbour_are_named() {
    // Lift a header out from between a folded group and its own mods, and
    // those mods join the folded group: off screen, and with nothing else to
    // say so. The fold is the user's and is left alone; the disappearance is
    // not left to be discovered.
    let mut app = nav_app(&["Armour_separator", "a", "Weapons_separator", "w1", "w2"]);
    app.collapsed.insert("Armour".to_string());
    let _ = update(&mut app, Message::ModSendBottom(2));
    assert_eq!(
        names(&app.mods),
        ["Armour_separator", "a", "w1", "w2", "Weapons_separator"]
    );
    assert!(
        app.status
            .as_deref()
            .is_some_and(|s| s.contains("folded group")),
        "two mods went off screen unremarked: {:?}",
        app.status
    );

    // An ordinary move hides nothing, and says nothing.
    let mut app = nav_app(&["a", "b", "c"]);
    let _ = update(&mut app, Message::ModSendBottom(0));
    assert_eq!(app.status, None);
}

#[test]
fn alt_click_on_a_separator_selects_its_whole_group() {
    // MO2's gesture for taking a section rather than its label
    // (ModListView::mousePressEvent, modlistview.cpp:1444).
    let mut app = nav_app(&["Head_separator", "a", "b", "Tail_separator", "c"]);
    app.modifiers = iced::keyboard::Modifiers::ALT;
    let _ = update(&mut app, Message::DragStart(0));
    assert_eq!(
        sel(&app),
        vec![0, 1, 2],
        "header plus its group, stopping at the next header"
    );

    let _ = update(&mut app, Message::DragStart(3));
    assert_eq!(
        sel(&app),
        vec![3, 4],
        "the last group runs to the end of the list"
    );

    // Alt on an ordinary row is not this gesture.
    let _ = update(&mut app, Message::DragStart(1));
    assert_eq!(sel(&app), Vec::<usize>::new());
}

#[test]
fn a_group_selected_with_alt_moves_as_one_block() {
    let mut app = nav_app(&["Head_separator", "a", "b", "Tail_separator", "c"]);
    app.modifiers = iced::keyboard::Modifiers::ALT;
    let _ = update(&mut app, Message::DragStart(0));
    let _ = update(&mut app, Message::DragOverGap(5));
    let _ = update(&mut app, Message::DragDrop);
    assert_eq!(
        names(&app.mods),
        ["Tail_separator", "c", "Head_separator", "a", "b"]
    );
    assert_eq!(
        sel(&app),
        vec![2, 3, 4],
        "a block stays selected so it can be dragged again"
    );
}

#[test]
fn a_mixed_selection_no_longer_leaves_its_header_behind() {
    // `real_selection` filtered the separator out of the batch reorders, which
    // lifted a group's mods above their own header and stranded it.
    let mut app = nav_app(&["a", "Sec_separator", "b", "c"]);
    app.selected_mods = [1, 2].into_iter().collect();
    app.selected_mod = Some(1);
    let _ = update(&mut app, Message::BatchSendTop);
    assert_eq!(names(&app.mods), ["Sec_separator", "b", "a", "c"]);
}

#[test]
fn a_drag_re_anchors_the_selection_it_just_moved() {
    let mut app = nav_app(&["a", "b", "c", "d"]);
    app.selected_mods = [0, 1].into_iter().collect();
    app.selected_mod = Some(0);
    app.sel_anchor = Some(0);
    let _ = update(&mut app, Message::DragStart(0));
    let _ = update(&mut app, Message::DragOverGap(4));
    let _ = update(&mut app, Message::DragDrop);
    assert_eq!(names(&app.mods), ["c", "d", "a", "b"]);
    // Left at 0, the next Shift+click would have built its run from a row
    // nobody chose.
    assert_eq!(app.sel_anchor, Some(2));
    assert_eq!(sel(&app), vec![2, 3]);
}

#[test]
fn send_to_priority_keeps_the_menu_that_hosts_its_editor() {
    // Both "Send to..." items armed an inline editor and closed the card that
    // draws it, so they did nothing visible - for every row, not just
    // separators - and the armed state then hijacked the next right-click.
    let mut app = nav_app(&["a", "b"]);
    let _ = update(&mut app, Message::OpenModMenu(1));
    let _ = update(&mut app, Message::SendToPriorityStart(1));
    assert_eq!(
        app.menu_mod,
        Some(1),
        "the card holding the editor was dismissed"
    );
    assert!(app.send_priority.is_some());

    let _ = update(&mut app, Message::SendToPriorityChanged("0".to_string()));
    let _ = update(&mut app, Message::SendToPriorityCommit);
    assert_eq!(names(&app.mods), ["b", "a"]);
    assert_eq!(app.menu_mod, None, "the commit is what closes the menu");

    // And closing the menu disarms it, so the next right-click opens a menu.
    let _ = update(&mut app, Message::OpenModMenu(0));
    let _ = update(&mut app, Message::SendToSeparatorStart(0));
    let _ = update(&mut app, Message::CloseMenu);
    assert!(app.send_separator.is_none());
}

#[test]
fn opening_a_menu_freezes_where_it_was_summoned() {
    let mut app = nav_app(&["a", "b"]);
    let _ = update(&mut app, Message::PointerAt(iced::Point::new(300.0, 220.0)));
    let _ = update(&mut app, Message::OpenModMenu(1));
    assert_eq!(app.menu_at, Some(iced::Point::new(300.0, 220.0)));

    // The pointer keeps moving; a menu that followed it could not be aimed at.
    let _ = update(&mut app, Message::PointerAt(iced::Point::new(700.0, 600.0)));
    assert_eq!(app.menu_at, Some(iced::Point::new(300.0, 220.0)));

    // Closing releases it, so a stale point cannot place the next one.
    let _ = update(&mut app, Message::CloseMenu);
    assert_eq!(app.menu_at, None);
}

#[test]
fn a_criterion_cycles_off_only_except_and_back() {
    // Three settings, not two: "only conflicted" and "everything except
    // conflicted" are both questions people ask.
    let mut app = nav_app(&["a"]);
    assert_eq!(app.filters.get(FilterField::Active), Criterion::Off);
    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Active));
    assert_eq!(app.filters.get(FilterField::Active), Criterion::Require);
    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Active));
    assert_eq!(app.filters.get(FilterField::Active), Criterion::Exclude);
    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Active));
    assert_eq!(
        app.filters.get(FilterField::Active),
        Criterion::Off,
        "back to not filtering"
    );
}

#[test]
fn the_match_toggle_flips_and_clear_resets_it() {
    let mut app = nav_app(&["A"]);
    let _ = update_inner(&mut app, Message::ToggleFilterMatch);
    assert!(app.filters.match_any);
    let _ = update_inner(&mut app, Message::ClearFilters);
    assert!(!app.filters.match_any);
}

#[test]
fn changing_a_filter_drops_the_selection_and_any_drag() {
    // The visible set changes underneath every row index they hold.
    let mut app = nav_app(&["a", "b", "c"]);
    app.selected_mods.extend([0, 2]);
    app.drag_state = Some(DragState {
        from: 0,
        gap: 2,
        aimed: true,
    });
    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Conflicted));
    assert!(app.drag_state.is_none());
    // `Conflicted -> only` with no conflict map hides everything, so nothing
    // in the selection may survive it.
    assert!(app.selected_mods.is_empty());
}

/// Filtering does not renumber the rows, so an index kept across it still
/// RESOLVES - it just resolves to a mod that is no longer on screen. The
/// keyboard reads `selected_mod` raw, and `real_selection` falls back to it
/// when the multi-selection is empty, so a focus left on a hidden row aimed
/// Space, Delete and every batch action at a mod the user could not see.
#[test]
fn a_filter_never_leaves_the_keyboard_aimed_at_a_row_it_hid() {
    // Alpha stays visible (disabled); Ivy is enabled, so Active->Exclude hides it.
    let mut app = nav_app(&["Alpha", "Ivy"]);
    app.mods[0].enabled = false;
    app.mods[1].enabled = true;

    // A PLAIN CLICK - the only gesture a mouse user makes. It sets the focus
    // and the anchor and deliberately leaves `selected_mods` empty, which is
    // why clearing only that set was never enough.
    let _ = update_inner(&mut app, Message::SelectMod(1));
    assert_eq!(app.selected_mod, Some(1));
    assert!(
        app.selected_mods.is_empty(),
        "a plain click never populates the set"
    );

    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Active));
    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Active));
    assert_eq!(app.filters.get(FilterField::Active), Criterion::Exclude);
    assert_eq!(
        mod_row_visibility(&app, None),
        vec![true, false],
        "Ivy is off screen"
    );

    assert_eq!(app.selected_mod, None, "the focus went with the row");
    assert_eq!(app.sel_anchor, None, "and so did the shift-select anchor");
    // The proof that matters: the keys that ACT are now inert.
    let _ = update_inner(&mut app, Message::KeyNav(Nav::Toggle));
    assert!(
        app.mods[1].enabled,
        "Space must not toggle a mod that is not drawn"
    );
    let _ = update_inner(&mut app, Message::KeyNav(Nav::Remove));
    assert_ne!(
        app.confirm_remove,
        Some(1),
        "Delete must not arm on a hidden row"
    );
}

#[test]
fn a_filter_never_redirects_a_batch_action_onto_a_hidden_row() {
    let mut app = nav_app(&["Alpha", "Bravo", "Ivy"]);
    app.mods[0].enabled = false;
    app.mods[1].enabled = false;
    app.mods[2].enabled = true;
    // Ctrl+click three rows: the set is full and the focus is on the last.
    app.modifiers = iced::keyboard::Modifiers::CTRL;
    for i in 0..3 {
        let _ = update_inner(&mut app, Message::SelectMod(i));
    }
    app.modifiers = iced::keyboard::Modifiers::default();
    assert_eq!(app.selected_mods.len(), 3);

    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Active));
    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Active));
    // Ivy is hidden. `real_selection` falls back to `selected_mod` when the
    // set is empty, so a stale focus here would aim the batch Remove at the
    // one row nobody can see.
    assert!(
        !real_selection(&app).contains(&2),
        "the hidden row is not a batch target"
    );
}

#[test]
fn folding_a_group_takes_the_focus_with_it() {
    // Folding hides rows exactly like a filter does, through the same path.
    let mut app = nav_app(&["Gear_separator", "under"]);
    // The fold is keyed by DISPLAY name (the "_separator" suffix stripped),
    // which is what the header button sends.
    let key = app.mods[0].display_name().to_string();
    assert_eq!(key, "Gear");
    let _ = update_inner(&mut app, Message::SelectMod(1));
    assert_eq!(app.selected_mod, Some(1));
    let _ = update_inner(&mut app, Message::ToggleCollapse(key));
    assert_eq!(
        mod_row_visibility(&app, None),
        vec![true, false],
        "the group folded"
    );
    assert_eq!(app.selected_mod, None, "the focus did not survive the fold");
}

#[test]
fn select_all_only_takes_what_the_list_is_drawing() {
    let mut app = nav_app(&["Alpha", "Bravo", "Ivy"]);
    app.mods[0].enabled = false;
    app.mods[1].enabled = false;
    app.mods[2].enabled = true;
    app.focus = Pane::Mods;
    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Active));
    let _ = update_inner(&mut app, Message::CycleFilter(FilterField::Active));

    let _ = update_inner(&mut app, Message::SelectAllInFocus);
    // Not `0..mods.len()`: Ctrl+A used to sweep in every hidden row, and the
    // batch Remove then aimed remove_dir_all at all of them.
    assert_eq!(app.selected_mods.len(), 2);
    assert!(
        !app.selected_mods.contains(&2),
        "the hidden row is not selected"
    );
    assert_eq!(
        app.selected_mod,
        Some(0),
        "the focus lands on a row that is drawn"
    );
}

/// A download row dragged onto an insertion strip.
fn dl_row(name: &str) -> DownloadRow {
    DownloadRow {
        name: name.to_string(),
        path: PathBuf::from("/tmp").join(name),
        size: 1,
        version: String::new(),
        mod_name: None,
        mod_id: None,
        game_name: None,
        file_id: None,
        state: DownloadState::Ready,
        downloaded: 1,
        total: 1,
        speed: None,
        hidden: false,
        modified: std::time::SystemTime::UNIX_EPOCH,
    }
}

#[test]
fn dragging_a_download_aims_at_a_gap_and_a_plain_click_does_not() {
    let mut app = nav_app(&["a", "b", "c"]);
    app.downloads = vec![dl_row("Mod.7z")];

    // A press ARMS the drag - it does not commit anything, because the same
    // press is how the row is clicked.
    let _ = update_inner(&mut app, Message::DownloadDragStart(0));
    let d = app.download_drag.as_ref().expect("armed");
    assert!(!d.aimed, "a press alone is not an aim");
    assert_eq!(d.gap, 3, "unaimed, it would land at the end");

    // Releasing without ever crossing a strip is a plain click: no install.
    let _ = update_inner(&mut app, Message::PointerReleased);
    assert!(app.download_drag.is_none());
    assert_eq!(
        app.install_at, None,
        "a click on a download row installs nothing"
    );

    // Now with an aim.
    let _ = update_inner(&mut app, Message::DownloadDragStart(0));
    let _ = update_inner(&mut app, Message::DownloadDragOverGap(1));
    assert!(app.download_drag.as_ref().unwrap().aimed);
    let _ = update_inner(&mut app, Message::DownloadDragDrop);
    assert_eq!(
        app.install_at.as_ref().map(|(gap, _)| *gap),
        Some(1),
        "the drop remembers where it was aimed"
    );
    assert!(app.download_drag.is_none(), "and the drag is over");
}

#[test]
fn a_partial_download_cannot_be_dragged() {
    let mut app = nav_app(&["a"]);
    let mut row = dl_row("Half.7z");
    row.state = DownloadState::Downloading;
    app.downloads = vec![row];
    let _ = update_inner(&mut app, Message::DownloadDragStart(0));
    assert!(
        app.download_drag.is_none(),
        "there is nothing to install out of a partial"
    );
}

#[test]
fn a_gap_means_nothing_under_a_filter_so_the_drop_says_so() {
    let mut app = nav_app(&["a", "b", "c"]);
    app.downloads = vec![dl_row("Mod.7z")];
    app.search = "a".to_string();
    let _ = update_inner(&mut app, Message::DownloadDragStart(0));
    let _ = update_inner(&mut app, Message::DownloadDragOverGap(1));
    let _ = update_inner(&mut app, Message::DownloadDragDrop);
    // The strip between two VISIBLE rows can have any number of hidden rows
    // behind it, so "here" would be a lie. It installs at the end and says
    // so - through the installer, because `ModPicked` sets its own status a
    // moment later and would overwrite anything said here.
    assert_eq!(app.install_at, None);
    assert!(
        app.pending_note
            .as_deref()
            .unwrap_or("")
            .contains("end of the list"),
        "{:?}",
        app.pending_note
    );
}

#[test]
fn saving_morrowind_ini_in_the_window_does_not_block_its_next_plugin_edit() {
    // The INI editor writes the same Morrowind.ini the plugin state is hashed
    // from; the window's own save is not another process's sort.
    let root = temp_portable("morrowind");
    let inst = Instance::portable(root.join("instance"));
    inst.create().unwrap();
    let mut app = app_for_game("morrowind");
    app.games[0].install_path = root.join("game");
    app.games[0].data_path = root.join("game/Data Files");
    let game = app.games[0].clone();
    fs::create_dir_all(&game.data_path).unwrap();
    for name in ["A.esp", "B.esp"] {
        fs::write(game.data_path.join(name), []).unwrap();
    }
    let ini = "[General]\r\n[Game Files]\r\nGameFile0=A.esp\r\nGameFile1=B.esp\r\n";
    fs::write(game.install_path.join("Morrowind.ini"), ini).unwrap();
    app.created = Some(inst.clone());
    app.tab = Tab::Plugins;
    let spec = game.plugin_spec().unwrap();
    app.plugins = compute_plugins(&app);
    let list = app.plugins.clone().unwrap();
    write_plugin_state(&app, &list, &spec).unwrap();

    let _ = update_inner(&mut app, Message::ShowIniEditor);
    {
        let ed = app.ini_editor.as_mut().expect("the editor opened");
        assert_eq!(ed.current, "Morrowind.ini");
        let edited = ed
            .content
            .text()
            .replace("[General]", "[General]\r\nSubtitles=1");
        ed.content = iced::widget::text_editor::Content::with_text(&edited);
        ed.dirty = true;
    }
    let _ = update_inner(&mut app, Message::IniEditorSave);
    assert!(
        !app.ini_editor.as_ref().unwrap().dirty,
        "status={:?}",
        app.status
    );

    let mut next = app.plugins.clone().unwrap();
    assert!(next.set_enabled("B.esp", false));
    write_plugin_state(&app, &next, &spec).unwrap();
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_ini_editor_opens_the_real_morrowind_ini_and_never_reverts_an_outside_write() {
    // A fresh profile used to open an EMPTY buffer, and saving it founded
    // the profile's Morrowind.ini on a stub.
    let root = temp_portable("morrowind");
    let inst = Instance::portable(root.join("instance"));
    inst.create().unwrap();
    let mut app = app_for_game("morrowind");
    app.games[0].install_path = root.join("game");
    app.games[0].data_path = root.join("game/Data Files");
    let game = app.games[0].clone();
    fs::create_dir_all(&game.data_path).unwrap();
    let ini = "[General]\r\n[Game Files]\r\nGameFile0=A.esp\r\n";
    fs::write(game.install_path.join("Morrowind.ini"), ini).unwrap();
    app.created = Some(inst.clone());

    let _ = update_inner(&mut app, Message::ShowIniEditor);
    let ed = app.ini_editor.as_mut().expect("the editor opened");
    assert!(!ed.missing, "status={:?}", app.status);
    assert!(ed.original.contains("GameFile0=A.esp"), "{}", ed.original);

    // `eidos sort` rewrites it while the editor is open.
    let path = inst.active().ini_path("Morrowind.ini");
    fs::write(&path, "[Game Files]\r\nGameFile0=B.esp\r\n").unwrap();
    ed.content = iced::widget::text_editor::Content::with_text("[General]\r\nSubtitles=1\r\n");
    ed.dirty = true;
    let _ = update_inner(&mut app, Message::IniEditorSave);
    assert!(app.ini_editor.as_ref().unwrap().dirty);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "[Game Files]\r\nGameFile0=B.esp\r\n"
    );
    fs::remove_dir_all(root).unwrap();
}

/// An instance with two profiles and a save in the active one.
fn saves_app() -> (App, PathBuf) {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    // A second profile is a directory under profiles/; the copy target only
    // needs it to exist.
    fs::create_dir_all(inst.profile("Second").saves_dir()).unwrap();
    let dir = inst.active().saves_dir();
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("Save1.ess"), b"x").unwrap();
    fs::write(dir.join("Save1.skse"), b"co").unwrap();
    fs::write(dir.join("Save2.ess"), b"y").unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.screen = Screen::Main;
    load_saves(&mut app);
    (app, root)
}

#[test]
fn the_profile_chips_are_read_once_and_follow_every_change() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    fs::create_dir_all(inst.profile("Second").dir()).unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.screen = Screen::Main;

    let (names, active) = cached_profiles(&app);
    assert!(names.contains(&"Default".to_string()) && names.contains(&"Second".to_string()));
    assert_eq!(active, "Default");
    // Cached: a change on disk alone must NOT be picked up, or the memo is
    // not doing anything.
    fs::create_dir_all(app.created.as_ref().unwrap().profile("Third").dir()).unwrap();
    assert_eq!(cached_profiles(&app).0.len(), 2, "still memoised");

    // But a profile message drops it, whichever branch the handler takes -
    // delete and rename do not bump the view generation.
    let _ = update_inner(&mut app, Message::ProfileDeleteCommit("Second".into()));
    let (names, _) = cached_profiles(&app);
    assert!(
        names.contains(&"Third".to_string()),
        "the memo fell: {names:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_mod_page_that_is_not_a_web_link_is_refused_before_it_is_stored() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    fs::create_dir_all(root.join("mods/M")).unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.mods = vec![ModEntry {
        name: "M".into(),
        enabled: true,
        path: root.join("mods/M"),
        unmanaged: false,
    }];
    app.screen = Screen::Main;
    app.info_mod = Some(0);

    // Refused at the SAVE, not at the click that opens it: a value that
    // cannot be opened must not be storable, or the menu entry becomes a
    // dead end that looks live.
    app.url_edit = "file:///etc/passwd".to_string();
    let _ = update_inner(&mut app, Message::ModUrlSave);
    assert!(app.status.as_deref().unwrap_or("").contains("http"));
    assert_eq!(app.created.as_ref().unwrap().mod_meta("M").url(), None);

    app.url_edit = "https://github.com/me/mod".to_string();
    let _ = update_inner(&mut app, Message::ModUrlSave);
    assert_eq!(
        app.created.as_ref().unwrap().mod_meta("M").url().as_deref(),
        Some("https://github.com/me/mod")
    );
    let _ = fs::remove_dir_all(&root);
}

/// A collection state holding a revision built from the captured payload.
/// `mods` is (folder, mod id, extra `meta.ini` lines), `downloads` is the
/// file ids to leave a WHOLE archive for.
fn collection_app_with(
    mods: &[(&str, u64, &str)],
    downloads: &[u64],
    partial: &[u64],
) -> (App, PathBuf) {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    for (name, mod_id, extra) in mods {
        let dir = root.join("mods").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("meta.ini"),
            format!("[General]\nmodid={mod_id}\n{extra}"),
        )
        .unwrap();
    }
    let dl = inst.downloads_dir();
    fs::create_dir_all(&dl).unwrap();
    for file_id in downloads.iter().chain(partial) {
        fs::write(
            dl.join(format!("a{file_id}.7z.meta")),
            format!(
                "[General]\ngameName=SkyrimSE\nmodID={}\nfileID={file_id}\n",
                captured_revision()
                    .mods
                    .iter()
                    .find(|m| m.file_id == *file_id)
                    .map(|m| m.mod_id)
                    .unwrap_or(1)
            ),
        )
        .unwrap();
    }
    // Whole: the archive is there and nothing is still arriving beside it.
    for file_id in downloads {
        fs::write(dl.join(format!("a{file_id}.7z")), b"x").unwrap();
    }
    // Interrupted: `eidos nxm` wrote the sidecar before the first byte and
    // left it behind when the transfer died.
    for file_id in partial {
        fs::write(dl.join(format!("a{file_id}.7z.unfinished")), b"x").unwrap();
    }
    let mut app = app_for_game("skyrimse");
    app.mods = mods
        .iter()
        .map(|(n, _, _)| ModEntry {
            name: (*n).to_string(),
            enabled: true,
            path: root.join("mods").join(n),
            unmanaged: false,
        })
        .collect();
    app.created = Some(inst);
    app.screen = Screen::Main;
    refresh_meta_cache(&mut app);
    (app, root)
}

fn collection_app(mods: &[(&str, u64)], downloads: &[u64]) -> (App, PathBuf) {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    for (name, mod_id) in mods {
        let dir = root.join("mods").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("meta.ini"), format!("[General]\nmodid={mod_id}\n")).unwrap();
    }
    let dl = inst.downloads_dir();
    fs::create_dir_all(&dl).unwrap();
    for file_id in downloads {
        fs::write(dl.join(format!("a{file_id}.7z")), b"x").unwrap();
        fs::write(
            dl.join(format!("a{file_id}.7z.meta")),
            format!(
                "[General]\ngameName=SkyrimSE\nmodID={}\nfileID={file_id}\n",
                captured_revision()
                    .mods
                    .iter()
                    .find(|m| m.file_id == *file_id)
                    .map(|m| m.mod_id)
                    .unwrap_or(1)
            ),
        )
        .unwrap();
    }
    let mut app = app_for_game("skyrimse");
    app.mods = mods
        .iter()
        .map(|(n, _)| ModEntry {
            name: (*n).to_string(),
            enabled: true,
            path: root.join("mods").join(n),
            unmanaged: false,
        })
        .collect();
    app.created = Some(inst);
    app.screen = Screen::Main;
    refresh_meta_cache(&mut app);
    (app, root)
}

#[test]
fn a_collection_member_is_matched_against_what_the_instance_already_has() {
    let rev = captured_revision();
    // First member installed by mod id, second downloaded by file id, the
    // rest missing.
    let (first, second) = (rev.mods[0].mod_id, rev.mods[1].file_id);
    let (mut app, root) = collection_app(&[("Karthwasten", first)], &[second]);
    app.collection = Some(CollectionState {
        install_check: None,
        runtime: None,
        link: String::new(),
        revision: Some(rev),
        states: Vec::new(),
        loading: false,
        error: None,
        confirm_fetch: false,
        asked: std::collections::HashSet::new(),
        walk: None,
        ..Default::default()
    });
    recompute_collection_states(&mut app);

    let st = &app.collection.as_ref().unwrap().states;
    assert_eq!(
        st[0],
        MemberState::Unverified,
        "a mod id does not identify the requested file"
    );
    assert_eq!(
        st[1],
        MemberState::Downloaded,
        "matched on the exact file id"
    );
    assert!(st[2..].iter().all(|s| *s == MemberState::Missing));
    let _ = fs::remove_dir_all(&root);
}

/// The three things the join used to get wrong, each of which told the user
/// something specific and false.
#[test]
fn the_join_does_not_claim_more_than_it_knows() {
    let rev = captured_revision();
    let (first, second) = (rev.mods[0].mod_id, rev.mods[1].file_id);
    let want = rev.mods[0].version.clone();
    assert!(!want.is_empty(), "the fixture must pin a version");

    // (1) A mod id from ANOTHER game's page is not this member. Nexus ids
    //     are per game, so a bare id is ambiguous across them.
    let (mut app, root) =
        collection_app_with(&[("Elsewhere", first, "gameName=Skyrim\n")], &[], &[second]);
    let state = |app: &mut App| {
        app.collection = Some(CollectionState {
            install_check: None,
            runtime: None,
            link: String::new(),
            revision: Some(captured_revision()),
            states: Vec::new(),
            loading: false,
            error: None,
            confirm_fetch: false,
            asked: std::collections::HashSet::new(),
            walk: None,
            ..Default::default()
        });
        recompute_collection_states(app);
        app.collection.as_ref().unwrap().states.clone()
    };
    let st = state(&mut app);
    assert_eq!(st[0], MemberState::Missing, "another game's mod id");
    // (2) A sidecar beside an UNFINISHED transfer is not a download. It is
    //     written before the first byte and survives a failure.
    assert_eq!(st[1], MemberState::Missing, "the archive never arrived");
    let _ = fs::remove_dir_all(&root);

    // (3) An outdated copy is not the version the collection asks for.
    let (mut app, root) = collection_app_with(
        &[("Outdated", first, "gameName=SkyrimSE\nversion=0.0.1-old\n")],
        &[],
        &[],
    );
    let st = state(&mut app);
    assert_eq!(st[0], MemberState::OtherVersion);
    let _ = fs::remove_dir_all(&root);

    // A Skyrim VR install records the SE domain's mods as `SkyrimVR`: still
    // this member's mod, not another game's.
    let (mut app, root) = collection_app_with(
        &[("Vr", first, "gameName=SkyrimVR\nversion=0.0.1-old\n")],
        &[],
        &[],
    );
    let st = state(&mut app);
    assert_eq!(st[0], MemberState::OtherVersion);
    let _ = fs::remove_dir_all(&root);

    // A matching version alone cannot verify the requested file.
    let (mut app, root) = collection_app_with(
        &[(
            "Right",
            first,
            &format!("gameName=SkyrimSE\nversion={want}\n"),
        )],
        &[],
        &[],
    );
    let st = state(&mut app);
    assert_eq!(st[0], MemberState::Unverified);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn async_results_do_not_mutate_another_instance_or_collection_request() {
    let (mut app, root) = list_app(&["Personal"]);
    let inst = app.created.clone().unwrap();
    let path = inst.meta_path("Personal");
    fs::write(&path, "[General]\nmodid=42\nendorsed=0\n").unwrap();
    let _ = update_inner(
        &mut app,
        Message::ModEndorsed(root.join("other-instance"), "Personal".into(), 42, Ok(true)),
    );
    let _ = update_inner(
        &mut app,
        Message::ModEndorsed(root.clone(), "Personal".into(), 99, Ok(true)),
    );
    assert!(!inst.mod_meta("Personal").endorsed());
    let _ = update_inner(
        &mut app,
        Message::CollectionFetched(
            root.join("other-instance"),
            "old-request".into(),
            Ok(captured_revision()),
        ),
    );
    assert!(app.collection.is_none());
    let _ = update_inner(&mut app, Message::ShowCollection(String::new()));
    app.collection.as_mut().unwrap().loading = true;
    let _ = update_inner(
        &mut app,
        Message::CollectionLinkChanged("current-request".into()),
    );
    let _ = update_inner(
        &mut app,
        Message::CollectionFetched(root.clone(), "old-request".into(), Ok(captured_revision())),
    );
    assert!(app.collection.as_ref().unwrap().revision.is_none());
    assert!(!app.collection.as_ref().unwrap().loading);
    let names = BTreeSet::new();
    let snapshot = SortFingerprint {
        game: "skyrimse".into(),
        profile: "Default".into(),
        names,
        instance: Some(root.clone()),
        epoch: app.archive_epoch.get(),
    };
    let _ = update_inner(
        &mut app,
        Message::PluginsSorted(Ok((
            SortFingerprint {
                instance: Some(root.join("other-instance")),
                ..snapshot.clone()
            },
            vec![],
            Err("unused report".into()),
        ))),
    );
    assert!(app
        .status
        .as_deref()
        .unwrap_or_default()
        .contains("Discarded"));
    plugin_state_changed(&app);
    let _ = update_inner(
        &mut app,
        Message::PluginsSorted(Ok((snapshot, vec![], Err("unused report".into())))),
    );
    assert!(app
        .status
        .as_deref()
        .unwrap_or_default()
        .contains("Discarded"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn metadata_actions_preserve_unreadable_content_and_invalidate_ini_views() {
    let (mut app, root) = list_app(&["Personal"]);
    let inst = app.created.clone().unwrap();
    let path = inst.meta_path("Personal");
    fs::write(&path, [0xff, 0xfe, 0xfd]).unwrap();
    let _ = update_inner(
        &mut app,
        Message::ModTracked(root.clone(), "Personal".into(), 42, Ok(true)),
    );
    assert_eq!(fs::read(&path).unwrap(), [0xff, 0xfe, 0xfd]);
    assert_eq!(
        app.status.as_deref(),
        Some(t("status_track_meta_unreadable"))
    );
    fs::write(&path, "[General]\nmodid=42\n").unwrap();
    let epoch = app.archive_epoch.get();
    let _ = update_inner(&mut app, Message::ToggleIniTweak(0, "Skyrim.ini".into()));
    assert_eq!(inst.mod_meta("Personal").ini_tweaks(), &["Skyrim.ini"]);
    assert!(app.archive_epoch.get() > epoch);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn mod_information_shows_generated_receipts_and_input_drift() {
    let (mut app, root) = list_app(&["Input", "Output"]);
    let inst = app.created.clone().unwrap();
    inst.save_modlist(&app.mods).unwrap();
    let run = inst
        .begin_tool_run("Test Generator", None, &["generator".into()], &[])
        .unwrap();
    fs::write(inst.overwrite_dir().join("generated.txt"), b"output").unwrap();
    inst.finish_tool_run(run).unwrap();
    inst.overwrite_into_mod("Output").unwrap();
    let _ = update(&mut app, Message::ShowModInfo(1));
    assert!(app.info_provenance.contains("Test Generator"));
    assert!(
        app.info_provenance.contains("Recorded inputs unchanged"),
        "{}",
        app.info_provenance
    );
    let mut meta = inst.mod_meta("Input");
    meta.set("version", "changed");
    meta.write(&inst.meta_path("Input")).unwrap();
    let _ = update(&mut app, Message::ShowModInfo(1));
    assert!(app.info_provenance.contains("Inputs changed"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn collection_matching_uses_every_exact_merged_source_and_rejects_same_version_files() {
    let mut rev = captured_revision();
    rev.mods[1].mod_id = rev.mods[0].mod_id;
    let id = rev.mods[0].mod_id;
    let file = rev.mods[0].file_id;
    let extra = format!("gameName=SkyrimSE\nversion=2.1\n[installedFiles]\n1\\modid={id}\n1\\fileid={file}\n2\\modid=999\n2\\fileid=123\nsize=2\n");
    let (mut app, root) = collection_app_with(&[("Merged", id, &extra)], &[], &[]);
    app.collection = Some(CollectionState {
        install_check: None,
        runtime: None,
        revision: Some(rev),
        link: String::new(),
        states: Vec::new(),
        loading: false,
        error: None,
        confirm_fetch: false,
        asked: HashSet::new(),
        walk: None,
        ..Default::default()
    });
    recompute_collection_states(&mut app);
    assert_eq!(
        app.collection.as_ref().unwrap().states[..2],
        [MemberState::Installed, MemberState::OtherVersion]
    );
    app.collection
        .as_mut()
        .unwrap()
        .revision
        .as_mut()
        .unwrap()
        .mods[0]
        .mod_id = 999;
    app.collection
        .as_mut()
        .unwrap()
        .revision
        .as_mut()
        .unwrap()
        .mods[0]
        .file_id = 123;
    recompute_collection_states(&mut app);
    assert_eq!(
        app.collection.as_ref().unwrap().states[0],
        MemberState::Installed
    );
    app.meta_cache.get_mut("Merged").unwrap().install_warning = Some("Missing source".into());
    recompute_collection_states(&mut app);
    assert_eq!(
        app.collection.as_ref().unwrap().states[0],
        MemberState::Unverified
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn one_click_asks_for_a_capped_batch_not_the_whole_collection() {
    use crate::update::{next_fetch_batch, FETCH_BATCH};
    let mut rev = captured_revision();
    // Twenty missing members - a modest collection by Nexus standards, and
    // twenty `eidos nxm` children would be twenty processes at once.
    let one = rev.mods[0].clone();
    rev.mods = (0..20u64)
        .map(|i| eidos_nexus::collections::CollectionMod {
            mod_id: 1000 + i,
            file_id: 2000 + i,
            ..one.clone()
        })
        .collect();
    let states = vec![MemberState::Missing; rev.mods.len()];
    let mut asked = std::collections::HashSet::new();

    let (batch, left) = next_fetch_batch(&rev, &states, &asked, FETCH_BATCH);
    assert_eq!(batch.len(), FETCH_BATCH, "capped");
    assert_eq!(
        left,
        20 - FETCH_BATCH,
        "and it says how many are behind them"
    );

    // Clicking again advances instead of restarting the same few: the first
    // batch is still `Missing` (its downloads are running), so only `asked`
    // can tell them apart.
    asked.extend(batch.iter().map(|(_, f, _)| *f));
    let (second, _) = next_fetch_batch(&rev, &states, &asked, FETCH_BATCH);
    assert_eq!(second.len(), FETCH_BATCH);
    assert!(
        second
            .iter()
            .all(|(_, f, _)| !batch.iter().any(|(_, g, _)| g == f)),
        "no overlap with the first batch"
    );

    // And the tail is short rather than wrapping.
    asked.extend(rev.mods.iter().map(|m| m.file_id).take(18));
    let (tail, left) = next_fetch_batch(&rev, &states, &asked, FETCH_BATCH);
    assert_eq!(tail.len(), 2);
    assert_eq!(left, 0);
}

#[test]
fn fetching_the_missing_members_takes_two_clicks() {
    let (mut app, root) = collection_app(&[], &[]);
    let rev = captured_revision();
    app.collection = Some(CollectionState {
        install_check: None,
        runtime: None,
        link: String::new(),
        revision: Some(rev),
        states: Vec::new(),
        loading: false,
        error: None,
        confirm_fetch: false,
        asked: std::collections::HashSet::new(),
        walk: None,
        ..Default::default()
    });
    recompute_collection_states(&mut app);
    assert!(
        app.collection
            .as_ref()
            .unwrap()
            .states
            .iter()
            .all(|s| *s == MemberState::Missing),
        "the fixture instance has none of them"
    );

    // First click arms and spawns nothing.
    let _ = update_inner(&mut app, Message::CollectionFetchMissing);
    assert!(app.collection.as_ref().unwrap().confirm_fetch);
    assert!(
        app.collection.as_ref().unwrap().asked.is_empty(),
        "nothing started yet"
    );

    // And any other action disarms it, so a stray click cannot start a
    // dozen transfers a minute later.
    let _ = update_inner(&mut app, Message::CollectionLinkChanged("x".to_string()));
    assert!(!app.collection.as_ref().unwrap().confirm_fetch);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_member_already_asked_for_is_not_asked_for_twice() {
    let (mut app, root) = collection_app(&[], &[]);
    let rev = captured_revision();
    let all: Vec<u64> = rev.mods.iter().map(|m| m.file_id).collect();
    app.collection = Some(CollectionState {
        install_check: None,
        runtime: None,
        link: String::new(),
        revision: Some(rev),
        states: Vec::new(),
        loading: false,
        error: None,
        confirm_fetch: false,
        // Every member already started. A download in flight leaves its
        // member `missing` until the sidecar lands, so without this set the
        // pane would spawn the same transfers again on the next click.
        asked: all.into_iter().collect(),
        walk: None,
        ..Default::default()
    });
    recompute_collection_states(&mut app);

    let _ = update_inner(&mut app, Message::CollectionFetchMissing);
    assert!(
        !app.collection.as_ref().unwrap().confirm_fetch,
        "nothing to confirm"
    );
    let s = app.status.clone().unwrap_or_default();
    assert!(s.contains("already started"), "{s}");
    assert!(s.contains("Look up again"), "and how to retry: {s}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn walk_opens_the_next_member_once_the_awaited_file_lands() {
    use MemberState::{Downloaded, Installed, Missing};
    let rev = captured_revision();
    let m0 = &rev.mods[0];
    let mut w = CollectionWalk {
        queue: vec![0, 2],
        at: 0,
        seen: HashSet::new(),
    };
    assert_eq!(
        walk_step(&mut w, &rev, &[Missing, Installed, Missing], &[]),
        WalkStep::Wait
    );
    assert_eq!(
        walk_step(
            &mut w,
            &rev,
            &[Downloaded, Installed, Missing],
            &[(m0.mod_id, m0.file_id)]
        ),
        WalkStep::Open(2)
    );
    assert_eq!(
        walk_step(&mut w, &rev, &[Downloaded, Installed, Downloaded], &[]),
        WalkStep::Done
    );
}

#[test]
fn walk_flags_a_different_file_of_the_same_mod_and_keeps_waiting() {
    let rev = captured_revision();
    let m0 = &rev.mods[0];
    let mut w = CollectionWalk {
        queue: vec![0],
        at: 0,
        seen: HashSet::new(),
    };
    let got = m0.file_id + 1;
    assert_eq!(
        walk_step(&mut w, &rev, &[MemberState::Missing], &[(m0.mod_id, got)]),
        WalkStep::Wrong {
            want: m0.file_id,
            got
        }
    );
    assert_eq!(w.at, 0);
}

#[test]
fn walk_queues_missing_required_members_only() {
    use MemberState::{Installed, Missing};
    // rev.mods: 0 required, 1 optional, 2 required, 3 required
    let mut rev = captured_revision();
    rev.mods.push(rev.mods[0].clone());
    rev.mods[1].optional = true;
    assert_eq!(
        walk_queue(&rev, &[Missing, Missing, Installed, Missing]),
        [0, 3]
    );
}

/// The tick end to end, on the two steps that open nothing: a wrong file is
/// named and holds the counter, and the last file landing ends the walk.
#[test]
fn the_walk_names_a_wrong_file_then_offers_the_install_when_the_last_one_lands() {
    let rev = captured_revision();
    let (mod_id, want) = (rev.mods[2].mod_id, rev.mods[2].file_id);
    let (mut app, root) = collection_app(&[], &[]);
    app.collection = Some(CollectionState {
        install_check: None,
        runtime: None,
        link: String::new(),
        revision: Some(rev),
        states: Vec::new(),
        loading: false,
        error: None,
        confirm_fetch: false,
        asked: HashSet::new(),
        walk: Some(CollectionWalk {
            queue: vec![2],
            at: 0,
            seen: HashSet::new(),
        }),
        ..Default::default()
    });
    let dl = app.created.as_ref().unwrap().downloads_dir();
    let land = |name: &str, file_id: u64| {
        fs::write(dl.join(name), b"x").unwrap();
        fs::write(
            dl.join(format!("{name}.meta")),
            format!("[General]\ngameName=SkyrimSE\nmodID={mod_id}\nfileID={file_id}\n"),
        )
        .unwrap();
    };

    land("newest.7z", want + 1);
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert_eq!(
        app.status,
        Some(tf(
            "collection_walk_wrong",
            &[("want", &want), ("got", &(want + 1))]
        ))
    );
    assert_eq!(
        app.collection.as_ref().unwrap().walk.as_ref().unwrap().at,
        0
    );

    land("pinned.7z", want);
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.collection.as_ref().unwrap().walk.is_none());
    assert_eq!(app.status, Some(tf("collection_walk_done", &[("n", &1)])));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_empty_link_opens_browse_and_a_link_opens_the_collection() {
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::ShowCollection(String::new()));
    let c = app.collection.as_ref().unwrap();
    assert_eq!(c.pane, CollectionPane::Browse);
    assert!(!c.browse.loading, "no instance, no request");
    assert_eq!(
        c.browse.result.as_ref().unwrap().as_ref().unwrap_err(),
        t("status_open_instance_first")
    );
    let link = "nxm://skyrimspecialedition/collections/rqhcxy/revisions/latest".to_string();
    let _ = update_inner(&mut app, Message::ShowCollection(link));
    assert_eq!(app.collection.as_ref().unwrap().pane, CollectionPane::Link);
}

#[test]
fn picking_a_tile_loads_it_through_the_link_path() {
    let (mut app, root) = collection_app(&[], &[]);
    let _ = update_inner(&mut app, Message::ShowCollection(String::new()));
    app.collection.as_mut().unwrap().browse.result =
        Some(Ok(eidos_nexus::collections::CollectionSearch {
            tiles: vec![browse_tile("abc123")],
            total: 1,
            hidden: 0,
        }));
    let _ = update_inner(&mut app, Message::CollectionBrowsePick(7));
    assert_eq!(
        app.collection.as_ref().unwrap().pane,
        CollectionPane::Browse,
        "out of range does nothing"
    );
    let _ = update_inner(&mut app, Message::CollectionBrowsePick(0));
    let c = app.collection.as_ref().unwrap();
    assert_eq!(c.pane, CollectionPane::Link);
    assert_eq!(
        c.link,
        "nxm://skyrimspecialedition/collections/abc123/revisions/latest"
    );
    // CollectionFetch ran past the link parse and the game guard.
    assert!(
        c.loading || c.error.as_deref() == Some(t("status_connect_nexus_first_short")),
        "{:?}",
        c.error
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_browse_answer_for_another_query_sort_or_instance_is_dropped() {
    use eidos_nexus::collections::{CollectionSearch, CollectionSort};
    let (mut app, root) = collection_app(&[], &[]);
    let _ = update_inner(&mut app, Message::ShowCollection(String::new()));
    app.collection.as_mut().unwrap().browse.result = None;
    let reply = |instance: PathBuf, query: &str, sort| Message::CollectionBrowseFetched {
        instance,
        query: query.into(),
        sort,
        result: Ok(CollectionSearch {
            tiles: vec![browse_tile("abc123")],
            total: 1,
            hidden: 0,
        }),
    };
    let _ = update_inner(
        &mut app,
        reply(root.join("other"), "", CollectionSort::Downloads),
    );
    let _ = update_inner(
        &mut app,
        reply(root.clone(), "cities", CollectionSort::Downloads),
    );
    let _ = update_inner(&mut app, reply(root.clone(), "", CollectionSort::Updated));
    assert!(app.collection.as_ref().unwrap().browse.result.is_none());
    let _ = update_inner(&mut app, reply(root.clone(), "", CollectionSort::Downloads));
    assert!(
        matches!(&app.collection.as_ref().unwrap().browse.result, Some(Ok(s)) if s.tiles.len() == 1)
    );
    assert!(is_ambient(
        &app,
        &reply(root.clone(), "", CollectionSort::Downloads)
    ));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn only_a_failed_nexus_answer_says_nexus_did_not_send_the_list() {
    use eidos_nexus::collections::CollectionSort;
    let (mut app, root) = collection_app(&[], &[]);
    let error = |app: &App| {
        app.collection
            .as_ref()
            .unwrap()
            .browse
            .result
            .as_ref()
            .unwrap()
            .clone()
            .unwrap_err()
    };
    // No account in the scratch env: nothing was sent, so nothing failed.
    let _ = update_inner(&mut app, Message::ShowCollection(String::new()));
    assert_eq!(error(&app), t("status_connect_nexus_first_short"));
    let _ = update_inner(
        &mut app,
        Message::CollectionBrowseFetched {
            instance: root.clone(),
            query: String::new(),
            sort: CollectionSort::Downloads,
            result: Err("Nexus answered 500".into()),
        },
    );
    assert_eq!(
        error(&app),
        tf(
            "collection_browse_failed",
            &[("error", &"Nexus answered 500")]
        )
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn typing_a_query_releases_a_search_in_flight() {
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::ShowCollection(String::new()));
    app.collection.as_mut().unwrap().browse.loading = true;
    let _ = update_inner(
        &mut app,
        Message::CollectionBrowseQueryChanged("cit".into()),
    );
    let c = app.collection.as_ref().unwrap();
    assert!(!c.browse.loading);
    assert_eq!(c.browse.query, "cit");
}

#[test]
fn preview_results_cannot_replace_a_newer_selection_or_changed_file() {
    let (mut app, root) = data_app(&[("old.txt", "old"), ("new.txt", "new")], &[]);
    let old = app.mods[0].path.join("old.txt");
    let new = app.mods[0].path.join("new.txt");
    let _ = update_inner(&mut app, Message::PreviewFile(old.clone()));
    let first = app.preview_pending.as_ref().unwrap().id;
    let _ = update_inner(&mut app, Message::PreviewFile(new.clone()));
    let second = app.preview_pending.as_ref().unwrap().id;
    let _ = update_inner(&mut app, Message::PreviewReady(first, build_preview(&old)));
    assert_eq!(app.preview_pending.as_ref().unwrap().id, second);
    assert_eq!(app.preview.as_ref().unwrap().path(), new);
    let decoded = build_preview(&new);
    fs::write(&new, "changed after decoding").unwrap();
    let _ = update_inner(&mut app, Message::PreviewReady(second, decoded));
    assert!(app.preview.is_none());
    assert!(app.status.as_deref().unwrap().contains("changed"));
    let _ = update_inner(&mut app, Message::PreviewFile(old.clone()));
    let third = app.preview_pending.as_ref().unwrap().id;
    let _ = update_inner(&mut app, Message::ClosePreview);
    let _ = update_inner(&mut app, Message::PreviewReady(third, build_preview(&old)));
    assert!(app.preview.is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn cached_dds_selection_rejects_replaced_loose_files_and_archives() {
    let (mut app, root) = data_app(&[], &[]);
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
    bytes[148..].copy_from_slice(&[255, 0, 0, 255]);
    for (archived, change_view) in [(false, false), (true, false), (false, true), (true, true)] {
        let path = root.join(if archived {
            "textures.bsa"
        } else {
            "texture.dds"
        });
        fs::write(&path, &bytes).unwrap();
        let content = file_preview::from_bytes(
            if archived {
                Path::new("texture.dds")
            } else {
                &path
            },
            bytes.clone(),
            false,
        );
        assert!(matches!(content, Preview::Dds { .. }));
        let decoded = if archived {
            Preview::Archive {
                source: archive_conflicts::MemberSource {
                    path: path.clone(),
                    member: "texture.dds".into(),
                    identity: eidos_conflicts::archive_identity(&path).unwrap(),
                },
                content: Box::new(content),
            }
        } else {
            content
        };
        let _ = update_inner(&mut app, Message::PreviewFile(path.clone()));
        let id = app.preview_pending.as_ref().unwrap().id;
        let _ = file_preview::complete(&mut app, id, decoded);
        let cached = app.preview.clone().unwrap();
        // The cached pixels belong to the old source, even if a new control
        // request starts after its replacement has already finished.
        if change_view {
            bump_views(&app);
        } else {
            fs::write(&path, b"replacement source").unwrap();
        }
        let _ = update_inner(
            &mut app,
            Message::PreviewDdsSelection(dds_preview::Selection {
                channel: dds_preview::Channel::Alpha,
                ..Default::default()
            }),
        );
        let id = app.preview_pending.as_ref().unwrap().id;
        let _ = file_preview::complete(&mut app, id, cached);
        assert!(
            app.preview.is_none(),
            "accepted stale DDS pixels; archived={archived}"
        );
        assert!(app.status.as_deref().unwrap().contains("changed"));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_divider_resizes_the_panes_and_refuses_to_collapse_one() {
    let mut app = app_for_game("skyrimse");
    app.window = iced::Size::new(1000.0, 800.0);
    let before = app.split;

    // Moving the pointer without grabbing must not move anything: the
    // divider is a handle, not a hover target.
    let _ = update_inner(&mut app, Message::PointerAt(iced::Point::new(300.0, 400.0)));
    assert_eq!(app.split, before, "the pointer alone must not resize");

    let _ = update_inner(&mut app, Message::SplitGrab);
    let _ = update_inner(&mut app, Message::PointerAt(iced::Point::new(300.0, 400.0)));
    assert!((app.split - 0.3).abs() < 0.001, "split={}", app.split);

    // Dragged past the edge, both panes must survive: a pane at zero width
    // takes the divider with it and there is no way to get either back.
    let _ = update_inner(
        &mut app,
        Message::PointerAt(iced::Point::new(-500.0, 400.0)),
    );
    assert_eq!(app.split, 0.15);
    let _ = update_inner(
        &mut app,
        Message::PointerAt(iced::Point::new(5000.0, 400.0)),
    );
    assert_eq!(app.split, 0.85);

    // Releasing stops the drag and hands the value to the preferences, which
    // is what makes it survive a restart.
    let _ = update_inner(&mut app, Message::PointerReleased);
    assert!(!app.split_drag);
    assert_eq!(app.prefs.split, 0.85);

    // And a pointer move after release is inert again.
    let _ = update_inner(&mut app, Message::PointerAt(iced::Point::new(100.0, 400.0)));
    assert_eq!(app.split, 0.85);
}

#[test]
fn a_backup_is_inert_and_can_be_restored_over_the_mod_it_came_from() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let modd = root.join("mods").join("Armour");
    fs::create_dir_all(modd.join("Meshes")).unwrap();
    fs::write(modd.join("Meshes").join("a.nif"), b"original").unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.screen = Screen::Main;
    reload_mods(&mut app);

    let i = app.mods.iter().position(|m| m.name == "Armour").unwrap();
    let _ = update_inner(&mut app, Message::ModBackup(i));
    assert!(root
        .join("mods")
        .join("Armour_backup")
        .join("Meshes")
        .join("a.nif")
        .is_file());

    // Inert: it contributes nothing to the game, whatever modlist.txt says.
    let backup = app
        .mods
        .iter()
        .find(|m| m.name == "Armour_backup")
        .expect("in the list");
    assert!(backup.is_backup());
    assert!(!backup.is_active(), "a backup must never reach the game");

    // A second backup does not replace the first - that would lose the very
    // state somebody took a backup to keep.
    let i = app.mods.iter().position(|m| m.name == "Armour").unwrap();
    let _ = update_inner(&mut app, Message::ModBackup(i));
    assert!(
        root.join("mods").join("Armour_backup2").is_dir(),
        "status={:?}",
        app.status
    );

    // Now break the mod, and restore.
    fs::write(modd.join("Meshes").join("a.nif"), b"broken").unwrap();
    let b = app
        .mods
        .iter()
        .position(|m| m.name == "Armour_backup")
        .unwrap();
    let _ = update_inner(&mut app, Message::ModRestoreBackup(b));
    assert_eq!(
        fs::read(modd.join("Meshes").join("a.nif")).unwrap(),
        b"broken",
        "one click arms"
    );
    let _ = update_inner(
        &mut app,
        Message::ConfirmModRestoreBackup("Armour_backup".to_string()),
    );
    assert_eq!(
        fs::read(modd.join("Meshes").join("a.nif")).unwrap(),
        b"original",
        "status={:?} error={:?}",
        app.status,
        app.error
    );
    // And the scratch directory the restore used is gone.
    assert!(!root.join("mods").join("Armour.eidos-restoring").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn renaming_a_file_replaces_the_name_and_never_overwrites() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let modd = root.join("mods").join("Armour");
    fs::create_dir_all(modd.join("Meshes")).unwrap();
    fs::write(modd.join("Meshes").join("a.nif"), b"a").unwrap();
    fs::write(modd.join("Meshes").join("taken.nif"), b"b").unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.mods = vec![ModEntry {
        name: "Armour".to_string(),
        enabled: true,
        path: modd.clone(),
        unmanaged: false,
    }];
    app.screen = Screen::Main;

    let _ = update_inner(
        &mut app,
        Message::FiletreeRenameStart(0, "Meshes/a.nif".to_string()),
    );
    // The box holds the NAME, not the path - editing directories in a rename
    // box is a move, which this is not.
    assert_eq!(app.tree_rename_text, "a.nif");

    let _ = update_inner(
        &mut app,
        Message::FiletreeRenameChanged("b.nif".to_string()),
    );
    let _ = update_inner(&mut app, Message::FiletreeRenameCommit);
    assert!(
        modd.join("Meshes").join("b.nif").is_file(),
        "status={:?} error={:?}",
        app.status,
        app.error
    );
    assert!(!modd.join("Meshes").join("a.nif").exists());

    // Never over something already there: fs::rename would replace it in
    // silence, and this is a mod's own contents.
    let _ = update_inner(
        &mut app,
        Message::FiletreeRenameStart(0, "Meshes/b.nif".to_string()),
    );
    let _ = update_inner(
        &mut app,
        Message::FiletreeRenameChanged("taken.nif".to_string()),
    );
    let _ = update_inner(&mut app, Message::FiletreeRenameCommit);
    assert!(
        modd.join("Meshes").join("b.nif").is_file(),
        "the rename was refused"
    );
    assert_eq!(
        fs::read(modd.join("Meshes").join("taken.nif")).unwrap(),
        b"b"
    );
    assert!(app.error.is_some());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn deleting_from_the_filetree_takes_two_clicks() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let modd = root.join("mods").join("Armour");
    fs::create_dir_all(modd.join("Meshes")).unwrap();
    fs::write(modd.join("Meshes").join("a.nif"), b"a").unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.mods = vec![ModEntry {
        name: "Armour".to_string(),
        enabled: true,
        path: modd.clone(),
        unmanaged: false,
    }];
    app.screen = Screen::Main;

    let _ = update_inner(
        &mut app,
        Message::FiletreeDelete(0, "Meshes/a.nif".to_string()),
    );
    assert!(
        modd.join("Meshes").join("a.nif").is_file(),
        "one click only arms"
    );
    assert!(app.tree_delete_armed.is_some());

    // And any other action disarms it, like every other confirmation here.
    let _ = update_inner(&mut app, Message::Refresh);
    assert!(app.tree_delete_armed.is_none());
    assert!(modd.join("Meshes").join("a.nif").is_file());

    let _ = update_inner(
        &mut app,
        Message::FiletreeDelete(0, "Meshes/a.nif".to_string()),
    );
    let _ = update_inner(
        &mut app,
        Message::ConfirmFiletreeDelete("Armour".to_string(), "Meshes/a.nif".to_string()),
    );
    assert!(!modd.join("Meshes").join("a.nif").exists());
    let _ = fs::remove_dir_all(&root);
}

/// The View button no longer resolves its path while the row is drawn, so the
/// symlink refusal has to happen on the click instead, before anything reads.
#[test]
fn a_filetree_preview_is_resolved_on_the_click_and_refuses_a_symlink() {
    let root = temp_portable("skyrimse");
    let modd = root.join("mods").join("Armour");
    let outside = root.join("elsewhere");
    fs::create_dir_all(modd.join("Meshes")).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(modd.join("Meshes").join("a.nif"), b"a").unwrap();
    fs::write(outside.join("secret.txt"), b"not ours").unwrap();
    std::os::unix::fs::symlink(&outside, modd.join("Away")).unwrap();
    let mut app = app_for_game("skyrimse");
    app.mods = vec![ModEntry {
        name: "Armour".to_string(),
        enabled: true,
        path: modd.clone(),
        unmanaged: false,
    }];
    app.screen = Screen::Main;

    let _ = update_inner(
        &mut app,
        Message::FiletreePreview(0, "Away/secret.txt".to_string()),
    );
    assert!(app.error.is_some(), "a path through a link is refused");
    assert!(app.preview_pending.is_none() && app.preview.is_none());

    app.error = None;
    let _ = update_inner(
        &mut app,
        Message::FiletreePreview(0, "Meshes/a.nif".to_string()),
    );
    assert!(app.error.is_none(), "{:?}", app.error);
    assert!(
        app.preview_pending.is_some(),
        "a real file inside starts a preview"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_filetree_delete_rewalks_only_the_mod_it_changed() {
    // It dropped every mod's walk, so the conflict map after one delete
    // re-read every enabled mod on the UI thread.
    let (mut app, root) = list_app(&["Armour", "Other"]);
    let modd = root.join("mods").join("Armour");
    fs::create_dir_all(modd.join("Meshes")).unwrap();
    fs::write(modd.join("Meshes").join("a.nif"), b"a").unwrap();
    // A sentinel only an unwalked cache entry still holds.
    app.files_cache
        .borrow_mut()
        .insert("Other".into(), (vec!["cached.esp".into()], false).into());
    let _ = update_inner(
        &mut app,
        Message::ConfirmFiletreeDelete("Armour".to_string(), "Meshes/a.nif".to_string()),
    );
    assert!(!modd.join("Meshes").join("a.nif").exists());
    let cache = app.files_cache.borrow();
    assert_eq!(
        cache.get("Other").map(|walk| walk.0.clone()),
        Some(vec!["cached.esp".to_string()]),
        "an untouched mod was walked again"
    );
    assert!(
        cache
            .get("Armour")
            .is_some_and(|walk| !walk.0.iter().any(|p| p.ends_with("a.nif"))),
        "the changed mod still lists the deleted file"
    );
    drop(cache);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_edit_in_a_stale_window_keeps_what_another_process_wrote() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    for n in ["Aaa", "Zzz"] {
        fs::create_dir_all(root.join("mods").join(n)).unwrap();
    }
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst.clone());
    app.screen = Screen::Main;
    reload_mods(&mut app);
    // `eidos install` in a terminal while the window is open.
    fs::create_dir_all(root.join("mods").join("SkyUI")).unwrap();
    inst.register_installed_mod("SkyUI").unwrap();
    // A tick in the window, which still shows the list from before.
    let at = |app: &App| app.mods.iter().position(|m| m.name == "Aaa").unwrap();
    let i = at(&app);
    app.mods[i].enabled = !app.mods[i].enabled;
    mods_changed(&mut app);
    let skyui = inst.modlist().into_iter().find(|m| m.name == "SkyUI");
    assert!(skyui.is_some_and(|m| m.enabled), "status={:?}", app.status);
    assert!(
        app.mods.iter().any(|m| m.name == "SkyUI"),
        "the window reloaded"
    );
    // Reloaded, the window's edits land again - twice, so its own save is
    // not mistaken for another process's.
    for on in [true, false] {
        let i = at(&app);
        app.mods[i].enabled = on;
        mods_changed(&mut app);
        let aaa = inst
            .modlist()
            .into_iter()
            .find(|m| m.name == "Aaa")
            .unwrap();
        assert_eq!(aaa.enabled, on, "status={:?}", app.status);
    }
    // A removal edits modlist.txt itself before saving; that is the
    // window's own write, not another process's.
    let zzz = app.mods.iter().position(|m| m.name == "Zzz").unwrap();
    let _ = update_inner(&mut app, Message::ModRemove(zzz));
    let _ = update_inner(&mut app, Message::ModRemove(zzz));
    assert_eq!(app.status.as_deref(), Some("Removed 'Zzz'."));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_rename_in_a_stale_window_is_refused_before_the_folder_moves() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    for n in ["Aaa", "SkyUI"] {
        fs::create_dir_all(root.join("mods").join(n)).unwrap();
    }
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst.clone());
    app.screen = Screen::Main;
    reload_mods(&mut app);
    for m in app.mods.iter_mut() {
        m.enabled = true;
    }
    mods_changed(&mut app);
    // `eidos install` in a terminal while the window is open.
    fs::create_dir_all(root.join("mods").join("Foo")).unwrap();
    inst.register_installed_mod("Foo").unwrap();

    let i = app.mods.iter().position(|m| m.name == "SkyUI").unwrap();
    let _ = update_inner(&mut app, Message::RenameStart(i));
    let _ = update_inner(&mut app, Message::RenameChanged("SkyUI 5.2".to_string()));
    let _ = update_inner(&mut app, Message::RenameCommit);

    // Refused while the folder still had its old name, and said so: had it
    // moved first, the reload would have listed "SkyUI 5.2" DISABLED.
    assert!(
        root.join("mods").join("SkyUI").is_dir(),
        "status={:?}",
        app.status
    );
    assert!(!root.join("mods").join("SkyUI 5.2").exists());
    assert!(app
        .status
        .as_deref()
        .unwrap_or("")
        .contains("another Eidos process"));
    let listed = inst.modlist();
    assert!(listed.iter().any(|m| m.name == "SkyUI" && m.enabled));
    assert!(listed.iter().any(|m| m.name == "Foo" && m.enabled));
    assert!(
        app.mods.iter().any(|m| m.name == "Foo"),
        "the window reloaded"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn batch_edits_in_a_stale_window_report_the_refusal_not_success() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    for n in ["Aaa", "Bbb"] {
        fs::create_dir_all(root.join("mods").join(n)).unwrap();
    }
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst.clone());
    app.screen = Screen::Main;
    reload_mods(&mut app);
    let stale = |app: &mut App, name: &str| {
        fs::create_dir_all(root.join("mods").join(name)).unwrap();
        inst.register_installed_mod(name).unwrap();
        app.selected_mods = (0..app.mods.len()).collect();
    };

    // "Enable selected" used to replace the refusal with "Enabled 2 mod(s)."
    stale(&mut app, "Foo");
    let _ = update_inner(&mut app, Message::BatchToggleMods);
    assert!(app
        .status
        .as_deref()
        .unwrap_or("")
        .contains("another Eidos process"));

    // And a batch Remove refuses BEFORE deleting, not after.
    stale(&mut app, "Bar");
    let _ = update_inner(&mut app, Message::ConfirmBatchRemove);
    assert!(app
        .status
        .as_deref()
        .unwrap_or("")
        .contains("another Eidos process"));
    assert!(root.join("mods").join("Aaa").is_dir());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn renaming_a_mod_leaves_it_where_it_was_and_still_enabled() {
    // The defect, exactly as it was reported: rename a mod and it is
    // "teleported all the way to the top, unticked". The rename itself was
    // fine - what failed was `save_mods` immediately after it, refused by
    // the instance lock the rename handler was still holding. modlist.txt
    // then still named the OLD folder, the reload treated the renamed one as
    // a mod nobody had seen, and a new mod goes to the top disabled.
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    for n in ["Aaa", "Middle", "Zzz"] {
        fs::create_dir_all(root.join("mods").join(n).join("Meshes")).unwrap();
    }
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.screen = Screen::Main;
    reload_mods(&mut app);
    // Everything on, and remember where the middle one sits.
    for m in app.mods.iter_mut() {
        m.enabled = true;
    }
    mods_changed(&mut app);
    let before = app.mods.iter().position(|m| m.name == "Middle").unwrap();
    let total = app.mods.len();
    // A second profile sharing the pool must follow the rename too.
    let inst = app.created.clone().unwrap();
    inst.profile("Other").create_from(&inst.active()).unwrap();

    let _ = update_inner(&mut app, Message::RenameStart(before));
    let _ = update_inner(&mut app, Message::RenameChanged("Renamed".to_string()));
    let _ = update_inner(&mut app, Message::RenameCommit);

    assert!(
        root.join("mods").join("Renamed").is_dir(),
        "the folder moved: status={:?}",
        app.status
    );
    assert_eq!(app.mods.len(), total, "no row appeared or vanished");
    let after = app
        .mods
        .iter()
        .position(|m| m.name == "Renamed")
        .expect("still listed");
    assert_eq!(after, before, "same position - status={:?}", app.status);
    assert!(
        app.mods[after].enabled,
        "still enabled - status={:?}",
        app.status
    );

    // And it survives a reload, which is what proves modlist.txt was written
    // rather than merely the in-memory list being right.
    reload_mods(&mut app);
    let reloaded = app
        .mods
        .iter()
        .position(|m| m.name == "Renamed")
        .expect("in modlist.txt");
    assert_eq!(reloaded, before);
    assert!(app.mods[reloaded].enabled);
    let (other, trust) = inst.profile("Other").modlist_checked();
    assert!(trust.is_good(), "{trust:?}");
    let at = other
        .iter()
        .position(|m| m.name == "Renamed")
        .expect("listed in Other");
    assert_eq!(at, before);
    assert!(other[at].enabled);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_confirmation_survives_the_list_moving_under_it() {
    // Two-click confirmations that store an INDEX are a known trap here: a
    // reload between the clicks and the second one acts on a different row.
    // A restore would then overwrite a different mod - and the `is_backup`
    // guard would not catch it, because the other row is a backup too.
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    for (name, body) in [("A", "a"), ("B", "b")] {
        let d = root.join("mods").join(name);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("f.txt"), body).unwrap();
    }
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.screen = Screen::Main;
    reload_mods(&mut app);

    // Back both up, so there are two backups to confuse.
    for name in ["A", "B"] {
        let i = app.mods.iter().position(|m| m.name == name).unwrap();
        let _ = update_inner(&mut app, Message::ModBackup(i));
    }
    // Break A, then arm ITS restore.
    fs::write(root.join("mods").join("A").join("f.txt"), b"broken").unwrap();
    let i = app.mods.iter().position(|m| m.name == "A_backup").unwrap();
    let _ = update_inner(&mut app, Message::ModRestoreBackup(i));
    assert_eq!(
        app.confirm_restore.as_deref(),
        Some("A_backup"),
        "armed by name"
    );

    // Now the list moves under it - a refresh, an install, anything.
    app.mods.reverse();

    let _ = update_inner(
        &mut app,
        Message::ConfirmModRestoreBackup("A_backup".to_string()),
    );
    assert_eq!(
        fs::read(root.join("mods").join("A").join("f.txt")).unwrap(),
        b"a",
        "A was restored (status={:?} error={:?})",
        app.status,
        app.error
    );
    assert_eq!(
        fs::read(root.join("mods").join("B").join("f.txt")).unwrap(),
        b"b",
        "and B was not touched"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn nothing_can_act_on_a_row_the_list_is_not_drawing() {
    // The defect this exists for was systemic: sorting and grouping changed
    // what is DRAWN, and the keyboard, shift-extend, select-all and the bulk
    // actions were all still asking "which rows pass the filter" - a
    // different question once the two orders disagree. One answer now.
    let (mut app, root) = list_app(&["Zeta", "SEP_separator", "Alpha", "Mid"]);

    // Load order: exactly what it always was, separators included.
    assert_eq!(drawn_mod_rows(&app), vec![0, 1, 2, 3]);

    // Grouped, with one group folded: the folded rows are drawn by nobody,
    // so nothing may reach them.
    let _ = update_inner(&mut app, Message::SetGroupBy(Some(GroupBy::Source)));
    let label = match display_entries(&app).first() {
        Some(ListEntry::Group(l, _)) => l.clone(),
        other => panic!("expected a header, got {other:?}"),
    };
    let _ = update_inner(&mut app, Message::ToggleGroupFold(label));
    assert!(
        drawn_mod_rows(&app).is_empty(),
        "everything is inside the folded group"
    );
    // Select-all, which feeds the batch Remove that DELETES FROM DISK.
    assert!(
        mods_visible_for_bulk(&app).is_empty(),
        "a batch action must not reach a mod nobody can see"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_drag_is_refused_outside_load_order_rather_than_moving_the_wrong_row() {
    // Hiding the insertion strips was not enough: a row's own press still
    // armed a drag, and the gap it aimed at addressed the REAL list while
    // the rows on screen were somewhere else.
    let (mut app, root) = list_app(&["Zeta", "Alpha", "Mid"]);
    let before: Vec<String> = app.mods.iter().map(|m| m.name.clone()).collect();

    let _ = update_inner(&mut app, Message::CycleModSort(SortKey::Name));
    assert!(!can_reorder(&app));
    let _ = update_inner(&mut app, Message::SelectMod(0));
    assert!(app.drag_state.is_none(), "no drag is armed while sorted");
    let _ = update_inner(&mut app, Message::DragOverGap(2));
    let _ = update_inner(&mut app, Message::DragDrop);
    assert_eq!(
        app.mods.iter().map(|m| m.name.clone()).collect::<Vec<_>>(),
        before,
        "and nothing moved"
    );

    // Back in load order it works again, which is the point of the escape
    // hatch in the View menu.
    let _ = update_inner(&mut app, Message::CycleModSort(SortKey::Name));
    let _ = update_inner(&mut app, Message::CycleModSort(SortKey::Name));
    assert!(can_reorder(&app));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn shift_click_selects_the_run_that_is_on_screen() {
    let (mut app, root) = list_app(&["Zeta", "Alpha", "Mid"]);
    // Sorted by name the drawn order is Alpha(1), Mid(2), Zeta(0).
    let _ = update_inner(&mut app, Message::CycleModSort(SortKey::Name));
    assert_eq!(drawn_mod_rows(&app), vec![1, 2, 0]);

    let _ = update_inner(&mut app, Message::SelectMod(1));
    let _ = update_inner(&mut app, Message::SelectModExtend(2));
    // Alpha to Mid: two rows, adjacent on screen. Over the raw index range
    // that would have been 1..=2 by luck; the case that broke is below.
    assert_eq!(app.selected_mods.len(), 2);

    // Alpha to Zeta is the WHOLE drawn list. Over raw indices it would have
    // been 0..=1 - Zeta and Alpha - silently missing the row between them.
    let _ = update_inner(&mut app, Message::SelectMod(1));
    let _ = update_inner(&mut app, Message::SelectModExtend(0));
    let mut got: Vec<usize> = app.selected_mods.iter().copied().collect();
    got.sort_unstable();
    assert_eq!(got, vec![0, 1, 2], "every row between them ON SCREEN");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn collapse_all_acts_on_whichever_folds_are_on_screen() {
    let (mut app, root) = list_app(&["A", "SEP_separator", "B"]);
    // Ungrouped: the separators, as it always did.
    let _ = update_inner(&mut app, Message::CollapseAllGroups);
    assert!(!app.collapsed.is_empty());

    // Grouped: the separators are not drawn and their folds are suspended,
    // so folding them would be a menu entry that visibly does nothing.
    let _ = update_inner(&mut app, Message::SetGroupBy(Some(GroupBy::Source)));
    let _ = update_inner(&mut app, Message::CollapseAllGroups);
    assert!(
        !app.groups_collapsed.is_empty(),
        "the headers that ARE drawn"
    );
    assert!(drawn_mod_rows(&app).is_empty());
    let _ = update_inner(&mut app, Message::ExpandAllGroups);
    assert!(app.groups_collapsed.is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_separator_fold_cannot_hide_mods_in_a_grouped_list() {
    // The separator that would unfold them is not drawn under a grouping, so
    // a fold left standing hides mods with no way back.
    let (mut app, root) = list_app(&["SEP_separator", "A", "B"]);
    let _ = update_inner(&mut app, Message::ToggleCollapse("SEP".to_string()));
    assert_eq!(drawn_mod_rows(&app).len(), 1, "folded: only the separator");

    let _ = update_inner(&mut app, Message::SetGroupBy(Some(GroupBy::Source)));
    assert_eq!(drawn_mod_rows(&app).len(), 2, "the mods are back");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_group_header_counts_only_the_rows_it_actually_heads() {
    let (mut app, root) = list_app(&["Alpha", "Beta"]);
    let _ = update_inner(&mut app, Message::SetGroupBy(Some(GroupBy::Source)));
    assert!(matches!(
        display_entries(&app).first(),
        Some(ListEntry::Group(_, 2))
    ));

    // Filter one out: the count follows, and a header left with nothing does
    // not draw at all.
    let _ = update_inner(&mut app, Message::SearchChanged("alpha".to_string()));
    assert!(matches!(
        display_entries(&app).first(),
        Some(ListEntry::Group(_, 1))
    ));
    let _ = update_inner(&mut app, Message::SearchChanged("nothing".to_string()));
    assert!(
        display_entries(&app).is_empty(),
        "no header with nothing under it"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn offline_mode_stops_the_sign_in_that_never_reaches_connect() {
    let mut app = app_for_game("skyrimse");
    app.prefs.offline = true;
    let _ = update_inner(&mut app, Message::NexusSignInStart);
    // Signing in opens a BROWSER before any request is made, so the guard in
    // `Nexus::connect` is not on this path at all.
    assert!(!app.nexus_signing_in, "it must not start");
    assert_eq!(app.nexus_error.as_deref(), Some(t("nexus_offline")));
}

#[test]
fn an_archive_with_no_sidecar_can_still_be_hidden() {
    // The pile somebody most wants to hide is the one copied in by hand,
    // which has no sidecar at all - and the key-editing helper only edits a
    // file that already exists.
    let (mut app, root) = downloads_instance(&[("ByHand.7z", "")]);
    assert_eq!(app.downloads.len(), 1);

    let _ = update_inner(&mut app, Message::HideDownload("ByHand.7z".to_string()));
    assert!(app.error.is_none(), "{:?}", app.error);
    assert!(app.downloads.is_empty(), "it is hidden");
    assert!(
        root.join("downloads").join("ByHand.7z").is_file(),
        "and still there"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn grouping_puts_every_mod_under_exactly_one_header() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    // Two with a category, one without, plus a separator - which grouping
    // must drop, because it heads rows the grouping has moved.
    for (name, cat) in [
        ("Helm", "5"),
        ("Sword", "5"),
        ("Loose", ""),
        ("SEP_separator", ""),
    ] {
        let dir = root.join("mods").join(name);
        fs::create_dir_all(&dir).unwrap();
        if !cat.is_empty() {
            fs::write(
                dir.join("meta.ini"),
                format!("[General]\ncategory=\"{cat},\"\n"),
            )
            .unwrap();
        }
    }
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.mods = ["Helm", "Sword", "Loose", "SEP_separator"]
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

    let _ = update_inner(&mut app, Message::SetGroupBy(Some(GroupBy::Category)));
    let entries = display_entries(&app);
    let headers: Vec<String> = entries
        .iter()
        .filter_map(|e| match e {
            ListEntry::Group(l, _) => Some(l.clone()),
            _ => None,
        })
        .collect();
    // The catch-all sinks to the bottom whatever it is called - it is the
    // pile that needs sorting out, not the first thing anybody wants.
    assert_eq!(headers.last().map(String::as_str), Some("Uncategorised"));
    // Every non-separator mod appears exactly once, and the separator not at
    // all.
    let rows: Vec<usize> = entries
        .iter()
        .filter_map(|e| match e {
            ListEntry::Row(i) => Some(*i),
            _ => None,
        })
        .collect();
    assert_eq!(rows.len(), 3, "the separator is not a row under a grouping");
    assert!(!rows.contains(&3));
    // The counts on the headers add up to the rows drawn.
    let counted: usize = entries
        .iter()
        .filter_map(|e| match e {
            ListEntry::Group(_, n) => Some(*n),
            _ => None,
        })
        .sum();
    assert_eq!(counted, 3);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn folding_a_group_hides_its_rows_but_keeps_its_count() {
    let mut app = app_for_game("skyrimse");
    app.mods = ["A", "B"]
        .iter()
        .map(|n| ModEntry {
            name: (*n).to_string(),
            enabled: true,
            path: PathBuf::from("/tmp").join(n),
            unmanaged: false,
        })
        .collect();
    app.screen = Screen::Main;
    let _ = update_inner(&mut app, Message::SetGroupBy(Some(GroupBy::Source)));

    let label = match display_entries(&app).first() {
        Some(ListEntry::Group(l, _)) => l.clone(),
        other => panic!("expected a header, got {other:?}"),
    };
    let _ = update_inner(&mut app, Message::ToggleGroupFold(label.clone()));
    let entries = display_entries(&app);
    assert_eq!(entries.len(), 1, "only the header is left");
    // The count still says how many are inside, which is the whole reason to
    // fold rather than filter.
    assert_eq!(entries[0], ListEntry::Group(label.clone(), 2));

    // And the same click unfolds it.
    let _ = update_inner(&mut app, Message::ToggleGroupFold(label));
    assert_eq!(display_entries(&app).len(), 3);
}

#[test]
fn leaving_a_grouping_returns_the_list_to_load_order() {
    let mut app = app_for_game("skyrimse");
    app.mods = ["A", "B"]
        .iter()
        .map(|n| ModEntry {
            name: (*n).to_string(),
            enabled: true,
            path: PathBuf::from("/tmp").join(n),
            unmanaged: false,
        })
        .collect();
    app.screen = Screen::Main;
    let _ = update_inner(&mut app, Message::SetGroupBy(Some(GroupBy::Source)));
    let _ = update_inner(&mut app, Message::ToggleGroupFold("From Nexus".to_string()));

    let _ = update_inner(&mut app, Message::SetGroupBy(None));
    assert!(app.group_by.is_none());
    // The folds go with it: they key on labels that no longer exist, and a
    // stale one would fold a group with the same name next time.
    assert!(app.groups_collapsed.is_empty());
    assert_eq!(
        display_entries(&app),
        vec![ListEntry::Row(0), ListEntry::Row(1)],
        "back to the real list"
    );
}

#[test]
fn sorting_leaves_the_real_order_alone_and_takes_the_separators_out() {
    let mut app = app_for_game("skyrimse");
    app.mods = ["Zeta", "01 CITIES_separator", "Alpha", "Mid"]
        .iter()
        .map(|n| ModEntry {
            name: (*n).to_string(),
            enabled: true,
            path: PathBuf::from("/tmp").join(n),
            unmanaged: false,
        })
        .collect();
    app.screen = Screen::Main;

    // Load order is 0..len, which is what keeps the drag strips valid.
    assert_eq!(display_order(&app), vec![0, 1, 2, 3]);

    let _ = update_inner(&mut app, Message::CycleModSort(SortKey::Name));
    // A separator is a HEADING; ordered by name it heads nothing, so it
    // leaves the list rather than floating into the middle of it.
    assert_eq!(
        display_order(&app),
        vec![2, 3, 0],
        "Alpha, Mid, Zeta - no separator"
    );
    // And the underlying list is untouched: sorting is a view, not a move.
    assert_eq!(app.mods[0].name, "Zeta");

    // Second click reverses, third returns to load order - which has to be
    // one click away, because it is the only order where dragging works.
    let _ = update_inner(&mut app, Message::CycleModSort(SortKey::Name));
    assert_eq!(display_order(&app), vec![0, 3, 2]);
    let _ = update_inner(&mut app, Message::CycleModSort(SortKey::Name));
    assert!(app.mod_sort.is_none());
    assert_eq!(display_order(&app), vec![0, 1, 2, 3]);
}

#[test]
fn hiding_a_column_that_the_list_is_sorted_by_returns_it_to_load_order() {
    // Ordering a list by a column nobody can see is a list that looks
    // shuffled for no reason.
    let mut app = app_for_game("skyrimse");
    let _ = update_inner(
        &mut app,
        Message::CycleModSort(SortKey::Column(ModColumn::Version)),
    );
    assert!(app.mod_sort.is_some());
    assert!(app.mod_columns.contains(&ModColumn::Version));

    let _ = update_inner(&mut app, Message::ToggleModColumn(ModColumn::Version));
    assert!(!app.mod_columns.contains(&ModColumn::Version));
    assert!(app.mod_sort.is_none());
}

#[test]
fn columns_are_saved_and_come_back_in_the_headers_order() {
    let mut app = app_for_game("skyrimse");
    // Turned on in a deliberately awkward order.
    let _ = update_inner(&mut app, Message::ToggleModColumn(ModColumn::Game));
    let _ = update_inner(&mut app, Message::ToggleModColumn(ModColumn::Author));

    // Redrawn canonically, so toggling one on cannot move another.
    let after: Vec<&str> = app.mod_columns.iter().map(|c| c.title()).collect();
    assert_eq!(
        after,
        vec!["Category", "Content", "Version", "Author", "Game", "Flags"]
    );

    // And a hand-edited settings file cannot produce a header that
    // disagrees with the rows either.
    let mut prefs = eidos_instance::settings::Settings::default();
    prefs.mod_columns = Some(vec!["game".into(), "category".into()]);
    let back: Vec<&str> = columns_from_settings(&prefs)
        .iter()
        .map(|c| c.title())
        .collect();
    assert_eq!(back, vec!["Category", "Game"]);

    // An EMPTY list is a choice, not "never chosen" - it has to survive a
    // restart rather than springing back to the defaults.
    prefs.mod_columns = Some(Vec::new());
    assert!(columns_from_settings(&prefs).is_empty());
    assert!(!columns_from_settings(&eidos_instance::settings::Settings::default()).is_empty());
}

fn downloads_instance(files: &[(&str, &str)]) -> (App, PathBuf) {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let dl = inst.downloads_dir();
    fs::create_dir_all(&dl).unwrap();
    for (name, sidecar) in files {
        fs::write(dl.join(name), b"xxxx").unwrap();
        if !sidecar.is_empty() {
            fs::write(dl.join(format!("{name}.meta")), sidecar).unwrap();
        }
    }
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.screen = Screen::Main;
    load_downloads(&mut app);
    (app, root)
}

#[test]
fn hiding_a_download_keeps_the_archive_and_can_be_undone() {
    let (mut app, root) = downloads_instance(&[
        ("Keep.7z", "[General]\nmodID=1\ninstalled=true\n"),
        ("Stale.7z", "[General]\nmodID=2\ninstalled=true\n"),
    ]);
    assert_eq!(app.downloads.len(), 2);

    let _ = update_inner(&mut app, Message::HideDownload("Stale.7z".to_string()));
    assert_eq!(
        app.downloads.len(),
        1,
        "hidden rows are dropped from the list"
    );
    // The whole point: putting a book away is not burning it.
    assert!(
        root.join("downloads").join("Stale.7z").is_file(),
        "the archive must still be there"
    );

    // Show hidden brings it back, and the same button unhides it.
    let _ = update_inner(&mut app, Message::ToggleShowHiddenDownloads);
    assert_eq!(app.downloads.len(), 2);
    let _ = update_inner(&mut app, Message::HideDownload("Stale.7z".to_string()));
    let _ = update_inner(&mut app, Message::ToggleShowHiddenDownloads);
    assert_eq!(app.downloads.len(), 2, "unhidden again");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_bulk_purge_takes_two_clicks_and_only_what_is_on_screen() {
    let (mut app, root) = downloads_instance(&[
        ("Done.7z", "[General]\nmodID=1\ninstalled=true\n"),
        ("AlsoDone.7z", "[General]\nmodID=2\ninstalled=true\n"),
        ("NotYet.7z", "[General]\nmodID=3\n"),
    ]);

    // The filter is how the user said which ones they meant. A bulk delete
    // that ignores it deletes things they were not looking at.
    let _ = update_inner(&mut app, Message::DownloadFilterChanged("also".to_string()));
    assert_eq!(app.downloads.len(), 1);

    // One click only arms.
    let _ = update_inner(&mut app, Message::PurgeInstalledDownloads);
    assert!(app.confirm_purge_installed);
    assert!(root.join("downloads").join("AlsoDone.7z").is_file());

    let _ = update_inner(&mut app, Message::ConfirmPurgeInstalled);
    assert!(
        !root.join("downloads").join("AlsoDone.7z").exists(),
        "the filtered one went"
    );
    assert!(
        root.join("downloads").join("Done.7z").is_file(),
        "the one off screen did not"
    );
    assert!(
        root.join("downloads").join("NotYet.7z").is_file(),
        "and nor did the uninstalled"
    );
    // The sidecar goes with the archive, or the row comes back as a ghost.
    assert!(!root.join("downloads").join("AlsoDone.7z.meta").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_downloads_list_sorts_by_what_was_asked_for() {
    let (mut app, root) = downloads_instance(&[
        ("bbb.7z", "[General]\nmodID=1\nmodName=Zebra\n"),
        ("aaa.7z", "[General]\nmodID=2\nmodName=Apple\n"),
    ]);
    let _ = update_inner(&mut app, Message::DownloadSortChanged(DownloadSort::Name));
    let names: Vec<&str> = app.downloads.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, vec!["aaa.7z", "bbb.7z"]);

    // The friendly mod name is searched too: an archive called
    // `SkyUI_5_2_SE-12604.7z` is found by typing "skyui" only if it is.
    let _ = update_inner(
        &mut app,
        Message::DownloadFilterChanged("zebra".to_string()),
    );
    assert_eq!(app.downloads.len(), 1);
    assert_eq!(app.downloads[0].name, "bbb.7z");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_mod_that_looks_like_nothing_this_game_loads_is_flagged_and_can_be_silenced() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    // One real mod, one that is just a readme, and one that ships only a
    // Root/ tree - Eidos's own convention, which must NOT be flagged.
    for (name, inner) in [("Good", "Meshes"), ("Junk", "docs"), ("RootOnly", "Root")] {
        fs::create_dir_all(root.join("mods").join(name).join(inner)).unwrap();
    }
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.mods = ["Good", "Junk", "RootOnly"]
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

    assert!(
        !app.meta_cache["Good"].invalid_data,
        "Meshes/ is data this game loads"
    );
    assert!(app.meta_cache["Junk"].invalid_data, "docs/ alone is not");
    assert!(
        !app.meta_cache["RootOnly"].invalid_data,
        "a Root/ mod is correct - flagging it would flag every Root Builder mod"
    );

    // And "Mark as valid" silences it for good, through MO2's own key.
    let _ = update_inner(&mut app, Message::ModMarkValid(1));
    assert!(!app.meta_cache["Junk"].invalid_data);
    let text = fs::read_to_string(root.join("mods").join("Junk").join("meta.ini")).unwrap();
    assert!(
        text.contains("validated=true"),
        "MO2 reads this key too: {text}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_letter_walks_every_match_rather_than_sticking_on_the_first() {
    let mut app = app_for_game("skyrimse");
    app.mods = ["Apachii Hair", "Beyond Skyrim", "Amber Guard", "Cloaks"]
        .iter()
        .map(|n| ModEntry {
            name: (*n).to_string(),
            enabled: true,
            path: PathBuf::from("/tmp").join(n),
            unmanaged: false,
        })
        .collect();
    app.screen = Screen::Main;

    let _ = update_inner(&mut app, Message::JumpToLetter('a'));
    assert_eq!(app.selected_mod, Some(0), "the first A");
    let _ = update_inner(&mut app, Message::JumpToLetter('a'));
    assert_eq!(
        app.selected_mod,
        Some(2),
        "the next one, not the same one again"
    );
    // And it wraps, so the list has no dead end.
    let _ = update_inner(&mut app, Message::JumpToLetter('a'));
    assert_eq!(app.selected_mod, Some(0));
    // Case does not matter, and a letter nothing starts with moves nothing.
    let _ = update_inner(&mut app, Message::JumpToLetter('C'));
    assert_eq!(app.selected_mod, Some(3));
    let _ = update_inner(&mut app, Message::JumpToLetter('z'));
    assert_eq!(app.selected_mod, Some(3), "no match leaves the focus alone");
}

#[test]
fn a_letter_never_reaches_a_row_the_filter_is_hiding() {
    // Jumping onto a hidden row moves a highlight nobody can see, and the
    // next Space would then toggle a mod off screen.
    let mut app = app_for_game("skyrimse");
    app.mods = ["Apachii Hair", "Amber Guard"]
        .iter()
        .map(|n| ModEntry {
            name: (*n).to_string(),
            enabled: true,
            path: PathBuf::from("/tmp").join(n),
            unmanaged: false,
        })
        .collect();
    app.screen = Screen::Main;
    app.search = "amber".to_string();

    let _ = update_inner(&mut app, Message::JumpToLetter('a'));
    assert_eq!(
        app.selected_mod,
        Some(1),
        "only the row the filter still draws"
    );
}

#[test]
fn a_double_click_branches_on_the_modifiers_that_are_actually_held() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    fs::create_dir_all(root.join("mods").join("Mod")).unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.mods = vec![ModEntry {
        name: "Mod".to_string(),
        enabled: true,
        path: root.join("mods").join("Mod"),
        unmanaged: false,
    }];
    app.screen = Screen::Main;

    // Plain: Information. The closure that emits the double-click cannot see
    // the modifier set, which is why `update` reads it instead.
    let _ = update_inner(&mut app, Message::ModDoubleClick(0));
    assert_eq!(app.info_mod, Some(0));

    app.info_mod = None;
    app.modifiers = iced::keyboard::Modifiers::SHIFT;
    let _ = update_inner(&mut app, Message::ModDoubleClick(0));
    assert!(
        app.info_mod.is_none(),
        "Shift is the Nexus page, not Information"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn collapse_others_leaves_exactly_one_group_open() {
    let mut app = app_for_game("skyrimse");
    app.mods = ["A_separator", "one", "B_separator", "two", "C_separator"]
        .iter()
        .map(|n| ModEntry {
            name: (*n).to_string(),
            enabled: true,
            path: PathBuf::from("/tmp").join(n),
            unmanaged: false,
        })
        .collect();
    app.screen = Screen::Main;
    let keep = app.mods[2].display_name().to_string();
    // Start with the kept one folded, to prove it is opened rather than
    // merely left alone.
    app.collapsed.insert(keep.clone());

    let _ = update_inner(&mut app, Message::CollapseOthers(keep.clone()));

    assert!(
        !app.collapsed.contains(&keep),
        "the one you asked to keep is open"
    );
    for m in app
        .mods
        .iter()
        .filter(|m| m.is_separator() && m.display_name() != keep)
    {
        assert!(
            app.collapsed.contains(m.display_name()),
            "{} should be folded",
            m.name
        );
    }
}

#[test]
fn a_drag_resting_on_a_folded_group_opens_it_but_brushing_past_does_not() {
    let mut app = app_for_game("skyrimse");
    app.mods = ["A_separator", "one", "B_separator", "two"]
        .iter()
        .map(|n| ModEntry {
            name: (*n).to_string(),
            enabled: true,
            path: PathBuf::from("/tmp").join(n),
            unmanaged: false,
        })
        .collect();
    app.screen = Screen::Main;
    let folded = app.mods[2].display_name().to_string();
    app.collapsed.insert(folded.clone());

    let _ = update_inner(&mut app, Message::DragStart(1));
    let _ = update_inner(&mut app, Message::DragOverGap(2));
    assert_eq!(
        app.drag_hover_group.as_ref().map(|(n, t)| (n.clone(), *t)),
        Some((folded.clone(), 0))
    );

    // One tick is not enough - brushing past a group on the way somewhere
    // else must not open it.
    let _ = update_inner(&mut app, Message::DragHoverTick);
    assert!(
        app.collapsed.contains(&folded),
        "still folded after one tick"
    );

    // Resting does open it.
    let _ = update_inner(&mut app, Message::DragHoverTick);
    assert!(!app.collapsed.contains(&folded), "resting on it opens it");

    // And moving off a group forgets it, so the counter cannot accumulate
    // across two different groups.
    app.collapsed.insert(folded.clone());
    let _ = update_inner(&mut app, Message::DragOverGap(2));
    let _ = update_inner(&mut app, Message::DragOverGap(1));
    assert!(app.drag_hover_group.is_none());
}

#[test]
fn a_collection_for_another_game_is_refused_by_name() {
    // The failure this exists for: a Skyrim collection opened while a
    // Fallout 4 instance is loaded would join its members against Fallout 4's
    // mods and downloads, so every "installed" and every "missing" is noise
    // shaped like an answer.
    let root = temp_portable("fallout4");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let mut app = app_for_game("fallout4");
    app.created = Some(inst);
    app.screen = Screen::Main;

    let _ = update_inner(
        &mut app,
        Message::ShowCollection(
            "nxm://skyrimspecialedition/collections/rqhcxy/revisions/latest".to_string(),
        ),
    );
    let c = app.collection.as_ref().unwrap();
    let err = c.error.clone().unwrap_or_default();
    assert!(
        err.contains("skyrimspecialedition"),
        "it names the collection's game: {err}"
    );
    assert!(err.contains("Fallout"), "and the one that is open: {err}");
    assert!(!c.loading, "and no request was dispatched");
    assert!(c.revision.is_none());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_collection_for_the_open_game_gets_past_the_guard() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.screen = Screen::Main;

    let _ = update_inner(
        &mut app,
        Message::ShowCollection(
            "nxm://skyrimspecialedition/collections/rqhcxy/revisions/latest".to_string(),
        ),
    );
    let c = app.collection.as_ref().unwrap();
    // It gets as far as the credential check, which is the next gate - the
    // game guard is not what stopped it.
    assert!(
        c.error
            .as_deref()
            .is_none_or(|e| !e.contains("instance is")),
        "{:?}",
        c.error
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_mod_link_pasted_into_the_collection_box_says_what_it_is() {
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::ShowCollection(String::new()));
    let _ = update_inner(
        &mut app,
        Message::CollectionLinkChanged(
            "nxm://skyrimspecialedition/mods/266/files/1234".to_string(),
        ),
    );
    let _ = update_inner(&mut app, Message::CollectionFetch);
    let err = app
        .collection
        .as_ref()
        .unwrap()
        .error
        .clone()
        .unwrap_or_default();
    // Not "bad link": it IS a valid link, to the wrong kind of thing, and
    // saying which sends the user to the button that handles it.
    assert!(err.contains("single mod"), "{err}");
}

#[test]
fn a_malformed_collection_link_is_reported_without_a_request() {
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::ShowCollection("not a link".to_string()));
    let c = app.collection.as_ref().unwrap();
    assert!(c.error.is_some());
    assert!(!c.loading, "nothing was dispatched");
    assert!(c.revision.is_none());
}

#[test]
fn every_timer_tick_is_ambient() {
    // A tick that counts as an ACTION cancels every armed two-click
    // confirmation before the second click can land. The saves watcher fires
    // every 2.5s and the log tail every 1.5s, so on those screens the
    // confirmations were a coin flip. Asserted as a set rather than one by
    // one, so the next tick that gets added is caught here.
    let app = nav_app(&[]);
    for m in [
        Message::DownloadTick,
        Message::SavesTick,
        Message::LogRefresh,
        // The sharpest case: this one fires sixty times a second, so
        // treating it as an action would not shorten a confirmation's life,
        // it would end it between the two clicks every time.
        Message::AnimationTick,
        Message::ArchivePoll,
        // Reached from that same tick and at the same rate, for a job that
        // runs for twenty minutes - long enough that a confirmation
        // disarmed sixty times a second reads as a broken window.
        Message::TransferPoll,
        Message::PointerAt(iced::Point::ORIGIN),
        Message::ModifiersChanged(iced::keyboard::Modifiers::default()),
    ] {
        assert!(is_ambient(&app, &m), "{m:?} must not disarm a confirmation");
    }
}

#[test]
fn a_saves_tick_does_not_cancel_the_delete_it_is_ticking_beside() {
    let (mut app, root) = saves_app();
    app.tab = Tab::Saves;
    let _ = update_inner(&mut app, Message::SaveToggleSelect(0));
    let _ = update_inner(&mut app, Message::SavesDeleteSelected);
    assert!(app.confirm_saves_delete);
    // The watcher runs on its own, between the two clicks.
    let _ = update(&mut app, Message::SavesTick);
    assert!(
        app.confirm_saves_delete,
        "the tick cancelled the user's arming"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_saves_reload_keeps_the_whole_selection_not_just_the_focus() {
    let (mut app, root) = saves_app();
    let a = app
        .saves
        .iter()
        .position(|s| s.filename == "Save1.ess")
        .unwrap();
    let b = app
        .saves
        .iter()
        .position(|s| s.filename == "Save2.ess")
        .unwrap();
    let _ = update_inner(&mut app, Message::SaveToggleSelect(a));
    let _ = update_inner(&mut app, Message::SaveToggleSelect(b));
    assert_eq!(app.selected_saves.len(), 2);

    // The game writes an autosave, renumbering everything. The batch bar is
    // built on this set, so losing it takes the bar off screen mid-gesture.
    let dir = app.created.as_ref().unwrap().active().saves_dir();
    std::thread::sleep(std::time::Duration::from_millis(15));
    fs::write(dir.join("Autosave.ess"), b"z").unwrap();
    let _ = update_inner(&mut app, Message::SavesTick);

    let names: Vec<String> = app
        .selected_saves
        .iter()
        .filter_map(|&i| app.saves.get(i))
        .map(|s| s.filename.clone())
        .collect();
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(names.contains(&"Save1.ess".to_string()));
    assert!(names.contains(&"Save2.ess".to_string()));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_transfer_never_lands_a_cosave_beside_another_characters_save() {
    let (mut app, root) = saves_app();
    let inst = app.created.clone().unwrap();
    let dest = inst.profile("Second").saves_dir();
    let idx = app
        .saves
        .iter()
        .position(|s| s.filename == "Save1.ess")
        .unwrap();
    let stem = app.saves[idx]
        .path
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .into_owned();

    // The destination already holds a DIFFERENT character's save under that
    // stem. Guarding per file copied the co-save anyway - a co-save that
    // silently belongs to the wrong game state.
    fs::write(dest.join(format!("{stem}.ess")), b"SOMEONE ELSE").unwrap();

    let _ = update_inner(&mut app, Message::SaveToggleSelect(idx));
    let _ = update_inner(&mut app, Message::SavesCopyToProfile("Second".into()));
    assert_eq!(
        fs::read(dest.join(format!("{stem}.ess"))).unwrap(),
        b"SOMEONE ELSE"
    );
    assert!(
        !dest.join(format!("{stem}.skse")).exists(),
        "the co-save must not be planted beside a save it does not belong to"
    );
    assert!(app
        .status
        .as_deref()
        .unwrap_or("")
        .contains("already existed"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn deleting_selected_saves_takes_their_cosaves_and_does_not_shift_underneath_itself() {
    let (mut app, root) = saves_app();
    assert_eq!(app.saves.len(), 2);
    let dir = app.created.as_ref().unwrap().active().saves_dir();

    let _ = update_inner(&mut app, Message::SaveToggleSelect(0));
    let _ = update_inner(&mut app, Message::SaveToggleSelect(1));
    let _ = update_inner(&mut app, Message::SavesDeleteSelected);
    assert!(app.confirm_saves_delete, "the first click only arms");
    let _ = update_inner(&mut app, Message::SavesDeleteSelected);

    // Both gone, INCLUDING the co-save - which the game does not know about
    // and which orphans invisibly if it is left.
    assert!(!dir.join("Save1.ess").exists());
    assert!(
        !dir.join("Save1.skse").exists(),
        "the co-save travels with its save"
    );
    assert!(!dir.join("Save2.ess").exists());
    assert!(app.saves.is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn copying_saves_to_another_profile_copies_the_whole_group_and_never_overwrites() {
    let (mut app, root) = saves_app();
    let inst = app.created.clone().unwrap();
    let dest = inst.profile("Second").saves_dir();

    // The list is newest-first, so pick the one that HAS a co-save by name
    // rather than assuming an index.
    let idx = app
        .saves
        .iter()
        .position(|s| s.filename == "Save1.ess")
        .expect("Save1");
    let _ = update_inner(&mut app, Message::SaveToggleSelect(idx));
    let _ = update_inner(&mut app, Message::SavesCopyToProfile("Second".into()));

    let moved = app.saves[idx].clone();
    let stem = moved
        .path
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert!(
        dest.join(format!("{stem}.ess")).is_file(),
        "{:?}",
        app.status
    );
    // The co-save comes too: a save without it is one the script extender
    // cannot restore its state for.
    assert!(dest.join(format!("{stem}.skse")).is_file());
    // And the source is untouched - this is a copy, not a move.
    assert!(moved.path.is_file());

    // A second copy must not clobber somebody's character.
    fs::write(dest.join(format!("{stem}.ess")), b"DIFFERENT").unwrap();
    let _ = update_inner(&mut app, Message::SavesCopyToProfile("Second".into()));
    assert_eq!(
        fs::read(dest.join(format!("{stem}.ess"))).unwrap(),
        b"DIFFERENT"
    );
    assert!(app
        .status
        .as_deref()
        .unwrap_or("")
        .contains("already existed"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_saves_tick_only_reloads_when_the_directory_really_moved() {
    let (mut app, root) = saves_app();
    let _ = update_inner(&mut app, Message::SelectSave(0));
    let picked = app.saves[0].path.clone();
    assert_eq!(app.selected_save, Some(0));

    // A quiet tick changes nothing - reloading twice a second would close
    // the details pane under the user's hands.
    let _ = update_inner(&mut app, Message::SavesTick);
    assert_eq!(app.selected_save, Some(0));

    // A new save appears. The list reloads AND the selection follows its save
    // by path, because a new autosave renumbers every index.
    let dir = app.created.as_ref().unwrap().active().saves_dir();
    std::thread::sleep(std::time::Duration::from_millis(15));
    fs::write(dir.join("Save3.ess"), b"z").unwrap();
    let _ = update_inner(&mut app, Message::SavesTick);
    assert_eq!(app.saves.len(), 3);
    assert_eq!(
        app.selected_save
            .and_then(|i| app.saves.get(i))
            .map(|s| s.path.clone()),
        Some(picked),
        "the pane must not silently start describing a different save"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn no_conflict_map_is_not_the_same_as_nothing_to_send_back() {
    // "The question has not been asked" and "the answer is none" must not
    // look the same: one is fixed by opening a tab, the other by doing
    // something else entirely.
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.mods = mods(&["a"]);
    app.screen = Screen::Main;

    assert!(app.conflicts.is_none());
    assert!(overwrite_owners(&app).is_none());
    let _ = update_inner(&mut app, Message::OverwriteSyncToMods);
    assert!(app.confirm_sync, "the first click only arms");
    let _ = update_inner(&mut app, Message::OverwriteSyncToMods);
    assert!(
        app.status
            .as_deref()
            .unwrap_or("")
            .contains("Conflicts tab"),
        "{:?}",
        app.status
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_owner_of_an_overwrite_file_is_the_best_mod_under_it() {
    use eidos_conflicts::{ConflictMap, FileNode};
    let mut app = nav_app(&["Low", "High"]);
    let mut map = ConflictMap::default();
    // The Overwrite wins; under it, mod index 1 ("High", origin 2) beats
    // index 0 ("Low", origin 1), and the game's own Data (origin 0) is never
    // a destination - Eidos does not write there.
    map.files.insert(
        "meshes/a.nif".to_string(),
        FileNode {
            winner: u32::MAX,
            alternatives: vec![2, 1, 0],
            display_path: "meshes/a.nif".to_string(),
        },
    );
    // A file only the game provides underneath: nowhere to send it.
    map.files.insert(
        "vanilla.esm".to_string(),
        FileNode {
            winner: u32::MAX,
            alternatives: vec![0],
            display_path: "vanilla.esm".into(),
        },
    );
    // A file the Overwrite does NOT win is not its business at all.
    map.files.insert(
        "other.txt".to_string(),
        FileNode {
            winner: 2,
            alternatives: vec![1],
            display_path: "other.txt".into(),
        },
    );
    app.conflicts = Some(map);

    let owners = overwrite_owners(&app).unwrap();
    assert_eq!(owners.get("meshes/a.nif").map(String::as_str), Some("High"));
    assert!(
        !owners.contains_key("vanilla.esm"),
        "the game's Data is not a destination"
    );
    assert!(!owners.contains_key("other.txt"));
}

#[test]
fn renaming_a_portable_instance_moves_the_folder_and_the_registry_with_it() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let mut app = app_for_game("skyrimse");
    // NEVER the real user registry: these handlers persist.
    app.registry_path = root
        .parent()
        .unwrap()
        .join(format!("reg-{}.ini", std::process::id()));
    app.known = vec![KnownInstance {
        label: "Skyrim - portable".into(),
        inst: inst.clone(),
        game_index: 0,
        portable: true,
    }];
    app.instances_open = true;

    let dest = root
        .parent()
        .unwrap()
        .join(format!("renamed-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dest);
    let _ = update_inner(&mut app, Message::InstanceRenameStart(0));
    let _ = update_inner(
        &mut app,
        Message::InstanceRenameChanged(dest.file_name().unwrap().to_string_lossy().into_owned()),
    );
    let _ = update_inner(&mut app, Message::InstanceRenameCommit);

    assert!(dest.is_dir(), "the folder moved: {:?}", app.status);
    assert!(!root.exists());
    let _ = fs::remove_dir_all(&dest);
}

#[test]
fn the_open_instance_cannot_be_renamed_out_from_under_the_window() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let mut app = app_for_game("skyrimse");
    app.registry_path = root
        .parent()
        .unwrap()
        .join(format!("reg2-{}.ini", std::process::id()));
    app.created = Some(inst.clone());
    app.known = vec![KnownInstance {
        label: "Skyrim - portable".into(),
        inst,
        game_index: 0,
        portable: true,
    }];

    let _ = update_inner(&mut app, Message::InstanceRenameStart(0));
    let _ = update_inner(
        &mut app,
        Message::InstanceRenameChanged("something-else".into()),
    );
    let _ = update_inner(&mut app, Message::InstanceRenameCommit);
    // Every cached path in the window - and the lock it holds - points at
    // the old root.
    assert!(root.is_dir(), "it was renamed anyway");
    assert!(app
        .status
        .as_deref()
        .unwrap_or("")
        .contains("Switch to another"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_rename_that_is_not_a_folder_name_is_refused() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let mut app = app_for_game("skyrimse");
    app.registry_path = root
        .parent()
        .unwrap()
        .join(format!("reg3-{}.ini", std::process::id()));
    app.known = vec![KnownInstance {
        label: "x".into(),
        inst,
        game_index: 0,
        portable: true,
    }];
    for bad in ["", "  ", "..", ".", "a/b", "a\\b"] {
        let _ = update_inner(&mut app, Message::InstanceRenameStart(0));
        let _ = update_inner(&mut app, Message::InstanceRenameChanged(bad.into()));
        let _ = update_inner(&mut app, Message::InstanceRenameCommit);
        assert!(root.is_dir(), "{bad:?} moved something");
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn forgetting_an_instance_needs_two_clicks_and_never_touches_the_disk() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let mut app = app_for_game("skyrimse");
    app.registry_path = root
        .parent()
        .unwrap()
        .join(format!("reg4-{}.ini", std::process::id()));
    app.known = vec![KnownInstance {
        label: "x".into(),
        inst,
        game_index: 0,
        portable: true,
    }];

    let _ = update_inner(&mut app, Message::InstanceForget(0));
    assert_eq!(app.confirm_forget, Some(0), "the first click only arms");
    let _ = update_inner(&mut app, Message::InstanceForget(0));
    // Forgotten is not deleted, and that distinction is the whole design: an
    // instance is a mod pool, not a preference.
    assert!(root.is_dir(), "the folder must survive");
    assert!(app
        .status
        .as_deref()
        .unwrap_or("")
        .contains("Nothing on disk"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_global_instance_offers_neither_rename_nor_forget() {
    let mut app = app_for_game("skyrimse");
    app.registry_path = std::env::temp_dir().join(format!("reg5-{}.ini", std::process::id()));
    app.known = vec![KnownInstance {
        label: "Skyrim - global".into(),
        inst: Instance::global("skyrimse"),
        game_index: 0,
        portable: false,
    }];
    let _ = update_inner(&mut app, Message::InstanceForget(0));
    let _ = update_inner(&mut app, Message::InstanceForget(0));
    assert!(app
        .status
        .as_deref()
        .unwrap_or("")
        .contains("derived from the game id"));
}

#[test]
fn collection_notices_from_another_instance_are_dropped() {
    let mut app = nav_app(&[]);
    let notice = CollectionNotice {
        slug: "abc".into(),
        domain: "skyrimspecialedition".into(),
        name: "Some list".into(),
        have: 1,
        latest: 2,
        diff: None,
    };
    let _ = update_inner(
        &mut app,
        Message::CollectionRevisionsChecked(PathBuf::from("/elsewhere"), vec![notice]),
    );
    assert!(app.collection_notices.is_empty());
}

#[test]
fn collection_notices_do_not_survive_switching_instance() {
    let root = temp_portable("notices-switch");
    let inst = Instance::portable(root.join("instance"));
    inst.create().unwrap();
    let mut app = app_for_game("morrowind");
    app.collection_notices = vec![CollectionNotice {
        slug: "abc".into(),
        domain: "skyrimspecialedition".into(),
        name: "Some list".into(),
        have: 1,
        latest: 2,
        diff: None,
    }];
    open_instance(&mut app, inst);
    assert!(app.collection_notices.is_empty());
}

#[test]
fn an_update_check_records_what_is_left_of_the_budget() {
    let mut app = nav_app(&[]);
    let result = eidos_nexus::UpdateCheckResult {
        checked: 12,
        queried: 12,
        updates_found: 1,
        updates: Vec::new(),
        rate_limited: false,
        hourly_remaining: Some(1388),
        daily_remaining: Some(2100),
        unavailable: Vec::new(),
        failures: Vec::new(),
        account_sync_error: None,
    };
    let _ = update_inner(
        &mut app,
        Message::UpdatesChecked {
            root: PathBuf::from("/nowhere"),
            connected: true,
            result: Ok(result),
        },
    );
    // It arrived in the result and used to be dropped on the floor.
    assert_eq!(app.nexus_hourly_left, Some(1388));
    assert_eq!(app.nexus_daily_left, Some(2100));
    assert!(nexus_budget_suffix(&app).contains("1388"));
}

#[test]
fn track_without_a_nexus_session_sends_nothing_and_keeps_the_flag() {
    let (mut app, root) = list_app(&["Personal"]);
    let inst = app.created.clone().unwrap();
    fs::write(
        inst.meta_path("Personal"),
        "[General]\nmodid=42\ntracked=0\n",
    )
    .unwrap();
    refresh_meta_cache(&mut app);
    assert!(
        !eidos_nexus::Nexus::have_credentials(),
        "run with the scratch XDG env: with a Nexus session this test would track mod 42 on the real account"
    );
    let _ = update_inner(&mut app, Message::ModTrack(0));
    assert_eq!(app.status.as_deref(), Some(t("status_connect_nexus_first")));
    assert!(app.tracking.is_none());
    assert!(!inst.mod_meta("Personal").tracked());
    // One request at a time: a click while one is in flight does nothing.
    app.tracking = Some(0);
    app.status = None;
    let _ = update_inner(&mut app, Message::ModTrack(0));
    assert!(app.status.is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_track_reply_is_saved_only_for_the_same_mod_in_the_open_instance() {
    let (mut app, root) = list_app(&["Personal"]);
    let inst = app.created.clone().unwrap();
    fs::write(
        inst.meta_path("Personal"),
        "[General]\nmodid=42\ntracked=0\n",
    )
    .unwrap();
    let reply = |root: PathBuf, id, r| Message::ModTracked(root, "Personal".into(), id, r);
    let _ = update_inner(&mut app, reply(root.join("other-instance"), 42, Ok(true)));
    let _ = update_inner(&mut app, reply(root.clone(), 99, Ok(true)));
    assert!(!inst.mod_meta("Personal").tracked());
    app.tracking = Some(0);
    let _ = update_inner(&mut app, reply(root.clone(), 42, Err("HTTP 503".into())));
    assert_eq!(
        app.status,
        Some(tf("status_track_failed", &[("error", &"HTTP 503")]))
    );
    assert!(app.tracking.is_none());
    assert!(!inst.mod_meta("Personal").tracked());
    let _ = update_inner(&mut app, reply(root.clone(), 42, Ok(true)));
    assert!(inst.mod_meta("Personal").tracked());
    assert_eq!(
        app.status,
        Some(tf("status_tracking", &[("name", &"Personal")]))
    );
    // A worker's answer: it must not disarm a confirmation, and it must get
    // through while an installer is open, or `tracking` would stay set for good.
    assert!(is_ambient(&app, &reply(root.clone(), 42, Ok(false))));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_update_check_says_when_the_account_lists_were_not_read() {
    let mut app = nav_app(&[]);
    let result = eidos_nexus::UpdateCheckResult {
        checked: 1,
        account_sync_error: Some("HTTP 503".into()),
        ..Default::default()
    };
    let _ = update_inner(
        &mut app,
        Message::UpdatesChecked {
            root: PathBuf::from("/nowhere"),
            connected: true,
            result: Ok(result),
        },
    );
    let status = app.status.as_deref().unwrap();
    assert!(status.contains(&tf("status_flags_not_synced", &[("error", &"HTTP 503")])));
}

#[test]
fn an_update_check_reports_failed_requests_as_incomplete() {
    let mut app = nav_app(&[]);
    let result = eidos_nexus::UpdateCheckResult {
        checked: 1,
        queried: 1,
        failures: vec![("Example Mod".into(), "HTTP 503".into())],
        ..Default::default()
    };
    let _ = update_inner(
        &mut app,
        Message::UpdatesChecked {
            root: PathBuf::from("/nowhere"),
            connected: true,
            result: Ok(result),
        },
    );
    let status = app.status.as_deref().unwrap();
    assert!(status.contains("1 mod(s) could not be checked"));
    assert!(status.contains("0 update(s) found"));
}

#[test]
fn the_plugin_priority_field_never_outlives_its_menu() {
    let mut app = nav_app(&[]);
    let mut list = PluginList::default();
    for n in ["A.esp", "B.esp", "C.esp"] {
        list.plugins.push(plugin_row(n, "Some Mod"));
    }
    app.plugins = Some(list);
    app.screen = Screen::Main;

    let _ = update_inner(&mut app, Message::OpenPluginMenu(2));
    let _ = update_inner(&mut app, Message::PluginSendToPriorityStart);
    assert_eq!(app.plugin_send_priority.as_ref().map(|(r, _)| *r), Some(2));
    assert_eq!(app.menu_plugin, Some(2), "the field lives INSIDE the card");

    // Dismissing the card drops it - a half-typed index must not be armed
    // for whatever menu opens next.
    let _ = update_inner(&mut app, Message::ClosePluginMenu);
    assert!(app.plugin_send_priority.is_none());

    // And reopening on another row never inherits the old aim.
    let _ = update_inner(&mut app, Message::OpenPluginMenu(0));
    let _ = update_inner(&mut app, Message::PluginSendToPriorityStart);
    let _ = update_inner(&mut app, Message::PluginSendToPriorityChanged("2".into()));
    let _ = update_inner(&mut app, Message::OpenPluginMenu(1));
    assert!(
        app.plugin_send_priority.is_none(),
        "a new menu starts clean"
    );
}

#[test]
fn a_plugin_priority_that_is_not_a_number_says_so_and_moves_nothing() {
    let mut app = nav_app(&[]);
    let mut list = PluginList::default();
    for n in ["A.esp", "B.esp"] {
        list.plugins.push(plugin_row(n, "Some Mod"));
    }
    app.plugins = Some(list);
    app.screen = Screen::Main;
    let before: Vec<String> = app
        .plugins
        .as_ref()
        .unwrap()
        .plugins
        .iter()
        .map(|p| p.name.clone())
        .collect();

    let _ = update_inner(&mut app, Message::OpenPluginMenu(1));
    let _ = update_inner(&mut app, Message::PluginSendToPriorityStart);
    let _ = update_inner(&mut app, Message::PluginSendToPriorityChanged("  ".into()));
    let _ = update_inner(&mut app, Message::PluginSendToPriorityCommit);
    // "Row number", not "load index": the only numeric column the pane
    // draws is the game's hex load index, which this field does NOT take.
    assert!(app.status.as_deref().unwrap_or("").contains("row number"));
    let after: Vec<String> = app
        .plugins
        .as_ref()
        .unwrap()
        .plugins
        .iter()
        .map(|p| p.name.clone())
        .collect();
    assert_eq!(before, after);
    assert!(
        app.plugin_send_priority.is_none(),
        "the field closes either way"
    );
}

/// A menu-bar dropdown opens in TWO steps: the click asks iced where the
/// button is, and the answer opens the menu at that rectangle. Driven here
/// the way the runtime drives it, because the Task the click returns does
/// not run in a test.
fn open_bar_menu(app: &mut App, click: Message, at: Message) {
    let _ = update_inner(app, click);
    let _ = update_inner(app, at);
}

#[test]
fn only_one_menu_bar_dropdown_is_open_at_a_time() {
    // Two cards at the same corner would overlap, and the one underneath
    // would eat clicks aimed at the one on top.
    let mut app = nav_app(&[]);
    let some = |x: f32| {
        Some(iced::Rectangle {
            x,
            y: 38.0,
            width: 36.0,
            height: 30.9,
        })
    };
    open_bar_menu(
        &mut app,
        Message::OpenFileMenu,
        Message::FileMenuAt(some(5.0)),
    );
    assert!(app.file_menu_open && !app.view_menu_open);
    open_bar_menu(
        &mut app,
        Message::OpenViewMenu,
        Message::ViewMenuAt(some(41.0)),
    );
    assert!(app.view_menu_open && !app.file_menu_open);
    open_bar_menu(
        &mut app,
        Message::OpenFileMenu,
        Message::FileMenuAt(some(5.0)),
    );
    assert!(app.file_menu_open && !app.view_menu_open);
    let _ = update_inner(&mut app, Message::CloseFileMenu);
    assert!(!app.file_menu_open);
}

/// The measurement is what a dropdown hangs from, and it must be REMEMBERED:
/// the answer that arrives is the button's real rectangle, and a menu drawn
/// from a stale or absent one is the defect this whole mechanism replaced.
#[test]
fn a_dropdown_remembers_where_its_button_was_measured() {
    let mut app = nav_app(&[]);
    assert_eq!(app.file_menu_at, None, "nothing measured yet");
    let real = iced::Rectangle {
        x: 5.0,
        y: 38.0,
        width: 36.4,
        height: 30.9,
    };
    let _ = update_inner(&mut app, Message::FileMenuAt(Some(real)));
    assert_eq!(app.file_menu_at, Some(real));
    assert!(app.file_menu_open, "the answer is what opens it");

    // A measurement that comes back empty must not erase the last good one -
    // the menu would then fall back to a guess it had already improved on.
    let _ = update_inner(&mut app, Message::CloseFileMenu);
    let _ = update_inner(&mut app, Message::FileMenuAt(None));
    assert_eq!(app.file_menu_at, Some(real), "kept, not cleared");
    assert!(app.file_menu_open, "and it still opens");
}

/// The filter pane is the third surface with the same defect, and it toggles
/// rather than opening - so closing must NOT go looking for a rectangle.
#[test]
fn the_filter_pane_measures_on_the_way_open_and_not_on_the_way_shut() {
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::ToggleFilterPane);
    assert!(!app.filters_open, "the click only asks where the button is");
    let _ = update_inner(
        &mut app,
        Message::FiltersAt(Some(iced::Rectangle {
            x: 411.0,
            y: 72.9,
            width: 56.0,
            height: 26.0,
        })),
    );
    assert!(app.filters_open);
    let _ = update_inner(&mut app, Message::ToggleFilterPane);
    assert!(!app.filters_open, "shut, with no second round trip");
}

#[test]
fn the_file_menu_offers_every_folder_that_resolves_and_no_others() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    app.screen = Screen::Main;
    app.file_menu_open = true;

    // Eidos's own folders stay live even before they exist - several are
    // created on first use, and "not there yet" is a worse answer than an
    // empty folder.
    let i = app.created.as_ref().unwrap();
    let downloads = i.downloads_dir();
    assert!(!downloads.exists(), "not created until the first download");
    let _ = update_inner(&mut app, Message::OpenFolder(downloads.clone()));
    assert!(downloads.is_dir(), "opening it created it");
    // The card builds without an open Proton prefix - that entry is simply
    // the inert one, which is the whole point of drawing rather than hiding.
    assert!(app
        .games
        .first()
        .and_then(|g| g.compatdata.as_ref())
        .is_none());
    let _ = file_menu_card(&app);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_colour_can_be_set_on_an_ordinary_mod_but_never_on_the_games_own_content() {
    let root = temp_portable("skyrimse");
    let mut app = app_for_game("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    fs::create_dir_all(root.join("mods/Real")).unwrap();
    app.created = Some(inst);
    app.mods = vec![
        ModEntry {
            name: "Real".into(),
            enabled: true,
            path: root.join("mods/Real"),
            unmanaged: false,
        },
        ModEntry {
            name: "Skyrim.esm".into(),
            enabled: true,
            path: PathBuf::from("/game/Data/Skyrim.esm"),
            unmanaged: true,
        },
    ];
    app.screen = Screen::Main;

    let _ = update_inner(
        &mut app,
        Message::SetSeparatorColor(0, Some([0x2e, 0x5e, 0x8b])),
    );
    let meta = app.created.as_ref().unwrap().mod_meta("Real");
    assert_eq!(
        meta.color(),
        Some([0x2e, 0x5e, 0x8b]),
        "an ordinary mod takes a colour now"
    );

    // The game's own Data is never written to.
    let before = app.status.clone();
    let _ = update_inner(
        &mut app,
        Message::SetSeparatorColor(1, Some([0x8b, 0x2e, 0x2e])),
    );
    assert_ne!(
        app.status, before,
        "it says something rather than silently doing it"
    );
    assert!(!PathBuf::from("/game/Data/Skyrim.esm/meta.ini").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_saved_note_reaches_the_row_immediately() {
    let root = temp_portable("skyrimse");
    let mut app = app_for_game("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    fs::create_dir_all(root.join("mods/Real")).unwrap();
    app.created = Some(inst);
    app.mods = vec![ModEntry {
        name: "Real".into(),
        enabled: true,
        path: root.join("mods/Real"),
        unmanaged: false,
    }];
    app.screen = Screen::Main;
    refresh_meta_cache(&mut app);
    assert_eq!(app.meta_cache["Real"].notes, None);

    app.info_mod = Some(0);
    app.notes_edit = "needs the AE patch".to_string();
    let _ = update_inner(&mut app, Message::NotesSave);
    // Without dropping the cached row the glyph would not appear until the
    // next full refresh - which is exactly the first time anyone adds a note.
    assert_eq!(
        app.meta_cache["Real"].notes.as_deref(),
        Some("needs the AE patch")
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn installing_from_a_menu_lands_where_the_menu_was_opened() {
    let mut app = nav_app(&["a", "b", "c"]);
    // "Install below b" = the gap after index 1.
    let _ = update_inner(&mut app, Message::InstallAt(2));
    assert_eq!(
        app.install_gap,
        Some(2),
        "the place is held until an archive names itself"
    );
    assert_eq!(
        app.install_at, None,
        "and it is NOT an aim yet - there is no archive"
    );

    // The picker returns one: now it becomes a real aim, paired.
    let _ = update_inner(
        &mut app,
        Message::ModPicked(Some(PathBuf::from("/tmp/M.7z"))),
    );
    assert_eq!(app.install_gap, None, "consumed");
    assert_eq!(
        app.install_at,
        Some((2, PathBuf::from("/tmp/M.7z"))),
        "paired with the archive, so a later failure cannot move something else"
    );
}

/// The window must come back from `update()` with the archive UNOPENED.
/// Doing the extraction here is what froze it: iced processes no events
/// while this call is on the stack, so the compositor stops getting pings
/// and any resize it sent goes unanswered until 7-Zip finishes.
#[test]
fn a_picked_archive_is_handed_to_a_worker_instead_of_blocking_the_window() {
    let (mut app, root) = data_app(&[], &[]);
    let archive = root.join("Some Mod.7z");
    fs::write(&archive, b"not really an archive").unwrap();

    let _ = update_inner(&mut app, Message::ModPicked(Some(archive.clone())));

    let job = app.install_job.as_ref().expect("a job was started");
    assert_eq!(job.archive, archive);
    assert_eq!(job.name, eidos_install::mod_name_for(&archive));
    assert!(
        app.fomod.is_none() && app.picker.is_none() && app.collision.is_none(),
        "nothing was decided yet - the archive has not been read"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A job in flight has no animation running, so the old gate left the window
/// subscribed to nothing: the dialog would never repaint and the finished
/// worker would never be noticed.
#[test]
fn the_window_keeps_receiving_frames_while_an_archive_extracts() {
    let mut app = nav_app(&[]);
    assert!(!anim::needs_frames(&app), "idle asks for nothing");
    app.install_job = Some(fake_job(None));
    assert!(anim::needs_frames(&app));
}

/// A job alone shows a whole-number percentage, so it is polled at 10 Hz
/// rather than at the animation rate: every tick rebuilds the whole window
/// behind the modal. Something that moves gets its 60 Hz back, job or not.
#[test]
fn a_job_alone_is_polled_at_ten_hertz_and_an_animation_restores_sixty() {
    use std::time::Duration;
    let mut app = nav_app(&[]);
    app.ui_prefs.standard.animations = true;
    app.ui_prefs.standard.reduce_motion = false;
    app.install_job = Some(fake_job(None));
    assert!(!anim::animating(&app));
    assert_eq!(anim::frame_period(&app), Duration::from_millis(100));
    app.status_anim.start();
    assert!(anim::needs_frames(&app));
    assert_eq!(anim::frame_period(&app), Duration::from_millis(16));
}

/// A pack or unpack with no worker behind it. `outcome` decides whether it
/// reads as finished, so the whole state machine can be driven without
/// 7-Zip, which CI does not have.
fn fake_transfer(kind: TransferKind, outcome: Option<Result<String, String>>) -> TransferJob {
    use std::sync::atomic::{AtomicBool, AtomicU8};
    use std::sync::{Arc, Mutex};
    let done = outcome.is_some();
    TransferJob {
        kind,
        title: "Packing Eidos-Skyrim".into(),
        target: PathBuf::from("/tmp/eidos-gui-test-nowhere/skyrimse.eidos"),
        percent: Arc::new(AtomicU8::new(0)),
        phase: Arc::new(Mutex::new(eidos_transfer::Phase::Archive)),
        outcome: Arc::new(Mutex::new(outcome)),
        done: Arc::new(AtomicBool::new(done)),
        finished: None,
    }
}

/// The same gate as the extraction, and the same silent failure without it:
/// no frames means no repaint and no poll, so the job finishes on its thread
/// and the window never finds out.
#[test]
fn the_window_keeps_receiving_frames_while_an_instance_is_packed() {
    let mut app = nav_app(&[]);
    assert!(!anim::needs_frames(&app), "idle asks for nothing");
    app.transfer_job = Some(fake_transfer(TransferKind::Pack, None));
    assert!(anim::needs_frames(&app));
    // And stops when there is only a report left to read: sixty frames a
    // second to redraw a sentence is what this gate exists to avoid.
    let _ = update_inner(&mut app, Message::TransferPoll);
    app.transfer_job.as_mut().unwrap().finished = Some(Ok("done".into()));
    assert!(!anim::needs_frames(&app), "a finished job wants nothing");
}

/// The report has to SURVIVE the poll. Clearing the job the way the install
/// does would take the only thing the welcome screen can show - there is no
/// status bar there to fall back on.
#[test]
fn a_finished_transfer_keeps_its_report_until_it_is_closed() {
    let mut app = nav_app(&[]);
    app.transfer_job = Some(fake_transfer(
        TransferKind::Pack,
        Some(Err("Cannot pack now: in use by the Eidos window.".into())),
    ));
    let _ = update_inner(&mut app, Message::TransferPoll);
    let job = app.transfer_job.as_ref().expect("the card stays up");
    let msg = match job.finished.as_ref().expect("collected") {
        Ok(s) | Err(s) => s.clone(),
    };
    assert!(msg.contains("in use by the Eidos window"), "{msg}");
    // A second poll must not collect again - it arrives sixty times a second.
    let _ = update_inner(&mut app, Message::TransferPoll);
    assert!(app.transfer_job.as_ref().unwrap().finished.is_some());
    let _ = update_inner(&mut app, Message::CloseTransferResult);
    assert!(app.transfer_job.is_none());
}

/// A worker that panicked leaves `outcome` empty behind a `done` flag. The
/// user is watching a dialog, so it must say something rather than sit there.
#[test]
fn a_transfer_whose_worker_vanished_still_reports() {
    let mut app = nav_app(&[]);
    let mut job = fake_transfer(TransferKind::Pack, None);
    job.done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    app.transfer_job = Some(job);
    let _ = update_inner(&mut app, Message::TransferPoll);
    let job = app.transfer_job.as_ref().unwrap();
    assert!(matches!(job.finished, Some(Err(_))), "must not hang");
}

/// Unpacking is the one action that has to work with NO instance open: a
/// fresh machine has none, which is why somebody is holding a .eidos file.
#[test]
fn the_unpack_dialog_opens_with_no_instance_and_the_pack_dialog_does_not() {
    let mut app = nav_app(&[]);
    assert!(app.created.is_none());
    let _ = update_inner(&mut app, Message::ShowUnpackDialog);
    assert!(app.unpack.is_some(), "the whole point of the feature");
    let _ = update_inner(&mut app, Message::CloseUnpackDialog);
    assert!(app.unpack.is_none());
    // Pack acts ON an instance, so it says so instead of opening onto one.
    let _ = update_inner(&mut app, Message::ShowPackDialog);
    assert!(app.pack.is_none());
    assert!(app.status.unwrap_or_default().contains("instance"));
}

/// The recovery box is the one Pack option the library cannot see in the
/// dialog's state: it only arrives through the options the worker is given.
#[test]
fn the_recovery_box_reaches_the_pack_worker_and_is_dead_without_par2() {
    let (mut app, _root) = collection_app(&[], &[]);
    let _ = update_inner(&mut app, Message::ShowPackDialog);
    let d = app.pack.as_mut().expect("an instance is open");
    assert_eq!(
        d.recovery, d.par2,
        "on by default exactly when par2 is there"
    );
    // Both states, whatever this machine has installed.
    d.par2 = true;
    d.recovery = true;
    assert!(instances::pack_options(d).recovery);
    let _ = update_inner(&mut app, Message::PackToggleRecovery);
    let d = app.pack.as_ref().unwrap();
    assert!(!d.recovery);
    assert!(
        !instances::pack_options(d).recovery,
        "the untick reaches the worker"
    );
    // Without par2 the box cannot be ticked.
    let d = app.pack.as_mut().unwrap();
    d.par2 = false;
    let _ = update_inner(&mut app, Message::PackToggleRecovery);
    assert!(!app.pack.as_ref().unwrap().recovery);
}

/// A collection install is the third long job, and it shares the one slot
/// the other two use - they are all minutes of archive work on one instance.
#[test]
fn a_collection_install_uses_the_same_single_job_slot() {
    let mut app = nav_app(&[]);
    app.transfer_job = Some(fake_transfer(TransferKind::Collection, None));
    assert!(
        anim::needs_frames(&app),
        "it must get frames like the others"
    );
    // And nothing else may start beside it.
    let _ = update_inner(&mut app, Message::ShowUnpackDialog);
    assert!(app.unpack.is_none());
    let _ = update_inner(&mut app, Message::CollectionInstall);
    assert!(
        app.status.clone().unwrap_or_default().contains("already"),
        "{:?}",
        app.status
    );
}

#[test]
fn collection_runtime_mismatch_requires_a_current_explicit_continuation() {
    let (mut app, root) = collection_app(&[], &[]);
    let target = CollectionTarget {
        instance: root.clone(),
        profile: app.created.as_ref().unwrap().active_profile(),
        installation: app.games[0].selection_id(),
    };
    app.collection = Some(CollectionState {
        install_check: Some(7),
        runtime: None,
        link: "request".into(),
        revision: Some(captured_revision()),
        states: Vec::new(),
        loading: true,
        error: None,
        confirm_fetch: false,
        asked: Default::default(),
        walk: None,
        ..Default::default()
    });
    let mismatch = eidos_collections::recipe::RuntimeCheck::Mismatch {
        observed: "1.7.104.0".into(),
        expected: vec!["1.6.1170.0".into()],
    };
    for (request, changed) in [(6, false), (7, true)] {
        let mut stale = target.clone();
        if changed {
            stale.profile = "another profile".into();
        }
        let _ = update_inner(
            &mut app,
            Message::CollectionInstallChecked {
                request,
                target: stale,
                link: "request".into(),
                result: Ok(mismatch.clone()),
            },
        );
        assert!(app.collection.as_ref().unwrap().runtime.is_none());
        assert!(app.transfer_job.is_none());
    }
    let _ = update_inner(
        &mut app,
        Message::CollectionInstallChecked {
            request: 7,
            target,
            link: "request".into(),
            result: Ok(mismatch),
        },
    );
    assert!(
        app.transfer_job.is_none(),
        "checking an incompatible recipe installs nothing"
    );
    assert!(app.collection.as_ref().unwrap().runtime.is_some());
    assert!(app
        .collection
        .as_ref()
        .unwrap()
        .error
        .as_ref()
        .unwrap()
        .contains("1.7.104.0"));
    let _ = update_inner(
        &mut app,
        Message::CollectionLinkChanged("other recipe".into()),
    );
    assert!(
        app.collection.as_ref().unwrap().runtime.is_none(),
        "a changed recipe needs its own decision"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn collision_backup_choice_preserves_payload_metadata_and_disabled_state() {
    for merge in [false, true] {
        let (mut app, root) = collection_app(&[("Existing", 1)], &[]);
        let inst = app.created.as_ref().unwrap().clone();
        fs::write(root.join("mods/Existing/chosen.esp"), b"old payload").unwrap();
        let old_meta = fs::read(root.join("mods/Existing/meta.ini")).unwrap();
        app.mods[0].enabled = false;
        inst.active().save_modlist(&app.mods).unwrap();
        let archive = root.join("reinstall.zip");
        fs::write(
            &archive,
            include_bytes!("../../tests/fixtures/reinstall.zip"),
        )
        .unwrap();
        app.collision = Some(CollisionPrompt {
            target: update::collection_target(&app).unwrap(),
            backup: false,
            archive,
            name: "Existing".into(),
            game_id: "skyrimse".into(),
            rename_to: "Existing2".into(),
            fomod: false,
            tree: None,
            pick: None,
        });
        let _ = update_inner(&mut app, Message::CollisionBackupChanged(true));
        assert!(app.prefs.retain_install_backup);
        assert!(eidos_instance::Settings::parse(&app.prefs.to_ini()).retain_install_backup);
        // The copy runs on a worker now; drive its task to the `Placed`.
        let task = update_inner(
            &mut app,
            if merge {
                Message::CollisionMerge
            } else {
                Message::CollisionReplace
            },
        );
        assert!(app.place_job.is_some(), "the copy left the window's thread");
        crate::installers::tests::drive(&mut app, task);
        assert!(app.place_job.is_none());
        assert_eq!(
            fs::read(root.join("mods/Existing/chosen.esp")).unwrap(),
            b"new payload",
            "{:?}",
            app.status
        );
        assert_eq!(
            fs::read(root.join("mods/Existing_backup/chosen.esp")).unwrap(),
            b"old payload"
        );
        assert_eq!(
            fs::read(root.join("mods/Existing_backup/meta.ini")).unwrap(),
            old_meta
        );
        assert!(
            !inst
                .modlist()
                .iter()
                .find(|m| m.name == "Existing")
                .unwrap()
                .enabled
        );
        assert!(inst
            .modlist()
            .iter()
            .filter(|m| m.is_backup())
            .all(|m| !m.is_active()));
        assert!(app.status.as_ref().unwrap().contains("Backup retained"));
        fs::remove_dir_all(root).unwrap();
    }
}

/// Installing a collection acts ON an instance, so with none open it says so
/// rather than starting a worker with nowhere to put anything.
#[test]
fn installing_a_collection_needs_an_instance() {
    let mut app = nav_app(&[]);
    assert!(app.created.is_none());
    let _ = update_inner(&mut app, Message::CollectionInstall);
    assert!(app.transfer_job.is_none());
    assert!(app.status.unwrap_or_default().contains("instance"));
}

/// Two 7-Zips on one disk racing each other is slower than either alone, and
/// a pack reading an instance a drop is installing into is worse than slow.
#[test]
fn nothing_else_starts_while_a_transfer_runs() {
    let mut app = nav_app(&[]);
    app.transfer_job = Some(fake_transfer(TransferKind::Pack, None));
    let _ = update_inner(&mut app, Message::ShowUnpackDialog);
    assert!(app.unpack.is_none(), "one at a time");
    assert!(app.status.clone().unwrap_or_default().contains("already"));
    app.dropped = vec![PathBuf::from("/tmp/a.7z")];
    let _ = update_inner(&mut app, Message::DrainDrops);
    assert_eq!(app.dropped.len(), 1, "the drop waits its turn");
    assert!(app.install_job.is_none());
}

/// A copy step's worker holds the instance lock, so a queued drop must wait
/// for its `Placed` rather than start an install the lock would refuse; and a
/// `Placed` for another job is not this one's answer.
#[test]
fn a_queued_drop_waits_for_a_copy_step_and_its_own_answer() {
    let mut app = nav_app(&[]);
    let outcome = std::sync::Arc::new(std::sync::Mutex::new(Some((
        Err("refused".to_string()),
        crate::Restore::Nothing,
    ))));
    app.place_job = Some(crate::PlaceJob {
        id: 7,
        name: "Big Textures".into(),
        target: CollectionTarget {
            instance: PathBuf::from("/tmp/eidos-gui-test-nowhere"),
            profile: "Default".into(),
            installation: String::new(),
        },
        archive: PathBuf::from("/tmp/Big Textures.7z"),
        choice: None,
        outcome,
    });
    app.dropped = vec![PathBuf::from("/tmp/a.7z")];
    let _ = update_inner(&mut app, Message::DrainDrops);
    assert_eq!(app.dropped.len(), 1, "the drop waits its turn");
    assert!(app.install_job.is_none());

    let _ = update_inner(&mut app, Message::Placed(8));
    assert!(app.place_job.is_some(), "another job's answer");
    let _ = update_inner(&mut app, Message::Placed(7));
    assert!(app.place_job.is_none());
    assert_eq!(app.status.as_deref(), Some("refused"));
}

/// A Merge that stops halfway leaves the live mod's meta.ini with its
/// checkpoint warning. Diagnostics read the cached row, so a failed `Placed`
/// has to drop it, or the Health card stays hidden until F5.
#[test]
fn a_failed_copy_step_refreshes_the_target_row() {
    let root = temp_portable("skyrimse");
    let mut app = app_for_game("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    fs::create_dir_all(inst.mods_dir().join("SkyUI")).unwrap();
    app.created = Some(inst.clone());
    app.mods = mods(&["SkyUI"]);
    app.screen = Screen::Main;
    crate::state::refresh_meta_cache(&mut app);
    assert!(app.meta_cache["SkyUI"].install_warning.is_none());

    let mut meta = eidos_instance::ModMeta::default();
    meta.set_install_warning("Merge did not complete; installed content is unverified.");
    meta.write(&inst.mods_dir().join("SkyUI").join("meta.ini"))
        .unwrap();
    let outcome = std::sync::Arc::new(std::sync::Mutex::new(Some((
        Err("Install failed: no space left".to_string()),
        crate::Restore::Nothing,
    ))));
    app.place_job = Some(crate::PlaceJob {
        id: 3,
        name: "SkyUI".into(),
        target: update::collection_target(&app).unwrap(),
        archive: root.join("SkyUI.7z"),
        choice: None,
        outcome,
    });
    let _ = update_inner(&mut app, Message::Placed(3));
    assert!(app.place_job.is_none());
    assert!(
        app.meta_cache["SkyUI"].install_warning.is_some(),
        "the half-merged mod's warning reaches the row Health reads"
    );
    let _ = fs::remove_dir_all(&root);
}

/// An update check that fails midway has already rewritten the meta.ini of
/// the mods before the failure, so the count must come back from disk.
#[test]
fn a_failed_update_check_still_recounts_updates() {
    let root = temp_portable("skyrimse");
    let mut app = app_for_game("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    fs::create_dir_all(inst.mods_dir().join("a")).unwrap();
    app.created = Some(inst.clone());
    app.mods = mods(&["a"]);
    app.screen = Screen::Main;
    crate::state::refresh_meta_cache(&mut app);
    crate::state::recompute_counts(&mut app);
    assert_eq!(app.updated_count, 0);

    fs::write(
        inst.mods_dir().join("a").join("meta.ini"),
        "[General]\nversion=1.0\nnewestVersion=2.0\n",
    )
    .unwrap();
    app.update_in_progress = true;
    let next = update_inner(
        &mut app,
        Message::UpdatesChecked {
            root: root.clone(),
            connected: true,
            result: Err("lock held".into()),
        },
    );
    assert_eq!(
        app.updated_count, 1,
        "the mod rewritten before the failure counts"
    );
    assert_eq!(next.units(), 0, "no Nexus id, so no requirements refresh");
    assert!(!app.update_in_progress);
    let _ = fs::remove_dir_all(&root);
}

/// The requirements refresh and the update check both write meta.ini under the
/// instance lock, which a second thread of this process is refused. So the
/// refresh starts only once the check answered, failed or not, and Check for
/// updates stays off until the refresh answered too. Starting it signs in to
/// Nexus for real, so these tests ask the decision and never send a check
/// answer for an instance that has a Nexus id.
#[test]
fn the_requirements_refresh_runs_after_the_update_check_never_beside_it() {
    let (mut app, root) = collection_app(&[("Mod", 42)], &[]);
    let target = |app: &App, root: &Path, connected: bool| {
        nexus::requirements_refresh_target(app, root, connected).map(|(i, d)| (i.root, d.id))
    };
    assert_eq!(
        target(&app, &root, true),
        Some((root.clone(), "skyrimse")),
        "the checked instance, still open, with a Nexus mod"
    );
    assert_eq!(
        target(&app, &root, false),
        None,
        "a check that could not sign in is not followed by a second sign-in"
    );
    assert_eq!(
        target(&app, Path::new("/elsewhere"), true),
        None,
        "another instance was opened while the check ran"
    );

    for error in [None, Some("HTTP 502")] {
        app.update_in_progress = true;
        app.status = Some("Update check: 1 mod(s) checked.".into());
        let result = error.map_or(Ok(0), |e| Err(e.to_string()));
        let _ = update_inner(
            &mut app,
            Message::RequirementsRefreshed(root.clone(), result),
        );
        assert!(!app.update_in_progress);
        let status = app.status.clone().unwrap();
        assert!(status.starts_with("Update check"), "{status}");
        assert_eq!(
            status.contains("HTTP 502"),
            error.is_some(),
            "the refresh error follows the check's summary: {status}"
        );
    }
    // Another instance's answer still frees the button.
    app.update_in_progress = true;
    let _ = update_inner(
        &mut app,
        Message::RequirementsRefreshed(PathBuf::from("/elsewhere"), Ok(0)),
    );
    assert!(!app.update_in_progress);
    let _ = fs::remove_dir_all(&root);
}

/// Nothing to look up, nothing started: the update check's answer for an
/// instance whose mods have no Nexus id frees the button at once.
#[test]
fn an_instance_without_nexus_ids_starts_no_requirements_refresh() {
    let root = temp_portable("skyrimse");
    let mut app = app_for_game("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    fs::create_dir_all(inst.mods_dir().join("Local")).unwrap();
    fs::write(
        inst.mods_dir().join("Local").join("meta.ini"),
        "[General]\nversion=1.0\n",
    )
    .unwrap();
    app.created = Some(inst);
    app.mods = mods(&["Local"]);
    app.screen = Screen::Main;
    crate::state::refresh_meta_cache(&mut app);
    assert_eq!(
        nexus::requirements_refresh_target(&app, &root, true).map(|(i, _)| i.root),
        None
    );
    for result in [Ok(Default::default()), Err("HTTP 503".to_string())] {
        app.update_in_progress = true;
        let next = update_inner(
            &mut app,
            Message::UpdatesChecked {
                root: root.clone(),
                connected: true,
                result,
            },
        );
        assert_eq!(next.units(), 0, "no refresh started");
        assert!(!app.update_in_progress, "Check for updates is back on");
    }
    let _ = fs::remove_dir_all(&root);
}

/// A copy step that panics still answers. `unblock` would otherwise re-raise
/// the panic in a task the executor drops, no `Placed` would come back, and
/// the modal (which has no dismiss) would stay up for the session.
#[test]
fn a_panicking_copy_step_still_closes_its_modal() {
    let (mut app, root) = collection_app(&[], &[]);
    let target = update::collection_target(&app).unwrap();
    let task = crate::modinfo::place_on_worker(
        &mut app,
        target,
        "Odd Archive".into(),
        root.join("odd.7z"),
        None,
        |_| panic!("synthetic copy-step panic"),
    );
    assert!(app.place_job.is_some());
    crate::installers::tests::drive(&mut app, task);
    assert!(app.place_job.is_none(), "the modal closed");
    assert!(
        app.status
            .as_deref()
            .unwrap_or_default()
            .contains("Odd Archive"),
        "{:?}",
        app.status
    );
    fs::remove_dir_all(root).unwrap();
}

/// Polling before the worker is done must leave the job alone - taking the
/// (empty) outcome would drop the install on the floor.
#[test]
fn polling_an_unfinished_job_leaves_it_running() {
    let mut app = nav_app(&[]);
    app.install_job = Some(fake_job(None));
    let _ = update_inner(&mut app, Message::InstallPoll);
    assert!(app.install_job.is_some(), "still extracting");
}

/// And a failure has to reach the status bar: the worker is off-screen, so
/// an error it swallows is an install that silently never happened.
#[test]
fn a_finished_job_reports_its_failure_and_clears_itself() {
    let mut app = nav_app(&[]);
    app.install_job = Some(fake_job(Some(Err(eidos_install::InstallError::Extract(
        "Cannot open the file as archive".into(),
    )))));
    let _ = update_inner(&mut app, Message::InstallPoll);
    assert!(app.install_job.is_none(), "the finished job is taken");
    let s = app.status.clone().unwrap_or_default();
    assert!(s.contains("Cannot open the file as archive"), "{s}");
}

/// A multi-file drop is walked one archive at a time. Without this the queue
/// would spawn a worker per file at once: several 7-Zip processes competing
/// for the disk, and their extractions racing to create `mods/<name>/`.
#[test]
fn a_queued_archive_waits_for_the_one_being_extracted() {
    let (mut app, root) = data_app(&[], &[]);
    app.install_job = Some(fake_job(None));
    app.dropped = vec![root.join("Second.7z")];
    fs::write(root.join("Second.7z"), b"x").unwrap();

    let _ = update_inner(&mut app, Message::DrainDrops);

    assert_eq!(app.dropped.len(), 1, "still queued, untouched");
    assert_eq!(
        app.install_job.as_ref().map(|j| j.name.clone()).as_deref(),
        Some("Some Mod"),
        "and the running job was not replaced"
    );
    let _ = fs::remove_dir_all(&root);
}

/// An `InstallJob` with no worker behind it: `outcome` decides whether it
/// reads as finished, so the state machine can be driven without 7-Zip
/// (which CI does not have).
fn fake_job(
    outcome: Option<Result<eidos_install::Opened, eidos_install::InstallError>>,
) -> InstallJob {
    use std::sync::atomic::{AtomicBool, AtomicU8};
    use std::sync::{Arc, Mutex};
    let done = outcome.is_some();
    InstallJob {
        fresh: false,
        cancel: Arc::new(AtomicBool::new(false)),
        target: None,
        name: "Some Mod".into(),
        archive: PathBuf::from("/tmp/Some Mod.7z"),
        percent: Arc::new(AtomicU8::new(0)),
        outcome: Arc::new(Mutex::new(outcome)),
        done: Arc::new(AtomicBool::new(done)),
    }
}

#[test]
fn cancelling_the_picker_forgets_the_position() {
    let mut app = nav_app(&["a", "b"]);
    let _ = update_inner(&mut app, Message::InstallAt(1));
    let _ = update_inner(&mut app, Message::ModPicked(None));
    assert_eq!(
        app.install_gap, None,
        "a cancelled pick must not aim the NEXT install"
    );
    assert_eq!(app.install_at, None);
}

#[test]
fn a_menu_install_under_a_filter_says_it_is_going_to_the_end() {
    let mut app = nav_app(&["Alpha", "Bravo"]);
    app.search = "Alpha".to_string();
    let _ = update_inner(&mut app, Message::InstallAt(1));
    // The gap between two visible rows means nothing when rows are hidden -
    // the same promise the drag makes, made the same way.
    assert_eq!(app.install_gap, None);
    assert!(app
        .pending_note
        .as_deref()
        .unwrap_or("")
        .contains("end of the list"));
}

#[test]
fn an_empty_mod_can_be_created_at_a_position() {
    let root = temp_portable("skyrimse");
    let mut app = app_for_game("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    app.created = Some(inst);
    app.mods = mods(&["a", "b", "c"]);
    app.screen = Screen::Main;

    let _ = update_inner(&mut app, Message::CreateEmptyModAt(1));
    assert_eq!(app.mods.len(), 4);
    assert_eq!(
        app.selected_mod,
        Some(1),
        "the new row is where it was asked for"
    );
    assert!(app.mods[1].name.starts_with("New Mod"));
    assert_eq!(
        app.mods[2].name, "b",
        "everything after it shifted, not got overwritten"
    );
    assert!(app.selected_mods.is_empty(), "stale indices are dropped");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_toolbar_separator_card_opens_at_the_click_not_at_an_old_menu() {
    let root = temp_portable("skyrimse");
    let mut app = app_for_game("skyrimse");
    let inst = Instance::portable(root.clone());
    inst.create().unwrap();
    app.created = Some(inst);
    app.mods = mods(&["a", "b"]);
    let mut list = PluginList::default();
    list.plugins.push(plugin_row("A.esp", "a"));
    app.plugins = Some(list);
    app.screen = Screen::Main;
    let old = iced::Point::new(900.0, 300.0);
    let click = iced::Point::new(40.0, 20.0);

    // A plugin menu dismissed by an outside click leaves its anchor behind.
    let _ = update_inner(&mut app, Message::PointerAt(old));
    let _ = update_inner(&mut app, Message::OpenPluginMenu(0));
    let _ = update_inner(&mut app, Message::ClosePluginMenu);
    let _ = update_inner(&mut app, Message::PointerAt(click));
    let _ = update_inner(&mut app, Message::AddSeparator(0));
    assert!(app.rename.is_some(), "the separator was created");
    assert_eq!(
        app.menu_at,
        Some(click),
        "the card opens at the toolbar click"
    );

    // From a mod's context menu the card keeps that menu's frozen anchor.
    let _ = update_inner(&mut app, Message::CloseMenu);
    let _ = update_inner(&mut app, Message::PointerAt(old));
    let _ = update_inner(&mut app, Message::OpenModMenu(1));
    let _ = update_inner(&mut app, Message::PointerAt(click));
    let _ = update_inner(&mut app, Message::CreateEmptyModAt(1));
    assert!(app.rename.is_some(), "the mod was created");
    assert_eq!(app.menu_at, Some(old), "the menu's own anchor is kept");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn bulk_enable_touches_only_what_is_on_screen_and_needs_two_clicks() {
    let mut app = nav_app(&["Alpha", "Bravo", "Ivy"]);
    for m in app.mods.iter_mut() {
        m.enabled = false;
    }
    // A filter that hides Ivy.
    app.search = "a".to_string(); // Alpha, Bravo
    assert_eq!(mods_visible_for_bulk(&app), vec![0, 1]);

    // First click only arms.
    let _ = update_inner(&mut app, Message::SetAllModsEnabled(true));
    assert_eq!(app.confirm_set_all, Some(true));
    assert!(!app.mods[0].enabled, "nothing happened yet");

    let _ = update_inner(&mut app, Message::SetAllModsEnabled(true));
    assert!(app.mods[0].enabled && app.mods[1].enabled);
    assert!(!app.mods[2].enabled, "the hidden row was NOT touched");
    assert_eq!(app.confirm_set_all, None, "disarmed after firing");
}

#[test]
fn arming_enable_all_and_clicking_disable_all_does_not_fire() {
    let mut app = nav_app(&["a", "b"]);
    let _ = update_inner(&mut app, Message::SetAllModsEnabled(true));
    assert_eq!(app.confirm_set_all, Some(true));
    // A different TARGET is a different action: it re-arms, it does not fire.
    let _ = update_inner(&mut app, Message::SetAllModsEnabled(false));
    assert_eq!(app.confirm_set_all, Some(false));
    assert!(app.mods.iter().all(|m| m.enabled), "nothing was disabled");
}

#[test]
fn a_download_can_be_dropped_into_an_empty_mod_list() {
    // A fresh instance has no rows, so there is nothing to aim at except the
    // trailing strip. Without it the drag can never become aimed and the
    // release installs nothing, silently.
    let mut app = nav_app(&[]);
    app.downloads = vec![dl_row("First.7z")];
    let _ = update_inner(&mut app, Message::DownloadDragStart(0));
    let _ = update_inner(&mut app, Message::DownloadDragOverGap(0));
    assert!(app.download_drag.as_ref().is_some_and(|d| d.aimed));
    let _ = update_inner(&mut app, Message::DownloadDragDrop);
    assert_eq!(app.install_at.as_ref().map(|(g, _)| *g), Some(0));
}

#[test]
fn merging_onto_an_existing_mod_never_moves_it() {
    // The mod already has a place in the load order; honouring a drop's
    // target priority would yank it out and flip every conflict it is in.
    let mut app = nav_app(&["a", "b"]);
    app.install_at = Some((0, PathBuf::from("/tmp/Mod.7z")));
    let _ = update_inner(&mut app, Message::CollisionMerge);
    assert_eq!(app.install_at, None, "the aim is discarded, not applied");
}

#[test]
fn a_cancelled_install_does_not_leave_its_target_for_the_next_one() {
    let mut app = nav_app(&["a"]);
    for cancel in [
        Message::FomodCancel,
        Message::PickerCancel,
        Message::CollisionCancel,
    ] {
        app.install_at = Some((0, PathBuf::from("/tmp/Mod.7z")));
        let _ = update_inner(&mut app, cancel);
        assert_eq!(app.install_at, None);
    }
}

#[test]
fn a_multi_file_drop_is_drained_one_file_at_a_time() {
    let mut app = nav_app(&["a"]);
    // Three files arrive as three messages, not one.
    for n in ["one.7z", "two.zip", "three.rar"] {
        let _ = update_inner(
            &mut app,
            Message::FileDropped(PathBuf::from("/tmp").join(n)),
        );
    }
    assert_eq!(app.dropped.len(), 3, "queued, not handled inline");

    // With no instance open, the queue is dropped with one explanation
    // rather than three.
    assert!(app.created.is_none());
    let _ = update_inner(&mut app, Message::DrainDrops);
    assert!(app.dropped.is_empty());
    assert!(app
        .status
        .as_deref()
        .unwrap_or("")
        .contains("game instance"));
}

#[test]
fn a_dropped_file_that_is_not_a_mod_archive_is_named_and_skipped() {
    let mut app = app_for_game("skyrimse");
    let root = temp_portable("skyrimse");
    app.created = Some(Instance::portable(root.clone()));
    let _ = update_inner(&mut app, Message::FileDropped(root.join("notes.txt")));
    let _ = update_inner(&mut app, Message::DrainDrops);
    let msg = app.status.clone().unwrap_or_default();
    assert!(msg.contains("notes.txt"), "{msg}");
    assert!(msg.contains(".7z"), "and it says what IS accepted: {msg}");
    let _ = fs::remove_dir_all(&root);
}

/// A throwaway logs dir with one session file, and the pane loaded from it.
fn log_fixture(body: &str) -> (LogPaneState, PathBuf) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "eidos-logs-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::create_dir_all(&dir);
    let f = dir.join("gui.20260824-170411.1234.log");
    fs::write(&f, body).unwrap();
    (
        load_log_pane(vec![f.clone()], f, eidos_log::Level::Info),
        dir,
    )
}

#[test]
fn a_tool_extension_with_an_unresolvable_placeholder_is_refused_not_run() {
    let mut app = nav_app(&[]);
    assert!(
        app.created.is_none(),
        "no instance, so the instance placeholder cannot resolve"
    );
    app.addons = vec![eidos_addons::parse_addon(
        "id='x'\nname='X'\nkind='tool'\nexec='sh'\nargs=['-c','ls {instance}']\n",
        std::path::Path::new("/x.toml"),
    )
    .unwrap()];
    let _ = update_inner(&mut app, Message::RunAddon("x".to_string()));
    let msg = app.status.clone().unwrap_or_default();
    assert!(msg.contains("instance"), "it names what is missing: {msg}");
    assert!(msg.contains("needs"), "{msg}");
}

#[test]
fn the_log_pane_filters_by_level_and_says_what_it_is_hiding() {
    let (pane, dir) = log_fixture(
        "2026-08-24 17:04:11.238 DEBUG resolving layers\n\
         2026-08-24 17:04:11.239 INFO  mounted 412 layers\n\
         2026-08-24 17:04:11.240 ERROR could not open the prefix\n",
    );
    assert_eq!(pane.total, 3, "every record is counted, filtered or not");
    assert_eq!(pane.lines.len(), 2, "Debug is below the floor");
    assert_eq!(
        pane.lines[0],
        (eidos_log::Level::Info, "mounted 412 layers".to_string())
    );
    assert_eq!(pane.lines[1].0, eidos_log::Level::Error);
    assert!(!pane.truncated);

    // Lowering the floor shows everything.
    let all = load_log_pane(
        pane.files.clone(),
        pane.current.clone(),
        eidos_log::Level::Debug,
    );
    assert_eq!(all.lines.len(), 3);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_multi_line_message_stays_attached_to_its_record() {
    let (pane, dir) = log_fixture(
        "2026-08-24 17:04:11.240 ERROR mount failed:\n    \
         fuse: device not found\n    try: modprobe fuse\n",
    );
    // Three lines on disk, ONE record: the continuation lines carry no
    // level, and inventing one for them would put text at a severity
    // nothing claimed.
    assert_eq!(pane.total, 1);
    assert_eq!(pane.lines.len(), 1);
    assert!(
        pane.lines[0].1.contains("device not found"),
        "{:?}",
        pane.lines[0].1
    );
    assert!(pane.lines[0].1.contains("modprobe fuse"));

    // And filtering it out takes its continuations with it.
    let quiet = load_log_pane(
        pane.files.clone(),
        pane.current.clone(),
        eidos_log::Level::Debug,
    );
    assert_eq!(quiet.lines.len(), 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_filtered_out_records_continuations_do_not_land_on_the_record_before_it() {
    // `concat!` rather than a `\`-continued literal: the continuation eats
    // the following source indentation INTO the next line, which pushes the
    // timestamp off the offset `parse_line` reads.
    let (pane, dir) = log_fixture(concat!(
        "2026-08-24 17:04:11.238 ERROR mount failed\n",
        "2026-08-24 17:04:11.239 DEBUG probing layers\n",
        "    layer 3: /mods/AAA\n",
        "    layer 4: /mods/BBB\n",
    ));
    // The Debug record is below the floor; its two continuation lines belong
    // to IT, not to the error above. Attaching them there would put a debug
    // trace under an error's severity and call it evidence.
    assert_eq!(pane.lines.len(), 1);
    assert_eq!(pane.lines[0].1, "mount failed", "{:?}", pane.lines[0].1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_line_orphaned_by_the_tail_seek_is_dropped_rather_than_guessed_at() {
    // Reading only the END of a big file lands mid-line. That fragment
    // belongs to a record that is not in the buffer, so there is nothing to
    // attach it to and nothing honest to say about its level.
    let (pane, dir) = log_fixture("ount 412 layers\n2026-08-24 17:04:11.239 INFO  mounted\n");
    assert_eq!(pane.lines.len(), 1);
    assert_eq!(pane.lines[0].1, "mounted");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_empty_or_unreadable_session_is_not_a_panic() {
    let (pane, dir) = log_fixture("");
    assert_eq!(pane.total, 0);
    assert!(pane.lines.is_empty());
    let _ = fs::remove_dir_all(&dir);

    // A file that is not there at all.
    let gone = std::env::temp_dir().join("eidos-no-such.log");
    let pane = load_log_pane(vec![gone.clone()], gone, eidos_log::Level::Info);
    assert!(pane.lines.is_empty());
}

#[test]
fn the_ini_editor_writes_the_profiles_copy_in_the_encoding_it_found() {
    let (mut app, root) = data_app(&[], &[]);
    let inst = app.created.clone().unwrap();
    let prof = inst.active();
    // A CP1252 file: Windows-written game INIs are as often this as UTF-8,
    // and re-encoding one silently mangles every accented value in it.
    let path = prof.ini_path("Skyrim.ini");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"[General]\nsLanguage=Fran\xe7ais").unwrap();

    let _ = update_inner(&mut app, Message::ShowIniEditor);
    let ed = app.ini_editor.as_ref().expect("the editor opened");
    assert_eq!(ed.current, "Skyrim.ini");
    assert!(
        ed.cp1252,
        "the file was not UTF-8 and must be written back as it was read"
    );
    assert!(ed.original.contains("Français"), "decoded: {}", ed.original);
    assert!(!ed.dirty, "opening a file is not an edit");
    assert!(!ed.missing);

    // Saving an untouched buffer must not grow the file. `Content::text()`
    // always ends with a newline, and this one did not.
    let _ = update_inner(&mut app, Message::IniEditorSave);
    assert_eq!(
        fs::read(&path).unwrap(),
        b"[General]\nsLanguage=Fran\xe7ais",
        "byte-identical after a no-op save"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_ini_editor_refuses_to_switch_away_from_unsaved_edits() {
    let (mut app, root) = data_app(&[], &[]);
    let _ = update_inner(&mut app, Message::ShowIniEditor);
    {
        let ed = app.ini_editor.as_mut().unwrap();
        ed.dirty = true;
    }
    let _ = update_inner(
        &mut app,
        Message::IniEditorPick("SkyrimPrefs.ini".to_string()),
    );
    assert_eq!(
        app.ini_editor.as_ref().unwrap().current,
        "Skyrim.ini",
        "switching would have thrown the edits away without saying so"
    );
    assert!(app.status.as_deref().unwrap_or("").contains("unsaved"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_ini_the_profile_does_not_have_yet_opens_empty_and_says_so() {
    let (mut app, root) = data_app(&[], &[]);
    let _ = update_inner(&mut app, Message::ShowIniEditor);
    let ed = app.ini_editor.as_ref().unwrap();
    assert!(ed.missing, "a fresh profile owns none of them");
    assert!(ed.original.is_empty());
    assert!(
        !ed.cp1252,
        "an absent file is not CP1252 - it would be written back wrong"
    );

    // Saving creates it, and the flag clears.
    let _ = update_inner(&mut app, Message::IniEditorSave);
    assert!(!app.ini_editor.as_ref().unwrap().missing);
    assert!(app
        .created
        .as_ref()
        .unwrap()
        .active()
        .ini_path("Skyrim.ini")
        .is_file());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_button_says_how_many_criteria_are_narrowing_the_list() {
    // A list that looks short must always say why.
    let mut app = nav_app(&["a"]);
    assert_eq!(app.filters.active_count(), 0);
    app.filters.set(FilterField::Active, Criterion::Require);
    app.filters.set(FilterField::Update, Criterion::Exclude);
    assert_eq!(app.filters.active_count(), 2);
    let _ = update_inner(&mut app, Message::ClearFilters);
    assert_eq!(app.filters.active_count(), 0, "Clear really clears");
}

#[test]
fn send_to_top_moves_as_far_as_the_engine_allows_not_to_row_zero() {
    // The defect this shipped with: gap 0 is refused for every plugin,
    // because the game's own masters sit above them - so the action did
    // nothing at all, silently.
    let spec = GameSpec::for_id("skyrimse").unwrap();
    let mut list = PluginList::default();
    list.plugins.push(plugin_row("Skyrim.esm", ""));
    for n in ["A.esp", "B.esp", "C.esp"] {
        list.plugins.push(plugin_row(n, "Some Mod"));
    }
    list.plugins[0].is_master = true;
    // C is last; sending it to the top must land it above A, not above the
    // master.
    let gap = list
        .edge_gap(&[3], true, &spec)
        .expect("a reachable destination");
    assert!(gap >= 1, "never above the game's own master, got {gap}");
    assert!(
        list.move_plugins_to(&[3], gap, &spec),
        "and the move is accepted"
    );
    list.refresh(&spec);
    let names: Vec<&str> = list.plugins.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names[0], "Skyrim.esm", "the master did not move");
    assert_eq!(names[1], "C.esp", "C went as high as it may: {names:?}");

    // Already there: reported as such rather than rewritten.
    assert_eq!(list.edge_gap(&[1], true, &spec), None);
}

#[test]
fn send_to_bottom_lands_the_selection_last() {
    let spec = GameSpec::for_id("skyrimse").unwrap();
    let mut list = PluginList::default();
    for n in ["A.esp", "B.esp", "C.esp"] {
        list.plugins.push(plugin_row(n, "Some Mod"));
    }
    let gap = list.edge_gap(&[0], false, &spec).expect("a destination");
    assert!(list.move_plugins_to(&[0], gap, &spec));
    list.refresh(&spec);
    let names: Vec<&str> = list.plugins.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names.last(), Some(&"A.esp"), "{names:?}");
    assert_eq!(list.edge_gap(&[2], false, &spec), None, "already last");
}

#[test]
fn activate_all_leaves_the_engines_own_plugins_alone() {
    // Writing them would be a lie the next refresh silently corrects.
    let mut app = app_for_game("skyrimse");
    let mut list = PluginList::default();
    list.plugins.push(plugin_row("Skyrim.esm", ""));
    list.plugins.push(plugin_row("Mine.esp", "Some Mod"));
    list.plugins[0].enabled = true;
    list.plugins[1].enabled = false;
    app.plugins = Some(list);
    let _ = update_inner(&mut app, Message::PluginsSetAll(true));
    let list = app.plugins.as_ref().unwrap();
    assert!(
        list.plugins
            .iter()
            .find(|p| p.name == "Mine.esp")
            .unwrap()
            .enabled
    );
    // And saying nothing changed is itself an outcome worth stating.
    let _ = update_inner(&mut app, Message::PluginsSetAll(true));
    assert!(
        app.status.as_deref().unwrap_or("").contains("already"),
        "{:?}",
        app.status
    );
}

#[test]
fn deactivate_all_under_a_filter_touches_only_the_shown_plugins() {
    let mut app = app_for_game("skyrimse");
    let mut list = PluginList::default();
    for n in ["Armour.esp", "Armour Patch.esp", "Weapons Patch.esp"] {
        list.plugins.push(plugin_row(n, "Some Mod"));
    }
    app.plugins = Some(list);
    app.plugin_search = "  patch ".into();
    assert_eq!(
        crate::view::set_all_plugins_label(&app, false),
        "Deactivate all shown (2)"
    );
    let _ = update_inner(&mut app, Message::PluginsSetAll(false));
    let on: Vec<&str> = app
        .plugins
        .as_ref()
        .unwrap()
        .plugins
        .iter()
        .filter(|p| p.enabled)
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(on, ["Armour.esp"], "the hidden row keeps its state");
    // Nothing shown is left to change: the status names the shown rows.
    let _ = update_inner(&mut app, Message::PluginsSetAll(false));
    assert_eq!(
        app.status.as_deref(),
        Some(t("status_plugins_shown_none_to_deactivate"))
    );
    // A filter that matches no row says so instead of giving a reason.
    app.plugin_search = "nothing".into();
    let _ = update_inner(&mut app, Message::PluginsSetAll(false));
    assert_eq!(app.status.as_deref(), Some(t("status_plugins_none_shown")));
    // A menu opened on a row does not survive the filter changing.
    app.menu_plugin = Some(1);
    let _ = update_inner(&mut app, Message::PluginSearchChanged("armour".into()));
    assert_eq!(app.menu_plugin, None);
}

#[test]
fn a_second_identify_cannot_start_while_one_is_running() {
    // Two whole-file hashes racing to write one sidecar.
    let mut app = nav_app(&[]);
    app.identifying_download = Some("a.zip".into());
    let _ = update_inner(&mut app, Message::IdentifyDownload("b.zip".into()));
    assert_eq!(
        app.identifying_download.as_deref(),
        Some("a.zip"),
        "the first one still owns it"
    );
}

#[test]
fn right_clicking_a_plugin_outside_the_selection_takes_that_row_alone() {
    // Same rule as the mod list: otherwise a batch action would run on rows
    // the user can no longer see.
    let mut app = app_for_game("skyrimse");
    let mut list = PluginList::default();
    for n in ["A.esp", "B.esp", "C.esp"] {
        list.plugins.push(plugin_row(n, "Some Mod"));
    }
    app.plugins = Some(list);
    app.selected_plugins.extend([0, 1]);
    let _ = update_inner(&mut app, Message::OpenPluginMenu(2));
    assert_eq!(app.menu_plugin, Some(2), "the menu opens on the row");
    assert!(app.selected_plugins.is_empty(), "the old set is dropped");
    assert_eq!(app.selected_plugin, Some(2));

    // Right-clicking INSIDE the selection keeps it whole.
    app.selected_plugins.extend([0, 1]);
    let _ = update_inner(&mut app, Message::OpenPluginMenu(1));
    assert_eq!(app.selected_plugins.len(), 2, "the set survives");
}

#[test]
fn opening_the_origin_of_a_vanilla_plugin_says_so_instead_of_doing_nothing() {
    // A menu action that silently no-ops reads as a broken button.
    let mut app = app_for_game("skyrimse");
    let mut list = PluginList::default();
    list.plugins.push(plugin_row("Skyrim.esm", ""));
    app.plugins = Some(list);
    let _ = update_inner(&mut app, Message::OpenPluginOrigin(0));
    assert!(
        app.status
            .as_deref()
            .unwrap_or("")
            .contains("game's own Data"),
        "{:?}",
        app.status
    );
}

#[test]
fn the_backups_dialog_offers_ini_restore_points_for_a_game_with_inis() {
    use eidos_instance::BackupKind;
    let (mut app, _root) = list_app(&["A"]);
    let prof = app.created.as_ref().unwrap().active();
    fs::create_dir_all(prof.dir()).unwrap();
    fs::write(prof.ini_path("Skyrim.ini"), "a").unwrap();
    let _ = update_inner(&mut app, Message::ShowBackupsDialog);
    let (files, list) = app
        .backups
        .as_ref()
        .unwrap()
        .inis
        .clone()
        .expect("Skyrim SE has INIs");
    assert!(list.is_empty());
    let _ = update_inner(&mut app, Message::CreateBackup(BackupKind::Inis(files)));
    let stamp = app.backups.as_ref().unwrap().inis.as_ref().unwrap().1[0].stamp;
    fs::write(prof.ini_path("Skyrim.ini"), "b").unwrap();
    let _ = update_inner(
        &mut app,
        Message::RestoreBackup(BackupKind::Inis(files), stamp),
    );
    assert_eq!(
        fs::read_to_string(prof.ini_path("Skyrim.ini")).unwrap(),
        "a"
    );
}

#[test]
fn the_backups_dialog_reads_both_lists_and_restores_through_the_instance() {
    use eidos_instance::BackupKind;
    let root = std::env::temp_dir().join(format!("eidos-gui-bk-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let inst = eidos_instance::Instance::portable(root.clone());
    inst.create().unwrap();
    let prof = inst.active();
    fs::write(prof.dir().join("modlist.txt"), "+Kept\n").unwrap();

    let mut app = nav_app(&[]);
    app.created = Some(inst);
    let _ = update_inner(&mut app, Message::CreateBackup(BackupKind::ModList));
    let _ = update_inner(&mut app, Message::ShowBackupsDialog);
    let state = app.backups.as_ref().expect("the dialog opened");
    assert_eq!(state.mods.len(), 1, "the mod-list restore point is listed");
    let stamp = state.mods[0].stamp;

    // Destroy the list, restore it through the message the button sends.
    fs::write(prof.dir().join("modlist.txt"), "+Ruined\n").unwrap();
    let _ = update_inner(&mut app, Message::RestoreBackup(BackupKind::ModList, stamp));
    assert_eq!(
        fs::read_to_string(prof.dir().join("modlist.txt")).unwrap(),
        "+Kept\n"
    );
    assert!(app.backups.is_none(), "the dialog closes on a restore");
    assert!(
        app.status.as_deref().unwrap_or("").contains("Restored"),
        "the outcome is said out loud: {:?}",
        app.status
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn releasing_the_button_that_armed_a_confirmation_does_not_cancel_it() {
    // The reported bug, and the half the previous fix missed: the pointer
    // fix covered MOVING, but every left-button release publishes
    // PointerReleased, so letting go of the very click that armed Delete
    // disarmed it again. The confirmation flashed for as long as the button
    // was held down - about a tenth of a second - and could never be
    // completed.
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::DeleteDownload("a.zip".into()));
    let _ = update_inner(&mut app, Message::PointerReleased);
    assert_eq!(
        app.confirm_delete_download.as_deref(),
        Some("a.zip"),
        "letting go is the end of that same click, not a new action"
    );
    // The same release must not cancel the other confirmations either.
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::DeleteSave(0));
    let _ = update_inner(&mut app, Message::PointerReleased);
    assert!(app.confirm_delete_save.is_some(), "saves too");

    // Every drag the release ladder can cancel has to be exempt. Adding one
    // and forgetting it here reintroduces the exact bug above, through a
    // different door: the release emits the cancel, the cancel counts as an
    // action, and the confirmation is gone before the second click lands.
    let mut app = nav_app(&[]);
    for cancel in [
        Message::DragCancel,
        Message::PluginDragCancel,
        Message::DownloadDragCancel,
    ] {
        app.confirm_delete_download = Some("a.zip".into());
        let _ = update_inner(&mut app, cancel.clone());
        assert_eq!(
            app.confirm_delete_download.as_deref(),
            Some("a.zip"),
            "cancelling a drag is the absence of an action"
        );
    }
}

#[test]
fn a_release_that_commits_a_drag_still_counts_as_an_action() {
    // The exemption is not blanket: a release that DROPS a dragged mod is a
    // real action, and it must cancel an armed confirmation like any other.
    let mut app = nav_app(&["a", "b", "c"]);
    app.drag_state = Some(DragState {
        from: 0,
        gap: 2,
        aimed: true,
    });
    let _ = update_inner(&mut app, Message::DeleteDownload("a.zip".into()));
    let _ = update_inner(&mut app, Message::PointerReleased);
    assert_eq!(
        app.confirm_delete_download, None,
        "a committed drop is an action"
    );
}

#[test]
fn holding_a_modifier_does_not_cancel_an_armed_confirmation() {
    // Ctrl is how a multi-selection is made, so pressing or releasing it
    // around a batch action is part of that gesture, not a decision to do
    // something else. The handler only stores the modifier set.
    let mut app = nav_app(&["a", "b"]);
    let _ = update_inner(&mut app, Message::DeleteDownload("a.zip".into()));
    let _ = update_inner(
        &mut app,
        Message::ModifiersChanged(iced::keyboard::Modifiers::CTRL),
    );
    assert_eq!(app.confirm_delete_download.as_deref(), Some("a.zip"));
}

#[test]
fn a_frame_of_animation_does_not_cancel_an_armed_confirmation() {
    // Sixty a second while a tab is cross-fading. Arm Delete, switch tabs so
    // the strip animates, and the arming must survive every frame of it.
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::DeleteDownload("a.zip".into()));
    assert_eq!(app.confirm_delete_download.as_deref(), Some("a.zip"));

    for _ in 0..12 {
        let _ = update(&mut app, Message::AnimationTick);
    }
    assert_eq!(
        app.confirm_delete_download.as_deref(),
        Some("a.zip"),
        "the frame timer disarmed the user's confirmation"
    );
}

#[test]
fn changing_tab_crossfades_from_the_one_being_left() {
    let mut app = nav_app(&[]);
    app.tab = Tab::Data;
    assert!(
        !anim::animating(&app),
        "an idle window must ask for no frames"
    );

    let _ = update(&mut app, Message::SelectTab(Tab::Saves));
    assert_eq!(app.tab, Tab::Saves);
    assert_eq!(
        app.tab_prev,
        Some(Tab::Data),
        "the strip needs both ends to cross-fade"
    );
    assert!(
        anim::animating(&app),
        "the frame timer should be running now"
    );

    // Mid-flight the two ends share the transition between them.
    let t = anim::at(&app, &app.tab_anim);
    let arriving = anim::tab_mix(t, &app.tab, app.tab_prev.as_ref(), &Tab::Saves);
    let leaving = anim::tab_mix(t, &app.tab, app.tab_prev.as_ref(), &Tab::Data);
    assert!((arriving + leaving - 1.0).abs() < 1e-6);
    // And a tab that took no part in it is simply unselected.
    assert_eq!(
        anim::tab_mix(t, &app.tab, app.tab_prev.as_ref(), &Tab::Archives),
        0.0
    );
}

#[test]
fn re_selecting_the_tab_already_open_starts_nothing() {
    // Otherwise clicking the current tab restarts a transition from itself
    // to itself, which flashes.
    let mut app = nav_app(&[]);
    app.tab = Tab::Data;
    let _ = update(&mut app, Message::SelectTab(Tab::Data));
    assert_eq!(app.tab_prev, None);
    assert!(!anim::animating(&app));
}

#[test]
fn a_new_status_message_fades_in_however_it_was_set() {
    // The fade is armed by comparison after the message, not by each of the
    // dozen places that assign `status` - so this must work for a path that
    // knows nothing about animation.
    let mut app = nav_app(&[]);
    assert!(!anim::animating(&app));

    app.status = Some("Installed 3 mods.".to_string());
    let _ = update(&mut app, Message::Noop);
    assert!(anim::animating(&app), "a new status message must fade in");
    assert_eq!(app.status_shown.as_deref(), Some("Installed 3 mods."));

    // The SAME message arriving again is not a new one, and must not restart
    // the fade - otherwise a repeating status strobes.
    app.status_anim = anim::Phase::default();
    let _ = update(&mut app, Message::Noop);
    assert!(
        !anim::animating(&app),
        "an unchanged status restarted the fade"
    );
}

#[test]
fn with_motion_off_nothing_animates_and_no_frames_are_asked_for() {
    // "Reduced motion" has to mean none, not faster: every animated value is
    // drawn at its destination and the frame timer is never subscribed.
    let _look = look_lock();
    let mut app = nav_app(&[]);
    let _ = update(
        &mut app,
        Message::Preference(colony_ui::preferences::Change::ReduceMotion(true)),
    );
    assert!(
        app.ui_prefs.standard.reduce_motion,
        "the preference is what gets saved"
    );
    assert!(
        !app.ui_prefs.motion(),
        "it has to stop the animations at once"
    );

    app.tab = Tab::Data;
    let _ = update(&mut app, Message::SelectTab(Tab::Saves));
    app.status = Some("Something happened.".to_string());
    let _ = update(&mut app, Message::Noop);

    assert!(
        !anim::animating(&app),
        "motion is off; nothing may ask for frames"
    );
    // Drawn at the end state: the selected tab is fully selected, the one
    // left behind fully unselected, on the very first frame.
    let t = anim::at(&app, &app.tab_anim);
    assert_eq!(t, 1.0);
    assert_eq!(
        anim::tab_mix(t, &app.tab, app.tab_prev.as_ref(), &Tab::Saves),
        1.0
    );
    assert_eq!(
        anim::tab_mix(t, &app.tab, app.tab_prev.as_ref(), &Tab::Data),
        0.0
    );
    assert_eq!(anim::at(&app, &app.status_anim), 1.0);
}

#[test]
fn moving_the_mouse_does_not_cancel_an_armed_confirmation() {
    // The reported bug: arm Delete on a download, twitch the mouse, and the
    // confirmation is gone. The pointer HAS to move to reach the button, so
    // the two-click guard could never be completed.
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::DeleteDownload("a.zip".into()));
    assert_eq!(
        app.confirm_delete_download.as_deref(),
        Some("a.zip"),
        "the first click arms it"
    );

    let _ = update_inner(&mut app, Message::PointerAt(iced::Point::new(10.0, 10.0)));
    let _ = update_inner(
        &mut app,
        Message::WindowResized(iced::Size::new(800.0, 600.0)),
    );
    assert_eq!(
        app.confirm_delete_download.as_deref(),
        Some("a.zip"),
        "ambient messages are not actions"
    );
}

#[test]
fn a_real_action_still_cancels_every_confirmation() {
    // The guard must not become decorative: the whole point is that doing
    // anything ELSE takes the loaded gun out of your hand.
    let mut app = nav_app(&[]);
    for (arm, check) in [
        (Message::DeleteDownload("a.zip".into()), 0),
        (Message::DeleteSave(0), 1),
        (Message::ClearOverwrite, 2),
        (Message::BatchRemoveMods, 3),
    ] {
        let _ = update_inner(&mut app, arm);
        let _ = update_inner(&mut app, Message::Refresh);
        match check {
            0 => assert_eq!(app.confirm_delete_download, None),
            1 => assert_eq!(app.confirm_delete_save, None),
            2 => assert!(!app.confirm_clear),
            _ => assert!(!app.confirm_batch_remove),
        }
    }
}

#[test]
fn arming_one_row_disarms_another() {
    let mut app = nav_app(&[]);
    let _ = update_inner(&mut app, Message::DeleteDownload("a.zip".into()));
    let _ = update_inner(&mut app, Message::DeleteDownload("b.zip".into()));
    assert_eq!(
        app.confirm_delete_download.as_deref(),
        Some("b.zip"),
        "only one may be armed"
    );
}

#[test]
fn the_delete_confirmation_survives_the_background_tick() {
    // The tick re-sorts the list twice a second. Keyed by index, arming a
    // row and confirming it could delete a DIFFERENT archive.
    let mut app = downloads_app(&[("a.zip", b"a"), ("b.zip", b"b")], &[]);
    let _ = update_inner(&mut app, Message::DeleteDownload("a.zip".into()));
    assert_eq!(app.confirm_delete_download.as_deref(), Some("a.zip"));
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert_eq!(
        app.confirm_delete_download.as_deref(),
        Some("a.zip"),
        "a periodic re-scan is not an action"
    );
}

#[test]
fn deleting_a_stalled_download_takes_the_partial_with_it() {
    // Otherwise the file that produced the row is still there, and the row
    // is back on the next tick - an entry the user cannot get rid of.
    let mut app = downloads_app(
        &[("dead.zip.unfinished", b"half")],
        &[("dead.zip.meta", "[General]\ntotalSize=999\n")],
    );
    let dl = app.created.as_ref().unwrap().downloads_dir();
    // BOTH files have to be old. A fresh sidecar means a retry is in its
    // API/latency window, and calling that stalled is what used to hand the
    // user a Delete button aimed at a live transfer.
    let old = std::time::SystemTime::now() - STALLED_AFTER - std::time::Duration::from_secs(30);
    for f in ["dead.zip.unfinished", "dead.zip.meta"] {
        fs::File::options()
            .write(true)
            .open(dl.join(f))
            .unwrap()
            .set_modified(old)
            .unwrap();
    }
    load_downloads(&mut app);
    assert_eq!(app.downloads[0].state, DownloadState::Stalled);

    let _ = update_inner(&mut app, Message::DeleteDownload("dead.zip".into()));
    let _ = update_inner(&mut app, Message::ConfirmDeleteDownload("dead.zip".into()));
    assert!(
        !dl.join("dead.zip.unfinished").exists(),
        "the partial must go"
    );
    assert!(!dl.join("dead.zip.meta").exists(), "and its sidecar");
    assert!(app.downloads.is_empty(), "so the row does not come back");
}

#[test]
fn cleaning_debris_only_touches_eidos_install_folders() {
    // The handler deletes recursively inside `mods/`, which is where every
    // mod the user owns also lives. The prefix is the ONLY thing standing
    // between the two, so it is worth a test of its own.
    let mut app = nav_app(&[]);
    let root = std::env::temp_dir().join(format!("eidos-debris-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let mods = root.join("mods");
    // Dead pids (past the kernel's default pid_max, so /proc never has
    // them): genuine debris from crashed installs.
    for d in [".eidos-install-4194305-0", ".eidos-install-4194306-0"] {
        fs::create_dir_all(mods.join(d).join("00 Core")).unwrap();
        fs::write(mods.join(d).join("00 Core/a.esp"), b"x").unwrap();
    }
    // A temp whose embedded pid is ALIVE (this very test process) is a
    // running install's workspace - deleting it failed that install while
    // the button called it safe debris.
    let live = format!(".eidos-install-{}-0", std::process::id());
    fs::create_dir_all(mods.join(&live)).unwrap();
    fs::write(mods.join(&live).join("extracting.7z.part"), b"x").unwrap();
    // Everything that must survive: a real mod, a separator, and a dotfile
    // that is not ours.
    fs::create_dir_all(mods.join("A Real Mod/meshes")).unwrap();
    fs::write(mods.join("A Real Mod/meshes/m.nif"), b"keep").unwrap();
    fs::create_dir_all(mods.join("Group_separator")).unwrap();
    fs::create_dir_all(mods.join(".git")).unwrap();
    app.created = Some(eidos_instance::Instance::portable(root.clone()));

    let _ = update_inner(&mut app, Message::CleanInstallDebris);

    assert!(!mods.join(".eidos-install-4194305-0").exists());
    assert!(!mods.join(".eidos-install-4194306-0").exists());
    assert!(
        mods.join(&live).is_dir(),
        "a live install's temp is not debris"
    );
    assert_eq!(
        fs::read(mods.join("A Real Mod/meshes/m.nif")).unwrap(),
        b"keep"
    );
    assert!(mods.join("Group_separator").is_dir());
    assert!(
        mods.join(".git").is_dir(),
        "a dotfile that is not ours is not ours to delete"
    );
    assert!(
        app.status.as_deref().unwrap_or("").contains('2'),
        "{:?}",
        app.status
    );
    assert!(
        app.status.as_deref().unwrap_or("").contains("in use"),
        "the skip must be said, not silent: {:?}",
        app.status
    );
    let _ = fs::remove_dir_all(&root);
}

/// An instance whose active list names two mods the user deleted with the file
/// manager (and nothing that is still there, so the trust check calls it
/// suspect), a second profile listing one of them, and a third listing none.
fn deleted_mods_app() -> (App, PathBuf) {
    let (mut app, root) = list_app(&["Keep"]);
    let inst = app.created.clone().unwrap();
    fs::write(
        inst.active().dir().join("modlist.txt"),
        "# order\n+GoneA\n-GoneB\n",
    )
    .unwrap();
    for (name, list) in [("Other", "+GoneA\n*DLC.esm\n+Keep\n"), ("Third", "+Keep\n")] {
        inst.profile(name).create().unwrap();
        fs::write(inst.profile(name).dir().join("modlist.txt"), list).unwrap();
    }
    reload_mods(&mut app);
    assert!(
        !inst.modlist_checked().1.is_good(),
        "the fixture must be suspect"
    );
    (app, root)
}

fn offers_forget(app: &App) -> bool {
    diagnostics(app)
        .into_iter()
        .find(|d| d.title == t("diag_modlist_mismatch"))
        .expect("the mismatch card")
        .actions
        .iter()
        .any(|(_, m)| matches!(m, Message::ForgetMissingMods))
}

#[test]
fn forgetting_missing_mods_edits_every_profile_after_backing_each_up() {
    let (mut app, root) = deleted_mods_app();
    let inst = app.created.clone().unwrap();
    assert!(offers_forget(&app));

    let _ = update_inner(&mut app, Message::ForgetMissingMods);

    let list = |p: &str| fs::read_to_string(inst.profile(p).dir().join("modlist.txt")).unwrap();
    let active = inst.active().name;
    assert_eq!(list(&active), "# order\n");
    assert_eq!(list("Other"), "*DLC.esm\n+Keep\n");
    assert_eq!(list("Third"), "+Keep\n");
    // Undoable from the Backups dialog: one restore point per profile that
    // was edited, holding the list as it was, and none for a profile that
    // listed nothing missing (each one takes a slot of the ten kept).
    let backups = |p: &str| inst.profile(p).backups(eidos_instance::BackupKind::ModList);
    assert_eq!(
        fs::read_to_string(&backups(&active)[0].files[0]).unwrap(),
        "# order\n+GoneA\n-GoneB\n"
    );
    assert_eq!(backups("Other").len(), 1);
    assert!(backups("Third").is_empty());
    assert!(inst.modlist_checked().1.is_good());
    assert!(app.mods.iter().any(|m| m.name == "Keep"));
    assert!(
        app.status.as_deref().unwrap_or("").contains('2'),
        "{:?}",
        app.status
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn forgetting_missing_mods_does_nothing_when_the_mods_folder_is_unreadable() {
    use std::os::unix::fs::PermissionsExt;
    let (mut app, root) = deleted_mods_app();
    let inst = app.created.clone().unwrap();
    let before: Vec<String> = ["Default", "Other", "Third"]
        .iter()
        .map(|p| fs::read_to_string(inst.profile(p).dir().join("modlist.txt")).unwrap())
        .collect();
    fs::set_permissions(inst.mods_dir(), fs::Permissions::from_mode(0o0)).unwrap();

    let offered = offers_forget(&app);
    let _ = update_inner(&mut app, Message::ForgetMissingMods);

    fs::set_permissions(inst.mods_dir(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!offered, "an unreadable folder may be an unmounted drive");
    let after: Vec<String> = ["Default", "Other", "Third"]
        .iter()
        .map(|p| fs::read_to_string(inst.profile(p).dir().join("modlist.txt")).unwrap())
        .collect();
    assert_eq!(before, after);
    for p in ["Default", "Other", "Third"] {
        assert!(inst
            .profile(p)
            .backups(eidos_instance::BackupKind::ModList)
            .is_empty());
    }
    assert!(app.status.is_some());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn run_is_blocked_before_spawning_while_the_mod_list_cannot_be_trusted() {
    // `eidos play` and `eidos tool` both refuse this list; the window says why
    // instead of starting a run that can only end in "exited with an error".
    let (mut app, root) = deleted_mods_app();
    app.launch_command = vec!["/bin/true".into()];
    for tool in [None, Some("xEdit".to_string())] {
        app.tool_choice = tool;
        app.status = None;
        // The cache as a window opened before the deletion holds it: no card.
        app.diag = Vec::new();
        app.diag_stale.set(false);
        app.diag_dirty = false;
        let _ = update_inner(&mut app, Message::Run);
        assert!(app.running.is_none());
        let status = app.status.clone().unwrap_or_default();
        assert!(status.contains("missing"), "{status}");
        // The tab the status points at must show the card and its button.
        refresh_diagnostics(&mut app);
        assert!(app
            .diag
            .iter()
            .any(|d| d.title == t("diag_modlist_mismatch") && !d.actions.is_empty()));
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn run_without_a_launch_option_or_game_tool_shows_the_hint_without_overrides() {
    let (mut app, root) = list_app(&[]);
    app.tools.clear();
    let _ = update_inner(&mut app, Message::Run);
    assert!(app.running.is_none());
    let status = app.status.clone().unwrap_or_default();
    assert!(status.contains("%command%"), "{status}");
    assert!(!status.contains("WINEDLLOVERRIDES"), "{status}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_game_entry_outside_a_store_window_takes_the_hand_off_not_a_tool_run() {
    // Steam copy without `compatdata`: the hint comes before any read or spawn.
    let (mut app, root) = list_app(&[]);
    app.tools = vec![eidos_instance::Tool {
        title: "SKSE".into(),
        exe: "skse64_loader.exe".into(),
        ..Default::default()
    }];
    app.tool_choice = Some("SKSE".into());
    let _ = update_inner(&mut app, Message::Run);
    assert!(app.running.is_none());
    let status = app.status.clone().unwrap_or_default();
    assert!(status.contains("%command%"), "{status}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_hand_off_pick_is_taken_once() {
    let (app, root) = list_app(&[]);
    let inst = app.created.as_ref().unwrap();
    crate::state::remember_handoff_pick(inst, Some("SKSE"));
    assert_eq!(
        crate::state::take_handoff_pick(inst).as_deref(),
        Some("SKSE")
    );
    assert_eq!(crate::state::take_handoff_pick(inst), None);
    crate::state::remember_handoff_pick(inst, Some("SKSE"));
    crate::state::remember_handoff_pick(inst, None);
    assert_eq!(crate::state::take_handoff_pick(inst), None);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_direct_start_needs_a_store_window_the_preference_and_no_override() {
    let (mut app, root) = list_app(&[]);
    // The game's own executable, so these two reach their guards; past them,
    // the fixture's diag_no_prefix would set status_direct_start_held.
    app.launch_command = vec![app.games[0]
        .install_path
        .join("SkyrimSE.exe")
        .display()
        .to_string()];
    assert!(!start_directly(&mut app, false), "preference off");
    app.prefs.start_game_directly = true;
    assert!(!start_directly(&mut app, true), "EIDOS_WINDOW=1");
    app.launch_command.clear();
    assert!(
        !start_directly(&mut app, false),
        "no store opened this window"
    );
    // The nxm handler opens a window with arguments too, and they name no game.
    app.launch_command = vec![
        "--collection".into(),
        "nxm://skyrimspecialedition/collections/x".into(),
    ];
    assert!(!start_directly(&mut app, false), "a collection link");
    assert!(app.running.is_none());
    assert!(
        app.status.is_none(),
        "nothing to explain when it was never asked"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_direct_start_waits_for_the_window_on_a_health_problem() {
    let (mut app, root) = list_app(&[]);
    // The store's command names the game's own executable.
    app.launch_command = vec![app.games[0]
        .install_path
        .join("SkyrimSE.exe")
        .display()
        .to_string()];
    app.prefs.start_game_directly = true;
    // Fixture check, before the call that would otherwise press Run: list_app's
    // Steam copy has no compatdata, so Health holds diag_no_prefix.
    app.diag_dirty = true;
    refresh_diagnostics(&mut app);
    assert!(app.diag.iter().any(|d| d.level == DiagLevel::Problem));
    assert!(!start_directly(&mut app, false));
    assert!(app.running.is_none());
    assert_eq!(
        app.status.as_deref(),
        Some(
            tf(
                "status_direct_start_held",
                &[("game", &"Skyrim Special Edition")]
            )
            .as_str()
        )
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_direct_run_exits_with_the_childs_code() {
    let (mut app, root) = list_app(&[]);
    let mut cmd = std::process::Command::new("sh");
    cmd.args(["-c", "exit 3"]);
    start_run(&mut app, "Game".into(), cmd);
    assert_eq!(wait_direct_run(&app), 3);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn setup_prereqs_is_refused_while_a_run_is_tracked() {
    // winetricks and the running game share one prefix.
    let (mut app, root) = list_app(&["Keep"]);
    start_run(
        &mut app,
        "Game".into(),
        std::process::Command::new("/bin/true"),
    );
    let pid = app.running.as_ref().map(|r| r.pid);

    let _ = update_inner(&mut app, Message::SetupPrereqs);

    assert_eq!(app.running.as_ref().map(|r| r.pid), pid);
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_prereqs_wait_run", &[("title", &"Game")]).as_str())
    );
    assert!(!root.join("prereqs.log").exists());
    app.running.take();
    let _ = fs::remove_dir_all(root);
}

#[test]
fn health_fix_is_refused_while_a_game_runs() {
    let (mut app, root) = list_app(&["Keep"]);
    let prefs_path = app
        .created
        .as_ref()
        .unwrap()
        .active()
        .ini_path("SkyrimPrefs.ini");
    start_run(
        &mut app,
        "Skyrim".into(),
        std::process::Command::new("/bin/true"),
    );
    let _ = update_inner(&mut app, Message::HealthFix("fullscreen_blocks_framegen"));
    assert!(app.status.as_deref().unwrap().contains("Skyrim"));
    assert!(!prefs_path.exists());
    app.running.take();
    let _ = fs::remove_dir_all(root);
}

#[test]
fn display_apply_checks_the_size_and_waits_for_the_run() {
    let (mut app, root) = list_app(&["Keep"]);
    let prefs = app
        .created
        .as_ref()
        .unwrap()
        .active()
        .ini_path("SkyrimPrefs.ini");
    let facts = eidos::check::display::DisplayFacts {
        ini: "SkyrimPrefs.ini",
        current: None,
        screen: None,
        tweaks: false,
    };
    app.display = Some(next_form(None, facts));
    app.display.as_mut().unwrap().width = "abc".into();
    let _ = update_inner(&mut app, Message::DisplayApply);
    assert_eq!(app.status.as_deref(), Some(t("status_display_invalid")));
    let _ = update_inner(&mut app, Message::DisplayWidth("1280".into()));
    let _ = update_inner(&mut app, Message::DisplayHeight("800".into()));
    start_run(
        &mut app,
        "Skyrim".into(),
        std::process::Command::new("/bin/true"),
    );
    let _ = update_inner(&mut app, Message::DisplayApply);
    assert!(app.status.as_deref().unwrap().contains("Skyrim"));
    assert!(!prefs.exists());
    app.running.take();
    let _ = update_inner(&mut app, Message::DisplayApply);
    let text = fs::read_to_string(&prefs).unwrap();
    assert!(
        text.contains("iSize W=1280") && text.contains("bBorderless=1"),
        "{text}"
    );
    assert!(app.diag_dirty);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn typed_display_values_survive_a_health_refresh() {
    use eidos::check::display::{Display, DisplayFacts, WindowMode};
    let facts = |current| DisplayFacts {
        ini: "SkyrimPrefs.ini",
        current,
        screen: Some((1280, 800)),
        tweaks: false,
    };
    let fresh = next_form(None, facts(None));
    assert_eq!(
        (
            fresh.width.as_str(),
            fresh.height.as_str(),
            fresh.mode,
            fresh.edited
        ),
        ("1280", "800", WindowMode::Borderless, false)
    );
    let set = Some(Display {
        width: 1920,
        height: 1080,
        mode: WindowMode::Fullscreen,
    });
    assert_eq!(next_form(Some(&fresh), facts(set)).width, "1920");
    let typed = DisplayForm {
        width: "1600".into(),
        edited: true,
        ..fresh
    };
    let kept = next_form(Some(&typed), facts(set));
    assert_eq!((kept.width.as_str(), kept.facts.current), ("1600", set));
}

#[test]
fn a_profile_without_a_window_size_holds_the_direct_start() {
    use super::launch::direct_start_hold;
    use eidos::check::display::{Display, DisplayFacts, WindowMode};
    let mut app = app_for_game("skyrimse");
    app.diag = Vec::new();
    let facts = |current, tweaks| DisplayFacts {
        ini: "SkyrimPrefs.ini",
        current,
        screen: None,
        tweaks,
    };
    app.display = Some(next_form(None, facts(None, false)));
    assert_eq!(direct_start_hold(&app), Some("status_direct_start_display"));
    app.display = Some(next_form(None, facts(None, true)));
    assert_eq!(
        direct_start_hold(&app),
        None,
        "SSE Display Tweaks sets the window"
    );
    app.display = Some(next_form(
        None,
        facts(
            Some(Display {
                width: 1280,
                height: 800,
                mode: WindowMode::Borderless,
            }),
            false,
        ),
    ));
    assert_eq!(direct_start_hold(&app), None);
    app.display = None;
    assert_eq!(direct_start_hold(&app), None, "a game without the card");
}

#[test]
fn the_test_file_fix_edits_the_profile_copy() {
    let (mut app, root) = list_app(&["Keep"]);
    app.games[0].def = eidos_games::GameDef::for_id("fallout4").unwrap();
    let ini = app
        .created
        .as_ref()
        .unwrap()
        .active()
        .ini_path("Fallout4Custom.ini");
    fs::create_dir_all(ini.parent().unwrap()).unwrap();
    fs::write(&ini, "[General]\nsTestFile1=T.esp\nsLanguage=en\n").unwrap();
    let _ = update_inner(&mut app, Message::HealthFix("stestfile_present"));
    assert_eq!(
        fs::read_to_string(&ini).unwrap(),
        "[General]\nsLanguage=en\n"
    );
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_fix_applied", &[("path", &ini.display())]).as_str())
    );
    let _ = fs::remove_dir_all(root);
}

/// Wait for the tracked run's child to exit, then let the poll finish it.
fn finish_tracked_run(app: &mut App) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !app
        .running
        .as_ref()
        .is_some_and(|r| r.done.load(std::sync::atomic::Ordering::SeqCst))
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the child never exited"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let _ = update_inner(app, Message::PollRunning);
    assert!(app.running.is_none());
}

#[test]
fn run_tool_keeps_the_picker_and_the_run_guards() {
    let (mut app, root) = list_app(&["Keep"]);
    let mut cmd = std::process::Command::new("/bin/sleep");
    cmd.arg("30");
    start_run(&mut app, "Game".into(), cmd);
    app.tool_choice = None;
    let _ = update_inner(&mut app, Message::RunTool("xEdit".into()));
    assert_eq!(app.tool_choice, None);
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_still_running", &[("title", &"Game")]).as_str())
    );
    let _ = update_inner(&mut app, Message::StopRun);
    let _ = update_inner(&mut app, Message::StopRun);
    finish_tracked_run(&mut app);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_run_with_an_explicit_log_writes_its_header_and_exit_there() {
    // What the prerequisite install relies on. The SetupPrereqs arm itself
    // (tracked, unlocked, status naming the log) is not driven here: that
    // would spawn a real `eidos prereqs --install`.
    let (mut app, root) = list_app(&["Keep"]);
    let log = root.join("prereqs.log");
    start_run_with_log(
        &mut app,
        t("prereqs_run_title").to_string(),
        std::process::Command::new("/bin/true"),
        Some(log.clone()),
    );
    assert!(app.running.is_some());

    finish_tracked_run(&mut app);
    let text = fs::read_to_string(&log).unwrap();
    assert!(text.starts_with("# eidos: running"), "{text}");
    assert!(text.contains("exited with code 0"), "{text}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_game_exit_rewalks_only_the_overwrite_and_a_tool_exit_everything() {
    // A game under `eidos play` writes only into the Overwrite, so re-walking
    // every mod after it froze the window for nothing. A tool can write into
    // a mod folder, so its exit still drops every walk.
    for game in [true, false] {
        let (mut app, root) = list_app(&["Keep"]);
        start_run(
            &mut app,
            "Skyrim".into(),
            std::process::Command::new("/bin/true"),
        );
        app.running.as_mut().unwrap().game = game;
        {
            let mut cache = app.files_cache.borrow_mut();
            cache.insert("Keep".into(), (vec!["kept.esp".into()], false).into());
            cache.insert("Overwrite".into(), (vec!["stale.esp".into()], false).into());
        }
        finish_tracked_run(&mut app);
        let cache = app.files_cache.borrow();
        let has = |layer: &str, file: &str| {
            cache
                .get(layer)
                .is_some_and(|walk| walk.0.iter().any(|f| f == file))
        };
        assert!(!has("Overwrite", "stale.esp"), "game={game}");
        assert_eq!(has("Keep", "kept.esp"), game, "game={game}");
        drop(cache);
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
fn a_run_eidos_refused_says_why_in_the_status_bar() {
    let (mut app, root) = list_app(&["Keep"]);
    let mut cmd = std::process::Command::new("/bin/sh");
    cmd.arg("-c").arg(
        "echo \"ERROR: ld.so: object 'gameoverlayrenderer.so' from LD_PRELOAD cannot be preloaded\" >&2; \
         echo 'WARN  eidos: refusing to launch: /x is in use by installing tool prerequisites (pid 7)' >&2; \
         exit 1",
    );
    start_run(&mut app, "Skyrim".into(), cmd);
    finish_tracked_run(&mut app);
    let status = app.status.clone().unwrap_or_default();
    assert!(
        status.contains("refusing to launch: /x is in use by installing tool prerequisites"),
        "{status}"
    );
    assert!(status.contains("run-"), "the log stays named: {status}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_crashed_game_names_its_log_only_after_this_run_recorded_its_start() {
    let (mut app, root) = list_app(&["Keep"]);
    let compat = root.join("compatdata");
    let skse =
        compat.join("pfx/drive_c/users/steamuser/Documents/My Games/Skyrim Special Edition/SKSE");
    fs::create_dir_all(&skse).unwrap();
    let log = skse.join("crash-2026-11-09-21-30-00.log");
    fs::write(&log, "Unhandled exception \"EXCEPTION_ACCESS_VIOLATION\"\n").unwrap();
    app.games[0].compatdata = Some(compat);
    let inst = app.created.clone().unwrap();
    // The previous session's record: that run crashed and wrote the log above.
    let earlier = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        - 60;
    inst.record_launch_start(&Default::default(), earlier)
        .unwrap();

    // (script, records its start, stopped, expected status)
    for (script, records, stop, expected) in [
        // Refused before recording: the refusal, not the old crash.
        (
            "echo 'WARN  eidos: refusing to launch: in use' >&2; exit 1",
            false,
            false,
            "refusing to launch",
        ),
        // Failed before recording without a refusal line: the exit error.
        (
            "echo 'Cannot prepare this instance' >&2; exit 1",
            false,
            false,
            "exited with an error",
        ),
        // Recorded its start, then a crash log appeared: the crash.
        ("exit 0", true, false, "crashed"),
        // The user stopped it: stopped, whatever log the stop left.
        (
            "trap 'kill $!; exit 1' TERM; sleep 30 & wait",
            true,
            true,
            "was stopped",
        ),
    ] {
        let mut cmd = std::process::Command::new("/bin/sh");
        cmd.arg("-c").arg(script);
        start_run(&mut app, "Skyrim".into(), cmd);
        app.running.as_mut().unwrap().game = true;
        if records {
            let started = app.running.as_ref().unwrap().started;
            inst.record_launch_start(&Default::default(), started)
                .unwrap();
            fs::write(&log, "Unhandled exception \"EXCEPTION_ACCESS_VIOLATION\"\n").unwrap();
        }
        if stop {
            let _ = update_inner(&mut app, Message::StopRun);
            let _ = update_inner(&mut app, Message::StopRun);
        }
        finish_tracked_run(&mut app);
        let status = app.status.clone().unwrap_or_default();
        assert!(status.contains(expected), "{expected}: {status}");
        assert_eq!(
            status.contains(&log.display().to_string()),
            expected == "crashed",
            "{status}"
        );
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_refusal_line_is_eidos_s_own_and_only_its_first_line() {
    let log = "# eidos: running Skyrim\n\
               ERROR: ld.so: object '/s/gameoverlayrenderer.so' from LD_PRELOAD cannot be preloaded\n\
               WARN  eidos play: refusing to start - the mod list cannot be trusted: 3 of 9 missing\n\
               \x20 Nothing has been written.\n\
               WARN  eidos: refusing to launch: second\n";
    assert_eq!(
        refusal_line(log).as_deref(),
        Some("eidos play: refusing to start - the mod list cannot be trusted: 3 of 9 missing")
    );
    // Proton's noise alone, or a plain failure, is not a refusal.
    assert_eq!(
        refusal_line(
            "ERROR: ld.so: object 'gameoverlayrenderer.so' from LD_PRELOAD cannot be preloaded\n\
             WARN  wine: refusing to do something\n\
             INFO  eidos: mounted\n"
        ),
        None
    );
    assert_eq!(refusal_line(""), None);
    assert_eq!(
        refusal_line("WARN  eidos prereqs: refusing to install: /x is in use by eidos play\n")
            .as_deref(),
        Some("eidos prereqs: refusing to install: /x is in use by eidos play")
    );
    // `eidos stock-game` says its refusals at INFO.
    assert_eq!(
        refusal_line("INFO  eidos: refusing to freeze: Steam reports the game as busy\n")
            .as_deref(),
        Some("eidos: refusing to freeze: Steam reports the game as busy")
    );
}

#[test]
fn forget_is_withheld_for_an_empty_mods_folder_and_a_damaged_active_list() {
    let (mut app, root) = deleted_mods_app();
    let inst = app.created.clone().unwrap();
    let lists = || -> Vec<String> {
        ["Default", "Other", "Third"]
            .iter()
            .map(|p| fs::read_to_string(inst.profile(p).dir().join("modlist.txt")).unwrap())
            .collect()
    };

    // An empty, readable mods/ is what an unmounted bind-mount target looks
    // like: every listed mod "missing", and forgetting them all would erase
    // the order the drive is waiting to come back to.
    let keep = inst.mods_dir().join("Keep");
    fs::remove_dir_all(&keep).unwrap();
    let before = lists();
    assert!(!offers_forget(&app));
    let _ = update_inner(&mut app, Message::ForgetMissingMods);
    assert_eq!(lists(), before);

    // An emptied active modlist.txt: the verdict is about that file, which
    // forgetting the other profiles' lines cannot fix.
    fs::create_dir(&keep).unwrap();
    fs::write(inst.active().dir().join("modlist.txt"), "").unwrap();
    assert!(!inst.modlist_checked().1.is_good());
    let before = lists();
    assert!(!offers_forget(&app));
    let _ = update_inner(&mut app, Message::ForgetMissingMods);
    assert_eq!(lists(), before);
    for p in ["Default", "Other", "Third"] {
        assert!(inst
            .profile(p)
            .backups(eidos_instance::BackupKind::ModList)
            .is_empty());
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn an_unlocked_run_neither_disarms_confirmations_nor_drops_the_selection() {
    let (mut app, root) = list_app(&["A", "B", "C"]);
    start_run(
        &mut app,
        "Game".into(),
        std::process::Command::new("/bin/true"),
    );
    app.running.as_mut().unwrap().lock = false;
    app.selected_mods = [0usize, 2].into_iter().collect();
    // Each 600 ms exit poll of a still-running child is the program watching,
    // not the user acting; only the tick that ends the run is an action.
    // Flipped by hand only once the wait thread is through with the flag.
    let done = app.running.as_ref().unwrap().done.clone();
    while !done.load(std::sync::atomic::Ordering::SeqCst) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    done.store(false, std::sync::atomic::Ordering::SeqCst);
    assert!(is_ambient(&app, &Message::PollRunning));
    done.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(!is_ambient(&app, &Message::PollRunning));

    finish_tracked_run(&mut app);
    assert_eq!(app.selected_mods.len(), 2);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn archive_extraction_names_the_new_mod_and_never_reuses_a_folder() {
    let (mut app, root) = list_app(&["Source"]);
    assert_eq!(
        extracted_mod_name("Source - Textures.bsa"),
        "Source - Textures (extracted)"
    );
    let taken = root.join("mods/Source (extracted)");
    fs::create_dir_all(&taken).unwrap();
    fs::write(taken.join("keep.txt"), b"mine").unwrap();
    let _ = update_inner(
        &mut app,
        Message::ExtractArchive("Source".into(), "Source.ba2".into()),
    );
    assert!(app.status.as_deref().unwrap().contains("already exists"));
    assert_eq!(fs::read(taken.join("keep.txt")).unwrap(), b"mine");
    // The worker's answer registers the new folder like an install.
    let fresh = root.join("mods/Other (extracted)");
    fs::create_dir_all(&fresh).unwrap();
    let _ = update_inner(
        &mut app,
        Message::ArchiveExtracted(
            root.clone(),
            fresh.clone(),
            "Other (extracted)".into(),
            Ok(fresh),
        ),
    );
    assert!(app.mods.iter().any(|m| m.name == "Other (extracted)"));
    let _ = update_inner(
        &mut app,
        Message::ArchiveExtracted(
            root.clone(),
            root.join("mods/Third (extracted)"),
            "Third (extracted)".into(),
            Err("disk full".into()),
        ),
    );
    assert!(app.status.as_deref().unwrap().contains("disk full"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_second_extract_of_the_same_archive_starts_nothing_until_the_first_ends() {
    // The running decode publishes its folder only at the end, so a second
    // click used to queue a duplicate that failed with "File exists".
    let (mut app, root) = list_app(&["Source"]);
    let click = || Message::ExtractArchive("Source".into(), "Source.ba2".into());
    assert_eq!(update_inner(&mut app, click()).units(), 1);
    assert_eq!(
        update_inner(&mut app, click()).units(),
        0,
        "the first still runs"
    );
    // Source.bsa extracts into the same "Source (extracted)" folder.
    assert_eq!(
        update_inner(
            &mut app,
            Message::ExtractArchive("Source".into(), "Source.bsa".into())
        )
        .units(),
        0,
        "a same-stem archive targets the running folder"
    );
    // An answer meant for another instance frees the folder and nothing else.
    let _ = update_inner(
        &mut app,
        Message::ArchiveExtracted(
            root.join("other-instance"),
            root.join("mods/Source (extracted)"),
            "Source (extracted)".into(),
            Err("disk full".into()),
        ),
    );
    assert!(!app.status.as_deref().unwrap().contains("disk full"));
    assert!(app.extracting_archives.is_empty());
    assert_eq!(update_inner(&mut app, click()).units(), 1);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn stop_takes_two_presses_then_ends_the_run() {
    let (mut app, root) = list_app(&["Keep"]);
    let mut cmd = std::process::Command::new("sleep");
    cmd.arg("30");
    start_run(&mut app, "Game".into(), cmd);
    let pid = app.running.as_ref().unwrap().pid as libc::pid_t;
    let _ = update_inner(&mut app, Message::StopRun);
    assert!(app.confirm_stop);
    assert_eq!(unsafe { libc::kill(pid, 0) }, 0, "one press kills nothing");
    let _ = update_inner(&mut app, Message::StopRun);
    finish_tracked_run(&mut app);
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_run_stopped", &[("title", &"Game")]).as_str())
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_stopped_run_says_stopped_whatever_its_exit_code() {
    let (mut app, root) = list_app(&["Keep"]);
    let mut cmd = std::process::Command::new("sh");
    cmd.args(["-c", "trap 'kill $!; exit 1' TERM; sleep 30 & wait"]); // exits 1 on SIGTERM
    start_run(&mut app, "Game".into(), cmd);
    let _ = update_inner(&mut app, Message::StopRun);
    let _ = update_inner(&mut app, Message::StopRun);
    finish_tracked_run(&mut app);
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_run_stopped", &[("title", &"Game")]).as_str())
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn any_other_action_disarms_stop_and_a_prereqs_run_cannot_be_stopped() {
    let (mut app, root) = list_app(&["Keep"]);
    let mut cmd = std::process::Command::new("sleep");
    cmd.arg("30");
    start_run(&mut app, "Game".into(), cmd);
    let pid = app.running.as_ref().unwrap().pid as libc::pid_t;
    let _ = update_inner(&mut app, Message::StopRun);
    assert!(app.confirm_stop);
    let _ = update_inner(&mut app, Message::SelectTab(Tab::Data));
    assert!(!app.confirm_stop);
    app.running.as_mut().unwrap().stoppable = false;
    let _ = update_inner(&mut app, Message::StopRun);
    let _ = update_inner(&mut app, Message::StopRun);
    assert_eq!(
        unsafe { libc::kill(pid, 0) },
        0,
        "a prerequisite install is never signalled"
    );
    unsafe { libc::kill(pid, libc::SIGKILL) };
    finish_tracked_run(&mut app);
    let _ = fs::remove_dir_all(root);
}

fn prefix_app() -> (App, PathBuf, PathBuf) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    let mut app = app_for_game("skyrimse");
    let t = std::env::temp_dir().join(format!(
        "eidos-rebuild-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&t);
    let compat = t.join("compatdata/489830");
    fs::create_dir_all(compat.join("pfx")).unwrap();
    app.games[0].compatdata = Some(compat.clone());
    (app, t, compat)
}

#[test]
fn rebuild_prefix_takes_two_presses_and_keeps_the_old_prefix() {
    let (mut app, t, compat) = prefix_app();
    let _ = update_inner(&mut app, Message::RebuildPrefix);
    assert!(compat.is_dir() && app.confirm_rebuild_prefix);
    let _ = update_inner(&mut app, Message::RebuildPrefix);
    assert!(!compat.exists());
    let backups: Vec<String> = fs::read_dir(t.join("compatdata"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("489830.eidos-backup-"))
        .collect();
    assert_eq!(backups.len(), 1);
    assert!(app.status.as_deref().unwrap().contains(&backups[0]));
    assert!(app.diag_dirty && !app.confirm_rebuild_prefix);
    let _ = fs::remove_dir_all(t);
}

#[test]
fn rebuild_prefix_waits_for_a_tracked_run() {
    let (mut app, t, compat) = prefix_app();
    start_run(
        &mut app,
        "Game".into(),
        std::process::Command::new("/bin/true"),
    );
    let _ = update_inner(&mut app, Message::RebuildPrefix);
    let _ = update_inner(&mut app, Message::RebuildPrefix);
    assert!(compat.is_dir() && !app.confirm_rebuild_prefix);
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_rebuild_prefix_wait_run", &[("title", &"Game")]).as_str())
    );
    app.running.take();
    let _ = fs::remove_dir_all(t);
}

#[test]
fn a_run_note_is_prepended_and_no_note_keeps_the_status() {
    let mut app = nav_app(&[]);
    app.status = Some("Could not start BodySlide.".into());
    launch::prepend_status(&mut app, None);
    assert_eq!(app.status.as_deref(), Some("Could not start BodySlide."));
    launch::prepend_status(&mut app, Some("Check the data path.".into()));
    assert_eq!(
        app.status.as_deref(),
        Some("Check the data path. Could not start BodySlide.")
    );
    app.status = None;
    launch::prepend_status(&mut app, Some("Check the data path.".into()));
    assert_eq!(app.status, None);
}

#[test]
fn backup_stamp_is_utc_and_sortable() {
    assert_eq!(launch::backup_stamp(1_793_448_000), "20261031-120000");
}

#[test]
fn a_flagged_generator_asks_before_play_once_per_drift_state() {
    let (mut app, root) = data_app(&[("meshes/test.nif", "mesh")], &[]);
    let inst = app.created.as_ref().unwrap();
    let plugins = crate::modinfo::compute_plugins(&app)
        .unwrap()
        .plugins
        .into_iter()
        .map(|p| (p.name, p.enabled))
        .collect::<Vec<_>>();
    let run = inst
        .begin_tool_run("Gen", None, &["Gen.exe".into()], &plugins)
        .unwrap();
    fs::write(inst.overwrite_dir().join("Patch.esp"), b"generated").unwrap();
    inst.finish_tool_run(run).unwrap();
    let touch = |app: &App, files: &[(u64, u64)]| {
        let inst = app.created.as_ref().unwrap();
        let mut meta = inst.mod_meta("AAA");
        meta.set_installed_files(files);
        meta.write(&inst.meta_path("AAA")).unwrap();
    };
    touch(&app, &[(12, 34)]);
    let mut gen = eidos_instance::Tool {
        title: "Gen".into(),
        exe: "Gen.exe".into(),
        ..Default::default()
    };
    app.tools = vec![gen.clone()];
    let _ = update_inner(&mut app, Message::Run);
    assert!(app.play_prompt.is_none(), "an unflagged tool never prompts");
    gen.check_before_play = true;
    app.tools = vec![gen];
    let _ = update_inner(&mut app, Message::Run);
    assert_eq!(
        app.play_prompt.as_ref().map(|p| p.tool.as_str()),
        Some("Gen")
    );
    assert!(app.running.is_none());
    let _ = update_inner(&mut app, Message::PlayAnyway);
    assert!(app.play_prompt.is_none());
    let _ = update_inner(&mut app, Message::Run);
    assert!(
        app.play_prompt.is_none(),
        "same drift state: not asked again"
    );
    touch(&app, &[(12, 35)]);
    let _ = update_inner(&mut app, Message::Run);
    assert!(app.play_prompt.is_some(), "a new drift state asks again");
    let _ = update_inner(&mut app, Message::ClosePlayPrompt);
    assert!(app.play_prompt.is_none());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn importing_mo2_executables_adds_checked_rows_with_new_titles_only() {
    let (mut app, root) = list_app(&[]);
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::write(root.join("tools/a.exe"), b"").unwrap();
    fs::write(root.join("tools/b.exe"), b"").unwrap();
    let z = |n: &str| format!("Z:{}", root.join("tools").join(n).display());
    fs::write(
        root.join("ModOrganizer.ini"),
        format!(
            "[customExecutables]\n1\\title=SSEEdit\n1\\binary={}\n2\\title=Other\n2\\binary={}\nsize=2\n",
            z("a.exe"),
            z("b.exe")
        ),
    )
    .unwrap();
    app.created
        .as_ref()
        .unwrap()
        .save_tools(&[eidos_instance::Tool {
            title: "SSEEdit".into(),
            exe: "/bin/true".into(),
            ..Default::default()
        }])
        .unwrap();
    let _ = update_inner(&mut app, Message::ShowExecutablesDialog);
    let _ = update_inner(&mut app, Message::ExecImportMo2);
    let rows = app
        .executables
        .as_ref()
        .unwrap()
        .mo2_import
        .as_ref()
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows.iter().filter(|(_, checked)| *checked).count(),
        1,
        "SSEEdit's title is taken"
    );
    let before = fs::read_to_string(root.join("tools.ini")).unwrap();
    let _ = update_inner(&mut app, Message::ExecImportApply);
    let state = app.executables.as_ref().unwrap();
    assert!(state.mo2_import.is_none());
    assert_eq!(
        state.merged[..state.user_len]
            .iter()
            .filter(|t| t.title == "Other")
            .count(),
        1
    );
    assert_eq!(
        state.selected,
        Some(1),
        "the first added row, after the existing SSEEdit"
    );
    assert_eq!(
        fs::read_to_string(root.join("tools.ini")).unwrap(),
        before,
        "nothing saved yet"
    );
    let _ = fs::remove_dir_all(root);
}

/// Two steps: a texture size (SD recommended) and a patch step. `{snow}` names
/// the patch option, so a rename can stand for a mod update.
const REPLAY_XML: &str = r#"<config><installSteps order="Explicit">
<installStep name="Main"><optionalFileGroups order="Explicit"><group name="Textures" type="SelectExactlyOne"><plugins order="Explicit">
<plugin name="SD"><typeDescriptor><type name="Recommended"/></typeDescriptor></plugin>
<plugin name="HD"><typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
</plugins></group></optionalFileGroups></installStep>
<installStep name="Extras"><optionalFileGroups><group name="Patches" type="SelectAny"><plugins>
<plugin name="{snow}"><typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
</plugins></group></optionalFileGroups></installStep>
</installSteps></config>"#;

fn replay_config(snow: &str) -> eidos_fomod::ModuleConfig {
    eidos_fomod::ModuleConfig::parse(&REPLAY_XML.replace("{snow}", snow)).unwrap()
}

#[test]
fn wizard_start_ticks_stored_choices_and_stops_at_a_changed_step() {
    let ctx = eidos_fomod::Context::default();
    let config = replay_config("Snow");
    let picked: eidos_fomod::Selection = vec![vec![vec![false, true]], vec![vec![true]]];
    let stored_same =
        eidos_install::fomod_choices_json(&eidos_fomod::to_recorded(&config, &picked, &ctx));

    let (sel, step, notes) = wizard_start(&config, &ctx, Some(&stored_same));
    assert_eq!((sel, step, notes), (picked.clone(), 0, Some(vec![])));

    let (_, step, notes) =
        wizard_start(&replay_config("Snow (Cathedral)"), &ctx, Some(&stored_same));
    assert_eq!(step, 1);
    assert!(!notes.unwrap().is_empty());

    let (sel, step, notes) = wizard_start(&config, &ctx, None);
    assert_eq!(
        (sel, step, notes),
        (eidos_fomod::default_selection(&config, &ctx), 0, None)
    );
    // An answer that no longer reads is no answer at all.
    assert_eq!(wizard_start(&config, &ctx, Some("{")).2, None);
}

#[test]
fn a_reinstall_opens_on_the_stored_choices_and_new_choices_start_from_defaults() {
    let (mut app, root) = list_app(&["Chosen"]);
    let inst = app.created.clone().unwrap();
    let ctx = eidos_fomod::Context::default();
    let config = replay_config("Snow");
    let picked: eidos_fomod::Selection = vec![vec![vec![false, true]], vec![vec![true]]];
    let mut meta = inst.mod_meta("Chosen");
    meta.set_fomod_choices(&eidos_install::fomod_choices_json(
        &eidos_fomod::to_recorded(&config, &picked, &ctx),
    ));
    meta.write(&inst.meta_path("Chosen")).unwrap();
    let archive = root.join("Chosen.zip");
    let status = std::process::Command::new("python3")
        .arg("-c")
        .arg("import sys,zipfile\nwith zipfile.ZipFile(sys.argv[1],'w') as z: z.writestr('fomod/ModuleConfig.xml',sys.argv[2])")
        .arg(&archive)
        .arg(REPLAY_XML.replace("{snow}", "Snow"))
        .status()
        .unwrap();
    assert!(status.success());

    for fresh in [false, true] {
        let opened =
            eidos_install::open_archive(&archive, &inst.mods_dir(), "Chosen", "skyrimse").unwrap();
        let target = collection_target(&app).unwrap();
        let _ = finish_open(
            &mut app,
            Ok(opened),
            archive.clone(),
            "Chosen".into(),
            target,
            fresh,
        );
        let w = app.fomod.as_ref().expect("the wizard opened");
        let _ = fomod_wizard_view(w);
        if fresh {
            assert_eq!(w.replayed, None, "new choices start from the defaults");
            assert_eq!(w.selection, eidos_fomod::default_selection(&config, &ctx));
        } else {
            assert_eq!(w.replayed, Some(vec![]));
            assert_eq!(w.selection, picked);
            // One changed answer and "the same choices" is no longer true.
            let _ = update_inner(&mut app, Message::FomodToggle(0, 0));
            assert_eq!(app.fomod.as_ref().unwrap().replayed, None);
        }
        app.fomod = None;
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn update_is_refused_for_a_folder_that_merges_several_nexus_files() {
    let merged =
        "[installedFiles]\n1\\modid=42\n1\\fileid=101\n2\\modid=42\n2\\fileid=201\nsize=2\n";
    let (mut app, root) = collection_app_with(&[("Merged", 42, merged), ("Mod", 42, "")], &[], &[]);
    let update = |folder: &str| Message::NexusUpdate {
        folder: folder.into(),
        domain: "skyrimspecialedition".into(),
        mod_id: 42,
        file_id: 103,
    };
    let _ = update_inner(&mut app, update("Merged"));
    assert!(app.pending_update.is_none());
    assert_eq!(
        app.status,
        Some(tf("nexus_update_merged_refused", &[("folder", &"Merged")]))
    );
    // A single-file folder gets past that check; without an account it stops
    // before anything is spawned or opened.
    app.nexus_account = None;
    let _ = update_inner(&mut app, update("Mod"));
    assert!(app.pending_update.is_none());
    assert_eq!(app.status.as_deref(), Some(t("status_connect_nexus_first")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_second_update_waits_for_the_pending_one() {
    let (mut app, root) = collection_app_with(&[("A", 41, ""), ("B", 42, "")], &[], &[]);
    // No account: a check that let the click through stops before a spawn.
    app.nexus_account = None;
    app.pending_update = Some(PendingUpdate {
        folder: "A".into(),
        mod_id: 41,
        file_id: 501,
    });
    let update = |folder: &str| Message::NexusUpdate {
        folder: folder.into(),
        domain: "skyrimspecialedition".into(),
        mod_id: 42,
        file_id: 103,
    };
    let _ = update_inner(&mut app, update("B"));
    let pending = app
        .pending_update
        .as_ref()
        .map(|p| (p.folder.as_str(), p.file_id));
    assert_eq!(pending, Some(("A", 501)), "A's update is kept");
    assert_eq!(
        app.status,
        Some(tf("status_update_still_waiting", &[("folder", &"A")]))
    );
    // The waiting folder itself may ask again.
    let _ = update_inner(&mut app, update("A"));
    assert_eq!(app.status.as_deref(), Some(t("status_connect_nexus_first")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_finished_update_download_opens_the_install_for_that_folder() {
    let (mut app, root) = collection_app_with(&[("Mod", 42, "")], &[], &[]);
    app.pending_update = Some(PendingUpdate {
        folder: "Mod".into(),
        mod_id: 42,
        file_id: 103,
    });
    let dl = app.created.as_ref().unwrap().downloads_dir();
    let meta = "[General]\ngameName=SkyrimSE\nmodID=42\nfileID=103\n";
    // Still arriving: nothing starts yet.
    fs::write(dl.join("new.7z.unfinished"), b"x").unwrap();
    fs::write(dl.join("new.7z.meta"), meta).unwrap();
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.pending_update.is_some());
    assert!(app.install_job.is_none());

    fs::rename(dl.join("new.7z.unfinished"), dl.join("new.7z")).unwrap();
    // Arrived while another install runs: it waits for that one.
    app.install_job = Some(fake_job(None));
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.pending_update.is_some());
    app.install_job = None;
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.pending_update.is_none());
    assert_eq!(
        app.install_job.as_ref().map(|j| j.name.as_str()),
        Some("Mod")
    );
    assert_eq!(app.update_target.as_deref(), Some("Mod"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_update_collision_defaults_to_keeping_a_backup() {
    let mut app = nav_app(&[]);
    app.prefs.retain_install_backup = false;
    app.update_target = Some("Mod".into());
    assert!(!backup_default(&mut app, "Other"), "another folder");
    app.update_target = Some("Mod".into());
    assert!(backup_default(&mut app, "Mod"));
    assert!(!backup_default(&mut app, "Mod"), "used once");
    app.prefs.retain_install_backup = true;
    assert!(backup_default(&mut app, "Mod"));
}

#[test]
fn an_update_over_its_folder_asks_with_the_backup_ticked() {
    let (mut app, root) = list_app(&["Mod"]);
    let inst = app.created.clone().unwrap();
    fs::write(inst.mods_dir().join("Mod").join("old.esp"), b"x").unwrap();
    let archive = root.join("new.zip");
    let status = std::process::Command::new("python3")
        .arg("-c")
        .arg("import sys,zipfile\nwith zipfile.ZipFile(sys.argv[1],'w') as z: z.writestr('new.esp','x')")
        .arg(&archive)
        .status()
        .unwrap();
    assert!(status.success());
    app.prefs.retain_install_backup = false;
    app.update_target = Some("Mod".into());
    let opened =
        eidos_install::open_archive(&archive, &inst.mods_dir(), "Mod", "skyrimse").unwrap();
    let target = collection_target(&app).unwrap();
    let _ = finish_open(&mut app, Ok(opened), archive, "Mod".into(), target, false);
    assert!(app.collision.as_ref().expect("Replace is offered").backup);
    assert_eq!(app.update_target, None);
    fs::remove_dir_all(root).unwrap();
}

mod saves_use {
    use super::super::mod_list::arm_disable;
    use super::*;
    use eidos_gamefeatures::SaveInfo;

    fn save_with(full: &[&str], light: &[&str]) -> Vec<(PathBuf, SaveInfo)> {
        vec![(
            PathBuf::from("Save1.ess"),
            SaveInfo {
                plugins: full.iter().map(|s| s.to_string()).collect(),
                light_plugins: light.iter().map(|s| s.to_string()).collect(),
                ..Default::default()
            },
        )]
    }

    #[test]
    fn plugins_saves_use_matches_case_insensitively_and_skips_other_winners() {
        let (mut app, root) = list_app(&["Foo", "Bar"]);
        fs::write(root.join("mods/Foo/Foo.esp"), b"x").unwrap();
        fs::write(root.join("mods/Bar/Bar.esp"), b"x").unwrap();
        app.plugins = Some(PluginList {
            plugins: vec![plugin_row("Foo.esp", "Foo"), plugin_row("Bar.esp", "Other")],
            ..Default::default()
        });
        let saves = save_with(&["Skyrim.esm", "FOO.ESP"], &["Bar.esp"]);
        assert_eq!(plugins_saves_use(&app, &[0, 1], &saves), ["Foo.esp"]);
        assert!(plugins_saves_use(&app, &[0], &save_with(&["Skyrim.esm"], &[])).is_empty());
        app.mods[0].enabled = false;
        // Removing a disabled mod still deletes the only copy of its plugin...
        assert_eq!(plugins_saves_use(&app, &[0, 1], &saves), ["Foo.esp"]);
        // ...but disabling it again has nothing to warn about.
        assert!(!arm_disable(&mut app, vec![0], &saves));
        assert!(app.disable_confirm.is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn disabling_a_mod_the_newest_saves_use_waits_for_a_choice() {
        let (mut app, root) = list_app(&["Foo"]);
        fs::write(root.join("mods/Foo/Foo.esp"), b"x").unwrap();
        app.plugins = Some(PluginList {
            plugins: vec![plugin_row("Foo.esp", "Foo")],
            ..Default::default()
        });
        let uses_foo = || save_with(&["Foo.esp"], &[]);
        assert!(arm_disable(&mut app, vec![0], &uses_foo()));
        assert!(app.mods[0].enabled, "nothing toggles until the user picks");
        assert_eq!(app.disable_confirm.as_ref().unwrap().plugins, ["Foo.esp"]);
        let _ = update(&mut app, Message::CancelDisable);
        assert!(app.disable_confirm.is_none() && app.mods[0].enabled);
        assert!(arm_disable(&mut app, vec![0], &uses_foo()));
        let _ = update(&mut app, Message::ClearSelection); // Escape cancels too
        assert!(app.disable_confirm.is_none() && app.mods[0].enabled);
        assert!(arm_disable(&mut app, vec![0], &uses_foo()));
        let _ = update(&mut app, Message::ConfirmDisable);
        assert!(app.disable_confirm.is_none() && !app.mods[0].enabled);
        assert!(!arm_disable(
            &mut app,
            vec![0],
            &save_with(&["Other.esp"], &[])
        ));
        fs::remove_dir_all(root).unwrap();
    }

    fn chain_app() -> (App, PathBuf) {
        let (mut app, root) = list_app(&["Fw", "UsesFw", "UsesA"]);
        let mut a = plugin_row("A.esp", "UsesFw");
        a.masters = vec!["Fw.esm".into()];
        let mut b = plugin_row("B.esp", "UsesA");
        b.masters = vec!["A.esp".into()];
        app.plugins = Some(PluginList {
            plugins: vec![plugin_row("Fw.esm", "Fw"), a, b],
            ..Default::default()
        });
        (app, root)
    }

    #[test]
    fn disable_them_too_disables_the_whole_chain() {
        let (mut app, _root) = chain_app();
        assert!(arm_disable(&mut app, vec![0], &[]));
        assert_eq!(app.disable_confirm.as_ref().unwrap().dependents, [1, 2]);
        let _ = update(&mut app, Message::ConfirmDisableWithDependents);
        assert!(app.mods.iter().all(|m| !m.enabled));
    }

    #[test]
    fn keep_them_enabled_disables_only_the_target() {
        let (mut app, _root) = chain_app();
        assert!(arm_disable(&mut app, vec![0], &[]));
        let _ = update(&mut app, Message::ConfirmDisable);
        assert!(!app.mods[0].enabled && app.mods[1].enabled && app.mods[2].enabled);
    }

    #[test]
    fn a_master_from_the_overwrite_or_the_game_asks_nothing() {
        let (mut app, _root) = list_app(&["UsesBoth"]);
        let mut a = plugin_row("A.esp", "UsesBoth");
        a.masters = vec!["Gen.esm".into(), "Skyrim.esm".into()];
        app.plugins = Some(PluginList {
            plugins: vec![
                plugin_row("Skyrim.esm", ""),
                plugin_row("Gen.esm", "overwrite"),
                a,
            ],
            ..Default::default()
        });
        assert!(!arm_disable(&mut app, vec![0], &[]));
        assert!(app.disable_confirm.is_none());
    }

    #[test]
    fn the_saves_warning_names_five_plugins_then_counts() {
        let names: Vec<String> = (1..=7).map(|n| format!("P{n}.esp")).collect();
        let w = saves_warning(&names);
        assert!(
            w.contains("P5.esp")
                && !w.contains("P6.esp")
                && w.contains(&tf("diag_and_n_more", &[("n", &2)])),
            "{w}"
        );
    }
}

#[test]
fn the_missing_masters_card_enables_the_mod_that_holds_the_master() {
    let (mut app, root) = list_app(&["Needs", "Provider"]);
    app.mods[1].enabled = false;
    fs::write(root.join("mods/Provider/B.esm"), b"x").unwrap();
    let mut a = plugin_row("A.esp", "Needs");
    a.masters = vec!["B.esm".into()];
    app.plugins = Some(PluginList {
        plugins: vec![a],
        ..Default::default()
    });
    let card = diagnostics(&app)
        .into_iter()
        .find(|d| d.title.contains("missing a master"))
        .unwrap();
    assert!(matches!(card.actions[0].1, Message::EnableMissingMasters));
    let _ = update(&mut app, Message::EnableMissingMasters);
    assert!(app.mods[1].enabled);
    assert!(
        fs::read_to_string(root.join("profiles/Default/modlist.txt"))
            .unwrap()
            .contains("+Provider")
    );
}

#[test]
fn a_master_no_mod_provides_is_named_without_an_enabled_count() {
    let (mut app, _root) = list_app(&["Needs"]);
    let mut a = plugin_row("A.esp", "Needs");
    a.masters = vec!["Gone.esm".into()];
    app.plugins = Some(PluginList {
        plugins: vec![a],
        ..Default::default()
    });
    let _ = update(&mut app, Message::EnableMissingMasters);
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_masters_unprovided", &[("list", &"Gone.esm")]).as_str())
    );
}

fn history_app(names: &[&str]) -> (App, PathBuf) {
    let (mut app, root) = list_app(names);
    app.created
        .as_ref()
        .unwrap()
        .save_modlist(&app.mods)
        .unwrap();
    reload_mods(&mut app);
    (app, root)
}

#[test]
fn ctrl_z_undoes_a_mod_toggle_and_ctrl_shift_z_redoes_it() {
    let (mut app, root) = history_app(&["A", "B"]);
    let _ = update(&mut app, Message::ToggleMod(0));
    assert!(!app.mods[0].enabled);
    let _ = update(&mut app, Message::Undo);
    assert!(app.mods[0].enabled);
    assert!(
        fs::read_to_string(root.join("profiles/Default/modlist.txt"))
            .unwrap()
            .contains("+A")
    );
    let _ = update(&mut app, Message::Redo);
    assert!(!app.mods[0].enabled);
}

#[test]
fn undo_drops_a_drag_whose_rows_it_moves() {
    // The drop would move whichever row the step put at the drag's `from`.
    let (mut app, _root) = history_app(&["A", "B"]);
    let _ = update(&mut app, Message::ToggleMod(0));
    app.drag_state = Some(DragState {
        from: 0,
        gap: 2,
        aimed: true,
    });
    let _ = update(&mut app, Message::Undo);
    assert!(app.mods[0].enabled && app.drag_state.is_none());
    let (mut app, _root, i) = plugin_history_app();
    let _ = update(&mut app, Message::TogglePlugin(i));
    let _ = update(&mut app, Message::PluginDragStart(i));
    assert!(app.plugin_drag.is_some());
    let _ = update(&mut app, Message::Undo);
    assert!(app.plugin_drag.is_none());
}

#[test]
fn undo_refuses_after_mods_were_added_removed_or_renamed() {
    let (mut app, root) = history_app(&["A"]);
    let _ = update(&mut app, Message::ToggleMod(0));
    fs::create_dir_all(root.join("mods/New")).unwrap();
    app.mods.push(ModEntry {
        name: "New".into(),
        enabled: true,
        path: root.join("mods/New"),
        unmanaged: false,
    });
    mods_changed(&mut app);
    let _ = update(&mut app, Message::Undo);
    assert_eq!(app.mods.len(), 2);
    assert!(app.status.as_deref().unwrap().contains("Cannot undo"));
    let _ = update(&mut app, Message::Undo);
    assert!(app.status.as_deref().unwrap().contains("Nothing to undo"));
    // The refusal said the history was cleared, so the next change is recorded.
    let _ = update(&mut app, Message::ToggleMod(0));
    assert!(app.mods[0].enabled);
    let _ = update(&mut app, Message::Undo);
    assert!(app.status.as_deref().unwrap().contains("Undid"));
    assert!(!app.mods[0].enabled);
}

#[test]
fn undo_after_an_outside_edit_is_refused_and_clears_history() {
    let (mut app, root) = history_app(&["A"]);
    let _ = update(&mut app, Message::ToggleMod(0));
    // Another process; bytes unlike the window's own "-A\n", or the
    // fingerprint would not see the change.
    fs::write(
        root.join("profiles/Default/modlist.txt"),
        "# elsewhere\n-A\n",
    )
    .unwrap();
    let _ = update(&mut app, Message::Undo);
    assert!(app
        .status
        .as_deref()
        .unwrap()
        .contains("another Eidos process"));
    assert!(!app.mods[0].enabled, "the list on disk wins");
    let _ = update(&mut app, Message::Undo);
    assert!(app.status.as_deref().unwrap().contains("Nothing to undo"));
}

#[test]
fn ctrl_z_in_a_text_field_does_not_touch_the_list() {
    let (mut app, _root) = history_app(&["A"]);
    let _ = update(&mut app, Message::ToggleMod(0));
    app.typing = true;
    let _ = update(&mut app, Message::Undo);
    assert!(!app.mods[0].enabled);
}

/// A 24-byte TES4 record: flags at bytes 8..12, form version 44 at 20..22, no
/// subrecords.
fn tes4_header(flags: u32) -> Vec<u8> {
    let mut b = vec![0u8; 24];
    b[..4].copy_from_slice(b"TES4");
    b[8..12].copy_from_slice(&flags.to_le_bytes());
    b[20..22].copy_from_slice(&44u16.to_le_bytes());
    b
}

#[test]
fn flag_as_light_writes_a_new_mod_above_the_source() {
    let (mut app, root) = list_app(&["Base"]);
    let original = tes4_header(0x1);
    fs::write(root.join("mods/Base/Patch.esp"), &original).unwrap();
    let mut row = plugin_row("Patch.esp", "Base");
    row.path = root.join("mods/Base/Patch.esp");
    app.plugins = Some(PluginList {
        plugins: vec![row],
        ..Default::default()
    });
    let _ = update(&mut app, Message::FlagPluginLight(0));
    let out = fs::read(root.join("mods/Patch.esp (light)/Patch.esp")).unwrap();
    assert_eq!(
        u32::from_le_bytes(out[8..12].try_into().unwrap()),
        0x1 | 0x200
    );
    assert_eq!(app.mods.last().unwrap().name, "Patch.esp (light)");
    assert!(app.mods.last().unwrap().enabled);
    assert_eq!(
        fs::read(root.join("mods/Base/Patch.esp")).unwrap(),
        original
    );
    let meta = eidos_instance::ModMeta::read(&root.join("mods/Patch.esp (light)/meta.ini"));
    assert_eq!(meta.plugin_sources()[0].name, "Patch.esp");
    // On disk at the bottom of the list, the row that wins.
    let listed = Instance::portable(root.clone()).modlist();
    assert!(listed
        .last()
        .is_some_and(|m| m.name == "Patch.esp (light)" && m.enabled));

    // A second flag finds the folder and leaves it alone.
    let mut row = plugin_row("Patch.esp", "Base");
    row.path = root.join("mods/Base/Patch.esp");
    app.plugins = Some(PluginList {
        plugins: vec![row],
        ..Default::default()
    });
    let mods = app.mods.len();
    let _ = update(&mut app, Message::FlagPluginLight(0));
    assert_eq!(app.mods.len(), mods);
    assert_eq!(
        app.status.as_deref(),
        Some(
            tf(
                "status_flag_light_exists",
                &[("mod", &"Patch.esp (light)"), ("plugin", &"Patch.esp")]
            )
            .as_str()
        )
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_failed_light_copy_leaves_no_mod_behind() {
    let (mut app, root) = list_app(&["Base"]);
    fs::write(root.join("mods/Base/Patch.esp"), b"not a plugin").unwrap();
    let mut row = plugin_row("Patch.esp", "Base");
    row.path = root.join("mods/Base/Patch.esp");
    app.plugins = Some(PluginList {
        plugins: vec![row],
        ..Default::default()
    });
    let _ = update(&mut app, Message::FlagPluginLight(0));
    assert!(!root.join("mods/Patch.esp (light)").exists());
    assert_eq!(app.mods.len(), 1);
    assert!(app
        .status
        .as_deref()
        .is_some_and(|s| s.contains("Patch.esp")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_plugin_in_the_overwrite_is_not_flagged_as_light() {
    // The Overwrite outranks every mod, so a light copy in a mod would never load.
    let (mut app, root) = list_app(&["Base"]);
    let ow = root.join("overwrite");
    fs::create_dir_all(&ow).unwrap();
    fs::write(ow.join("Synthesis.esp"), tes4_header(0x1)).unwrap();
    let mut row = plugin_row("Synthesis.esp", "overwrite");
    row.path = ow.join("Synthesis.esp");
    app.plugins = Some(PluginList {
        plugins: vec![row],
        ..Default::default()
    });
    let _ = update(&mut app, Message::FlagPluginLight(0));
    assert!(!root.join("mods/Synthesis.esp (light)").exists());
    assert_eq!(app.mods.len(), 1);
    assert_eq!(
        app.status.as_deref(),
        Some(
            tf(
                "status_flag_light_in_overwrite",
                &[("plugin", &"Synthesis.esp")]
            )
            .as_str()
        )
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_save_that_loads_the_plugin_as_full_is_named() {
    use eidos_gamefeatures::SaveInfo;
    let saves = vec![(
        PathBuf::from("Save9.ess"),
        SaveInfo {
            plugins: vec!["PATCH.esp".into()],
            ..Default::default()
        },
    )];
    assert_eq!(
        full_in_saves("Patch.esp", &saves),
        Some(Path::new("Save9.ess"))
    );
    let light = vec![(
        PathBuf::from("Save9.ess"),
        SaveInfo {
            light_plugins: vec!["Patch.esp".into()],
            ..Default::default()
        },
    )];
    assert_eq!(full_in_saves("Patch.esp", &light), None);
}

fn plugin_history_app() -> (App, PathBuf, usize) {
    let (mut app, root) = history_app(&["A"]);
    fs::write(root.join("mods/A/A.esp"), tes4_header(0)).unwrap();
    app.tab = Tab::Plugins;
    app.plugins = compute_plugins(&app); // records the plugins baseline
    let i = app
        .plugins
        .as_ref()
        .unwrap()
        .plugins
        .iter()
        .position(|p| p.name == "A.esp")
        .unwrap();
    (app, root, i)
}

#[test]
fn ctrl_z_undoes_a_plugin_toggle() {
    let (mut app, _root, i) = plugin_history_app();
    let before = app.plugins.as_ref().unwrap().plugins[i].enabled;
    let _ = update(&mut app, Message::TogglePlugin(i));
    assert_ne!(app.plugins.as_ref().unwrap().plugins[i].enabled, before);
    let _ = update(&mut app, Message::Undo);
    assert_eq!(app.plugins.as_ref().unwrap().plugins[i].enabled, before);
    assert!(app.status.as_deref().unwrap().contains("load order"));
    let _ = update(&mut app, Message::Redo);
    assert_ne!(app.plugins.as_ref().unwrap().plugins[i].enabled, before);
}

#[test]
fn a_plugin_undo_after_the_plugin_set_changed_is_refused() {
    let (mut app, _root, i) = plugin_history_app();
    let _ = update(&mut app, Message::TogglePlugin(i));
    app.plugins.as_mut().unwrap().plugins.remove(i); // the set changed, nothing saved
    let _ = update(&mut app, Message::Undo);
    assert!(app.status.as_deref().unwrap().contains("Cannot undo"));
    assert!(app
        .plugins
        .as_ref()
        .unwrap()
        .plugins
        .iter()
        .all(|p| p.name != "A.esp"));
}

mod cleaning {
    use super::*;
    use eidos_gamefeatures::QAC_LOG;
    use eidos_instance::{ModMeta, PluginSource};

    fn qac() -> Tool {
        Tool {
            title: "SSEEdit QuickAutoClean".into(),
            exe: "/t/SSEEditQuickAutoClean.exe".into(),
            ..Default::default()
        }
    }

    #[test]
    fn cleaning_without_quickautoclean_says_where_to_add_it() {
        let mut app = nav_app(&[]);
        let _ = update(&mut app, Message::CleanPlugins(vec!["Dirty.esp".into()]));
        assert_eq!(app.status.as_deref(), Some(t("status_no_qac")));
        assert!(app.clean_queue.is_empty() && app.cleaning.is_none());
    }

    #[test]
    fn the_clean_command_runs_quickautoclean_into_cleaned_plugins() {
        let (mut app, _root) = list_app(&[]);
        app.tools = vec![qac()];
        let cmd = clean_command(&app, "Dirty Plugin.esp", Path::new("/s")).unwrap();
        let args: Vec<_> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let at = args.iter().position(|a| a == "tool").unwrap();
        assert_eq!(
            &args[at + 2..at + 7],
            [
                "run",
                "SSEEdit QuickAutoClean",
                "--output-mod",
                "Cleaned plugins",
                "--"
            ]
        );
        assert_eq!(args.last().unwrap(), "Dirty Plugin.esp");
    }

    #[test]
    fn a_finished_clean_reports_counts_and_records_its_source() {
        let (mut app, root) = list_app(&["Base", "Cleaned plugins"]);
        fs::write(root.join("mods/Base/Dirty.esp"), b"source").unwrap();
        fs::write(root.join("mods/Cleaned plugins/Dirty.esp"), b"clean").unwrap();
        let scratch = root.join("logs/qac-1");
        fs::create_dir_all(&scratch).unwrap();
        // Task 67's LOG lives in eidos-gamefeatures' test module, out of reach: the same counts, inline
        fs::write(scratch.join(QAC_LOG), "[00:03] Done: Removing \"Identical to Master\" records, Processed Records: 4210, Removed Records: 4, Elapsed Time: 00:01\n[00:03] Done: Undeleting and Disabling References, Processed Records: 4207, Undeleted Records: 2, Elapsed Time: 00:00\n[00:04] Saving: Dirty.esp\n").unwrap();
        let source = PluginSource::of("Dirty.esp", &root.join("mods/Base/Dirty.esp"));
        assert!(finish_clean(
            &mut app,
            Cleaning {
                plugin: "Dirty.esp".into(),
                scratch: scratch.clone(),
                source: source.clone()
            }
        ));
        let status = app.status.clone().unwrap();
        assert!(status.contains('4') && status.contains('2'), "{status}");
        let meta = ModMeta::read(&root.join("mods/Cleaned plugins/meta.ini"));
        assert_eq!(meta.plugin_sources(), [source.unwrap()]);
        assert!(!scratch.exists());
    }

    /// The Data folder `diagnostics` hands to `stale_copies`.
    fn game_data(app: &App) -> Option<PathBuf> {
        crate::state::game_files(app).map(|f| f.data)
    }

    #[test]
    fn a_copy_whose_source_changed_is_reported_with_a_hide_action() {
        let (mut app, root) = list_app(&["Base", "Cleaned plugins"]);
        let src = root.join("mods/Base/Dirty.esp");
        fs::write(&src, b"source").unwrap();
        fs::write(root.join("mods/Cleaned plugins/Dirty.esp"), b"clean").unwrap();
        edit_mod_meta(app.created.as_ref().unwrap(), "Cleaned plugins", |m| {
            m.set_plugin_source(PluginSource::of("Dirty.esp", &src).unwrap())
        })
        .unwrap();
        invalidate_meta(&mut app, "Cleaned plugins");
        refresh_meta_cache(&mut app);
        assert!(stale_copies(&app, game_data(&app).as_deref()).is_empty());
        fs::write(&src, b"updated source").unwrap();
        assert_eq!(
            stale_copies(&app, game_data(&app).as_deref()),
            [(1, "Dirty.esp".to_string())]
        );
        let card = diagnostics(&app)
            .into_iter()
            .find(|d| d.title == tf("diag_stale_copy", &[("plugin", &"Dirty.esp")]))
            .unwrap();
        assert!(
            matches!(&card.actions[0].1, Message::ToggleFileHidden(1, rel) if rel == "Dirty.esp")
        );
        crate::view::set_hidden(&root.join("mods/Cleaned plugins/Dirty.esp"), true).unwrap();
        invalidate_meta(&mut app, "Cleaned plugins");
        refresh_meta_cache(&mut app);
        assert!(stale_copies(&app, game_data(&app).as_deref()).is_empty());
    }

    #[test]
    fn a_copy_of_a_game_plugin_is_checked_against_the_game_copy() {
        let (mut app, root) = stock_game_app();
        let store = app.games[0].data_path.join("Dirty.esp");
        let in_copy = root.join("Stock Game/Data/Dirty.esp");
        fs::write(&store, b"store").unwrap();
        fs::write(&in_copy, b"copy").unwrap();
        fs::write(root.join("mods/Keep/Dirty.esp"), b"clean").unwrap();
        let inst = app.created.as_ref().unwrap();
        inst.edit_manifest(|m| m.base_game = Some("Stock Game".into()))
            .unwrap();
        edit_mod_meta(inst, "Keep", |m| {
            m.set_plugin_source(PluginSource::of("Dirty.esp", &in_copy).unwrap())
        })
        .unwrap();
        invalidate_meta(&mut app, "Keep");
        refresh_meta_cache(&mut app);
        let data = game_data(&app);
        assert!(stale_copies(&app, data.as_deref()).is_empty());
        // A store update changes the install, which the game no longer reads.
        fs::write(&store, b"store update").unwrap();
        assert!(stale_copies(&app, data.as_deref()).is_empty());
        fs::write(&in_copy, b"copy changed").unwrap();
        assert_eq!(
            stale_copies(&app, data.as_deref()),
            [(0, "Dirty.esp".to_string())]
        );
    }

    #[test]
    fn a_clean_that_left_no_log_stops_the_queue() {
        let (mut app, root) = list_app(&[]);
        app.clean_queue = ["Next.esp".to_string()].into();
        assert!(!finish_clean(
            &mut app,
            Cleaning {
                plugin: "Dirty.esp".into(),
                scratch: root.join("logs/qac-2"),
                source: None
            }
        ));
        assert!(app.status.as_deref().unwrap().contains("Dirty.esp"));
    }

    #[test]
    fn a_failed_clean_names_its_run_log_and_ends_the_queue_when_the_run_exits() {
        let (mut app, root) = list_app(&[]);
        app.tools = vec![qac()];
        start_run(
            &mut app,
            "SSEEdit QuickAutoClean".into(),
            std::process::Command::new("/bin/true"),
        );
        let run_log = app.running.as_ref().unwrap().log.clone().unwrap();
        app.cleaning = Some(Cleaning {
            plugin: "Dirty.esp".into(),
            scratch: root.join("logs/qac-4"),
            source: None,
        });
        app.clean_queue = ["Next.esp".to_string()].into();
        super::finish_tracked_run(&mut app);
        assert!(app.cleaning.is_none() && app.clean_queue.is_empty());
        let status = app.status.clone().unwrap();
        assert!(
            status.contains("Dirty.esp") && status.contains(&run_log.display().to_string()),
            "{status}"
        );
    }

    #[test]
    fn a_stopped_clean_says_stopped_and_ends_the_queue() {
        let (mut app, root) = list_app(&["Cleaned plugins"]);
        // No tool: a regression that lets the queue go on cannot spawn a real run.
        app.tools = vec![];
        let mut cmd = std::process::Command::new("sleep");
        cmd.arg("30");
        start_run(&mut app, "SSEEdit QuickAutoClean".into(), cmd);
        app.cleaning = Some(Cleaning {
            plugin: "Dirty.esp".into(),
            scratch: root.join("logs/qac-5"),
            source: None,
        });
        // xEdit saved before the stop: finish_clean succeeds, only the stop ends the queue.
        let scratch = root.join("logs/qac-5");
        fs::create_dir_all(&scratch).unwrap();
        fs::write(scratch.join(QAC_LOG), "[00:03] Done: Removing \"Identical to Master\" records, Processed Records: 9, Removed Records: 1, Elapsed Time: 00:01\n[00:04] Saving: Dirty.esp\n").unwrap();
        fs::write(root.join("mods/Cleaned plugins/Dirty.esp"), b"clean").unwrap();
        app.clean_queue = ["Next.esp".to_string()].into();
        let _ = update_inner(&mut app, Message::StopRun);
        let _ = update_inner(&mut app, Message::StopRun);
        super::finish_tracked_run(&mut app);
        assert!(app.cleaning.is_none() && app.clean_queue.is_empty());
        assert_eq!(
            app.status.as_deref(),
            Some(
                tf(
                    "status_run_stopped",
                    &[("title", &"SSEEdit QuickAutoClean")]
                )
                .as_str()
            )
        );
    }

    #[test]
    fn a_refused_clean_keeps_the_cli_reason() {
        let (mut app, root) = list_app(&[]);
        app.tools = vec![qac()];
        let mut cmd = std::process::Command::new("sh");
        cmd.args([
            "-c",
            "echo 'WARN  eidos: refusing to launch: /x is in use by eidos play' >&2; exit 1",
        ]);
        start_run(&mut app, "SSEEdit QuickAutoClean".into(), cmd);
        app.cleaning = Some(Cleaning {
            plugin: "Dirty.esp".into(),
            scratch: root.join("logs/qac-6"),
            source: None,
        });
        super::finish_tracked_run(&mut app);
        let status = app.status.clone().unwrap();
        assert!(
            status.contains("Dirty.esp")
                && status.contains("refusing to launch: /x is in use by eidos play"),
            "{status}"
        );
    }

    #[test]
    fn a_saved_clean_whose_copy_never_reached_the_mod_stops_the_queue() {
        let (mut app, root) = list_app(&[]);
        let scratch = root.join("logs/qac-3");
        fs::create_dir_all(&scratch).unwrap();
        fs::write(scratch.join(QAC_LOG), "[00:03] Done: Removing \"Identical to Master\" records, Processed Records: 9, Removed Records: 1, Elapsed Time: 00:01\n[00:04] Saving: Dirty.esp\n").unwrap();
        assert!(!finish_clean(
            &mut app,
            Cleaning {
                plugin: "Dirty.esp".into(),
                scratch: scratch.clone(),
                source: None
            }
        ));
        let status = app.status.clone().unwrap();
        assert!(
            status.contains("Dirty.esp") && status.contains("logs"),
            "{status}"
        );
        assert!(scratch.exists(), "the xEdit log stays for the user");
    }

    #[test]
    fn the_dirty_card_shows_with_or_without_xedit_and_says_which() {
        let (mut app, root) = list_app(&["Base"]);
        fs::write(root.join("mods/Base/Dirty.esp"), tes4_header(0)).unwrap();
        app.plugins = compute_plugins(&app);
        for p in &mut app.plugins.as_mut().unwrap().plugins {
            p.enabled = true;
        }
        app.loot_meta = Some(HashMap::from([(
            "dirty.esp".to_string(),
            eidos_loot::PluginMetadataBundle {
                dirty_info: vec![eidos_loot::LootDirtyInfo {
                    crc: 1,
                    cleaning_utility: "SSEEdit".into(),
                    itm_count: 3,
                    deleted_reference_count: 0,
                    deleted_navmesh_count: 0,
                }],
                ..Default::default()
            },
        )]));
        app.tools.clear();
        assert_eq!(dirty_card(&app).map(|c| c.slot), Some(DirtySlot::AddXedit));
        app.tools = vec![qac()];
        assert_eq!(
            dirty_card(&app),
            Some(DirtyCard {
                names: vec!["Dirty.esp".into()],
                slot: DirtySlot::Clean(1)
            })
        );
        app.tools = vec![Tool {
            title: "SSEEdit".into(),
            exe: "/t/SSEEdit.exe".into(),
            ..Default::default()
        }];
        assert_eq!(
            dirty_card(&app).map(|c| c.slot),
            Some(DirtySlot::Clean(1)),
            "the editor counts as xEdit"
        );
        app.clean_queue = ["Dirty.esp".to_string()].into();
        assert!(matches!(
            dirty_card(&app).map(|c| c.slot),
            Some(DirtySlot::Cleaning { .. })
        ));
        app.clean_queue.clear();
        app.plugins.as_mut().unwrap().plugins[0].enabled = false;
        assert_eq!(dirty_card(&app), None, "a disabled plugin is not listed");
        app.plugins.as_mut().unwrap().plugins[0].enabled = true;
        app.loot_meta = None;
        assert_eq!(dirty_card(&app), None);
    }

    #[test]
    fn the_dirty_card_stays_while_a_queued_clean_runs() {
        let (mut app, root) = list_app(&["Base"]);
        let dirty = ["A.esp", "B.esp", "C.esp"];
        for p in dirty {
            fs::write(root.join("mods/Base").join(p), tes4_header(0)).unwrap();
        }
        app.plugins = compute_plugins(&app);
        for p in &mut app.plugins.as_mut().unwrap().plugins {
            p.enabled = true;
        }
        app.loot_meta = Some(
            dirty
                .iter()
                .map(|p| {
                    let bundle = eidos_loot::PluginMetadataBundle {
                        dirty_info: vec![eidos_loot::LootDirtyInfo {
                            crc: 1,
                            cleaning_utility: "SSEEdit".into(),
                            itm_count: 3,
                            deleted_reference_count: 0,
                            deleted_navmesh_count: 0,
                        }],
                        ..Default::default()
                    };
                    (p.to_ascii_lowercase(), bundle)
                })
                .collect(),
        );
        app.tools = vec![qac()];
        let cleaning = |plugin: &str| Cleaning {
            plugin: plugin.into(),
            scratch: root.join("logs/qac-1"),
            source: None,
        };
        let card = |names: &[&str], plugin: &str, left: usize| {
            Some(DirtyCard {
                names: names.iter().map(|n| n.to_string()).collect(),
                slot: DirtySlot::Cleaning {
                    plugin: plugin.into(),
                    left,
                },
            })
        };
        // Clean all 3 from idle: A runs.
        app.cleaning = Some(cleaning("A.esp"));
        app.clean_queue = ["B.esp".to_string(), "C.esp".to_string()].into();
        assert_eq!(dirty_card(&app), card(&dirty, "A.esp", 2));
        // A exited: finish_run dropped the LOOT verdicts, and B runs.
        invalidate_plugins(&mut app);
        assert!(app.loot_meta.is_none());
        app.cleaning = Some(cleaning("B.esp"));
        app.clean_queue = ["C.esp".to_string()].into();
        assert_eq!(dirty_card(&app), card(&["B.esp", "C.esp"], "B.esp", 1));
        // Clean all while a game runs: the game exited and A is next.
        app.cleaning = None;
        app.clean_queue = dirty.iter().map(|p| p.to_string()).collect();
        assert_eq!(dirty_card(&app), card(&dirty, "A.esp", 2));
        // The last clean ended.
        app.clean_queue.clear();
        assert_eq!(dirty_card(&app), None);
    }

    #[test]
    fn a_clean_queue_stays_in_its_instance() {
        let (mut app, root) = list_app(&[]);
        app.tools = vec![qac()];
        start_run(
            &mut app,
            "SSEEdit QuickAutoClean".into(),
            std::process::Command::new("/bin/true"),
        );
        let scratch = root.join("logs/qac-5");
        fs::create_dir_all(&scratch).unwrap();
        fs::write(scratch.join(QAC_LOG), "[00:03] Done: Removing \"Identical to Master\" records, Processed Records: 9, Removed Records: 1, Elapsed Time: 00:01\n[00:04] Saving: Dawnguard.esm\n").unwrap();
        let source = PluginSource {
            name: "Dawnguard.esm".into(),
            size: 10,
            mtime: 1,
        };
        let done = || Cleaning {
            plugin: "Dawnguard.esm".into(),
            scratch: scratch.clone(),
            source: Some(source.clone()),
        };
        app.cleaning = Some(done());
        app.clean_queue = ["Hearthfires.esm".to_string()].into();
        // Unlock, then open another instance that has a Cleaned plugins mod.
        let (other, other_root) = list_app(&["Cleaned plugins"]);
        fs::write(
            other_root.join("mods/Cleaned plugins/Dawnguard.esm"),
            b"clean",
        )
        .unwrap();
        open_instance(&mut app, other.created.unwrap());
        app.tools = vec![qac()];
        assert!(app.clean_queue.is_empty() && app.cleaning.is_none());
        super::finish_tracked_run(&mut app);
        let meta = other_root.join("mods/Cleaned plugins/meta.ini");
        assert!(!meta.exists());
        // finish_clean on its own leaves a clean from another instance alone.
        assert!(!finish_clean(&mut app, done()));
        assert!(!meta.exists());
        assert!(scratch.exists());
    }

    #[test]
    fn only_games_with_an_xedit_and_loot_dirty_data_get_the_dirty_card() {
        let mut with: Vec<&str> = eidos_games::catalog()
            .iter()
            .filter(|d| has_dirty_card(d))
            .map(|d| d.id)
            .collect();
        with.sort();
        assert_eq!(
            with,
            [
                "enderalse",
                "fallout3",
                "fallout4",
                "fallout4vr",
                "falloutnv",
                "oblivion",
                "skyrim",
                "skyrimse",
                "skyrimvr",
                "starfield"
            ]
        );
    }

    #[test]
    fn a_dirty_plugin_row_offers_clean_only_with_xedit() {
        let (mut app, root) = list_app(&["Base"]);
        fs::write(root.join("mods/Base/Dirty.esp"), tes4_header(0)).unwrap();
        app.plugins = compute_plugins(&app);
        app.loot_meta = Some(HashMap::from([(
            "dirty.esp".to_string(),
            eidos_loot::PluginMetadataBundle {
                dirty_info: vec![eidos_loot::LootDirtyInfo {
                    crc: 1,
                    cleaning_utility: "SSEEdit".into(),
                    itm_count: 3,
                    deleted_reference_count: 0,
                    deleted_navmesh_count: 0,
                }],
                ..Default::default()
            },
        )]));
        assert_eq!(plugin_clean_target(&app, 0), None);
        app.tools = vec![qac()];
        assert_eq!(plugin_clean_target(&app, 0).as_deref(), Some("Dirty.esp"));
        app.loot_meta = None;
        assert_eq!(plugin_clean_target(&app, 0), None);
    }

    #[test]
    fn a_dirty_plugin_in_the_overwrite_is_never_cleaned() {
        // xEdit would save over the Overwrite's file, and its backup leaves with the scratch.
        let (mut app, root) = list_app(&["Base"]);
        fs::create_dir_all(root.join("overwrite")).unwrap();
        fs::write(root.join("overwrite/Dirty.esp"), tes4_header(0)).unwrap();
        app.plugins = compute_plugins(&app);
        assert_eq!(
            app.plugins.as_ref().unwrap().plugins[0].origin_mod,
            "overwrite"
        );
        app.loot_meta = Some(HashMap::from([(
            "dirty.esp".to_string(),
            eidos_loot::PluginMetadataBundle {
                dirty_info: vec![eidos_loot::LootDirtyInfo {
                    crc: 1,
                    cleaning_utility: "SSEEdit".into(),
                    itm_count: 3,
                    deleted_reference_count: 0,
                    deleted_navmesh_count: 0,
                }],
                ..Default::default()
            },
        )]));
        app.tools = vec![qac()];
        assert_eq!(plugin_clean_target(&app, 0), None);
        assert_eq!(dirty_card(&app), None);
        let refused = tf("status_clean_in_overwrite", &[("plugin", &"Dirty.esp")]);
        // Behind a harmless run, so a missing guard queues instead of spawning xEdit.
        start_run(
            &mut app,
            "Game".into(),
            std::process::Command::new("/bin/true"),
        );
        let _ = update(&mut app, Message::CleanPlugins(vec!["Dirty.esp".into()]));
        assert!(app.clean_queue.is_empty());
        assert_eq!(app.status.as_deref(), Some(refused.as_str()));
        // The queue's own guard, reached with no xEdit so nothing can spawn past it.
        app.running = None;
        app.tools.clear();
        app.clean_queue = ["Dirty.esp".to_string(), "Next.esp".to_string()].into();
        start_next_clean(&mut app);
        assert!(app.clean_queue.is_empty() && app.cleaning.is_none());
        assert_eq!(app.status.as_deref(), Some(refused.as_str()));
        assert!(root.join("overwrite/Dirty.esp").is_file());
    }

    #[test]
    fn clean_requests_queue_behind_a_running_program_without_duplicates() {
        let (mut app, _root) = list_app(&[]);
        app.tools = vec![qac()];
        start_run(
            &mut app,
            "Game".into(),
            std::process::Command::new("/bin/true"),
        );
        assert!(app.running.is_some());
        let _ = update(
            &mut app,
            Message::CleanPlugins(vec!["A.esp".into(), "B.esp".into()]),
        );
        let _ = update(&mut app, Message::CleanPlugins(vec!["a.esp".into()]));
        assert_eq!(app.clean_queue, ["A.esp", "B.esp"]);
        assert!(app.cleaning.is_none());
        assert!(app.status.as_deref().unwrap().contains("Game"));
    }
}

#[test]
fn typing_a_generator_title_seeds_its_capture_mod_only_while_empty() {
    let (mut app, _root) = list_app(&["A"]);
    let _ = update_inner(&mut app, Message::ShowExecutablesDialog);
    let _ = update_inner(&mut app, Message::AddExecutableTool);
    let _ = update_inner(&mut app, Message::ToolTitleChanged("Nemesis".into()));
    assert_eq!(
        app.executables.as_ref().unwrap().output_mod,
        "Nemesis Output"
    );
    let _ = update_inner(&mut app, Message::ToolOutputModChanged("Mine".into()));
    let _ = update_inner(&mut app, Message::ToolTitleChanged("Nemesis 2".into()));
    assert_eq!(app.executables.as_ref().unwrap().output_mod, "Mine");
}

#[test]
fn add_tool_from_data_opens_the_editor_prefilled_and_writes_nothing() {
    let (mut app, root) = list_app(&["FNIS"]);
    let exe = root.join("mods/FNIS/tools/GenerateFNIS_for_Users/GenerateFNISforUsers.exe");
    let _ = update_inner(&mut app, Message::DataAddTool(exe.clone()));
    let st = app.executables.as_ref().expect("the editor is open");
    let i = st.selected.unwrap();
    assert_eq!(i, st.user_len - 1, "a user entry, ahead of the defaults");
    assert_eq!(
        (st.title.as_str(), st.exe.as_str(), st.output_mod.as_str()),
        ("FNIS", exe.to_str().unwrap(), "FNIS Output")
    );
    assert!(!app
        .created
        .as_ref()
        .unwrap()
        .root
        .join("tools.ini")
        .exists());
}

#[test]
fn save_tree_writes_every_winner_with_its_mod_and_reports_the_count() {
    let (mut app, root) = data_app(&[("textures/a.dds", "mod"), ("meta.ini", "[General]")], &[]);
    let out = root.join("tree.txt");
    let task = update_inner(&mut app, Message::DataSaveTreeTo(Some(out.clone())));
    installers::tests::drive(&mut app, task);
    let text = fs::read_to_string(&out).unwrap();
    let lines: Vec<&str> = text.lines().skip(1).collect();
    assert_eq!(lines, ["Skyrim.esm\t[skyrimse]", "textures/a.dds\tAAA"]);
    assert_eq!(
        app.status.as_deref(),
        Some(
            tf(
                "status_data_tree_saved",
                &[("n", &2), ("path", &out.display())]
            )
            .as_str()
        )
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_saved_tree_answer_disarms_nothing() {
    let app = nav_app(&[]);
    assert!(is_ambient(
        &app,
        &Message::DataTreeSaved(Err("disk full".into()))
    ));
}

/// A scratch app with auto-install on and a window that started a minute ago.
fn auto_install_app() -> (App, PathBuf, PathBuf) {
    let (mut app, root) = collection_app_with(&[("Mod", 42, "")], &[], &[]);
    let dl = app.created.as_ref().unwrap().downloads_dir();
    fs::create_dir_all(&dl).unwrap();
    app.prefs.auto_install_downloads = true;
    app.auto_install_since = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    (app, root, dl)
}

fn arrive(dl: &Path, name: &str, mod_id: u64, file_id: u64) {
    fs::write(dl.join(name), b"x").unwrap();
    fs::write(
        dl.join(format!("{name}.meta")),
        format!("[General]\ngameName=SkyrimSE\nmodID={mod_id}\nfileID={file_id}\n"),
    )
    .unwrap();
}

#[test]
fn a_finished_download_installs_itself_when_the_option_is_on() {
    let (mut app, root, dl) = auto_install_app();
    arrive(&dl, "new.7z", 77, 701);
    let _ = update_inner(&mut app, Message::DownloadTick);
    let name = eidos_install::mod_name_for(&dl.join("new.7z"));
    assert_eq!(
        app.install_job.as_ref().map(|j| j.name.as_str()),
        Some(name.as_str())
    );
    assert_eq!(
        app.status,
        Some(tf("status_auto_installing", &[("name", &name)]))
    );
    fs::remove_dir_all(root).unwrap();
}

/// Auto-install returns early from the tick, so the notification check must
/// run before it: a download that installs itself still says it has ended.
#[test]
fn an_auto_installed_download_still_notifies_when_away() {
    let (mut app, root, dl) = auto_install_app();
    app.prefs.notify_when_away = true;
    app.focused = false;
    let _ = crate::notify::take_sent();
    fs::write(dl.join("new.7z.unfinished"), b"x").unwrap();
    fs::write(
        dl.join("new.7z.meta"),
        "[General]\ngameName=SkyrimSE\nmodID=77\nfileID=701\n",
    )
    .unwrap();
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.install_job.is_none(), "a partial was installed");
    fs::rename(dl.join("new.7z.unfinished"), dl.join("new.7z")).unwrap();
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(
        app.install_job.is_some(),
        "the download did not install itself"
    );
    let sent = crate::notify::take_sent();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].0, t("notify_downloads_done"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn auto_install_leaves_older_archives_and_the_option_off_alone() {
    let (mut app, root, dl) = auto_install_app();
    arrive(&dl, "old.7z", 77, 701);
    fs::File::options()
        .write(true)
        .open(dl.join("old.7z"))
        .unwrap()
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600))
        .unwrap();
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(
        app.install_job.is_none(),
        "an archive older than the option was installed"
    );
    app.prefs.auto_install_downloads = false;
    arrive(&dl, "new.7z", 78, 801);
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.install_job.is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_cancelled_auto_install_is_not_opened_again() {
    let (mut app, root, dl) = auto_install_app();
    arrive(&dl, "new.7z", 77, 701);
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.install_job.is_some());
    app.install_job = None; // the wizard was cancelled; the archive stays Ready
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.install_job.is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn auto_install_waits_for_a_busy_installer_and_a_locked_instance() {
    let (mut app, root, dl) = auto_install_app();
    arrive(&dl, "new.7z", 77, 701);
    app.install_job = Some(fake_job(None));
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.auto_install_tried.is_empty());
    app.install_job = None;
    // A running game holds the lock from another process; another thread stands in.
    let inst = app.created.clone().unwrap();
    let (held, release) = (std::sync::mpsc::channel(), std::sync::mpsc::channel::<()>());
    let holder = std::thread::spawn(move || {
        let _lock = inst.try_lock("synthetic game run").unwrap();
        held.0.send(()).unwrap();
        release.1.recv().unwrap();
    });
    held.1.recv().unwrap();
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.install_job.is_none() && app.auto_install_tried.is_empty());
    release.0.send(()).unwrap();
    holder.join().unwrap();
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.install_job.is_some());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn collection_members_are_never_auto_installed() {
    let (mut app, root, dl) = auto_install_app();
    let _ = update_inner(&mut app, Message::ShowCollection(String::new()));
    arrive(&dl, "member.7z", 77, 701);
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.install_job.is_none());
    let _ = update_inner(&mut app, Message::CloseCollection);
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(
        app.install_job.is_none(),
        "a member arrived during the pane was installed later"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_update_download_is_not_auto_installed_as_a_second_mod() {
    let (mut app, root, dl) = auto_install_app();
    app.pending_update = Some(PendingUpdate {
        folder: "Mod".into(),
        mod_id: 42,
        file_id: 103,
    });
    arrive(&dl, "upd.7z", 42, 103);
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert_eq!(
        app.install_job.as_ref().map(|j| j.name.as_str()),
        Some("Mod")
    );
    app.install_job = None; // the update's install failed; the archive stays Ready
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(app.install_job.is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_downloads_tick_runs_on_every_tab_only_with_the_option_and_an_instance() {
    let (mut app, _root) = collection_app_with(&[], &[], &[]);
    app.tab = Tab::Plugins;
    assert!(!crate::subscription::watches_downloads(&app));
    app.prefs.auto_install_downloads = true;
    assert!(crate::subscription::watches_downloads(&app));
    app.prefs.auto_install_downloads = false;
    app.prefs.notify_when_away = true;
    assert!(!crate::subscription::watches_downloads(&app), "focused");
    app.focused = false;
    assert!(crate::subscription::watches_downloads(&app));
    app.created = None;
    assert!(!crate::subscription::watches_downloads(&app));
}

#[test]
fn a_release_answer_disarms_no_confirmation() {
    let app = nav_app(&[]);
    assert!(is_ambient(
        &app,
        &Message::EidosReleaseChecked(Ok("99.0.0".into()))
    ));
}

#[test]
fn the_hidden_saves_tooltip_starts_with_the_whole_notice() {
    let hidden: Vec<String> = (0..12).map(|i| format!("Deck{i}.ess")).collect();
    let tip = crate::modinfo::hidden_saves_tip(&hidden);
    let lines: Vec<&str> = tip.lines().collect();
    assert_eq!(lines[0], tf("saves_hidden_notice", &[("n", &12)]));
    assert_eq!(lines[1..11], hidden[..10]);
    assert_eq!(lines[11], tf("plugins_and_more", &[("n", &2)]));
    assert_eq!(lines.len(), 12);
}

#[test]
fn importing_hidden_saves_copies_them_into_the_profile_and_clears_the_notice() {
    let (mut app, root) = list_app(&[]);
    app.games[0].compatdata = Some(root.join("compatdata"));
    let prefix = app.games[0].saves_path().unwrap();
    let saves = app.created.as_ref().unwrap().active().saves_dir();
    let stamp = |path: &std::path::Path, secs: u64| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"save").unwrap();
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
            .unwrap();
    };
    stamp(&saves.join(".seeded"), 1_700_000_000);
    stamp(&prefix.join("Deck.ess"), 1_700_000_100);
    crate::modinfo::load_saves(&mut app);
    assert_eq!(app.hidden_saves, vec!["Deck.ess".to_string()]);
    let _ = update_inner(&mut app, Message::SavesImportHidden);
    assert!(app.hidden_saves.is_empty());
    assert!(app.saves.iter().any(|s| s.filename == "Deck.ess"));
}

#[test]
fn a_profile_shortcut_without_a_game_entry_says_so() {
    let (mut app, root) = list_app(&[]);
    app.tools.clear();
    let _ = update_inner(&mut app, Message::ProfileDesktopShortcut("Default".into()));
    assert_eq!(
        app.status.as_deref(),
        Some(
            tf(
                "status_profile_shortcut_no_game",
                &[("game", &"Skyrim Special Edition")]
            )
            .as_str()
        )
    );
    assert!(app.profile_menu.is_none());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_finished_tool_run_notifies_only_while_the_window_is_away() {
    let (mut app, root) = list_app(&[]);
    let _ = crate::notify::take_sent();
    let run = |app: &mut App, notify: bool, focused: bool, game: bool| {
        app.prefs.notify_when_away = notify;
        app.focused = focused;
        start_run(
            app,
            "xEdit".into(),
            std::process::Command::new("/bin/false"),
        );
        let r = app.running.as_mut().expect("the run started");
        r.game = game;
        let done = r.done.clone();
        for _ in 0..50 {
            if done.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = update_inner(app, Message::PollRunning);
        crate::notify::take_sent()
    };
    let sent = run(&mut app, true, false, false);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "xEdit");
    assert_eq!(Some(sent[0].1.as_str()), app.status.as_deref());
    assert!(
        run(&mut app, true, true, false).is_empty(),
        "the window has focus"
    );
    assert!(
        run(&mut app, false, false, false).is_empty(),
        "the preference is off"
    );
    assert!(
        run(&mut app, true, false, true).is_empty(),
        "the game is not a long job"
    );
    let _ = fs::remove_dir_all(root);
}

/// A free account's walk lands one file at a time, so no row is Downloading
/// between two of them: only the walk's end may notify, and only once.
#[test]
fn a_collection_walk_notifies_once_when_it_ends() {
    let rev = captured_revision();
    let (mod_id, want) = (rev.mods[2].mod_id, rev.mods[2].file_id);
    let (mut app, root) = collection_app(&[], &[]);
    app.collection = Some(CollectionState {
        install_check: None,
        runtime: None,
        link: String::new(),
        revision: Some(rev),
        states: Vec::new(),
        loading: false,
        error: None,
        confirm_fetch: false,
        asked: HashSet::new(),
        walk: Some(CollectionWalk {
            queue: vec![2],
            at: 0,
            seen: HashSet::new(),
        }),
        ..Default::default()
    });
    app.prefs.notify_when_away = true;
    app.focused = false;
    let _ = crate::notify::take_sent();
    let dl = app.created.as_ref().unwrap().downloads_dir();
    // Each file is seen arriving on one tick and landed on the next.
    let mut land = |name: &str, file_id: u64| {
        let part = dl.join(format!("{name}.unfinished"));
        fs::write(&part, b"x").unwrap();
        fs::write(
            dl.join(format!("{name}.meta")),
            format!("[General]\ngameName=SkyrimSE\nmodID={mod_id}\nfileID={file_id}\n"),
        )
        .unwrap();
        let _ = update_inner(&mut app, Message::DownloadTick);
        fs::rename(&part, dl.join(name)).unwrap();
        let _ = update_inner(&mut app, Message::DownloadTick);
        crate::notify::take_sent()
    };

    assert!(
        land("newest.7z", want + 1).is_empty(),
        "the walk still runs"
    );
    let sent = land("pinned.7z", want);
    assert!(app.collection.as_ref().unwrap().walk.is_none());
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, t("notify_downloads_done"));
    assert_eq!(Some(sent[0].1.as_str()), app.status.as_deref());
    let _ = fs::remove_dir_all(&root);
}

/// The tick stops while the window has focus outside the Downloads tab, so a
/// download that ends then must not be announced once the window goes away.
#[test]
fn a_download_that_ended_while_the_window_had_focus_sends_nothing() {
    let (mut app, root) = list_app(&[]);
    app.prefs.notify_when_away = true;
    let _ = crate::notify::take_sent();
    let dl = app.created.as_ref().unwrap().downloads_dir();
    fs::create_dir_all(&dl).unwrap();
    let arrive = |name: &str| {
        fs::write(dl.join(format!("{name}.unfinished")), b"x").unwrap();
        fs::write(
            dl.join(format!("{name}.meta")),
            "[General]\ngameName=SkyrimSE\nmodID=1\nfileID=2\n",
        )
        .unwrap();
    };
    let land = |name: &str| {
        fs::rename(dl.join(format!("{name}.unfinished")), dl.join(name)).unwrap();
    };

    // Clicked in the browser: the window is away, the tick sees the arrival.
    arrive("a.7z");
    let _ = update_inner(&mut app, Message::WindowFocused(false));
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert_eq!(app.downloads[0].state, DownloadState::Downloading);
    // Back in Eidos on the Mods tab: no tick runs, and the download ends.
    let _ = update_inner(&mut app, Message::WindowFocused(true));
    land("a.7z");
    let _ = update_inner(&mut app, Message::WindowFocused(false));
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert!(crate::notify::take_sent().is_empty(), "old news");

    // One that ends while the window is away still notifies.
    arrive("b.7z");
    let _ = update_inner(&mut app, Message::DownloadTick);
    land("b.7z");
    let _ = update_inner(&mut app, Message::DownloadTick);
    assert_eq!(crate::notify::take_sent().len(), 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_focus_change_disarms_nothing() {
    let app = nav_app(&[]);
    assert!(is_ambient(&app, &Message::WindowFocused(false)));
    assert!(is_ambient(&app, &Message::WindowFocused(true)));
}

#[test]
fn move_mod_below_acts_by_name_and_ignores_a_stale_card() {
    let (mut app, root) = list_app(&["Patch", "Other", "Master"]);
    let mv = |a: &str, b: &str| Message::MoveModBelow {
        folder: a.into(),
        below: b.into(),
    };
    let _ = update_inner(&mut app, mv("Patch", "Master"));
    assert_eq!(names(&app.mods), ["Other", "Master", "Patch"]);
    let _ = update_inner(&mut app, mv("Patch", "Master"));
    let _ = update_inner(&mut app, mv("Gone", "Other"));
    assert_eq!(names(&app.mods), ["Other", "Master", "Patch"]);
    let _ = fs::remove_dir_all(root);
}

/// The `base_game` the manifest records now.
fn base_game(app: &App) -> Option<String> {
    app.created
        .as_ref()
        .unwrap()
        .read_manifest()
        .unwrap()
        .base_game
}

/// A list instance holding `Stock Game/SkyrimSE.exe` and `Stock Game/Data/copy only.esp`,
/// its game installed in a temp dir.
fn stock_game_app() -> (App, PathBuf) {
    let (mut app, root) = list_app(&["Keep"]);
    fs::create_dir_all(root.join("Stock Game/Data")).unwrap();
    fs::write(root.join("Stock Game/SkyrimSE.exe"), b"x").unwrap();
    fs::write(root.join("Stock Game/Data/copy only.esp"), b"x").unwrap();
    let install = root.join("game");
    fs::create_dir_all(install.join("Data")).unwrap();
    app.games[0].data_path = install.join("Data");
    app.games[0].install_path = install;
    (app, root)
}

#[test]
fn use_takes_one_press_and_return_to_the_store_takes_two() {
    let (mut app, inst_root) = stock_game_app();
    // Whether the conflict map's game layer holds the file only the copy has.
    let copy_file_is_base = |app: &App| {
        let map = app.conflicts.as_ref().expect("a conflict map");
        map.files
            .get("copy only.esp")
            .is_some_and(|n| n.winner == eidos_conflicts::BASE_ORIGIN)
    };
    // The store install's Data walk is cached, as after any earlier view.
    app.conflicts = compute_conflicts(&app);
    assert!(!copy_file_is_base(&app));
    let _ = update_inner(
        &mut app,
        Message::GameFiles(GameFilesAction::Use("Stock Game".into())),
    );
    assert_eq!(base_game(&app).as_deref(), Some("Stock Game"));
    assert!(
        copy_file_is_base(&app),
        "the conflicts read the copy's Data"
    );
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_game_files_use_copy", &[("folder", &"Stock Game")]).as_str())
    );
    assert_eq!(
        app.game_files_facts
            .as_ref()
            .and_then(|f| f.files.copy.as_deref()),
        Some("Stock Game"),
        "the card reads the new game files"
    );
    let _ = update_inner(&mut app, Message::GameFiles(GameFilesAction::Store));
    assert_eq!(
        (base_game(&app).as_deref(), app.confirm_game_files.clone()),
        (Some("Stock Game"), Some(GameFilesAction::Store))
    );
    let _ = update_inner(&mut app, Message::GameFiles(GameFilesAction::Store));
    assert_eq!(base_game(&app), None);
    assert!(
        !copy_file_is_base(&app),
        "the conflicts read the store Data again"
    );
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_game_files_use_store", &[("folder", &"Stock Game")]).as_str())
    );
    assert!(
        inst_root.join("Stock Game/SkyrimSE.exe").is_file(),
        "returning keeps the copy"
    );
    let _ = fs::remove_dir_all(inst_root);
}

#[test]
fn game_files_actions_wait_for_a_tracked_run_and_any_other_action_disarms() {
    let (mut app, root) = stock_game_app();
    let _ = update_inner(
        &mut app,
        Message::GameFiles(GameFilesAction::Use("Stock Game".into())),
    );
    let _ = update_inner(&mut app, Message::GameFiles(GameFilesAction::Store));
    let _ = update_inner(&mut app, Message::SelectTab(Tab::Data));
    assert_eq!(app.confirm_game_files, None);
    let mut cmd = std::process::Command::new("sleep");
    cmd.arg("30");
    start_run(&mut app, "Game".into(), cmd);
    let _ = update_inner(&mut app, Message::GameFiles(GameFilesAction::Store));
    let _ = update_inner(&mut app, Message::GameFiles(GameFilesAction::Store));
    assert_eq!(
        app.status.as_deref(),
        Some(tf("status_game_files_wait_run", &[("title", &"Game")]).as_str())
    );
    assert_eq!(
        (base_game(&app).as_deref(), app.confirm_game_files.clone()),
        (Some("Stock Game"), None),
        "a tracked run blocks the switch"
    );
    let pid = app.running.as_ref().unwrap().pid as libc::pid_t;
    assert_eq!(unsafe { libc::kill(pid, libc::SIGKILL) }, 0);
    finish_tracked_run(&mut app);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn freeze_shows_the_plan_on_the_first_press_and_copies_nothing() {
    let (mut app, inst_root) = list_app(&[]);
    let install = inst_root.join("game");
    fs::create_dir_all(install.join("Data")).unwrap();
    fs::write(install.join("SkyrimSE.exe"), b"x").unwrap();
    fs::write(install.join("Data/Skyrim.esm"), b"x").unwrap();
    app.games[0].data_path = install.join("Data");
    app.games[0].install_path = install;
    let _ = update_inner(&mut app, Message::GameFiles(GameFilesAction::Freeze));
    assert_eq!(app.confirm_game_files, Some(GameFilesAction::Freeze));
    let s = app.status.clone().unwrap();
    assert!(
        s.contains(&inst_root.join("Stock Game").display().to_string()) && s.contains("(2 files)"),
        "{s}"
    );
    assert!(!inst_root.join("Stock Game").exists() && app.running.is_none());
    let _ = fs::remove_dir_all(inst_root);
}

#[test]
fn a_full_copy_that_does_not_fit_is_refused_before_arming() {
    use super::game_files::freeze_status;
    use eidos::stock_game::{CopyKind, FreezePlan};
    let p = FreezePlan {
        from: "/g".into(),
        to: "/i/Stock Game".into(),
        bytes: 10 << 30,
        files: 3,
        kind: CopyKind::Full,
        fs: Some("ext4"),
        free: Some(1 << 30),
    };
    assert!(freeze_status(&p)
        .unwrap_err()
        .contains(&eidos_transfer::human_bytes(10 << 30)));
    let reflink = freeze_status(&FreezePlan {
        kind: CopyKind::Reflink,
        fs: Some("btrfs"),
        ..p
    })
    .unwrap();
    assert!(
        reflink.contains(&tf("freeze_how_reflink", &[("fs", &"btrfs")])),
        "{reflink}"
    );
}

#[test]
fn the_freeze_and_delete_commands_run_the_cli_with_yes() {
    use super::game_files::{delete_copy_command, freeze_command};
    let args = |c: std::process::Command| {
        c.get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
    };
    assert!(args(freeze_command("/i")).ends_with(&[
        "stock-game".into(),
        "/i".into(),
        "freeze".into(),
        "--yes".into()
    ]));
    assert!(args(delete_copy_command("/i")).ends_with(&[
        "stock-game".into(),
        "/i".into(),
        "delete".into(),
        "--yes".into()
    ]));
}

#[test]
fn delete_the_copy_arms_with_its_path_and_size() {
    let (mut app, inst_root) = list_app(&[]);
    let inst = app.created.clone().unwrap();
    inst.edit_manifest(|m| m.frozen_copy = Some("Stock Game".into()))
        .unwrap();
    fs::create_dir_all(inst_root.join("Stock Game")).unwrap();
    fs::write(inst_root.join("Stock Game/SkyrimSE.exe"), b"x").unwrap();
    let _ = update_inner(&mut app, Message::GameFiles(GameFilesAction::Delete));
    assert_eq!(app.confirm_game_files, Some(GameFilesAction::Delete));
    assert_eq!(
        app.status.as_deref(),
        Some(
            tf(
                "status_delete_copy_confirm",
                &[
                    ("path", &inst_root.join("Stock Game").display()),
                    ("size", &"1 B")
                ]
            )
            .as_str()
        )
    );
    assert!(inst_root.join("Stock Game").is_dir() && app.running.is_none());
    let _ = fs::remove_dir_all(inst_root);
}

/// A cached recipe and install state for `slug` revision 1: `members` are
/// (name, mod id, file id), each installed as a folder of its own name.
fn write_ruled(root: &Path, slug: &str, members: &[(&str, u64, u64)], before: &[(&str, &str)]) {
    use eidos_collections::state::{self, InstallState, Status};
    let mods: Vec<serde_json::Value> = members
        .iter()
        .map(|(n, m, f)| {
            serde_json::json!({"name": n, "source": {"type": "nexus", "modId": m, "fileId": f}})
        })
        .collect();
    let rules: Vec<serde_json::Value> = before
        .iter()
        .map(|(a, b)| {
            serde_json::json!({"source": {"fileExpression": a}, "type": "before", "reference": {"fileExpression": b}})
        })
        .collect();
    let text = serde_json::json!({
        "info": {"name": "Cities", "domainName": "skyrimspecialedition"},
        "mods": mods,
        "modRules": rules,
    })
    .to_string();
    let dir = state::revision_dir(root, slug, 1);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("collection.json"), &text).unwrap();
    let md5 = eidos_nexus::md5_file(&dir.join("collection.json")).unwrap();
    fs::write(dir.with_extension("payload-complete"), md5).unwrap();
    let mut st = InstallState {
        slug: slug.to_string(),
        revision: 1,
        game_domain: "skyrimspecialedition".to_string(),
        ..InstallState::default()
    };
    for m in &eidos_collections::read(&text).unwrap().collection.mods {
        st.set(
            &state::key_for(m, "skyrimspecialedition"),
            Status::Installed(m.name.clone()),
        );
    }
    st.save(&InstallState::path(root, slug, 1)).unwrap();
}

#[test]
fn a_broken_collection_order_gets_a_last_card_and_restore_puts_it_back() {
    // history_app saves the list and reloads it, so the history has its baseline.
    let (mut app, root) = history_app(&["B", "Mine", "A"]);
    write_ruled(
        &root,
        "abc123",
        &[("A", 1, 10), ("B", 2, 20)],
        &[("A", "B")],
    );
    let restore = |m: &Message| matches!(m, Message::RestoreCollectionOrder(s) if s == "abc123");
    let cards = crate::modinfo::diagnostics(&app);
    let last = cards.last().expect("cards");
    assert!(
        last.actions.iter().any(|(_, m)| restore(m)),
        "the card is last: {}",
        last.title
    );
    assert!(last.title.contains("Cities"), "{}", last.title);
    let _ = update(&mut app, Message::RestoreCollectionOrder("abc123".into()));
    assert_eq!(names(&app.mods), ["A", "Mine", "B"]);
    assert_eq!(
        app.status,
        Some(tf(
            "status_collection_order_restored",
            &[("n", &2), ("collection", &"Cities")]
        ))
    );
    let on_disk: Vec<String> = app
        .created
        .as_ref()
        .unwrap()
        .modlist()
        .into_iter()
        .map(|m| m.name)
        .collect();
    assert_eq!(on_disk, ["A", "Mine", "B"]);
    assert!(crate::modinfo::diagnostics(&app)
        .iter()
        .all(|d| !d.actions.iter().any(|(_, m)| restore(m))));
    // A second press finds nothing to move and records no step, so one Undo
    // still takes the list back.
    let _ = update(&mut app, Message::RestoreCollectionOrder("abc123".into()));
    assert_eq!(
        app.status,
        Some(tf(
            "status_collection_order_unchanged",
            &[("collection", &"Cities")]
        ))
    );
    let _ = update(&mut app, Message::Undo);
    assert_eq!(names(&app.mods), ["B", "Mine", "A"]);
    // The rules are kept between refreshes, and read again once the recipe goes.
    assert!(crate::modinfo::diagnostics(&app)
        .iter()
        .any(|d| d.actions.iter().any(|(_, m)| restore(m))));
    fs::remove_file(
        eidos_collections::state::revision_dir(&root, "abc123", 1).join("collection.json"),
    )
    .unwrap();
    assert!(crate::modinfo::diagnostics(&app)
        .iter()
        .all(|d| !d.actions.iter().any(|(_, m)| restore(m))));
    let _ = update(&mut app, Message::RestoreCollectionOrder("gone".into()));
    assert_eq!(
        app.status,
        Some(tf(
            "status_collection_order_unreadable",
            &[("collection", &"gone")]
        ))
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn opening_the_nexus_page_asks_once_and_keeps_only_the_awaited_answer() {
    let (mut app, root) = collection_app(&[("Sky UI", 3863)], &[]);
    app.info_mod = Some(0);
    let key = ("skyrimspecialedition".to_string(), 3863u64);
    let _ = update_inner(&mut app, Message::InfoSelectTab(InfoTab::NexusPage));
    assert_eq!(app.nexus_page_loading.as_ref(), Some(&key));
    let page = eidos_nexus::ModPage {
        description: "Text".into(),
        ..Default::default()
    };
    let reply = |mod_id| Message::NexusPageFetched {
        domain: key.0.clone(),
        mod_id,
        result: Ok(page.clone()),
    };
    assert!(is_ambient(&app, &reply(3863)));
    let _ = update_inner(&mut app, reply(99));
    assert!(
        app.nexus_pages.is_empty(),
        "an answer nobody waits for is dropped"
    );
    let _ = update_inner(&mut app, reply(3863));
    assert_eq!(app.nexus_pages.get(&key), Some(&Ok(page.clone())));
    assert!(app.nexus_page_loading.is_none());
    let _ = update_inner(&mut app, Message::InfoSelectTab(InfoTab::General));
    let _ = update_inner(&mut app, Message::InfoSelectTab(InfoTab::NexusPage));
    assert!(
        app.nexus_page_loading.is_none(),
        "the cached page is reused"
    );
    let _ = update_inner(&mut app, Message::NexusPageRefresh);
    assert_eq!(app.nexus_page_loading.as_ref(), Some(&key));
    assert!(!app.nexus_pages.contains_key(&key));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_ini_editor_opens_launch_env_for_every_game_and_names_ignored_lines() {
    let root = temp_portable("skyrimse");
    let inst = Instance::portable(root.join("instance"));
    inst.create().unwrap();
    let mut app = app_for_game("skyrimse");
    app.created = Some(inst);
    let _ = update_inner(&mut app, Message::ShowIniEditor);
    assert_eq!(
        app.ini_editor
            .as_ref()
            .unwrap()
            .files
            .last()
            .map(String::as_str),
        Some("launch-env.ini")
    );
    let _ = update_inner(&mut app, Message::IniEditorPick("launch-env.ini".into()));
    {
        let ed = app.ini_editor.as_mut().unwrap();
        assert_eq!(ed.current, "launch-env.ini");
        ed.content =
            iced::widget::text_editor::Content::with_text("env=DXVK_HUD=fps\nnot a line\n");
        ed.dirty = true;
    }
    let _ = update_inner(&mut app, Message::IniEditorSave);
    let prof = app.created.as_ref().unwrap().active();
    assert_eq!(
        fs::read_to_string(prof.dir().join("launch-env.ini")).unwrap(),
        "env=DXVK_HUD=fps\nnot a line\n"
    );
    assert_eq!(
        app.status.as_deref(),
        Some(
            tf(
                "status_launch_env_ignored",
                &[("file", &"launch-env.ini"), ("lines", &"2")]
            )
            .as_str()
        )
    );
    // A game with no INI of its own still gets the file.
    let mut app = app_for_game("stellarblade");
    app.created = Some(Instance::portable(root.join("instance")));
    let _ = update_inner(&mut app, Message::ShowIniEditor);
    assert_eq!(app.ini_editor.as_ref().unwrap().files, ["launch-env.ini"]);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn test_start_writes_the_request_then_runs_like_run() {
    let (mut app, root) = list_app(&["Keep"]);
    let _ = update_inner(&mut app, Message::OpenTestRun);
    let _ = update_inner(&mut app, Message::TestChoose(TestChoice::Vanilla));
    let _ = update_inner(&mut app, Message::TestStart);
    let run = app.created.as_ref().unwrap().test_run().unwrap();
    assert_eq!(
        (run.game.as_str(), run.mods.clone(), run.started),
        ("skyrimse", Some(vec![]), None)
    );
    assert!(
        app.running.is_none(),
        "no launch command and no prefix: Run only sets its hint"
    );
    assert!(app
        .status
        .as_deref()
        .unwrap()
        .starts_with(t("status_test_prefix")));
    assert!(app.test_dialog.is_none());
    let _ = update_inner(&mut app, Message::OpenTestRun);
    assert_eq!(
        app.test_state.as_ref().map(|s| s.1),
        Some(eidos_instance::TestState::Requested),
        "the press reads the state the dialog shows"
    );
    assert!(app.test_dialog.is_some());
    let _ = update_inner(&mut app, Message::TestCancelRequest);
    assert!(app.created.as_ref().unwrap().test_run().is_none());
    assert!(
        app.test_state.is_none(),
        "cancel refreshes what the dialog shows"
    );
    assert!(
        app.test_dialog.is_none(),
        "closed: the taller choices layout never replaces the waiting one under the pointer"
    );
    assert_eq!(app.status.as_deref(), Some(t("status_test_cancelled")));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_switched_off_selection_is_neither_tested_nor_pinned() {
    let (mut app, root) = list_app(&["A", "B", "C"]);
    app.mods[1].enabled = false;
    app.selected_mods = [1].into_iter().collect();
    assert!(
        active_selection(&app).is_empty(),
        "Only the selected mods counts none"
    );
    assert_eq!(test_mods(&app, TestChoice::Selected), Some(vec![]));
    assert!(bisect_pinned(&app).is_empty());
    // The focused row alone, the mod just switched off as the suspect.
    app.selected_mods.clear();
    app.selected_mod = Some(1);
    assert!(bisect_pinned(&app).is_empty());
    app.selected_mods = [0, 1].into_iter().collect();
    assert_eq!(active_selection(&app), [0]);
    assert_eq!(bisect_pinned(&app), ["A"]);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn only_selected_needs_a_selection_and_adds_masters() {
    let (mut app, root) = list_app(&["Base", "Patch"]);
    let mut patch = plugin_row("Patch.esp", "Patch");
    patch.masters = vec!["Base.esm".into()];
    app.plugins = Some(PluginList {
        plugins: vec![plugin_row("Base.esm", "Base"), patch],
        ..Default::default()
    });
    assert_eq!(test_mods(&app, TestChoice::Selected), Some(vec![]));
    app.selected_mods = [1].into_iter().collect();
    assert_eq!(
        test_mods(&app, TestChoice::Selected),
        Some(vec!["Base".into(), "Patch".into()])
    );
    assert_eq!(test_mods(&app, TestChoice::Profile), None);
    assert_eq!(test_mods(&app, TestChoice::Vanilla), Some(vec![]));
    let _ = fs::remove_dir_all(root);
}

/// A TES4 record holding `subrecords`, each `(type, data)`.
fn tes4_with(subrecords: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut body = Vec::new();
    for (kind, data) in subrecords {
        body.extend_from_slice(*kind);
        body.extend_from_slice(&(data.len() as u16).to_le_bytes());
        body.extend_from_slice(data);
    }
    let mut b = tes4_header(0);
    b[4..8].copy_from_slice(&(body.len() as u32).to_le_bytes());
    b.extend(body);
    b
}

#[test]
fn masters_are_found_when_the_plugins_tab_was_never_opened() {
    let (mut app, root) = list_app(&["Base", "Patch"]);
    fs::write(root.join("mods/Base/Base.esm"), tes4_header(0x1)).unwrap();
    fs::write(
        root.join("mods/Patch/Patch.esp"),
        tes4_with(&[
            (b"HEDR", &[0u8; 12]),
            (b"MAST", b"Base.esm\0"),
            (b"DATA", &[0u8; 8]),
        ]),
    )
    .unwrap();
    app.tab = Tab::Diagnostics;
    assert!(app.plugins.is_none());
    app.selected_mods = [1].into_iter().collect();
    assert_eq!(
        test_mods(&app, TestChoice::Selected),
        Some(vec!["Base".into(), "Patch".into()])
    );
    let _ = fs::remove_dir_all(root);
}

/// A test run of profile `Default` that ended with code 0, having written one
/// save and one Data file.
fn ended_test_app() -> (App, PathBuf) {
    let (app, root) = list_app(&["Keep"]);
    let inst = app.created.clone().unwrap();
    inst.request_test_run(&eidos_instance::TestRun {
        profile: "Default".into(),
        game: "skyrimse".into(),
        requested: 1,
        ..Default::default()
    })
    .unwrap();
    inst.begin_test_run(&inst.profile("Default"), "skyrimse", &[], None, false, 2)
        .unwrap()
        .unwrap();
    let saves = inst.test_run_profile().saves_dir();
    fs::create_dir_all(&saves).unwrap();
    fs::write(saves.join("new.ess"), "new").unwrap();
    fs::write(inst.test_data_upper().join("out.txt"), "out").unwrap();
    inst.end_test_run(Some(0), 3).unwrap();
    (app, root)
}

#[test]
fn a_finished_test_run_opens_the_review_and_apply_needs_every_group_decided() {
    use eidos_instance::TestGroup;
    let (mut app, root) = ended_test_app();
    load_test_state(&mut app, true);
    assert_eq!(app.test_review.as_ref().unwrap().writes.saves, ["new.ess"]);
    let _ = update_inner(&mut app, Message::ReviewApply);
    assert_eq!(
        app.test_review.as_ref().unwrap().line.as_deref(),
        Some(t("review_choose_all"))
    );
    let _ = update_inner(&mut app, Message::ReviewChoose(TestGroup::Saves, true));
    let _ = update_inner(&mut app, Message::ReviewChoose(TestGroup::Output, true));
    let _ = update_inner(&mut app, Message::ReviewApply);
    assert!(
        app.test_review.is_none(),
        "keeping everything deletes nothing, one press"
    );
    assert_eq!(app.status.as_deref(), Some(t("status_test_closed")));
    let inst = app.created.as_ref().unwrap();
    assert!(inst
        .profile("Default")
        .saves_dir()
        .join("new.ess")
        .is_file());
    assert!(inst.overwrite_dir().join("out.txt").is_file() && inst.test_run().is_none());
    assert!(
        app.test_state.is_none(),
        "closing refreshes the cached state"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn throwing_away_takes_two_presses_and_any_other_action_disarms() {
    use eidos_instance::TestGroup;
    let (mut app, root) = ended_test_app();
    load_test_state(&mut app, true);
    let _ = update_inner(&mut app, Message::ReviewChoose(TestGroup::Saves, false));
    let _ = update_inner(&mut app, Message::ReviewChoose(TestGroup::Output, true));
    let _ = update_inner(&mut app, Message::ReviewApply);
    let review = app.test_review.as_ref().unwrap();
    assert!(review.armed);
    assert_eq!(
        review.line.as_deref(),
        Some(tf("review_armed_line", &[("n", &1)]).as_str())
    );
    let _ = update_inner(&mut app, Message::SelectTab(Tab::Data));
    assert!(!app.test_review.as_ref().unwrap().armed);
    let _ = update_inner(&mut app, Message::ReviewApply);
    let _ = update_inner(&mut app, Message::ReviewApply);
    assert!(app.test_review.is_none());
    assert!(!app
        .created
        .as_ref()
        .unwrap()
        .profile("Default")
        .saves_dir()
        .join("new.ess")
        .exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn decide_later_closes_the_review_and_the_test_run_button_reopens_it() {
    let (mut app, root) = ended_test_app();
    load_test_state(&mut app, true);
    let _ = update_inner(&mut app, Message::ReviewLater);
    assert!(app.test_review.is_none());
    assert!(app.created.as_ref().unwrap().test_run().is_some());
    let _ = update_inner(&mut app, Message::OpenTestRun);
    assert!(app.test_review.is_some() && app.test_dialog.is_none());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_test_run_that_wrote_nothing_closes_on_one_press() {
    let (mut app, root) = list_app(&["Keep"]);
    let inst = app.created.clone().unwrap();
    inst.request_test_run(&eidos_instance::TestRun {
        profile: "Default".into(),
        game: "skyrimse".into(),
        requested: 1,
        ..Default::default()
    })
    .unwrap();
    inst.begin_test_run(&inst.profile("Default"), "skyrimse", &[], None, false, 2)
        .unwrap();
    inst.end_test_run(Some(0), 3).unwrap();
    load_test_state(&mut app, true);
    let _ = update_inner(&mut app, Message::ReviewApply);
    assert!(app.test_review.is_none() && inst.test_run().is_none());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn an_unfinished_test_run_opens_the_review_on_open() {
    // Both ways a window opens an instance: the switcher, and a window
    // starting up on the last-used one (or the one a store opened).
    for starting in [false, true] {
        let (mut app, root) = ended_test_app();
        // The manifest without `ended`, as a killed `eidos play` leaves it.
        let inst = app.created.clone().unwrap();
        let mut run = inst.test_run().unwrap();
        run.ended = None;
        run.exit = None;
        fs::write(
            inst.test_run_dir().join("test-run.json"),
            serde_json::to_vec(&run).unwrap(),
        )
        .unwrap();
        if starting {
            let i = app.selected.unwrap();
            open_existing(&mut app, i, inst);
        } else {
            open_instance(&mut app, inst);
        }
        let review = app.test_review.as_ref().expect("no review on open");
        assert_eq!((review.run.exit, review.run.ended.is_some()), (None, true));
        assert_eq!(review.writes.saves, ["new.ess"]);
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
fn the_test_run_button_sees_a_run_that_ended_in_another_window() {
    let (mut app, root) = list_app(&["Keep"]);
    let inst = app.created.clone().unwrap();
    inst.request_test_run(&eidos_instance::TestRun {
        profile: "Default".into(),
        game: "skyrimse".into(),
        requested: 1,
        ..Default::default()
    })
    .unwrap();
    load_test_state(&mut app, false);
    assert_eq!(
        app.test_state.as_ref().unwrap().1,
        eidos_instance::TestState::Requested
    );
    // The window Steam opened ran it: this window's cache was not told.
    inst.begin_test_run(&inst.profile("Default"), "skyrimse", &[], None, false, 2)
        .unwrap();
    inst.end_test_run(Some(0), 3).unwrap();
    let _ = update_inner(&mut app, Message::OpenTestRun);
    assert!(app.test_review.is_some() && app.test_dialog.is_none());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_end_of_the_test_run_opens_the_review_and_a_stop_still_says_stopped() {
    // (stopped, the test run began during this run)
    for (stop, during) in [(false, true), (true, true), (false, false)] {
        let (mut app, root) = list_app(&["Keep"]);
        let inst = app.created.clone().unwrap();
        inst.request_test_run(&eidos_instance::TestRun {
            profile: "Default".into(),
            game: "skyrimse".into(),
            requested: 1,
            ..Default::default()
        })
        .unwrap();
        let mut cmd = std::process::Command::new("sleep");
        cmd.arg(if stop { "30" } else { "0" });
        start_run(&mut app, "Game".into(), cmd);
        let run = app.running.as_mut().unwrap();
        run.game = true;
        let begun = if during { run.started } else { 1 };
        inst.begin_test_run(
            &inst.profile("Default"),
            "skyrimse",
            &[],
            None,
            false,
            begun,
        )
        .unwrap();
        inst.end_test_run(Some(0), begun).unwrap();
        if stop {
            let _ = update_inner(&mut app, Message::StopRun);
            let _ = update_inner(&mut app, Message::StopRun);
        }
        finish_tracked_run(&mut app);
        let said = app.status.clone().unwrap();
        match (stop, during) {
            (true, _) => assert_eq!(said, tf("status_run_stopped", &[("title", &"Game")])),
            (false, true) => assert_eq!(said, t("status_test_ended")),
            (false, false) => assert_ne!(said, t("status_test_ended"), "a normal run ended"),
        }
        assert!(
            app.test_review.is_some(),
            "{stop} {during}: the review opens"
        );
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
fn starting_a_search_pins_the_selection_and_the_extender_mod() {
    let (mut app, root) = list_app(&["SKSE", "A", "B", "C"]);
    let loader = root.join("mods/SKSE/Root/skse64_loader.exe");
    fs::create_dir_all(loader.parent().unwrap()).unwrap();
    fs::write(&loader, "loader").unwrap();
    app.created
        .as_ref()
        .unwrap()
        .save_modlist(&app.mods)
        .unwrap();
    app.selected_mods = [1].into_iter().collect();
    let _ = update_inner(&mut app, Message::OpenBisect);
    assert!(app.bisect_open);
    assert_eq!(bisect_stage(&app), BisectStage::Setup);
    let _ = update_inner(&mut app, Message::BisectStart);
    let b = app.created.as_ref().unwrap().read_bisect().unwrap();
    assert_eq!(
        b.pinned,
        ["A", "SKSE"],
        "the selection in display order, then the extender's mod"
    );
    assert_eq!(b.candidates, ["B", "C"]);
    assert_eq!(app.bisect.as_ref(), Some(&b));
    let _ = update_inner(&mut app, Message::BisectHide);
    assert!(!app.bisect_open && app.created.as_ref().unwrap().read_bisect() == Some(b));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn run_step_requests_a_bisect_test_run_with_the_split() {
    use eidos_instance::BisectStep;
    let (mut app, root) = list_app(&["A", "B", "C", "D"]);
    let _ = update_inner(&mut app, Message::OpenBisect);
    let _ = update_inner(&mut app, Message::BisectStart);
    assert_eq!(bisect_stage(&app), BisectStage::Ready);
    let _ = update_inner(&mut app, Message::BisectRunStep);
    let inst = app.created.as_ref().unwrap();
    let run = inst.test_run().unwrap();
    assert!(run.bisect);
    assert_eq!(run.mods, Some(vec!["A".into(), "B".into()]));
    assert_eq!(
        inst.read_bisect().unwrap().steps,
        [BisectStep {
            tested: vec!["A".into(), "B".into()],
            answer: None
        }]
    );
    assert!(
        app.running.is_none(),
        "no launch command: Run only sets its hint"
    );
    assert!(app
        .status
        .as_deref()
        .unwrap()
        .starts_with(t("status_test_prefix")));
    assert_eq!(bisect_stage(&app), BisectStage::Running);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_refused_step_request_leaves_the_search_as_it_was() {
    let (mut app, root) = list_app(&["A", "B", "C", "D"]);
    let _ = update_inner(&mut app, Message::OpenBisect);
    let _ = update_inner(&mut app, Message::BisectStart);
    let before = app.created.as_ref().unwrap().read_bisect();
    // A tool run (or a freeze) holds the instance lock; the lock is
    // re-entrant on one thread, so another thread holds it.
    let holder = app.created.clone().unwrap();
    let (held_tx, held) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let tool = std::thread::spawn(move || {
        let _lock = holder.try_lock("a tool run").unwrap();
        held_tx.send(()).unwrap();
        let _ = release_rx.recv();
    });
    held.recv().unwrap();
    let _ = update_inner(&mut app, Message::BisectRunStep);
    drop(release);
    tool.join().unwrap();
    let inst = app.created.as_ref().unwrap();
    assert!(inst.test_run().is_none());
    assert_eq!(
        inst.read_bisect(),
        before,
        "no step for a run that never started"
    );
    assert!(app
        .status
        .as_deref()
        .unwrap()
        .starts_with(&t("status_test_failed").replace("{error}", "")));
    assert_eq!(bisect_stage(&app), BisectStage::Ready);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn run_step_waits_for_the_review_of_a_normal_test_run() {
    let (mut app, root) = ended_test_app();
    let inst = app.created.clone().unwrap();
    inst.write_bisect(&eidos_instance::Bisect::new(
        "Default",
        vec![],
        vec!["Keep".into(), "Other".into()],
        1,
    ))
    .unwrap();
    load_test_state(&mut app, true);
    assert!(
        app.test_review.is_some() && !app.bisect_open,
        "a normal run opens its review"
    );
    app.test_review = None;
    let _ = update_inner(&mut app, Message::OpenBisect);
    let _ = update_inner(&mut app, Message::BisectRunStep);
    assert_eq!(app.status.as_deref(), Some(t("status_bisect_review_first")));
    assert!(app.test_review.is_some());
    assert!(inst.read_bisect().unwrap().steps.is_empty());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_search_resumes_after_the_window_reopens() {
    use eidos_instance::{Bisect, TestRun};
    let (mut app, root) = list_app(&["A", "B", "C", "D"]);
    let inst = app.created.clone().unwrap();
    // Saved with every mod on: `open_instance` reads the list back from disk.
    inst.save_modlist(&app.mods).unwrap();
    let mut b = Bisect::new(
        "Default",
        vec![],
        ["A", "B", "C", "D"].map(String::from).to_vec(),
        1,
    );
    b.begin_step(vec!["A".into(), "B".into()]);
    inst.write_bisect(&b).unwrap();
    // The step's test run ended while no window was open.
    inst.request_test_run(&TestRun {
        profile: "Default".into(),
        game: "skyrimse".into(),
        mods: Some(vec!["A".into(), "B".into()]),
        bisect: true,
        requested: 1,
        ..Default::default()
    })
    .unwrap();
    inst.begin_test_run(&inst.profile("Default"), "skyrimse", &[], None, false, 2)
        .unwrap();
    inst.end_test_run(Some(0), 3).unwrap();
    app.bisect = None;
    open_instance(&mut app, inst);
    assert!(app.bisect_open && app.test_review.is_none());
    assert_eq!(app.bisect.as_ref(), Some(&b));
    assert_eq!(bisect_stage(&app), BisectStage::Answer);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_search_of_another_profile_offers_no_step() {
    let (mut app, root) = list_app(&["A", "B"]);
    let inst = app.created.clone().unwrap();
    inst.write_bisect(&eidos_instance::Bisect::new(
        "Other",
        vec![],
        vec!["A".into(), "B".into()],
        1,
    ))
    .unwrap();
    load_test_state(&mut app, true);
    let _ = update_inner(&mut app, Message::OpenBisect);
    assert_eq!(bisect_stage(&app), BisectStage::OtherProfile);
    let _ = update_inner(&mut app, Message::BisectRunStep);
    assert!(inst.test_run().is_none());
    let _ = fs::remove_dir_all(root);
}

/// Task 88's resume fixture: four mods, step 1 tested A and B, and its test run
/// ended with code 0 after writing one save in the working copy. With `crash`,
/// the run also left an SKSE crash log.
fn answer_app(crash: bool) -> (App, PathBuf) {
    use eidos_instance::{Bisect, TestRun};
    let (mut app, root) = list_app(&["A", "B", "C", "D"]);
    let inst = app.created.clone().unwrap();
    let mut b = Bisect::new(
        "Default",
        vec![],
        ["A", "B", "C", "D"].map(String::from).to_vec(),
        1,
    );
    b.begin_step(vec!["A".into(), "B".into()]);
    inst.write_bisect(&b).unwrap();
    inst.request_test_run(&TestRun {
        profile: "Default".into(),
        game: "skyrimse".into(),
        mods: Some(vec!["A".into(), "B".into()]),
        bisect: true,
        requested: 1,
        ..Default::default()
    })
    .unwrap();
    inst.begin_test_run(&inst.profile("Default"), "skyrimse", &[], None, false, 2)
        .unwrap();
    let saves = inst.test_run_profile().saves_dir();
    fs::create_dir_all(&saves).unwrap();
    fs::write(saves.join("quick.ess"), "save").unwrap();
    if crash {
        let skse = inst.test_docs_upper().join("SKSE");
        fs::create_dir_all(&skse).unwrap();
        fs::write(skse.join("crash-1.log"), "crash").unwrap();
    }
    inst.end_test_run(Some(0), 3).unwrap();
    load_test_state(&mut app, true);
    (app, root)
}

#[test]
fn a_crashed_step_prefills_bad_and_a_stop_exit_does_not() {
    let (app, root) = answer_app(true);
    assert!(matches!(bisect_hint(&app), Some(BisectHint::Crash(_))));
    assert!(matches!(app.bisect_step.0, Some(BisectHint::Crash(_))));
    let (mut stopped, root2) = answer_app(false);
    let inst = stopped.created.clone().unwrap();
    for (exit, hint) in [
        (Some(143), None),
        (Some(137), None),
        (Some(1), Some(BisectHint::Exit(1))),
        (Some(0), None),
    ] {
        let mut run = inst.test_run().unwrap();
        run.exit = exit;
        fs::write(
            inst.test_run_dir().join("test-run.json"),
            serde_json::to_vec(&run).unwrap(),
        )
        .unwrap();
        load_test_state(&mut stopped, false);
        assert_eq!(bisect_hint(&stopped), hint, "{exit:?}");
    }
    let _ = (fs::remove_dir_all(root), fs::remove_dir_all(root2));
}

#[test]
fn answering_throws_away_after_two_presses_and_moves_on() {
    use eidos_instance::Answer;
    let (mut app, root) = answer_app(false);
    assert_eq!(bisect_stage(&app), BisectStage::Answer);
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    assert_eq!(app.bisect_armed, Some(BisectArm::Answer(Answer::Bad)));
    assert!(
        app.created.as_ref().unwrap().test_run().is_some(),
        "one press deletes nothing"
    );
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    let inst = app.created.as_ref().unwrap();
    assert!(inst.test_run().is_none());
    assert_eq!(inst.read_bisect().unwrap().candidates, ["A", "B"]);
    assert_eq!(bisect_stage(&app), BisectStage::Ready);
    assert_eq!(app.bisect_armed, None);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn another_answer_or_action_rearms_instead_of_deleting() {
    use eidos_instance::Answer;
    let (mut app, root) = answer_app(false);
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Good));
    assert_eq!(app.bisect_armed, Some(BisectArm::Answer(Answer::Good)));
    let _ = update_inner(&mut app, Message::SelectTab(Tab::Data));
    assert_eq!(app.bisect_armed, None, "any other action disarms");
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Good));
    let inst = app.created.as_ref().unwrap();
    assert!(inst.test_run().is_some());
    assert_eq!(inst.read_bisect().unwrap().steps[0].answer, None);
    let _ = fs::remove_dir_all(root);

    // An answer that needs no confirmation still disarms an armed Stop.
    let (mut app, root) = answer_app(false);
    let _ = update_inner(&mut app, Message::BisectReview);
    let _ = update_inner(
        &mut app,
        Message::ReviewChoose(eidos_instance::TestGroup::Saves, true),
    );
    let _ = update_inner(&mut app, Message::ReviewApply);
    assert!(app.created.as_ref().unwrap().test_run().is_none());
    let _ = update_inner(&mut app, Message::BisectStop);
    assert_eq!(app.bisect_armed, Some(BisectArm::Stop));
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    assert_eq!(bisect_stage(&app), BisectStage::Ready);
    assert_eq!(app.bisect_armed, None);
    let _ = update_inner(&mut app, Message::BisectStop);
    assert!(app.created.as_ref().unwrap().read_bisect().is_some());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_failed_throw_away_records_no_answer() {
    use eidos_instance::Answer;
    let (mut app, root) = answer_app(false);
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    // Another process holds the instance lock: the lock is re-entrant on one
    // thread, so another thread holds it.
    let holder = app.created.clone().unwrap();
    let (held_tx, held) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let other = std::thread::spawn(move || {
        let _lock = holder.try_lock("a tool run").unwrap();
        held_tx.send(()).unwrap();
        let _ = release_rx.recv();
    });
    held.recv().unwrap();
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    drop(release);
    other.join().unwrap();
    let inst = app.created.as_ref().unwrap();
    assert!(inst.test_run().is_some());
    assert_eq!(inst.read_bisect().unwrap().steps[0].answer, None);
    assert!(app
        .bisect_line
        .as_deref()
        .unwrap()
        .starts_with(t("review_failed").split("{error}").next().unwrap()));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn repeat_runs_the_same_set_again() {
    let (mut app, root) = answer_app(false);
    let _ = update_inner(&mut app, Message::BisectRepeat);
    assert_eq!(app.bisect_armed, Some(BisectArm::Repeat));
    assert!(app
        .created
        .as_ref()
        .unwrap()
        .test_run()
        .unwrap()
        .started
        .is_some());
    let _ = update_inner(&mut app, Message::BisectRepeat);
    let inst = app.created.as_ref().unwrap();
    let run = inst.test_run().unwrap();
    assert_eq!(
        (run.mods.clone(), run.started, run.bisect),
        (Some(vec!["A".into(), "B".into()]), None, true)
    );
    assert_eq!(
        inst.read_bisect().unwrap().steps.len(),
        1,
        "the step stays unanswered"
    );
    assert_eq!(bisect_stage(&app), BisectStage::Running);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_steps_review_leaves_the_answer_with_nothing_to_throw_away() {
    use eidos_instance::{Answer, TestGroup};
    let (mut app, root) = answer_app(false);
    assert_eq!(app.bisect_step.1, 1);
    let _ = update_inner(&mut app, Message::BisectReview);
    let _ = update_inner(&mut app, Message::ReviewChoose(TestGroup::Saves, true));
    let _ = update_inner(&mut app, Message::ReviewApply);
    assert!(app.test_review.is_none() && app.bisect_open);
    assert_eq!(bisect_stage(&app), BisectStage::Answer);
    assert_eq!(app.bisect_step.1, 0);
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Good));
    let inst = app.created.as_ref().unwrap();
    assert_eq!(inst.read_bisect().unwrap().candidates, ["C", "D"]);
    assert!(inst
        .profile("Default")
        .saves_dir()
        .join("quick.ess")
        .is_file());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn stop_takes_two_presses_and_leaves_a_waiting_test_run_for_review() {
    let (mut app, root) = answer_app(false);
    let _ = update_inner(&mut app, Message::BisectStop);
    assert_eq!(app.bisect_armed, Some(BisectArm::Stop));
    assert!(app.created.as_ref().unwrap().read_bisect().is_some());
    let _ = update_inner(&mut app, Message::BisectStop);
    let inst = app.created.as_ref().unwrap();
    assert!(inst.read_bisect().is_none() && inst.test_run().is_some());
    assert!(!app.bisect_open && app.bisect.is_none());
    assert!(app.test_review.is_some(), "the waiting run's review opens");
    let log = fs::read_dir(inst.root.join("logs"))
        .unwrap()
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("bisect-"))
        .unwrap()
        .path();
    assert_eq!(
        fs::read_to_string(log).unwrap(),
        "step 1: A, B -> no answer\nStopped with 4 suspects left: A, B, C, D\n"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn stop_drops_a_step_request_no_game_began() {
    let (mut app, root) = list_app(&["A", "B", "C", "D"]);
    let _ = update_inner(&mut app, Message::OpenBisect);
    let _ = update_inner(&mut app, Message::BisectStart);
    let _ = update_inner(&mut app, Message::BisectRunStep);
    assert!(app.created.as_ref().unwrap().test_run().is_some());
    let _ = update_inner(&mut app, Message::BisectStop);
    let _ = update_inner(&mut app, Message::BisectStop);
    let inst = app.created.as_ref().unwrap();
    assert!(inst.read_bisect().is_none());
    assert!(inst.test_run().is_none(), "the next Run is a normal run");
    assert_eq!(app.status.as_deref(), Some(t("status_test_cancelled")));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_stale_window_reads_the_search_again_before_it_acts() {
    use eidos_instance::Answer;
    let (mut app, root) = answer_app(false);
    let inst = app.created.clone().unwrap();
    // The window the store opened answered step 1: the step's run went and the
    // search moved on. This window still holds step 1 unanswered.
    inst.finish_test_run(&[]).unwrap();
    let mut moved = inst.read_bisect().unwrap();
    moved.answer(Answer::Good);
    inst.write_bisect(&moved).unwrap();
    assert_eq!(bisect_stage(&app), BisectStage::Answer, "the stale view");
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    assert_eq!(
        inst.read_bisect().as_ref(),
        Some(&moved),
        "no second answer over the other window's"
    );
    assert_eq!(bisect_stage(&app), BisectStage::Ready);
    app.bisect = None;
    let _ = update_inner(&mut app, Message::OpenBisect);
    assert_eq!(app.bisect.as_ref(), Some(&moved));
    // A search another window started is shown, never replaced.
    app.bisect = None;
    let _ = update_inner(&mut app, Message::BisectStart);
    assert_eq!(app.bisect.as_ref(), Some(&moved));
    assert_eq!(inst.read_bisect(), Some(moved));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_refused_step_says_why_and_keeps_waiting_for_its_game() {
    use eidos_instance::{Bisect, TestRun, TestState};
    let (mut app, root) = list_app(&["A", "B", "C", "D"]);
    let inst = app.created.clone().unwrap();
    let mut b = Bisect::new(
        "Default",
        vec![],
        ["A", "B", "C", "D"].map(String::from).to_vec(),
        1,
    );
    b.begin_step(vec!["A".into(), "B".into()]);
    inst.write_bisect(&b).unwrap();
    app.bisect = Some(b);
    app.bisect_universe = bisect_universe(&app);
    inst.request_test_run(&TestRun {
        profile: "Default".into(),
        game: "skyrimse".into(),
        mods: Some(vec!["A".into(), "B".into()]),
        bisect: true,
        requested: 1,
        ..Default::default()
    })
    .unwrap();
    let mut cmd = std::process::Command::new("sh");
    cmd.args([
        "-c",
        "echo 'WARN  eidos: refusing to launch: INI preparation failed: boom'; exit 1",
    ]);
    start_run(&mut app, "Game".into(), cmd);
    app.running.as_mut().unwrap().game = true;
    // What `eidos play` leaves when it refuses after making the working copy.
    inst.prepare_test_run(&inst.profile("Default"), "skyrimse", &[], None, false)
        .unwrap()
        .unwrap();
    finish_tracked_run(&mut app);
    let said = app.status.clone().unwrap();
    assert!(
        said.contains("eidos: refusing to launch: INI preparation failed: boom"),
        "{said}"
    );
    assert_eq!(
        app.test_state.as_ref().map(|s| s.1),
        Some(TestState::Requested)
    );
    assert!(app.test_review.is_none());
    assert_eq!(
        bisect_stage(&app),
        BisectStage::Running,
        "no answer for a game that never started"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_result_names_the_culprit_and_close_keeps_a_log() {
    use eidos_instance::Answer;
    let (mut app, root) = answer_app(false);
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    // step 2 on the candidates {A, B} tests ["A"]; its run writes nothing
    let _ = update_inner(&mut app, Message::BisectRunStep);
    let inst = app.created.clone().unwrap();
    assert_eq!(inst.test_run().unwrap().mods, Some(vec!["A".into()]));
    inst.begin_test_run(&inst.profile("Default"), "skyrimse", &[], None, false, 5)
        .unwrap();
    inst.end_test_run(Some(0), 6).unwrap();
    load_test_state(&mut app, true);
    let _ = update_inner(&mut app, Message::BisectAnswer(Answer::Bad));
    assert_eq!(
        bisect_stage(&app),
        BisectStage::Result,
        "nothing written, so one press answers"
    );
    let _ = update_inner(&mut app, Message::BisectClose);
    assert!(inst.read_bisect().is_none() && !app.bisect_open);
    let log = fs::read_dir(inst.root.join("logs"))
        .unwrap()
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("bisect-"))
        .unwrap()
        .path();
    assert_eq!(
        fs::read_to_string(log).unwrap(),
        "step 1: A, B -> Bad\nstep 2: A -> Bad\nFound: A\n"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_result_lines_say_how_sure_the_search_is() {
    use eidos_instance::BisectResult;
    let en = |k: &str| crate::i18n::t_in(colony_ui::i18n::Locale::En, k);
    let found = |mods: &[&str], confirmed| BisectResult::Found {
        mods: mods.iter().map(|m| m.to_string()).collect(),
        confirmed,
    };
    assert_eq!(bisect_result_lines(&found(&["A"], true), en), ["Found: A"]);
    assert_eq!(
        bisect_result_lines(&found(&["P", "Q"], false), en),
        [
            "Found: P, Q",
            en("bisect_result_unconfirmed"),
            en("bisect_result_set")
        ]
    );
    assert_eq!(
        bisect_result_lines(&BisectResult::NoneLeft, en),
        [en("bisect_result_none")]
    );
}
