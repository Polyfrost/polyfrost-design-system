use accesskit::Live;
use freya_core::prelude::{
    AccessibilityExt, AccessibilityRole, ContainerPositionExt, ContainerSizeExt, KeyExt, Rect,
    State, rect, use_state,
};
use torin::prelude::{Position, Size};

use crate::Announcer;

#[derive(Clone, Copy, PartialEq)]
pub struct Announce(State<Announcer>);

pub fn use_announcer() -> Announce {
    Announce(use_state(Announcer::new))
}

impl Announce {
    pub fn say(&self, text: &str) -> bool {
        let mut next = self.0.peek().clone();
        if !next.announce(text) {
            return false;
        }
        *self.0.write_unchecked() = next;
        true
    }

    pub fn region(&self) -> Rect {
        live_region(&self.0.read())
    }
}

pub fn live_region(announcer: &Announcer) -> Rect {
    let text = announcer.current().unwrap_or_default().to_owned();
    rect()
        .key(announcer.serial())
        .position(Position::new_absolute())
        .width(Size::px(1.0))
        .height(Size::px(1.0))
        .overflow(freya_core::prelude::Overflow::Clip)
        .a11y_role(AccessibilityRole::Label)
        .a11y_builder(move |node| {
            node.set_value(text.as_str());
            node.set_label(text);
            node.set_live(Live::Polite);
        })
}
