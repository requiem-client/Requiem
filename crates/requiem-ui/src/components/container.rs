use crate::{
    node::Node,
    widget::primitives::BoxWidget,
};

#[must_use]
pub fn div() -> Node {
    Node::new("div", BoxWidget)
}
