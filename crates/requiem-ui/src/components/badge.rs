use skia_safe::{
    Color,
    font_style::Weight,
};

use super::{
    icon::icon,
    text::{
        TextProps,
        text,
    },
};
use crate::{
    classes::badge as cls,
    font_system,
    font_system::TextFonts,
    icon_handle,
    node::Node,
    widget::primitives::{
        BoxWidget,
        GradientRingWidget,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    #[default]
    Default,
    Brand,
    Expressive,
    Common,
    Rare,
    Epic,
    Mythic,

    /// Error red, not a rarity tier.
    Critical,
}

impl BadgeVariant {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "default" => BadgeVariant::Default,
            "brand" => BadgeVariant::Brand,
            "expressive" => BadgeVariant::Expressive,
            "common" => BadgeVariant::Common,
            "rare" => BadgeVariant::Rare,
            "epic" => BadgeVariant::Epic,
            "mythic" => BadgeVariant::Mythic,
            "critical" => BadgeVariant::Critical,
            _ => return None,
        })
    }
}

#[derive(Default)]
pub struct BadgeProps {
    pub text: String,
    pub variant: BadgeVariant,

    pub icon: Option<icon_handle::IconSpec>,

    pub fonts: Option<TextFonts>,
}

crate::builder_fields!(BadgeProps {
    text: String,
    variant: BadgeVariant,
    opt icon: icon_handle::IconSpec,
    opt fonts: TextFonts,
});

impl BadgeProps {
    pub fn build(self) -> Node {
        badge(self)
    }
}

const fn rgb(
    r: u8,
    g: u8,
    b: u8,
) -> Color {
    Color::from_argb(255, r, g, b)
}

pub fn badge(props: BadgeProps) -> Node {
    let fonts = font_system::resolve(props.fonts);
    let (class, text_color) = match props.variant {
        BadgeVariant::Default => (cls::DEFAULT, rgb(0xFB, 0xFB, 0xFB)),
        BadgeVariant::Brand => (cls::BRAND, rgb(0xFF, 0xFF, 0xFF)),
        BadgeVariant::Expressive => (cls::EXPRESSIVE, rgb(0x2F, 0x30, 0x35)),
        BadgeVariant::Common => (cls::COMMON, rgb(0xC9, 0xCA, 0xCE)),
        BadgeVariant::Rare => (cls::RARE, rgb(0xA0, 0xA9, 0xFA)),
        BadgeVariant::Epic => (cls::EPIC, rgb(0xCA, 0x9E, 0xF9)),
        BadgeVariant::Mythic => (cls::MYTHIC, rgb(0xFE, 0x92, 0x42)),
        BadgeVariant::Critical => (cls::CRITICAL, rgb(0xFF, 0xFF, 0xFF)),
    };

    let ring = match props.variant {
        BadgeVariant::Rare => {
            Some((rgb(0x58, 0x65, 0xF2), rgb(0x2D, 0x35, 0xAD)))
        }
        BadgeVariant::Epic => {
            Some((rgb(0xFF, 0x4C, 0xD2), rgb(0xA0, 0x56, 0xF2)))
        }
        BadgeVariant::Mythic => {
            Some((rgb(0xFF, 0xE0, 0x47), rgb(0xFE, 0x6E, 0x0D)))
        }
        _ => None,
    };
    let mut node = match ring {
        Some((start, end)) => {
            Node::new("div", GradientRingWidget::new(start, end, -78.0))
        }
        None => Node::new("div", BoxWidget),
    }
    .class(cls::BADGE)
    .class(class);
    if let Some(path) = props.icon {
        node = node.child(icon(&path, text_color).class(cls::ICON));
    }
    node.child(text(TextProps {
        content: props.text.to_uppercase(),
        size: 12.0,
        color: text_color,
        weight: Weight::BOLD.into(),
        fonts: Some(fonts),
        ..Default::default()
    }))
}
