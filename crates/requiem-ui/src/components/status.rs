use skia_safe::Color;

use crate::{
    classes::status,
    node::Node,
    widget::primitives::{
        PresenceStatus,
        StatusIndicatorWidget,
    },
};

#[must_use]
pub fn status_indicator(status: PresenceStatus) -> Node {
    let class = match status {
        PresenceStatus::Online => status::ONLINE,
        PresenceStatus::Idle => status::IDLE,
        PresenceStatus::Dnd => status::DND,
        PresenceStatus::Offline => status::OFFLINE,
    };
    Node::new(
        "div",
        StatusIndicatorWidget::new(status, Color::from_rgb(0x84, 0x85, 0x8D)),
    )
    .class(class)
}
