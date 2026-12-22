//! Mouse control of the NIF preview image: drag to turn the model, drag with
//! the right or middle button to move it, wheel to zoom.
use crate::{
    nif_render::{View, WIDTH},
    Message,
};
use iced::{
    advanced::{
        layout, mouse, renderer,
        widget::{tree, Tree},
        Clipboard, Layout, Shell, Widget,
    },
    widget::{image::Handle, Image},
    ContentFit, Element, Event, Length, Point, Rectangle, Size, Theme,
};
use std::f32::consts::{PI, TAU};

/// The rendered frame, sending the view the mouse asks for.
pub(crate) struct Orbit {
    image: Image<Handle>,
    view: View,
}

#[derive(Clone, Copy)]
struct Drag {
    button: mouse::Button,
    from: Point,
    view: View,
}

#[derive(Default)]
struct State(Option<Drag>);

pub(crate) fn orbit<'a>(handle: Handle, view: View) -> Element<'a, Message> {
    Element::new(Orbit {
        // The bounds are then the drawn frame itself, so a drag maps to its pixels.
        image: Image::new(handle).content_fit(ContentFit::Contain),
        view,
    })
}

/// The view after dragging to `to`. Angles and position count from where the
/// drag began, so no step is lost when several moves arrive before a redraw.
fn dragged(now: View, drag: &Drag, to: Point, size: Size) -> View {
    let width = size.width.max(1.0);
    let (dx, dy) = ((to.x - drag.from.x) / width, (to.y - drag.from.y) / width);
    if drag.button == mouse::Button::Left {
        // Half a turn across the image; the near side follows the pointer.
        View {
            yaw: (drag.view.yaw - dx * PI + PI).rem_euclid(TAU) - PI,
            pitch: (drag.view.pitch + dy * PI).clamp(-1.5, 1.5),
            ..now
        }
    } else {
        View {
            pan: drag.view.pan,
            ..now
        }
        .moved(dx * WIDTH as f32, dy * WIDTH as f32)
    }
}

impl Widget<Message, Theme, iced::Renderer> for Orbit {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Widget::<Message, Theme, iced::Renderer>::size(&self.image)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        Widget::<Message, Theme, iced::Renderer>::layout(&mut self.image, tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        Widget::<Message, Theme, iced::Renderer>::draw(
            &self.image,
            tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let State(drag) = tree.state.downcast_mut();
        let bounds = layout.bounds();
        let Event::Mouse(event) = event else { return };
        match *event {
            mouse::Event::ButtonPressed(
                button @ (mouse::Button::Left | mouse::Button::Right | mouse::Button::Middle),
            ) if drag.is_none() => {
                if let Some(from) = cursor.position_over(bounds) {
                    *drag = Some(Drag {
                        button,
                        from,
                        view: self.view,
                    });
                    shell.capture_event();
                }
            }
            // Followed outside the image too, until the button is released.
            mouse::Event::CursorMoved { position } => {
                if let Some(drag) = drag {
                    self.view = dragged(self.view, drag, position, bounds.size());
                    shell.publish(Message::PreviewNifView(self.view));
                }
            }
            mouse::Event::ButtonReleased(button) => {
                if drag.is_some_and(|d| d.button == button) {
                    *drag = None;
                }
            }
            mouse::Event::WheelScrolled { delta } if cursor.is_over(bounds) => {
                let steps = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => y,
                    mouse::ScrollDelta::Pixels { y, .. } => y / 50.0,
                };
                self.view.zoom = (self.view.zoom * 1.15_f32.powf(steps)).clamp(0.1, 10.0);
                shell.publish(Message::PreviewNifView(self.view));
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if tree.state.downcast_ref::<State>().0.is_some() {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::None
        }
    }
}
