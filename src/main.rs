mod button;

use anathema::{
    component::Component,
    geometry::Pos,
    prelude::{Backend, Document, TuiBackend},
    runtime::Runtime,
    state::{State, Value},
};
use button::ButtonEvent;
use library_package::traits::{AsTypedEvent, Publishable};

fn main() {
    let document = Document::new("@app");
    let mut backend = TuiBackend::builder()
        .enable_alt_screen()
        .enable_mouse()
        .enable_raw_mode()
        .hide_cursor()
        .finish()
        .expect("creating backend");

    backend.finalize();

    let mut builder = Runtime::builder(document, &backend);

    builder
        .component("app", "templates/app.aml", App, AppState::default())
        .unwrap();

    builder
        .prototype("button", "templates/button.aml", || Button, || ())
        .unwrap();
    builder
        .prototype(
            "child",
            "templates/child.aml",
            || Child,
            ChildState::default,
        )
        .unwrap();

    builder
        .finish(&mut backend, |runtime, backend| runtime.run(backend))
        .unwrap();
}

struct App;

#[derive(Debug, State, Default)]
struct AppState {
    mouse_position_x: Value<i32>,
    mouse_position_y: Value<i32>,
}

impl Component for App {
    type State = AppState;

    type Message = ();

    fn on_event(
        &mut self,
        event: &mut anathema::component::UserEvent<'_>,
        state: &mut Self::State,
        mut _children: anathema::component::Children<'_, '_>,
        mut _context: anathema::component::Context<'_, '_, Self::State>,
    ) {
        match event.name() {
            "button_mouse_down" => {
                let position = event.data_checked::<Pos>().unwrap();
                let Pos { x, y } = position;

                state.mouse_position_x.set(*x);
                state.mouse_position_y.set(*y);
            }
            _ => (),
        }

        match event.as_typed_event() {
            Some(ButtonEvent::MouseUp(Pos { x, y })) => {
                state.mouse_position_x.set(*x);
                state.mouse_position_y.set(*y);
            }
            None => (),
        }
    }
}

struct Button;

impl Component for Button {
    type State = ();

    type Message = ();

    fn on_mouse(
        &mut self,
        mouse: anathema::component::MouseEvent,
        _state: &mut Self::State,
        mut children: anathema::component::Children<'_, '_>,
        mut context: anathema::component::Context<'_, '_, Self::State>,
    ) {
        let position = mouse.pos();

        if mouse.left_down() {
            children
                .elements()
                .at_position(position)
                .first(|_el, _attributes| {
                    context.publish("mouse_down", position);
                });
        } else if mouse.left_up() {
            children
                .elements()
                .at_position(position)
                .first(|_el, _attributes| {
                    let event = ButtonEvent::MouseUp(position);
                    context.publish_typed(event);
                });
        }
    }
}

struct Child;

#[derive(Debug, State, Default)]
struct ChildState {
    mouse_position: Value<String>,
}

impl Component for Child {
    type State = ChildState;

    type Message = ();

    fn on_event(
        &mut self,
        event: &mut anathema::component::UserEvent<'_>,
        state: &mut Self::State,
        mut _children: anathema::component::Children<'_, '_>,
        mut context: anathema::component::Context<'_, '_, Self::State>,
    ) {
        event.stop_propagation();

        match event.as_typed_event() {
            button_event @ Some(ButtonEvent::MouseUp(position)) => {
                dbg!("got here");
                let position = format!("x: {}, y: {}", position.x, position.y);
                state.mouse_position.set(position);
                context.publish_typed(button_event.cloned().unwrap());
            }
            None => {
                dbg!("got a none");
            }
        }
    }
}
