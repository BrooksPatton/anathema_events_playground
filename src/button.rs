use anathema::geometry::Pos;
use library_package::traits::Event;

#[derive(Event, Clone)]
pub enum ButtonEvent {
    MouseUp(Pos),
}
