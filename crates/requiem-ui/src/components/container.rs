use crate::{
    node::Node,
    widget::primitives::BoxWidget,
};

pub fn div() -> Node {
    Node::new("div", BoxWidget)
}
