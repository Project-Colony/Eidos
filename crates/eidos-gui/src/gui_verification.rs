//! Synthetic offscreen widget verification. No native window or user profile is opened.
use crate::*;
use iced::{mouse, Event, Font, Pixels, Point, Rectangle, Size};
use iced_runtime::{
    core,
    user_interface::{Cache, UserInterface},
};
use std::time::Instant;

const SIZE: Size = Size::new(1280.0, 800.0);

fn renderer() -> iced::Renderer {
    iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(Font::DEFAULT, Pixels(14.0)))
}

fn frame<'a>(
    element: Element<'a, Message>,
    renderer: &mut iced::Renderer,
    cache: Cache,
    events: &[Event],
    cursor: Point,
    name: Option<&str>,
) -> (Cache, Vec<Message>) {
    let mut ui = UserInterface::build(element, SIZE, cache, renderer);
    let cursor = mouse::Cursor::Available(cursor);
    let mut messages = Vec::new();
    ui.update(
        events,
        cursor,
        renderer,
        &mut core::clipboard::Null,
        &mut messages,
    );
    ui.update(
        &[Event::Window(iced::window::Event::RedrawRequested(
            Instant::now(),
        ))],
        cursor,
        renderer,
        &mut core::clipboard::Null,
        &mut messages,
    );
    ui.draw(
        renderer,
        &iced::Theme::custom("Eidos verification", crate::theme::palette()),
        &core::renderer::Style {
            text_color: crate::theme::pal().text_primary,
        },
        cursor,
    );
    if let Some(dir) = name.and_then(|name| {
        std::env::var_os("EIDOS_GUI_VISUAL_DIR").map(|dir| (PathBuf::from(dir), name))
    }) {
        fs::create_dir_all(&dir.0).unwrap();
        let iced::Renderer::Secondary(cpu) = renderer else {
            panic!("CPU renderer required")
        };
        // The compositor performs its native BGRA-to-RGBA conversion too.
        let pixels = iced_tiny_skia::window::compositor::screenshot(
            cpu,
            &iced_tiny_skia::graphics::Viewport::with_physical_size(
                Size::new(SIZE.width as u32, SIZE.height as u32),
                1.0,
            ),
            crate::theme::pal().bg_primary,
        );
        image_decoder::save_buffer(
            dir.0.join(format!("{}.png", dir.1)),
            &pixels,
            SIZE.width as u32,
            SIZE.height as u32,
            image_decoder::ColorType::Rgba8,
        )
        .unwrap();
    }
    (ui.into_cache(), messages)
}

fn click() -> [Event; 2] {
    [
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]
}

#[derive(Default)]
struct Positions {
    labels: Vec<(String, Rectangle)>,
    inputs: Vec<Rectangle>,
}
impl core::widget::Operation for Positions {
    fn traverse(&mut self, f: &mut dyn FnMut(&mut dyn core::widget::Operation)) {
        f(self);
    }
    fn text(&mut self, _: Option<&core::widget::Id>, bounds: Rectangle, text: &str) {
        self.labels.push((text.into(), bounds));
    }
    fn text_input(
        &mut self,
        _: Option<&core::widget::Id>,
        bounds: Rectangle,
        _: &mut dyn core::widget::operation::TextInput,
    ) {
        self.inputs.push(bounds);
    }
}
fn positions(element: Element<'_, Message>, renderer: &mut iced::Renderer) -> Positions {
    positions_in(element, renderer, SIZE)
}
fn positions_in(
    element: Element<'_, Message>,
    renderer: &mut iced::Renderer,
    size: Size,
) -> Positions {
    let mut ui = UserInterface::build(element, size, Cache::new(), renderer);
    let mut out = Positions::default();
    ui.operate(renderer, &mut out);
    out
}
fn label(
    element: Element<'_, Message>,
    renderer: &mut iced::Renderer,
    name: &str,
    index: usize,
) -> Point {
    let positions = positions(element, renderer);
    positions
        .labels
        .iter()
        .filter(|(text, _)| text == name)
        .nth(index)
        .unwrap_or_else(|| panic!("Missing label {name}: {:?}", positions.labels))
        .1
        .center()
}
fn apply(app: &mut App, messages: Vec<Message>) {
    assert!(!messages.is_empty(), "widget did not emit an action");
    for message in messages {
        let task = crate::update::update_inner(app, message);
        installers::tests::drive(app, task);
    }
}
fn key(
    key: iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
    text: Option<&str>,
) -> Event {
    Event::Keyboard(iced::keyboard::Event::KeyPressed {
        modified_key: key.clone(),
        key,
        physical_key: iced::keyboard::key::Physical::Unidentified(
            iced::keyboard::key::NativeCode::Unidentified,
        ),
        location: iced::keyboard::Location::Standard,
        modifiers,
        text: text.map(Into::into),
        repeat: false,
    })
}

/// Preferences open from the first-run screens too: the language, the text size
/// and the dyslexia-friendly font matter most before there is any instance.
#[test]
fn the_name_opens_preferences_from_the_welcome_screen() {
    let _look = crate::test_support::look_lock();
    let mut app = crate::test_support::nav_app(&[]);
    app.screen = Screen::Welcome;
    let mut renderer = renderer();
    let point = label(crate::view(&app), &mut renderer, "Eidos", 0);
    let (_, messages) = frame(
        crate::view(&app),
        &mut renderer,
        Cache::new(),
        &click(),
        point,
        None,
    );
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::TogglePreferences)),
        "{messages:?}"
    );
    apply(&mut app, messages);
    assert!(app.settings_open);

    let title = |locale| colony_ui::i18n::t_in(locale, "settings_title");
    let drawn = positions(crate::view(&app), &mut renderer).labels;
    assert!(
        drawn.iter().any(|(text, _)| {
            text == title(colony_ui::i18n::Locale::En) || text == title(colony_ui::i18n::Locale::Fr)
        }),
        "the page was not drawn: {drawn:?}"
    );
}

#[test]
fn installer_widgets_emit_pointer_and_keyboard_events_and_publish_exact_choice() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, archive) = installers::tests::fixture();
    installers::tests::open(&mut app, &archive);
    let mut renderer = renderer();
    let (mut cache, _) = frame(
        crate::view(&app),
        &mut renderer,
        Cache::new(),
        &[],
        Point::ORIGIN,
        Some("installer-options"),
    );
    let point = label(crate::view(&app), &mut renderer, "Two", 0);
    let (next, messages) = frame(
        crate::view(&app),
        &mut renderer,
        cache,
        &click(),
        point,
        None,
    );
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::Installer(installers::Action::Toggle(1)))),
        "{messages:?}"
    );
    cache = next;
    apply(&mut app, messages);
    let point = label(crate::view(&app), &mut renderer, "Continue", 0);
    let (next, messages) = frame(
        crate::view(&app),
        &mut renderer,
        cache,
        &click(),
        point,
        None,
    );
    cache = next;
    apply(&mut app, messages);
    let point = positions(crate::view(&app), &mut renderer).inputs[0].center();
    let (next, _) = frame(
        crate::view(&app),
        &mut renderer,
        cache,
        &click(),
        point,
        None,
    );
    let events = [
        Event::Keyboard(iced::keyboard::Event::ModifiersChanged(
            iced::keyboard::Modifiers::CTRL,
        )),
        key(
            iced::keyboard::Key::Character("a".into()),
            iced::keyboard::Modifiers::CTRL,
            None,
        ),
        Event::Keyboard(iced::keyboard::Event::ModifiersChanged(
            iced::keyboard::Modifiers::SHIFT,
        )),
        key(
            iced::keyboard::Key::Character("W".into()),
            iced::keyboard::Modifiers::SHIFT,
            Some("W"),
        ),
    ];
    let (next, messages) = frame(crate::view(&app), &mut renderer, next, &events, point, None);
    assert!(
        messages.iter().any(
            |m| matches!(m, Message::Installer(installers::Action::Name(name)) if name == "W")
        ),
        "{messages:?}"
    );
    cache = next;
    apply(&mut app, messages);
    let (next, _) = frame(
        crate::view(&app),
        &mut renderer,
        cache,
        &[],
        Point::ORIGIN,
        Some("installer-review"),
    );
    let point = label(
        crate::view(&app),
        &mut renderer,
        "Install reviewed files",
        0,
    );
    let (_, messages) = frame(
        crate::view(&app),
        &mut renderer,
        next,
        &click(),
        point,
        None,
    );
    apply(&mut app, messages);
    assert!(app.installer.is_none());
    assert_eq!(
        fs::read(
            app.created
                .as_ref()
                .unwrap()
                .mods_dir()
                .join("W/selected.txt")
        )
        .unwrap(),
        b"second"
    );
}

fn dds_fixture() -> Vec<u8> {
    let mut bytes = vec![0; 148];
    bytes[..4].copy_from_slice(b"DDS ");
    for (at, value) in [
        (4, 124u32),
        (8, 0x21007),
        (12, 256),
        (16, 256),
        (28, 2),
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
    bytes.extend_from_slice(&[40, 160, 220, 255].repeat(256 * 256));
    bytes.extend_from_slice(&[220, 100, 40, 255].repeat(128 * 128));
    bytes
}

#[test]
fn dds_nif_and_archive_controls_are_laid_out_rendered_and_clickable() {
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    let bytes = dds_fixture();
    let mut preview = file_preview::from_bytes(Path::new("synthetic.dds"), bytes, false);
    assert!(matches!(preview, Preview::Dds { .. }));
    let (cache, _) = frame(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        Cache::new(),
        &[],
        Point::ORIGIN,
        Some("dds-mip-0"),
    );
    let point = label(dialogs::preview_dialog(&preview), &mut renderer, "+", 0);
    let (_, messages) = frame(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        cache,
        &click(),
        point,
        None,
    );
    let selected = messages
        .iter()
        .find_map(|m| {
            if let Message::PreviewDdsSelection(s) = m {
                Some(*s)
            } else {
                None
            }
        })
        .expect("DDS mip button event");
    assert_eq!(selected.mip, 1);
    if let Preview::Dds {
        bytes,
        info,
        selection,
        image,
        ..
    } = &mut preview
    {
        let decoded = dds_preview::decode(bytes, selected).unwrap();
        *selection = selected;
        *info = decoded.info;
        *image = Ok(iced::widget::image::Handle::from_rgba(
            decoded.width,
            decoded.height,
            decoded.rgba,
        ));
    }
    frame(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        Cache::new(),
        &[],
        Point::ORIGIN,
        Some("dds-mip-1"),
    );

    let point = label(dialogs::preview_dialog(&preview), &mut renderer, "+", 2);
    let events = [
        Event::Keyboard(iced::keyboard::Event::ModifiersChanged(
            iced::keyboard::Modifiers::CTRL,
        )),
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
        }),
    ];
    let (_, messages) = frame(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        Cache::new(),
        &events,
        Point::new(point.x + 50.0, point.y),
        None,
    );
    assert!(messages.iter().any(|m| matches!(m, Message::PreviewDdsSelection(s) if s.channel == dds_preview::Channel::Rgb)), "DDS channel modifier-wheel event: {messages:?}");

    let mut preview = nif_preview::change_view(
        Preview::Nif {
            path: "synthetic.nif".into(),
            provenance: None,
            model: nif_preview::tests::fixture_model(),
        },
        Default::default(),
        &std::sync::atomic::AtomicBool::new(false),
    );
    let (cache, _) = frame(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        Cache::new(),
        &[],
        Point::ORIGIN,
        Some("nif-solid"),
    );
    let point = label(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        "Wireframe",
        0,
    );
    let (_, messages) = frame(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        cache,
        &click(),
        point,
        None,
    );
    let selected = messages
        .iter()
        .find_map(|m| {
            if let Message::PreviewNifView(view) = m {
                Some(*view)
            } else {
                None
            }
        })
        .expect("NIF wireframe checkbox event");
    assert!(selected.wireframe);
    preview = nif_preview::change_view(
        preview,
        selected,
        &std::sync::atomic::AtomicBool::new(false),
    );
    let (cache, _) = frame(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        Cache::new(),
        &[],
        Point::ORIGIN,
        Some("nif-wireframe"),
    );
    let orbit = label(dialogs::preview_dialog(&preview), &mut renderer, "Orbit", 0);
    let (_, messages) = frame(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        cache,
        &click(),
        Point::new(orbit.x + 190.0, orbit.y),
        None,
    );
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::PreviewNifView(view) if view.yaw != selected.yaw)),
        "{messages:?}"
    );

    let (_, messages) = frame(
        dialogs::preview_dialog(&preview),
        &mut renderer,
        Cache::new(),
        &[key(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowUp),
            iced::keyboard::Modifiers::empty(),
            None,
        )],
        Point::new(orbit.x + 190.0, orbit.y),
        None,
    );
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::PreviewNifView(view) if view.yaw > selected.yaw)),
        "NIF slider keyboard event: {messages:?}"
    );

    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("synthetic.bsa");
    let folder = b"textures\0";
    let member = b"synthetic.dds\0";
    let record = 52 + 1 + folder.len();
    let names = record + 16;
    let offset = names + member.len();
    let dds = dds_fixture();
    let mut bsa = vec![0; offset];
    bsa[..4].copy_from_slice(b"BSA\0");
    for (at, value) in [
        (4, 103u32),
        (8, 36),
        (12, 3),
        (16, 1),
        (20, 1),
        (24, folder.len() as u32),
        (28, member.len() as u32),
        (44, 1),
        (48, (52 + member.len()) as u32),
        (record + 8, dds.len() as u32),
        (record + 12, offset as u32),
    ] {
        bsa[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    bsa[52] = folder.len() as u8;
    bsa[53..53 + folder.len()].copy_from_slice(folder);
    bsa[names..offset].copy_from_slice(member);
    bsa.extend_from_slice(&dds);
    fs::write(&path, bsa).unwrap();
    let decoded_member =
        eidos_conflicts::read_archive_member(&path, "textures/synthetic.dds", 1024 * 1024).unwrap();
    assert_eq!(decoded_member, dds);
    let archive = Preview::Archive {
        source: archive_conflicts::MemberSource {
            identity: eidos_conflicts::archive_identity(&path).unwrap(),
            path,
            member: "textures/synthetic.dds".into(),
        },
        content: Box::new(file_preview::from_bytes(
            Path::new("textures/synthetic.dds"),
            decoded_member,
            false,
        )),
    };
    let (cache, _) = frame(
        dialogs::preview_dialog(&archive),
        &mut renderer,
        Cache::new(),
        &[],
        Point::ORIGIN,
        Some("archive-member-dds"),
    );
    let point = label(
        dialogs::preview_dialog(&archive),
        &mut renderer,
        "Extension",
        0,
    );
    let (cache, messages) = frame(
        dialogs::preview_dialog(&archive),
        &mut renderer,
        cache,
        &click(),
        point,
        None,
    );
    assert!(
        messages.is_empty(),
        "archive member must not dispatch a file extension: {messages:?}"
    );
    let point = label(dialogs::preview_dialog(&archive), &mut renderer, "Close", 0);
    let (_, messages) = frame(
        dialogs::preview_dialog(&archive),
        &mut renderer,
        cache,
        &click(),
        point,
        None,
    );
    assert!(messages.iter().any(|m| matches!(m, Message::ClosePreview)));
}

#[test]
fn the_mouse_turns_moves_and_zooms_a_model() {
    let _look = crate::test_support::look_lock();
    let mut model = crate::nif_preview::tests::fixture_model();
    model.image = Some(Ok(iced::widget::image::Handle::from_rgba(
        crate::nif_render::WIDTH,
        crate::nif_render::HEIGHT,
        vec![0; (crate::nif_render::WIDTH * crate::nif_render::HEIGHT * 4) as usize],
    )));
    let start = model.view;
    let preview = crate::file_preview::Preview::Nif {
        path: "model.nif".into(),
        provenance: None,
        model,
    };
    let mut renderer = renderer();
    // The dialog is centred and the frame fills its lower half.
    let on = Point::new(SIZE.width / 2.0, SIZE.height / 2.0 + 60.0);
    let to = |x: f32, y: f32| {
        Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(on.x + x, on.y + y),
        })
    };
    let press = |b| Event::Mouse(mouse::Event::ButtonPressed(b));
    let release = |b| Event::Mouse(mouse::Event::ButtonReleased(b));
    let mut views = |events: &[Event], cursor| {
        let element = container(dialogs::preview_dialog(&preview))
            .center(Length::Fill)
            .into();
        let (_, messages) = frame(element, &mut renderer, Cache::new(), events, cursor, None);
        messages
            .into_iter()
            .map(|m| match m {
                Message::PreviewNifView(view) => view,
                other => panic!("{other:?}"),
            })
            .collect::<Vec<_>>()
    };
    let left = mouse::Button::Left;

    // A plain click asks for nothing.
    assert!(views(&[press(left), release(left)], on).is_empty());
    // Dragging right and down: the near side follows, and nothing else changes.
    let turned = views(&[press(left), to(30.0, 0.0), to(60.0, 20.0)], on);
    let last = *turned.last().unwrap();
    assert_eq!(turned.len(), 2);
    assert!(last.yaw < start.yaw && last.pitch > start.pitch, "{last:?}");
    assert_eq!((last.zoom, last.pan), (start.zoom, start.pan));
    // The angle counts from the press: a direct move there gives the same view.
    assert_eq!(views(&[press(left), to(60.0, 20.0)], on), [last]);
    // It goes on outside the image and stops with the button.
    let out = views(
        &[press(left), to(900.0, 0.0), release(left), to(0.0, 0.0)],
        on,
    );
    assert_eq!(out.len(), 1);
    assert!((-std::f32::consts::PI..=std::f32::consts::PI).contains(&out[0].yaw));
    // The right button moves the model instead.
    let moved = views(&[press(mouse::Button::Right), to(50.0, 25.0)], on);
    assert_eq!((moved[0].yaw, moved[0].pitch), (start.yaw, start.pitch));
    assert!(moved[0].pan[0] > 0.0 && moved[0].pan[1] < 0.0);
    // The wheel zooms, step by step and within the slider's range.
    let wheel = |y| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y },
        })
    };
    let zoomed = views(&[wheel(1.0), wheel(1.0)], on);
    assert!(zoomed[1].zoom > zoomed[0].zoom && zoomed[0].zoom > start.zoom);
    assert_eq!(views(&[wheel(-99.0)], on)[0].zoom, 0.1);
    // Pressed or scrolled beside the image, the model stays.
    let beside = Point::new(5.0, 5.0);
    assert!(views(&[press(left), wheel(1.0), to(10.0, 0.0)], beside).is_empty());
}

#[test]
fn warmed_main_view_construction_and_layout_medians() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    let mut renderer = renderer();
    for count in [1_000, 10_000] {
        app.mods = (0..count)
            .map(|i| ModEntry {
                name: format!("Synthetic mod {i:05}"),
                enabled: i % 3 != 0,
                path: app
                    .created
                    .as_ref()
                    .unwrap()
                    .mods_dir()
                    .join(format!("mod-{i}")),
                unmanaged: false,
            })
            .collect();
        app.view_generation.set(app.view_generation.get() + 1);
        let mut cache = Cache::new();
        let mut builds = Vec::new();
        let mut layouts = Vec::new();
        for i in 0..13 {
            let start = Instant::now();
            let element = crate::view(&app);
            let constructed = Instant::now();
            let ui = UserInterface::build(element, SIZE, cache, &mut renderer);
            let laid_out = Instant::now();
            cache = ui.into_cache();
            if i >= 3 {
                builds.push(constructed.duration_since(start));
                layouts.push(laid_out.duration_since(constructed));
            }
        }
        builds.sort();
        layouts.sort();
        let profile = if cfg!(debug_assertions) {
            "debug"
        } else {
            "optimized"
        };
        println!("GUI_BENCH rows={count} samples=10 construction_us={} layout_us={} renderer=tiny-skia profile={profile} viewport=1280x800 statistic=upper-middle", builds[5].as_micros(), layouts[5].as_micros());
        let (_, messages) = frame(
            crate::view(&app),
            &mut renderer,
            cache,
            &[],
            Point::ORIGIN,
            Some(&format!("main-{count}")),
        );
        assert!(messages.is_empty());
    }
}

/// Rows aim a drag only while one is live. Without a drag, crossing rows
/// publishes nothing (each message would be a whole-window rebuild); once a
/// press arms one, entering another row aims at it, and the row already under
/// the pointer fires no false enter. Mod rows and plugin rows both.
#[test]
fn rows_aim_only_during_a_drag() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    let mods_dir = app.created.as_ref().unwrap().mods_dir();
    app.mods = ["Aim A", "Aim B", "Aim C"]
        .iter()
        .map(|name| ModEntry {
            name: name.to_string(),
            enabled: true,
            path: mods_dir.join(name),
            unmanaged: false,
        })
        .collect();
    app.view_generation.set(app.view_generation.get() + 1);
    let mut renderer = renderer();
    let moved = |at: Point| [Event::Mouse(mouse::Event::CursorMoved { position: at })];
    let aimed = |messages: &[Message]| -> Vec<usize> {
        messages
            .iter()
            .filter_map(|m| match m {
                Message::DragOverGap(i) | Message::PluginDragOverGap(i) => Some(*i),
                _ => None,
            })
            .collect()
    };

    let a = label(crate::view(&app), &mut renderer, "Aim A", 0);
    let c = label(crate::view(&app), &mut renderer, "Aim C", 0);
    let (cache, messages) = frame(
        crate::view(&app),
        &mut renderer,
        Cache::new(),
        &moved(a),
        a,
        None,
    );
    assert!(messages.is_empty(), "{messages:?}");
    let (cache, messages) = frame(crate::view(&app), &mut renderer, cache, &moved(c), c, None);
    assert!(messages.is_empty(), "no drag, no message: {messages:?}");
    let (cache, _) = frame(crate::view(&app), &mut renderer, cache, &moved(a), a, None);

    let _ = crate::update::update_inner(&mut app, Message::DragStart(0));
    assert!(app.drag_state.is_some(), "the press armed a drag");
    let (cache, messages) = frame(crate::view(&app), &mut renderer, cache, &moved(a), a, None);
    assert!(aimed(&messages).is_empty(), "no false enter: {messages:?}");
    let (_, messages) = frame(crate::view(&app), &mut renderer, cache, &moved(c), c, None);
    assert_eq!(aimed(&messages), vec![2], "{messages:?}");

    let mut list = eidos_plugins::PluginList::default();
    for name in ["AimA.esp", "AimB.esp", "AimC.esp"] {
        list.plugins
            .push(crate::test_support::plugin_row(name, "Aim A"));
    }
    app.plugins = Some(list);
    let panel = || crate::modinfo::plugins_panel(&app);
    let a = label(panel(), &mut renderer, "AimA.esp", 0);
    let c = label(panel(), &mut renderer, "AimC.esp", 0);
    let (cache, _) = frame(panel(), &mut renderer, Cache::new(), &moved(a), a, None);
    let (cache, messages) = frame(panel(), &mut renderer, cache, &moved(c), c, None);
    assert!(
        aimed(&messages).is_empty(),
        "no plugin drag, no aim: {messages:?}"
    );
    let (cache, _) = frame(panel(), &mut renderer, cache, &moved(a), a, None);

    let _ = crate::update::update_inner(&mut app, Message::PluginDragStart(0));
    assert!(app.plugin_drag.is_some(), "the press armed a plugin drag");
    // The range line has a slot of its own above the list, so the press moves
    // no row: a row sliding under a still pointer aimed the drag (#120).
    let panel = || crate::modinfo::plugins_panel(&app);
    assert_eq!(
        label(panel(), &mut renderer, "AimA.esp", 0),
        a,
        "the drag hint moved the rows"
    );
    let (cache, messages) = frame(panel(), &mut renderer, cache, &moved(a), a, None);
    assert!(aimed(&messages).is_empty(), "no false enter: {messages:?}");
    let (_, messages) = frame(panel(), &mut renderer, cache, &moved(c), c, None);
    assert_eq!(aimed(&messages), vec![2], "{messages:?}");

    // Unchecking a master raises the missing-master line in that same slot, so
    // the rows stay put and a quick second click lands on the same checkbox.
    app.plugin_drag = None;
    if let Some(list) = app.plugins.as_mut() {
        list.plugins[1].masters = vec!["AimA.esp".to_string()];
        list.plugins[0].enabled = false;
        assert!(!list.missing_masters().is_empty());
    }
    assert_eq!(
        label(
            crate::modinfo::plugins_panel(&app),
            &mut renderer,
            "AimC.esp",
            0
        ),
        c,
        "the missing-master line moved the rows"
    );
}

/// The plugin filter only skips rows. A drawn row still names its full-list
/// index, and while the gaps between drawn rows are not load-order gaps no drag
/// starts or aims. Clearing the box brings back every row and the drag.
#[test]
fn the_plugin_filter_keeps_full_list_indices_and_holds_the_drag() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    let mut list = eidos_plugins::PluginList::default();
    for name in ["Alpha.esp", "Beta.esp", "Gamma.esp"] {
        list.plugins
            .push(crate::test_support::plugin_row(name, "Alpha"));
    }
    app.plugins = Some(list);
    let mut renderer = renderer();
    let panel = |app: &App| crate::modinfo::plugins_panel(app);
    let drawn = |app: &App, renderer: &mut iced::Renderer| -> Vec<String> {
        positions(panel(app), renderer)
            .labels
            .into_iter()
            .map(|(text, _)| text)
            .filter(|text| text.ends_with(".esp"))
            .collect()
    };
    let moved = |at: Point| [Event::Mouse(mouse::Event::CursorMoved { position: at })];
    let press = [Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    ))];
    let drag_message = |m: &Message| {
        matches!(
            m,
            Message::PluginDragStart(..) | Message::PluginDragOverGap(..) | Message::PluginDragDrop
        )
    };
    assert_eq!(
        drawn(&app, &mut renderer),
        ["Alpha.esp", "Beta.esp", "Gamma.esp"]
    );

    // Typing narrows the rows, ignoring case.
    let input = positions(panel(&app), &mut renderer).inputs[0].center();
    let (cache, _) = frame(
        panel(&app),
        &mut renderer,
        Cache::new(),
        &click(),
        input,
        None,
    );
    let typed = [key(
        iced::keyboard::Key::Character("g".into()),
        iced::keyboard::Modifiers::empty(),
        Some("g"),
    )];
    let (_, messages) = frame(panel(&app), &mut renderer, cache, &typed, input, None);
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::PluginSearchChanged(q) if q == "g")),
        "{messages:?}"
    );
    apply(&mut app, messages);
    assert_eq!(drawn(&app, &mut renderer), ["Gamma.esp"]);

    // Gamma is drawn first and still selects row 2, without arming a drag.
    let gamma = label(panel(&app), &mut renderer, "Gamma.esp", 0);
    let (_, messages) = frame(
        panel(&app),
        &mut renderer,
        Cache::new(),
        &click(),
        gamma,
        Some("plugins-filtered"),
    );
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::SelectPlugin(2))),
        "{messages:?}"
    );
    assert!(!messages.iter().any(drag_message), "{messages:?}");
    apply(&mut app, messages);
    assert_eq!(app.selected_plugin, Some(2));
    assert!(app.plugin_drag.is_none(), "a filtered press armed a drag");
    let _ = crate::update::update_inner(&mut app, Message::PluginDragStart(2));
    assert!(app.plugin_drag.is_none(), "a drag started under a filter");

    // A drag armed before the box was filled aims nowhere either.
    app.plugin_search.clear();
    let _ = crate::update::update_inner(&mut app, Message::PluginDragStart(0));
    assert!(app.plugin_drag.is_some());
    app.plugin_search = "g".to_string();
    let (cache, _) = frame(
        panel(&app),
        &mut renderer,
        Cache::new(),
        &moved(input),
        input,
        None,
    );
    let (_, messages) = frame(
        panel(&app),
        &mut renderer,
        cache,
        &moved(gamma),
        gamma,
        None,
    );
    assert!(!messages.iter().any(drag_message), "{messages:?}");

    // Clearing the box restores every row and the drag.
    let _ = crate::update::update_inner(&mut app, Message::PluginSearchChanged(String::new()));
    assert!(app.plugin_drag.is_none(), "a filter change keeps no drag");
    assert_eq!(
        drawn(&app, &mut renderer),
        ["Alpha.esp", "Beta.esp", "Gamma.esp"]
    );
    let alpha = label(panel(&app), &mut renderer, "Alpha.esp", 0);
    let gamma = label(panel(&app), &mut renderer, "Gamma.esp", 0);
    let (cache, messages) = frame(
        panel(&app),
        &mut renderer,
        Cache::new(),
        &press,
        alpha,
        None,
    );
    apply(&mut app, messages);
    assert_eq!(app.selected_plugin, Some(0));
    assert!(app.plugin_drag.is_some(), "the press armed a drag again");
    let (_, messages) = frame(
        panel(&app),
        &mut renderer,
        cache,
        &moved(gamma),
        gamma,
        None,
    );
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::PluginDragOverGap(2))),
        "{messages:?}"
    );
}

/// The #120 pattern: the dirty-plugin card's one slot holds the Clean button,
/// the add-xEdit line or the cleaning status, so a label below the card never
/// moves when a clean starts or ends under the pointer.
#[test]
fn the_dirty_plugin_card_keeps_one_height_with_xedit_without_it_and_while_cleaning() {
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    let names = vec!["Dirty.esp".to_string(), "Other.esp".to_string()];
    let mut below = |slot: DirtySlot| {
        let card = DirtyCard {
            names: names.clone(),
            slot,
        };
        let col = Column::new()
            .push(dirty_plugins_card(&card))
            .push(text("below the card"));
        label(col.into(), &mut renderer, "below the card", 0).y
    };
    let with_xedit = below(DirtySlot::Clean(2));
    assert_eq!(
        below(DirtySlot::AddXedit),
        with_xedit,
        "the add-xEdit line changed the card height"
    );
    let long = "A plugin name long enough to wrap onto a second line if the slot let it grow.esp"
        .to_string();
    assert_eq!(
        below(DirtySlot::Cleaning {
            plugin: long,
            left: 1
        }),
        with_xedit,
        "the cleaning status changed the card height"
    );
    // The slot is one tool_btn tall: the button is neither clipped nor padded out.
    let button = label(
        Column::new()
            .push(crate::widgets::tool_btn(
                "Clean all 2",
                Message::CleanPlugins(names.clone()),
            ))
            .push(text("below the button"))
            .into(),
        &mut renderer,
        "below the button",
        0,
    )
    .y - label(
        Column::new().push(text("below the button")).into(),
        &mut renderer,
        "below the button",
        0,
    )
    .y;
    assert!(
        (button - crate::theme::scaled(DIRTY_SLOT_H)).abs() < 1.0,
        "tool_btn is {button} px, the slot {} px",
        crate::theme::scaled(DIRTY_SLOT_H)
    );
}

/// The Game files card's detail and slot are one line each, so nothing below
/// it moves when a switch, a freeze or a long install path changes what it says.
#[test]
fn the_game_files_card_keeps_one_height_in_every_state() {
    use crate::modinfo::tests::{copy_facts, long_path_facts, store_facts};
    use eidos::stock_game::GameFilesFacts;
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    let mut below = |f: &GameFilesFacts| {
        let col = Column::new()
            .push(game_files_card_view(&game_files_card(
                f,
                "Skyrim Special Edition",
            )))
            .push(text("below the card"));
        label(col.into(), &mut renderer, "below the card", 0).y
    };
    let one = below(&store_facts());
    for f in [
        copy_facts(),
        GameFilesFacts {
            frozen: Some("Stock Game".into()),
            ..store_facts()
        },
        GameFilesFacts {
            supported: false,
            ..store_facts()
        },
        long_path_facts(),
    ] {
        assert_eq!(below(&f), one, "the Game files card changed height");
    }
}

#[test]
fn the_display_card_keeps_one_height_set_unset_and_with_display_tweaks() {
    use eidos::check::display::{Display, DisplayFacts, WindowMode};
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    let mut below = |current, screen, tweaks, ini| {
        let form = next_form(
            None,
            DisplayFacts {
                ini,
                current,
                screen,
                tweaks,
            },
        );
        let col = Column::new()
            .push(display_card(&form))
            .push(text("below the card"));
        label(col.into(), &mut renderer, "below the card", 0).y
    };
    let unset = below(None, None, false, "SkyrimPrefs.ini");
    let set = Some(Display {
        width: 3840,
        height: 2160,
        mode: WindowMode::Borderless,
    });
    assert_eq!(
        below(set, Some((3840, 2160)), false, "Fallout4Prefs.ini"),
        unset,
        "a set size changed the height"
    );
    assert_eq!(
        below(None, Some((1280, 800)), true, "EnderalPrefs.ini"),
        unset,
        "the Display Tweaks line changed the height"
    );
}

/// The flags under a selected Executables entry stay on one line each at the
/// dialog's 720 px cap, and an entry that starts the game offers no Desktop
/// shortcut: from the desktop it would only hand the game to its store.
#[test]
fn executables_flags_fit_on_their_lines() {
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    let (app, root) = crate::test_support::list_app(&[]);
    let mut state = crate::state::open_executables_dialog(&app).unwrap();
    let tool = |title: &str, exe: &str| eidos_instance::Tool {
        title: title.into(),
        exe: exe.into(),
        ..Default::default()
    };
    state.merged = vec![
        tool("SSEEdit", "/t/SSEEdit.exe"),
        tool("SKSE", "skse64_loader.exe"),
    ];
    state.user_len = 2;
    let mut labels = |selected: usize| {
        state.selected = Some(selected);
        state.load_buffers();
        let dialog =
            iced::widget::container(dialogs::executables_dialog(&app, &state)).center(Length::Fill);
        positions(dialog.into(), &mut renderer).labels
    };
    let tool_labels = labels(0);
    let height = |name: &str| {
        tool_labels
            .iter()
            .find(|(text, _)| text == name)
            .unwrap_or_else(|| panic!("Missing label {name}: {tool_labels:?}"))
            .1
            .height
    };
    let one_line = height(t("exe_pin"));
    for name in [
        t("exe_hide_from_picker"),
        t("exe_desktop_shortcut"),
        t("exe_check_before_play"),
    ] {
        assert!(
            height(name) < one_line * 1.5,
            "{name} wraps: {tool_labels:?}"
        );
    }
    let game_labels = labels(1);
    assert!(game_labels.iter().any(|(text, _)| text == t("exe_pin")));
    assert!(
        !game_labels
            .iter()
            .any(|(text, _)| text == t("exe_desktop_shortcut")),
        "{game_labels:?}"
    );
    let _ = fs::remove_dir_all(root);
}

/// The Last update section closes the General tab: every row the tab had keeps
/// its place when a report exists.
#[test]
fn the_last_update_section_closes_the_general_tab() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    let folder = app.created.as_ref().unwrap().mods_dir().join("Sky UI");
    fs::create_dir_all(&folder).unwrap();
    app.mods = vec![ModEntry {
        name: "Sky UI".into(),
        enabled: true,
        path: folder,
        unmanaged: false,
    }];
    app.info_mod = Some(0);
    app.info_tab = InfoTab::General;
    let mut renderer = renderer();
    let before = positions(crate::modinfo::mod_info_dialog(&app, 0), &mut renderer).labels;
    app.info_update = Some((
        eidos_instance::UpdateReport {
            added: vec!["a.esp".into(), "b.dds".into()],
            ..Default::default()
        },
        Default::default(),
    ));
    let after = positions(crate::modinfo::mod_info_dialog(&app, 0), &mut renderer).labels;
    for (text, bounds) in &before {
        assert!(
            after.iter().any(|(t, b)| t == text && b.y == bounds.y),
            "{text} moved"
        );
    }
    let added = tf("info_update_files_added", &[("n", &2)]);
    assert!(after.iter().any(|(t, _)| *t == added), "{after:?}");
}

/// The fixture's only mod: `Sky UI`, Nexus mod 3863 on the fixture's game.
/// Returns its `meta.ini`.
fn sky_ui_mod(app: &mut App) -> PathBuf {
    let folder = app.created.as_ref().unwrap().mods_dir().join("Sky UI");
    fs::create_dir_all(&folder).unwrap();
    let meta = folder.join("meta.ini");
    fs::write(
        &meta,
        "[General]\nmodid=3863\nversion=5.1\n[installedFiles]\n1\\modid=3863\n1\\fileid=101\nsize=1\n",
    )
    .unwrap();
    app.mods = vec![ModEntry {
        name: "Sky UI".into(),
        enabled: true,
        path: folder,
        unmanaged: false,
    }];
    meta
}

/// The Nexus files tab of the 660 px mod info card: every file keeps its Open
/// button, the successor its Update button, each whole on one line and inside
/// the card. Fixed columns used to take 560 px before the buttons, which iced
/// then squeezed or cut off.
#[test]
fn nexus_file_buttons_fit_inside_the_mod_info_card() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    sky_ui_mod(&mut app);
    let file = |file_id, category_id, name: &str, version: &str| eidos_nexus::NexusFile {
        file_id,
        name: name.into(),
        file_name: format!("{name}.7z"),
        version: version.into(),
        category_id,
        size_in_bytes: 123_456_789,
        uploaded_timestamp: 1_760_000_000 + file_id,
    };
    let name = "SkyUI main file with a long descriptive name";
    app.nexus_files.insert(
        ("oblivion".into(), 3863),
        Ok(eidos_nexus::ModFiles {
            files: vec![file(101, 4, name, "5.1"), file(102, 1, name, "5.2")],
            updates: vec![(101, 102)],
        }),
    );
    app.info_mod = Some(0);
    app.info_tab = InfoTab::NexusFiles;
    let mut renderer = renderer();
    frame(
        crate::view(&app),
        &mut renderer,
        Cache::new(),
        &[],
        Point::ORIGIN,
        Some("nexus-files-tab"),
    );
    // The card alone, laid out from the left edge: 660 px wide, 16 px padding.
    let labels = positions(crate::modinfo::mod_info_dialog(&app, 0), &mut renderer).labels;
    let line = labels
        .iter()
        .find(|(s, _)| s == t("nexus_file_installed"))
        .map(|(_, b)| b.height)
        .unwrap();
    let buttons: Vec<Rectangle> = labels
        .iter()
        .filter(|(s, _)| s == t("nexus_file_open") || s == t("nexus_file_update"))
        .map(|(_, b)| *b)
        .collect();
    assert_eq!(buttons.len(), 3, "two Open and one Update: {labels:?}");
    for b in buttons {
        assert!(b.x + b.width <= 660.0 - 16.0, "past the card: {b:?}");
        assert!(b.height < line * 1.5, "wrapped: {b:?}");
    }
}

/// The Track and Refresh slots keep their place whether the mod is endorsed
/// or tracked, in English and French, and every label fits its slot.
#[test]
fn the_nexus_page_buttons_keep_their_places_in_english_and_french() {
    use colony_ui::i18n::Locale;
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    let meta = sky_ui_mod(&mut app);
    let key = crate::modinfo::nexus_files_target(&app, 0).unwrap();
    app.nexus_pages.insert(
        key,
        Ok(eidos_nexus::ModPage {
            description: "Text".into(),
            ..Default::default()
        }),
    );
    app.info_mod = Some(0);
    app.info_tab = InfoTab::NexusPage;
    let mut renderer = renderer();
    for locale in [Locale::En, Locale::Fr] {
        // A slot clips its label, so the label drawn there never reports more
        // than the slot: measure it alone and add the button's 6 px padding.
        for (keys, width) in [
            (
                &["nexus_page_endorse", "nexus_page_abstain"][..],
                PAGE_ENDORSE_W,
            ),
            (&["nexus_page_track", "nexus_page_untrack"], PAGE_TRACK_W),
            (&["nexus_page_refresh"], PAGE_REFRESH_W),
        ] {
            for key in keys {
                let alone = positions(
                    crate::theme::text(crate::i18n::t_in(locale, key))
                        .size(colony_ui::sz(12))
                        .into(),
                    &mut renderer,
                )
                .labels[0]
                    .1
                    .width;
                assert!(
                    alone + 12.0 <= crate::theme::scaled(width),
                    "{locale:?} {key}: {alone} px"
                );
            }
        }
        let mut slots = Vec::new();
        for flags in ["endorsed=0\ntracked=0\n", "endorsed=1\ntracked=1\n"] {
            fs::write(&meta, format!("[General]\nmodid=3863\n{flags}")).unwrap();
            let labels = crate::i18n::with_locale(locale, || {
                positions(crate::modinfo::mod_info_dialog(&app, 0), &mut renderer).labels
            });
            let at = |key: &str| {
                let s = crate::i18n::t_in(locale, key);
                labels.iter().find(|(t, _)| t == s).map(|(_, b)| *b)
            };
            let track = at("nexus_page_track")
                .or_else(|| at("nexus_page_untrack"))
                .unwrap();
            let refresh = at("nexus_page_refresh").unwrap();
            slots.push((track.x, refresh.x));
        }
        assert_eq!(
            slots[0], slots[1],
            "{locale:?}: a flag change moved a button"
        );
    }
}

/// Seven tabs, Nexus page last, fit the 660 px card in English and French,
/// each at the width of its label drawn alone.
#[test]
fn every_mod_info_tab_fits_the_card_in_english_and_french() {
    use colony_ui::i18n::Locale;
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    sky_ui_mod(&mut app);
    app.info_mod = Some(0);
    let mut renderer = renderer();
    for locale in [Locale::En, Locale::Fr] {
        let labels = crate::i18n::with_locale(locale, || {
            positions(crate::modinfo::mod_info_dialog(&app, 0), &mut renderer).labels
        });
        for key in [
            "info_tab_general",
            "info_tab_conflicts",
            "info_tab_filetree",
            "info_tab_ini_tweaks",
            "info_tab_notes",
            "info_tab_nexus_files",
            "info_tab_nexus_page",
        ] {
            let s = crate::i18n::t_in(locale, key);
            let tab = labels
                .iter()
                .find(|(t, _)| t == s)
                .unwrap_or_else(|| panic!("{locale:?}: no {key} tab in {labels:?}"))
                .1;
            // The row squeezes a tab that does not fit, and its label wraps
            // or is cut inside the card: it is then narrower than alone.
            let alone = positions(
                crate::theme::text(s).size(colony_ui::sz(12)).into(),
                &mut renderer,
            )
            .labels[0]
                .1
                .width;
            assert!(
                (tab.width - alone).abs() < 0.5 && tab.x + tab.width <= 660.0 - 16.0,
                "{locale:?} {key}: {tab:?}, {alone} px alone"
            );
        }
    }
}

#[test]
fn a_withheld_nexus_page_shows_the_reason_only() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    sky_ui_mod(&mut app);
    let key = crate::modinfo::nexus_files_target(&app, 0).unwrap();
    app.nexus_pages.insert(
        key,
        Ok(eidos_nexus::ModPage {
            hidden: Some(eidos_nexus::HiddenReason::AdultDenied),
            ..Default::default()
        }),
    );
    app.info_mod = Some(0);
    app.info_tab = InfoTab::NexusPage;
    let labels = positions(crate::modinfo::mod_info_dialog(&app, 0), &mut renderer()).labels;
    assert!(labels
        .iter()
        .any(|(s, _)| s == eidos_nexus::HiddenReason::AdultDenied.message()));
    assert!(!labels.iter().any(|(s, _)| s == t("nexus_page_description")));
}

/// Collection notices arrive seconds after Check for updates, maybe while the
/// pointer is on a row. They go under the list, so no row moves when they do.
#[test]
fn collection_notices_never_move_the_mod_rows() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    let mods_dir = app.created.as_ref().unwrap().mods_dir();
    app.mods = ["Alpha", "Beta"]
        .into_iter()
        .map(|name| ModEntry {
            name: name.into(),
            enabled: true,
            path: mods_dir.join(name),
            unmanaged: false,
        })
        .collect();
    let mut renderer = renderer();
    let before = label(crate::view(&app), &mut renderer, "Beta", 0);
    let notice = CollectionNotice {
        slug: "abc".into(),
        domain: "oblivion".into(),
        name: "Some list".into(),
        have: 1,
        latest: 2,
        diff: None,
    };
    app.collection_notices = vec![notice.clone(), notice];
    frame(
        crate::view(&app),
        &mut renderer,
        Cache::new(),
        &[],
        Point::ORIGIN,
        Some("collection-notices"),
    );
    assert_eq!(label(crate::view(&app), &mut renderer, "Beta", 0), before);
    let drawn = positions(crate::view(&app), &mut renderer).labels;
    assert!(
        drawn.iter().any(|(s, _)| s.contains("Some list")),
        "the notice is drawn: {drawn:?}"
    );
}

/// The nxm status line is empty until the first read answers and changes after
/// every Register, so the button must not move with it.
#[test]
fn the_nxm_register_button_stays_put_when_the_status_line_changes() {
    let _look = crate::test_support::look_lock();
    let mut app = crate::test_support::nav_app(&[]);
    app.settings_open = true;
    app.settings_tab = SettingsTab::Nexus;
    app.settings_expanded.insert("downloads".into());
    let mut renderer = renderer();
    let register = t("settings_nxm_register");
    let before = label(crate::view(&app), &mut renderer, register, 0);
    app.nxm_handler = Some(eidos::nxm_handler::NxmHandler::Eidos {
        exec: "/home/someone/Applications/eidos-portable/bin/eidos-gui".into(),
    });
    assert_eq!(label(crate::view(&app), &mut renderer, register, 0), before);
}

/// The disable confirmation answers a click or Space on a row. It floats over
/// the list, so no row moves under the pointer, and a second click at the same
/// spot cancels it instead of toggling the row that slid there (#120).
#[test]
fn the_disable_confirmation_never_moves_the_mod_rows() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    let mods_dir = app.created.as_ref().unwrap().mods_dir();
    app.mods = ["Alpha", "Beta"]
        .into_iter()
        .map(|name| ModEntry {
            name: name.into(),
            enabled: true,
            path: mods_dir.join(name),
            unmanaged: false,
        })
        .collect();
    let mut renderer = renderer();
    let before = label(crate::view(&app), &mut renderer, "Beta", 0);
    app.disable_confirm = Some(DisableConfirm {
        targets: vec![0],
        plugins: (1..=9)
            .map(|n| format!("A long plugin name {n}.esp"))
            .collect(),
        dependents: Vec::new(),
    });
    assert_eq!(label(crate::view(&app), &mut renderer, "Beta", 0), before);
    let drawn = positions(crate::view(&app), &mut renderer).labels;
    assert!(
        drawn.iter().any(|(s, _)| s == t("disable_anyway")),
        "the confirmation is drawn: {drawn:?}"
    );
    let (_, messages) = frame(
        crate::view(&app),
        &mut renderer,
        Cache::new(),
        &click(),
        before,
        Some("disable-confirm"),
    );
    assert!(
        messages.iter().any(|m| matches!(m, Message::CancelDisable))
            && !messages.iter().any(|m| matches!(m, Message::ToggleMod(_))),
        "{messages:?}"
    );
}

/// The match toggle sits in its own full-width row above the criteria, so
/// switching it changes only its own text.
#[test]
fn the_match_toggle_never_moves_the_filter_rows() {
    let _look = crate::test_support::look_lock();
    let mut app = crate::test_support::nav_app(&["A"]);
    let mut renderer = renderer();
    let before = label(
        crate::view::filter_pane(&app),
        &mut renderer,
        t("filter_active"),
        0,
    );
    let plugins = label(
        crate::view::filter_pane(&app),
        &mut renderer,
        t("filter_plugins"),
        0,
    );
    app.filters.match_any = true;
    assert_eq!(
        label(
            crate::view::filter_pane(&app),
            &mut renderer,
            t("filter_active"),
            0
        ),
        before
    );
    assert_eq!(
        label(
            crate::view::filter_pane(&app),
            &mut renderer,
            t("filter_plugins"),
            0
        ),
        plugins
    );
}

#[test]
fn a_plugin_ini_marker_never_moves_the_plugin_rows() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    // The fixture is an Oblivion instance, an engine without the column.
    app.games[0].def = eidos_games::GameDef::for_id("skyrimse").unwrap();
    let mut list = eidos_plugins::PluginList::default();
    for name in ["Alpha.esp", "Beta.esp"] {
        list.plugins
            .push(crate::test_support::plugin_row(name, "Alpha"));
    }
    app.plugins = Some(list);
    let mut renderer = renderer();
    let panel = |app: &App| crate::modinfo::plugins_panel(app);
    let inis = |app: &App, r: &mut iced::Renderer| {
        positions(panel(app), r)
            .labels
            .iter()
            .filter(|(s, _)| s == "INI")
            .count()
    };
    let beta = label(panel(&app), &mut renderer, "Beta.esp", 0);
    let loot = label(panel(&app), &mut renderer, "LOOT", 0);
    assert_eq!(inis(&app, &mut renderer), 1, "the column header only");
    app.plugins.as_mut().unwrap().plugins[0].ini = Some(PathBuf::from("/m/Alpha/Alpha.ini"));
    assert_eq!(label(panel(&app), &mut renderer, "Beta.esp", 0), beta);
    assert_eq!(label(panel(&app), &mut renderer, "LOOT", 0), loot);
    assert_eq!(
        inis(&app, &mut renderer),
        2,
        "the header and Alpha's marker"
    );
}

#[test]
fn exe_actions_keep_the_data_columns_aligned() {
    let _look = crate::test_support::look_lock();
    let (app, _root) =
        crate::test_support::data_app(&[("notes.txt", "12345"), ("Tool.exe", "MZ345")], &[]);
    let mut renderer = renderer();
    let drawn = positions(crate::modinfo::data_panel(&app), &mut renderer).labels;
    assert!(drawn.iter().any(|(s, _)| s == t("data_add_tool")));
    let sizes: Vec<_> = drawn
        .iter()
        .filter(|(s, _)| *s == crate::modinfo::format_size(5))
        .map(|(_, r)| r.center().x)
        .collect();
    assert_eq!(sizes.len(), 2);
    assert_eq!(
        sizes[0], sizes[1],
        "the Size column does not move on an exe row"
    );
}

/// French has the longest action labels. A mod-owned exe row holds Reveal, Add
/// tool, Run and Hide, a mod's file Reveal, View and Hide, a game file Reveal and
/// View. Checked at every text size that rounds differently: the default, the
/// smallest (Small x Small), Small, where `sz(10)` rounds 8.5 up to 9, and the
/// largest (Large x XLarge).
#[test]
fn french_data_actions_fit_their_cell_on_one_line() {
    use colony_ui::i18n::Locale;
    use colony_ui::typography::{FontSize, TextSize};
    let _look = crate::test_support::look_lock();
    let (app, _root) =
        crate::test_support::data_app(&[("notes.txt", "12345"), ("Tool.exe", "MZ345")], &[]);
    let mut renderer = renderer();
    let fr = |key| crate::i18n::t_in(Locale::Fr, key);
    for (font, text) in [
        (FontSize::Default, TextSize::Default),
        (FontSize::Small, TextSize::Small),
        (FontSize::Small, TextSize::Default),
        (FontSize::Large, TextSize::XLarge),
    ] {
        let mut look = crate::preferences::UiPreferences::default();
        look.standard.font_size = font;
        look.standard.text_size_a11y = text;
        look.standard.apply();
        let panel = crate::i18n::with_locale(Locale::Fr, || crate::modinfo::data_panel(&app));
        let drawn = positions(panel, &mut renderer).labels;
        // The header's empty label after Modified spans the action column.
        // Modified gives way in a narrow pane; Size is then the one before it.
        let at = drawn
            .iter()
            .position(|(s, _)| s == fr("col_modified"))
            .or_else(|| drawn.iter().position(|(s, _)| s == fr("col_size")))
            .unwrap_or_else(|| panic!("no header: {drawn:?}"));
        let cell = drawn[at + 1].1;
        let line = drawn
            .iter()
            .find(|(s, _)| s == "notes.txt")
            .map(|(_, r)| r.height)
            .unwrap();
        for (key, rows) in [
            ("preview_reveal", 3),
            ("data_add_tool", 1),
            ("data_run_exe", 1),
            ("info_view", 2),
            ("info_hide", 2),
        ] {
            let found: Vec<_> = drawn.iter().filter(|(s, _)| s == fr(key)).collect();
            assert_eq!(found.len(), rows, "{font:?} x {text:?} {key}: {drawn:?}");
            // A label the cell cannot hold is clipped, not pushed out: compare it
            // with the same text drawn on its own.
            let alone = positions(
                crate::theme::text(fr(key)).size(colony_ui::sz(10)).into(),
                &mut renderer,
            )
            .labels[0]
                .1
                .width;
            for (s, r) in found {
                assert!(
                    (r.width - alone).abs() < 0.5
                        && r.x >= cell.x
                        && r.x + r.width <= cell.x + cell.width,
                    "{font:?} x {text:?}: {s} leaves the cell {cell:?}: {r:?}"
                );
                assert!(r.height <= line, "{font:?} x {text:?}: {s} wraps: {r:?}");
            }
        }
    }
}

#[test]
fn an_ini_restore_point_never_moves_the_other_columns() {
    let _look = crate::test_support::look_lock();
    let mut state = BackupsDialogState {
        mods: Vec::new(),
        order: Vec::new(),
        inis: Some((&["Skyrim.ini"], Vec::new())),
    };
    let mut renderer = renderer();
    let heading = label(
        crate::dialogs::backups_dialog(&state),
        &mut renderer,
        t("backups_load_order"),
        0,
    );
    state.inis.as_mut().unwrap().1.push(eidos_instance::Backup {
        stamp: 1_787_580_000,
        files: Vec::new(),
    });
    assert_eq!(
        label(
            crate::dialogs::backups_dialog(&state),
            &mut renderer,
            t("backups_load_order"),
            0
        ),
        heading
    );
}

#[test]
fn the_hidden_saves_notice_never_moves_the_save_rows() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    app.saves = vec![eidos_instance::SaveEntry {
        filename: "Save1.ess".into(),
        path: PathBuf::from("/p/Save1.ess"),
        size: 10,
        mtime: std::time::UNIX_EPOCH,
    }];
    let mut renderer = renderer();
    let row = label(
        crate::modinfo::saves_panel(&app),
        &mut renderer,
        "Save1.ess",
        0,
    );
    app.hidden_saves = vec!["Deck.ess".into()];
    assert_eq!(
        label(
            crate::modinfo::saves_panel(&app),
            &mut renderer,
            "Save1.ess",
            0
        ),
        row
    );
    assert!(positions(crate::modinfo::saves_panel(&app), &mut renderer)
        .labels
        .iter()
        .any(|(s, _)| s == t("saves_import")));
    // A list narrower than the one-line notice (the 0.6 split with a save
    // selected) still leaves the Import button its own width.
    let narrow = container(crate::modinfo::saves_panel(&app)).width(Length::Fixed(400.0));
    let labels = positions(narrow.into(), &mut renderer).labels;
    let (_, import) = labels
        .iter()
        .find(|(s, _)| s == t("saves_import"))
        .unwrap_or_else(|| panic!("Missing Import: {labels:?}"));
    assert!(
        import.width > 0.0 && import.x + import.width <= 400.0,
        "Import squeezed out: {labels:?}"
    );
    assert!(
        labels
            .iter()
            .any(|(s, r)| s.ends_with("saves") && r.width > 0.0),
        "saves folder squeezed out: {labels:?}"
    );
}

/// The release link arrives from a worker after the window is up. It sits after
/// Help, where nothing follows it, so no menu item or mod row moves.
#[test]
fn the_eidos_release_link_never_moves_the_menu_or_the_mod_rows() {
    let _look = crate::test_support::look_lock();
    let (_dir, mut app, _archive) = installers::tests::fixture();
    let mods_dir = app.created.as_ref().unwrap().mods_dir();
    app.mods = ["Alpha", "Beta"]
        .into_iter()
        .map(|name| ModEntry {
            name: name.into(),
            enabled: true,
            path: mods_dir.join(name),
            unmanaged: false,
        })
        .collect();
    let mut renderer = renderer();
    let help = label(crate::view(&app), &mut renderer, t("menu_help"), 0);
    let beta = label(crate::view(&app), &mut renderer, "Beta", 0);
    app.eidos_release = Some("99.0.0".into());
    let link = tf("menu_eidos_release", &[("version", &"99.0.0")]);
    assert_eq!(
        label(crate::view(&app), &mut renderer, t("menu_help"), 0),
        help
    );
    assert_eq!(label(crate::view(&app), &mut renderer, "Beta", 0), beta);
    let at = label(crate::view(&app), &mut renderer, &link, 0);
    assert!(
        at.x > help.x && (at.y - help.y).abs() < 1.0,
        "the link sits after Help on the menu bar"
    );
    let (_, messages) = frame(
        crate::view(&app),
        &mut renderer,
        Cache::new(),
        &click(),
        at,
        Some("eidos-release"),
    );
    let want = eidos_nexus::release::notes_url("99.0.0");
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::OpenUrl(u) if *u == want)),
        "{messages:?}"
    );

    // Largest text (Large x XLarge, 1.68) in an 800 px window: the link no
    // longer fits after Help. It is cut at the edge; the bar keeps one line.
    let mut big = crate::preferences::UiPreferences::default();
    big.standard.font_size = colony_ui::typography::FontSize::Large;
    big.standard.text_size_a11y = colony_ui::typography::TextSize::XLarge;
    big.standard.apply();
    let narrow = Size::new(800.0, 800.0);
    let at = |app: &App, renderer: &mut iced::Renderer, name: &str| {
        positions_in(crate::view(app), renderer, narrow)
            .labels
            .into_iter()
            .find(|(s, _)| s == name)
            .unwrap_or_else(|| panic!("Missing label {name}"))
            .1
    };
    app.eidos_release = None;
    let help = at(&app, &mut renderer, t("menu_help"));
    let beta = at(&app, &mut renderer, "Beta");
    app.eidos_release = Some("99.0.0".into());
    assert_eq!(at(&app, &mut renderer, t("menu_help")), help);
    assert_eq!(at(&app, &mut renderer, "Beta"), beta);
    let link = at(&app, &mut renderer, &link);
    assert!(
        link.x + link.width >= narrow.width - 20.0 && link.height <= help.height + 1.0,
        "the link runs to the window edge on one line: {link:?}, Help {help:?}"
    );
}

/// The profile menu's Desktop shortcut row is drawn whether or not a Run list
/// entry starts the game, so Delete below it never moves.
#[test]
fn the_profile_menu_keeps_the_shortcut_row_in_place() {
    let _look = crate::test_support::look_lock();
    let (mut app, root) = crate::test_support::list_app(&[]);
    app.tools = vec![eidos_instance::Tool {
        title: "Skyrim Special Edition".into(),
        exe: "SkyrimSE.exe".into(),
        ..Default::default()
    }];
    let mut renderer = renderer();
    let menu = |app: &App| crate::modinfo::profile_menu_card(app, "Default");
    let row = label(menu(&app), &mut renderer, t("exe_desktop_shortcut"), 0);
    let delete = label(menu(&app), &mut renderer, t("common_delete"), 0);
    app.tools.clear(); // no game entry: the row stays, the click explains
    assert_eq!(
        label(menu(&app), &mut renderer, t("exe_desktop_shortcut"), 0),
        row
    );
    assert_eq!(
        label(menu(&app), &mut renderer, t("common_delete"), 0),
        delete
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_prefix_rows_keep_their_place_without_a_prefix() {
    let _look = crate::test_support::look_lock();
    let (mut with, root_with) = crate::test_support::list_app(&[]);
    let (without, root_without) = crate::test_support::list_app(&[]);
    let windows = root_with.join("compat/pfx/drive_c/windows");
    fs::create_dir_all(windows.join("system32")).unwrap();
    for f in [
        "system32/winecfg.exe",
        "system32/uninstaller.exe",
        "regedit.exe",
        "explorer.exe",
    ] {
        fs::write(windows.join(f), b"").unwrap();
    }
    with.games[0].compatdata = Some(root_with.join("compat"));
    let mut renderer = renderer();
    for key in [
        "menu_prefix_drive_c",
        "menu_prefix_winecfg",
        "menu_prefix_regedit",
        "menu_prefix_explorer",
        "menu_prefix_uninstaller",
        "menu_logs_folder",
    ] {
        let a = label(crate::view::file_menu_card(&with), &mut renderer, t(key), 0);
        let b = label(
            crate::view::file_menu_card(&without),
            &mut renderer,
            t(key),
            0,
        );
        assert!((a.y - b.y).abs() < 0.5, "{key} moved: {a:?} against {b:?}");
    }
    let _ = fs::remove_dir_all(root_with);
    let _ = fs::remove_dir_all(root_without);
}

/// The Browse list area and its footer keep one height whatever they hold,
/// so the explainer under them never moves while results load or fail.
#[test]
fn the_browse_results_keep_one_height_while_loading_failing_and_listing() {
    use eidos_nexus::collections::CollectionSearch;
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    let mut state = CollectionState {
        pane: CollectionPane::Browse,
        ..Default::default()
    };
    let mut y = |s: &CollectionState| {
        label(
            collection_dialog(s, false),
            &mut renderer,
            t("collection_explainer"),
            0,
        )
        .y
    };
    state.browse.loading = true;
    let loading = y(&state);
    state.browse.loading = false;
    state.browse.result = Some(Err("Nexus answered 500".into()));
    assert_eq!(y(&state), loading, "error");
    state.browse.result = Some(Ok(CollectionSearch::default()));
    assert_eq!(y(&state), loading, "empty");
    let tiles = (0..20)
        .map(|i| crate::test_support::browse_tile(&format!("s{i:05}")))
        .collect();
    state.browse.result = Some(Ok(CollectionSearch {
        tiles,
        total: 4933,
        hidden: 3,
    }));
    assert_eq!(y(&state), loading, "twenty tiles and a hidden count");
}

/// The Browse footer with a hidden count fits its two-line slot at every text
/// size, in English and French. The slot clips, so the text is measured alone
/// at the card's inner width: 720 px less 18 px padding on each side.
#[test]
fn the_browse_footer_and_its_hidden_count_fit_two_lines_at_every_text_size() {
    use colony_ui::i18n::Locale;
    use colony_ui::typography::{FontSize, TextSize};
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    for (font, size) in [
        (FontSize::Default, TextSize::Default),
        (FontSize::Small, TextSize::Small),
        (FontSize::Small, TextSize::Default),
        (FontSize::Large, TextSize::XLarge),
    ] {
        let mut look = crate::preferences::UiPreferences::default();
        look.standard.font_size = font;
        look.standard.text_size_a11y = size;
        look.standard.apply();
        for locale in [Locale::En, Locale::Fr] {
            let footer = crate::i18n::with_locale(locale, || {
                tf(
                    "collection_browse_footer",
                    &[("shown", &20), ("total", &99999)],
                ) + &tf("collection_browse_hidden", &[("n", &999)])
            });
            let drawn = positions_in(
                iced::widget::container(crate::theme::text(footer).size(colony_ui::sz(10)))
                    .width(iced::Length::Fill)
                    .into(),
                &mut renderer,
                Size::new(720.0 - 2.0 * 18.0, 800.0),
            )
            .labels[0]
                .1;
            assert!(
                drawn.height <= crate::theme::scaled(BROWSE_FOOT_H),
                "{font:?} x {size:?} {locale:?}: {drawn:?}"
            );
        }
    }
}

/// A Browse error is drawn in the words the handler gave it, so a missing
/// account never reads as an answer Nexus failed to send.
#[test]
fn a_browse_guard_is_drawn_in_its_own_words() {
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    let mut state = CollectionState {
        pane: CollectionPane::Browse,
        ..Default::default()
    };
    let guard = t("status_connect_nexus_first_short");
    state.browse.result = Some(Err(guard.into()));
    let _ = label(collection_dialog(&state, false), &mut renderer, guard, 0);
}

/// Browse and Link differ in height by hundreds of pixels, and a revision adds
/// more. The overlay hangs the card from a fixed top, so the pane buttons stay
/// under the pointer when either is pressed and when a revision arrives.
#[test]
fn the_collection_pane_buttons_stay_put_across_panes_and_a_loaded_revision() {
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    let mut y = |s: &CollectionState| {
        label(
            collection_overlay(s, false),
            &mut renderer,
            t("collection_pane_link"),
            0,
        )
        .y
    };
    let browse = y(&CollectionState {
        pane: CollectionPane::Browse,
        ..Default::default()
    });
    let mut link = CollectionState::default();
    assert_eq!(y(&link), browse, "empty Link pane");
    link.revision = Some(crate::test_support::captured_revision());
    assert_eq!(y(&link), browse, "Link pane with a revision");
}

/// The note under the INI editor sits in one slot, so the Save row stays put
/// on the Prefs tab, on the launch-env tab, on a fresh profile's main INI
/// (`ini_missing_main`, the longest note) and on an unreadable file, in English
/// and in French, at every text size, in the interface font and in the
/// dyslexia font (OpenDyslexic, wider). The slot also holds each note whole.
#[test]
fn the_ini_editor_keeps_its_save_row_in_place_on_the_launch_env_tab() {
    use colony_ui::i18n::Locale;
    use colony_ui::typography::{FontSize, TextSize};
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    // The window loads the Colony fonts at start; a test has only the system's.
    // BYTES[3] is OpenDyslexic (colony_ui::fonts::BYTES lists the order).
    iced::advanced::graphics::text::font_system()
        .write()
        .unwrap()
        .load_font(std::borrow::Cow::Borrowed(colony_ui::fonts::BYTES[3]));
    let mut width = |dyslexia| {
        colony_ui::set_dyslexia_font(dyslexia);
        let w = positions(text("Variables and wrappers").into(), &mut renderer).labels[0]
            .1
            .width;
        colony_ui::set_dyslexia_font(false);
        w
    };
    assert_ne!(width(true), width(false), "OpenDyslexic did not load");
    let app = crate::test_support::app_for_game("skyrimse");
    let state = |current: &str, missing| IniEditorState {
        files: vec![
            "Skyrim.ini".into(),
            "SkyrimPrefs.ini".into(),
            "launch-env.ini".into(),
        ],
        current: current.into(),
        content: iced::widget::text_editor::Content::with_text(""),
        cp1252: false,
        dirty: false,
        original: String::new(),
        missing,
        unreadable: false,
        on_disk: 0,
    };
    let states = [
        (state("SkyrimPrefs.ini", false), "ini_note"),
        (state("launch-env.ini", true), "launch_env_note"),
        (state("Skyrim.ini", true), "ini_missing_main"),
        (
            IniEditorState {
                unreadable: true,
                ..state("Skyrim.ini", false)
            },
            "ini_unreadable",
        ),
    ];
    for dyslexia in [false, true] {
        for (font, size) in FontSize::ALL
            .into_iter()
            .flat_map(|f| TextSize::ALL.into_iter().map(move |s| (f, s)))
        {
            let mut look = crate::preferences::UiPreferences::default();
            look.standard.font_size = font;
            look.standard.text_size_a11y = size;
            look.standard.dyslexia_font = dyslexia;
            look.standard.apply();
            for locale in [Locale::En, Locale::Fr] {
                let save = crate::i18n::t_in(locale, "common_save");
                let mut save_ys = Vec::new();
                for (s, key) in &states {
                    let (dialog, note) = crate::i18n::with_locale(locale, || {
                        (
                            crate::dialogs::ini_editor_dialog(&app, s),
                            crate::i18n::tf(key, &[("file", &s.current)]),
                        )
                    });
                    let drawn = positions(dialog, &mut renderer).labels;
                    let find = |name: &str| {
                        drawn
                            .iter()
                            .find(|(t, _)| t == name)
                            .unwrap_or_else(|| panic!("no {name}: {drawn:?}"))
                            .1
                    };
                    save_ys.push(find(save).y);
                    // The same text alone, as wide as the card less its padding.
                    let whole = positions(
                        container(text(note.clone()).size(sz(10)))
                            .width(Length::Fixed(760.0 - 2.0 * 18.0))
                            .into(),
                        &mut renderer,
                    )
                    .labels[0]
                        .1
                        .height;
                    assert_eq!(
                        find(&note).height,
                        whole,
                        "dyslexia {dyslexia} {font:?}/{size:?} {locale:?}: the slot cuts {key}"
                    );
                }
                assert!(
                    save_ys.iter().all(|y| *y == save_ys[0]),
                    "dyslexia {dyslexia} {font:?}/{size:?} {locale:?}: a note moved the Save row: {save_ys:?}"
                );
            }
        }
    }
}

/// The Test run button sits between the spacer and Run with a label that never
/// changes, so neither a tool pick (which disables it) nor a waiting request
/// moves Run.
#[test]
fn the_run_button_does_not_move_with_the_test_run_slot() {
    let _look = crate::test_support::look_lock();
    let (mut app, root) = crate::test_support::list_app(&["Keep"]);
    let mut renderer = renderer();
    let at = |app: &App, r: &mut iced::Renderer| label(crate::view(app), r, t("main_run"), 0);
    let plain = at(&app, &mut renderer);
    app.tool_choice = Some("Some tool".into());
    assert_eq!(
        at(&app, &mut renderer),
        plain,
        "a tool pick disabled the slot and moved Run"
    );
    app.tool_choice = None;
    app.created
        .as_ref()
        .unwrap()
        .request_test_run(&eidos_instance::TestRun {
            profile: "Default".into(),
            game: "skyrimse".into(),
            requested: 1,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        at(&app, &mut renderer),
        plain,
        "a waiting request moved Run"
    );
    let _ = std::fs::remove_dir_all(root);
}

/// The choices, a selection and the Steam Cloud note never change the dialog's
/// height: the note has a fixed slot that stays empty without it.
#[test]
fn the_test_dialog_keeps_one_height_across_choices_and_the_cloud_note() {
    let _look = crate::test_support::look_lock();
    let (mut app, root) = crate::test_support::list_app(&["Keep"]);
    let mut renderer = renderer();
    let mut below = |app: &App, choice: TestChoice| {
        let col = Column::new()
            .push(test_dialog(app, choice))
            .push(text("below the dialog"));
        label(col.into(), &mut renderer, "below the dialog", 0).y
    };
    let base = below(&app, TestChoice::Profile);
    for choice in [TestChoice::Vanilla, TestChoice::Selected] {
        assert_eq!(below(&app, choice), base, "{choice:?} changed the height");
    }
    // Enables "only selected", whose label carries {n}.
    app.selected_mods = [0].into_iter().collect();
    assert_eq!(
        below(&app, TestChoice::Selected),
        base,
        "a selection changed the height"
    );
    // A Steam copy with a saves path: the cloud note shows.
    app.games[0].compatdata = Some(root.join("compat"));
    assert_eq!(
        below(&app, TestChoice::Profile),
        base,
        "the cloud note changed the height"
    );
    // Panics when the note is missing from the slot.
    let _ = label(
        test_dialog(&app, TestChoice::Profile),
        &mut renderer,
        t("test_cloud_note"),
        0,
    );
    // The French note, the longer one, fits the slot at the dialog's inner
    // width (its 560 px cap less 2 x 20 px padding).
    let fr = crate::i18n::t_in(colony_ui::i18n::Locale::Fr, "test_cloud_note");
    let note = positions(
        container(text(fr).size(sz(11))).width(520.0).into(),
        &mut renderer,
    )
    .labels[0]
        .1
        .height;
    assert!(
        note <= crate::theme::scaled(30.0),
        "the French note is {note} px tall"
    );
    let _ = std::fs::remove_dir_all(root);
}

/// Files, notes, the crash line, an unfinished run's header and the armed line
/// never change the review's height: each has a fixed slot.
#[test]
fn the_review_keeps_one_height() {
    use eidos_instance::TestRunWrites;
    let _look = crate::test_support::look_lock();
    let mut renderer = renderer();
    let run = eidos_instance::TestRun {
        exit: Some(0),
        ..Default::default()
    };
    let mut below = |review: &TestReview| {
        let col = Column::new()
            .push(review_dialog(review))
            .push(text("below the review"));
        label(col.into(), &mut renderer, "below the review", 0).y
    };
    let empty = TestReview::new(TestRunWrites::default(), run.clone(), None);
    let base = below(&empty);
    let many = TestRunWrites {
        saves: (0..300).map(|i| format!("Save{i}.ess")).collect(),
        saves_replacing: 3,
        saves_deleted: 2,
        plugins: vec!["plugins.txt".into()],
        plugins_offered: true,
        output: vec!["Data/x".into()],
        output_deleted: 4,
        logs: vec!["SKSE/a.log".into()],
        ..Default::default()
    };
    let mut full = TestReview::new(
        many,
        eidos_instance::TestRun {
            exit: None,
            mods: Some(vec![]),
            cloud: true,
            ..run.clone()
        },
        Some("/very/long/path/to/a/crash/log/that/would/wrap/crash-2026-11-10-12-00-00.log".into()),
    );
    assert_eq!(
        below(&full),
        base,
        "files, notes and the crash line changed the height"
    );
    full.armed = true;
    full.line = Some(tf("review_armed_line", &[("n", &300)]));
    assert_eq!(below(&full), base, "the armed line changed the height");
    // The French header of an unfinished run, the longest, fits its slot at the
    // dialog's inner width (its 560 px cap less 2 x 20 px padding).
    let fr = crate::i18n::t_in(colony_ui::i18n::Locale::Fr, "review_interrupted");
    let header = positions(
        container(text(fr).size(sz(12))).width(520.0).into(),
        &mut renderer,
    )
    .labels[0]
        .1
        .height;
    assert!(
        header <= crate::theme::scaled(REVIEW_HEADER_H),
        "the French header is {header} px tall"
    );
}

/// Setup, Ready, Running, Answer and Result fill one fixed stage area, so the
/// bottom row (Hide) never moves.
#[test]
fn the_bisect_panel_keeps_its_bottom_row_in_place() {
    use eidos_instance::{Answer, Bisect, TestRun};
    let _look = crate::test_support::look_lock();
    let names = ["A", "B", "C", "D", "E", "F", "G", "H"];
    let (mut app, root) = crate::test_support::list_app(&names);
    let inst = app.created.clone().unwrap();
    let mut renderer = renderer();
    let mut hide_y = |app: &App| label(bisect_panel(app), &mut renderer, t("bisect_hide"), 0).y;
    app.bisect_open = true;
    app.bisect_universe = bisect_universe(&app);
    let setup = hide_y(&app); // Setup: no search yet
    assert_eq!(bisect_stage(&app), BisectStage::Setup);
    app.bisect_pinned = (0..60)
        .map(|i| format!("A selected mod with a long name {i}"))
        .collect();
    assert_eq!(
        hide_y(&app),
        setup,
        "a long always-on list moved the bottom row"
    );
    let mut b = Bisect::new("Default", vec![], names.map(String::from).to_vec(), 1);
    app.bisect = Some(b.clone());
    assert_eq!(bisect_stage(&app), BisectStage::Ready);
    assert_eq!(hide_y(&app), setup, "Ready moved the bottom row");
    b.begin_step(vec!["A".into(), "B".into(), "C".into(), "D".into()]);
    app.bisect = Some(b.clone());
    inst.request_test_run(&TestRun {
        profile: "Default".into(),
        game: "skyrimse".into(),
        mods: Some(vec!["A".into()]),
        bisect: true,
        requested: 1,
        ..Default::default()
    })
    .unwrap();
    load_test_state(&mut app, false);
    assert_eq!(bisect_stage(&app), BisectStage::Running);
    assert_eq!(hide_y(&app), setup, "Running moved the bottom row");
    inst.begin_test_run(&inst.profile("Default"), "skyrimse", &[], None, false, 2)
        .unwrap();
    inst.end_test_run(Some(1), 3).unwrap();
    load_test_state(&mut app, false);
    assert_eq!(bisect_stage(&app), BisectStage::Answer);
    assert_eq!(app.bisect_step, (Some(BisectHint::Exit(1)), 0));
    assert_eq!(hide_y(&app), setup, "Answer moved the bottom row");
    // A crash log with a path of over 200 characters, so the run wrote a file.
    let skse = inst.test_docs_upper().join("SKSE");
    std::fs::create_dir_all(&skse).unwrap();
    let crash = skse.join(format!("crash-{}.log", "x".repeat(200)));
    std::fs::write(&crash, "crash").unwrap();
    load_test_state(&mut app, false);
    assert_eq!(app.bisect_step, (Some(BisectHint::Crash(crash)), 1));
    assert_eq!(hide_y(&app), setup, "the crash line moved the bottom row");
    app.bisect_armed = Some(BisectArm::Answer(Answer::Bad));
    assert_eq!(hide_y(&app), setup, "the confirm line moved the bottom row");
    app.bisect_armed = Some(BisectArm::Stop);
    assert_eq!(hide_y(&app), setup, "the armed Stop moved the bottom row");
    app.bisect_armed = None;
    app.bisect_line = Some(tf("review_failed", &[("error", &"x".repeat(300))]));
    assert_eq!(hide_y(&app), setup, "a failure line moved the bottom row");
    app.bisect_line = None;
    for _ in 0..3 {
        b.answer(Answer::Bad);
        b.begin_step(vec!["A".into()]);
    }
    b.answer(Answer::Bad);
    app.bisect = Some(b.clone());
    assert_eq!(bisect_stage(&app), BisectStage::Result);
    assert_eq!(hide_y(&app), setup, "Result moved the bottom row");
    b.profile = "Other".into();
    app.bisect = Some(b);
    assert_eq!(bisect_stage(&app), BisectStage::OtherProfile);
    assert_eq!(
        hide_y(&app),
        setup,
        "another profile's search moved the bottom row"
    );
    let _ = std::fs::remove_dir_all(root);
}

/// The French Setup (with a long always-on list) and Ready stages keep their
/// action button inside the fixed stage area, at the default and the largest
/// text size: the area clips, so a button below it could not be pressed.
#[test]
fn the_french_bisect_actions_fit_the_stage_area() {
    use colony_ui::i18n::Locale;
    use colony_ui::typography::{FontSize, TextSize};
    let _look = crate::test_support::look_lock();
    let (mut app, root) = crate::test_support::list_app(&["A", "B", "C"]);
    app.bisect_universe = bisect_universe(&app);
    app.bisect_pinned = (0..60).map(|i| format!("A selected mod {i}")).collect();
    let mut renderer = renderer();
    let fr = |key| crate::i18n::t_in(Locale::Fr, key);
    let ready = eidos_instance::Bisect::new("Default", vec![], app.bisect_universe.0.clone(), 0);
    let mut asking = ready.clone();
    asking.begin_step(vec!["A".into(), "B".into()]);
    for (font, text) in [
        (FontSize::Default, TextSize::Default),
        (FontSize::Large, TextSize::XLarge),
    ] {
        let mut look = crate::preferences::UiPreferences::default();
        look.standard.font_size = font;
        look.standard.text_size_a11y = text;
        look.standard.apply();
        for (search, action) in [
            (None, fr("bisect_start").to_string()),
            (
                Some(ready.clone()),
                fr("bisect_run_step").replace("{n}", "1"),
            ),
        ] {
            app.bisect = search;
            let panel = crate::i18n::with_locale(Locale::Fr, || bisect_panel(&app));
            let drawn = positions(panel, &mut renderer).labels;
            let at = |s: &str| drawn.iter().find(|(l, _)| l == s).unwrap().1;
            let (button, hide) = (at(&action), at(fr("bisect_hide")));
            // Hide's own padding (6), the card spacing (10) and the status slot lie between them.
            assert!(
                button.y + button.height + 6.0
                    <= hide.y - 26.0 - crate::theme::scaled(BISECT_SLOT_H),
                "{font:?} x {text:?}: {action} at {button:?}, Hide at {hide:?}"
            );
        }
        // The Answer stage, with a crash hint and files to throw away: every
        // button sits inside the stage area on one line (none squeezed), none
        // on top of another.
        app.bisect = Some(asking.clone());
        app.test_state = Some((
            eidos_instance::TestRun {
                bisect: true,
                ended: Some(3),
                ..Default::default()
            },
            eidos_instance::TestState::Ended,
        ));
        app.bisect_step = (Some(BisectHint::Crash("/c/".repeat(70).into())), 12);
        assert_eq!(bisect_stage(&app), BisectStage::Answer);
        let panel = crate::i18n::with_locale(Locale::Fr, || bisect_panel(&app));
        let drawn = positions(panel, &mut renderer).labels;
        let at = |s: &str| drawn.iter().find(|(l, _)| l == s).unwrap().1;
        let hide = at(fr("bisect_hide"));
        let buttons = [
            "bisect_good",
            "bisect_bad",
            "bisect_unsure",
            "bisect_repeat",
            "bisect_review",
        ]
        .map(|k| at(fr(k)));
        for (i, b) in buttons.iter().enumerate() {
            assert!(
                b.y + b.height + 6.0 <= hide.y - 26.0 - crate::theme::scaled(BISECT_SLOT_H)
                    && b.x + b.width <= 540.0
                    && b.height <= hide.height,
                "{font:?} x {text:?}: answer button {i} at {b:?}, Hide at {hide:?}"
            );
            for c in &buttons[i + 1..] {
                let apart = b.x + b.width <= c.x
                    || c.x + c.width <= b.x
                    || b.y + b.height <= c.y
                    || c.y + c.height <= b.y;
                assert!(apart, "{font:?} x {text:?}: {b:?} overlaps {c:?}");
            }
        }
        let written = drawn
            .iter()
            .find(|(l, _)| l == &fr("bisect_writes").replace("{n}", "12"))
            .unwrap()
            .1;
        // The slot's fixed height caps the measured text: a line that does
        // not fit reports exactly the slot's height.
        assert!(
            written.height < crate::theme::scaled(BISECT_FILES_H),
            "{font:?} x {text:?}: the files line is {} px tall",
            written.height
        );
        // The longest French lines of the status slot fit it.
        for line in [
            fr("bisect_stop_line").replace("{n}", "12"),
            fr("bisect_confirm_answer").replace("{n}", "1200"),
            fr("review_armed_line").replace("{n}", "1200"),
        ] {
            let h = positions(
                container(crate::theme::text(line.clone()).size(sz(12)))
                    .width(520.0)
                    .into(),
                &mut renderer,
            )
            .labels[0]
                .1
                .height;
            assert!(
                h <= crate::theme::scaled(BISECT_SLOT_H),
                "{font:?} x {text:?}: {line} is {h} px tall"
            );
        }
        app.test_state = None;
    }
    let _ = std::fs::remove_dir_all(root);
}

/// A finished download can show four buttons at once - Nexus, Unhide, Reinstall
/// and an armed Delete - and every one of them must be whole, in each language,
/// at each text size and in the dyslexia-friendly font, with the name still
/// readable. The column was a 128 px constant from when a row had two buttons:
/// Install was cut in half and Delete was off the edge of the pane. Measured at
/// the window's real size: the pane is about 480 px at the default split.
#[test]
fn every_download_action_fits_its_row_in_every_language_and_text_size() {
    use colony_ui::i18n::Locale;
    use colony_ui::typography::{FontSize, TextSize};
    let _look = crate::test_support::look_lock();
    iced::advanced::graphics::text::font_system()
        .write()
        .unwrap()
        .load_font(std::borrow::Cow::Borrowed(colony_ui::fonts::BYTES[3]));
    let file = "SkyUI_5_2_SE-12604-5-2SE.7z";
    let meta = "[General]\ngameName=skyrimse\nmodID=12604\nfileID=35407\nname=SkyUI\nmodName=SkyUI\nversion=5.2SE\ninstalled=true\nremoved=true\n";
    let mut app = crate::test_support::downloads_app(
        &[(file, b"7z archive")],
        &[(&format!("{file}.meta"), meta)],
    );
    let game = crate::test_support::app_for_game("skyrimse");
    app.games = game.games;
    app.selected = Some(0);
    app.dl_show_hidden = true;
    crate::load_downloads(&mut app);
    app.confirm_delete_download = Some(file.into());
    app.screen = Screen::Main;
    app.tab = Tab::Downloads;
    app.window = SIZE;
    let mut renderer = renderer();
    // The default split, then a wide downloads pane.
    for split in [0.6, 0.2] {
        app.split = split;
        for locale in [Locale::En, Locale::Fr] {
            let wanted = [
                "Nexus".to_string(),
                crate::i18n::t_in(locale, "info_unhide").to_string(),
                crate::i18n::t_in(locale, "dl_reinstall").to_string(),
                crate::i18n::t_in(locale, "common_confirm").to_string(),
            ];
            for (font, text) in [
                (FontSize::Default, TextSize::Default),
                (FontSize::Small, TextSize::Small),
                (FontSize::Large, TextSize::XLarge),
            ] {
                for dyslexia in [false, true] {
                    let mut look = crate::preferences::UiPreferences::default();
                    look.standard.font_size = font;
                    look.standard.text_size_a11y = text;
                    look.standard.apply();
                    colony_ui::set_dyslexia_font(dyslexia);
                    let case =
                        format!("split {split} {locale:?} {font:?} {text:?} dyslexia={dyslexia}");
                    let drawn = crate::i18n::with_locale(locale, || {
                        positions(crate::view(&app), &mut renderer).labels
                    });
                    let at = |label: &str| {
                        drawn
                            .iter()
                            .rfind(|(s, _)| s == label)
                            .unwrap_or_else(|| panic!("{case}: no {label}: {drawn:?}"))
                            .1
                    };
                    // Squeezed, iced narrows a widget rather than letting it out
                    // of the row, so each label's own width is the tell.
                    let whole = |label: &str, size: f32| {
                        let b = at(label);
                        let natural = crate::theme::text_width(label, size);
                        assert!(
                            b.width + 0.5 >= natural && b.x + b.width <= SIZE.width + 0.5,
                            "{case}: {label} drawn {b:?}, needs {natural} wide"
                        );
                        b
                    };
                    let name = whole("SkyUI", sz(12));
                    let boxes: Vec<_> = wanted.iter().map(|l| whole(l, sz(11))).collect();
                    // In order: beside the previous one, or starting a line of
                    // its own below it when they cannot all fit one line.
                    for pair in boxes.windows(2) {
                        let beside = pair[0].x + pair[0].width <= pair[1].x + 0.5
                            && (pair[0].center_y() - pair[1].center_y()).abs() < 1.0;
                        let below = pair[1].y >= pair[0].y + pair[0].height;
                        assert!(beside || below, "{case}: {pair:?} overlap");
                    }
                    // At the default size the buttons go under the name in the
                    // default split and beside it in a wide pane.
                    if font == FontSize::Default && !dyslexia {
                        let inline = (boxes[0].center_y() - name.center_y()).abs() < 1.0;
                        assert_eq!(inline, split < 0.5, "{case}: buttons inline = {inline}");
                    }
                    colony_ui::set_dyslexia_font(false);
                }
            }
        }
    }
}

/// A narrow pane used to squeeze rather than reflow: the mod filter box came
/// down to three characters and "Install folder" wrapped in its button, the
/// last tab was cut at the pane's edge, and the Data tab's names wrapped and
/// ran into the next column.
#[test]
fn narrow_panes_reflow_instead_of_squeezing() {
    let _look = crate::test_support::look_lock();
    let (mut app, _root) = crate::test_support::data_app(&[("textures/sky.dds", "dds")], &[]);
    app.window = SIZE;
    let mut renderer = renderer();
    let label = |drawn: &[(String, Rectangle)], s: &str| {
        drawn
            .iter()
            .find(|(l, _)| l == s)
            .unwrap_or_else(|| panic!("no {s}: {drawn:?}"))
            .1
    };
    let install = t("view_install_folder");

    // Wide mod list: everything on the filter's line.
    app.split = 0.75;
    let drawn = positions(crate::view(&app), &mut renderer);
    let filter = drawn
        .inputs
        .iter()
        .find(|b| b.x < SIZE.width * app.split)
        .copied()
        .unwrap();
    let folder = label(&drawn.labels, install);
    assert!(
        (folder.center_y() - filter.center_y()).abs() < 2.0,
        "{folder:?} {filter:?}"
    );

    // Narrow mod list: the add buttons go below, and the box keeps its width.
    app.split = 0.3;
    let drawn = positions(crate::view(&app), &mut renderer);
    let filter = drawn
        .inputs
        .iter()
        .find(|b| b.x < SIZE.width * app.split)
        .copied()
        .unwrap();
    let folder = label(&drawn.labels, install);
    assert!(
        filter.width + 0.5 >= crate::theme::scaled(150.0),
        "{filter:?}"
    );
    assert!(
        folder.y >= filter.y + filter.height,
        "{folder:?} under {filter:?}"
    );
    assert!(
        folder.width + 0.5 >= crate::theme::text_width(install, sz(12)),
        "Install folder wrapped: {folder:?}"
    );

    // Narrow right pane: the tabs wrap, Diagnostics is whole, the Data
    // columns stay on one line and Modified gives way.
    app.split = 0.75;
    app.tab = Tab::Data;
    let drawn = positions(crate::view(&app), &mut renderer).labels;
    let diag = drawn
        .iter()
        .find(|(l, _)| l.starts_with(t("diag_tab")))
        .unwrap_or_else(|| panic!("no Diagnostics tab: {drawn:?}"))
        .clone();
    assert!(
        diag.1.width + 0.5 >= crate::theme::text_width(&diag.0, sz(12)),
        "{diag:?} is squeezed"
    );
    assert!(diag.1.x + diag.1.width <= SIZE.width, "{diag:?} is cut");
    let one_line = crate::theme::text_height("Provided by", sz(11), f32::INFINITY);
    let provided = label(&drawn, t("data_provided_by"));
    assert!(provided.height <= one_line + 0.5, "{provided:?} wraps");
    assert!(
        !drawn.iter().any(|(l, _)| l == t("col_modified")),
        "Modified kept in a narrow pane"
    );
}

/// iced hands a press to the layer below until a widget captures it, and a
/// `container` never does: a click on a dialog's padding or on plain text used
/// to reach the scrim behind it and close the dialog.
#[test]
fn a_click_on_a_dialog_or_menu_never_closes_it() {
    let _look = crate::test_support::look_lock();
    type Open = fn(&mut App);
    let cases: [(&str, Open, &str); 6] = [
        (
            "preview",
            |a| {
                a.preview = Some(crate::file_preview::unsupported(
                    Path::new("plain text.bin"),
                    "nothing to show",
                ))
            },
            "nothing to show",
        ),
        ("mod info", |a| a.info_mod = Some(0), "A"),
        ("about", |a| a.about_open = true, t("about_blurb")),
        ("extensions", |a| a.addons_open = true, t("ext_title")),
        (
            "instances",
            |a| a.instances_open = true,
            t("instances_title"),
        ),
        ("mod menu", |a| a.menu_mod = Some(0), "A"),
    ];
    for (name, open, text) in cases {
        let mut app = crate::test_support::nav_app(&["A", "B"]);
        app.window = SIZE;
        app.menu_at = Some(Point::new(500.0, 300.0));
        open(&mut app);
        let mut renderer = renderer();
        // The last match: the dialog is drawn above the mod list.
        let at = positions(crate::view(&app), &mut renderer)
            .labels
            .into_iter()
            .rev()
            .find(|(label, _)| label == text)
            .unwrap_or_else(|| panic!("{name}: no label {text}"))
            .1;
        // On the text itself, and in the empty space just beside its start.
        for point in [at.center(), Point::new(at.x - 3.0, at.y + at.height / 2.0)] {
            for button in [mouse::Button::Left, mouse::Button::Right] {
                let events = [
                    Event::Mouse(mouse::Event::ButtonPressed(button)),
                    Event::Mouse(mouse::Event::ButtonReleased(button)),
                ];
                let (_, messages) = frame(
                    crate::view(&app),
                    &mut renderer,
                    Cache::new(),
                    &events,
                    point,
                    None,
                );
                assert!(messages.is_empty(), "{name} at {point:?}: {messages:?}");
            }
        }
    }

    // Outside the card, the click still closes the dialog.
    let mut app = crate::test_support::nav_app(&["A"]);
    app.window = SIZE;
    app.about_open = true;
    let (_, messages) = frame(
        crate::view(&app),
        &mut renderer(),
        Cache::new(),
        &click(),
        Point::new(5.0, SIZE.height - 5.0),
        None,
    );
    assert!(
        messages.iter().any(|m| matches!(m, Message::CloseAbout)),
        "{messages:?}"
    );
}
