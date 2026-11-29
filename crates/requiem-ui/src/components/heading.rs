use skia_safe::Color;

use super::text::{
    TextProps,
    text,
};
use crate::{
    colors,
    font_system::TextFonts,
    node::Node,
    typography::TextVariant,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HeadingLevel {
    #[default]
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
}

impl HeadingLevel {
    #[must_use]
    pub const fn default_variant(self) -> TextVariant {
        match self {
            Self::H1 => TextVariant::HEADING_XXL_BOLD,
            Self::H2 => TextVariant::HEADING_XL_BOLD,
            Self::H3 => TextVariant::HEADING_LG_BOLD,
            Self::H4 => TextVariant::HEADING_MD_BOLD,
            Self::H5 => TextVariant::HEADING_SM_BOLD,
            Self::H6 => TextVariant::HEADING_SM_SEMIBOLD,
        }
    }

    const fn tag(self) -> &'static str {
        match self {
            Self::H1 => "h1",
            Self::H2 => "h2",
            Self::H3 => "h3",
            Self::H4 => "h4",
            Self::H5 => "h5",
            Self::H6 => "h6",
        }
    }
}

pub struct HeadingProps {
    pub level: HeadingLevel,
    pub content: String,

    /// Type size. Overrides the size implied by `level`.
    pub variant: TextVariant,
    pub color: Color,

    pub fonts: Option<TextFonts>,
}

impl Default for HeadingProps {
    fn default() -> Self {
        Self::new(HeadingLevel::default(), "")
    }
}

crate::builder_fields!(HeadingProps {
    level: HeadingLevel,
    content: String,
    variant: TextVariant,
    color: Color,
    opt fonts: TextFonts,
});

impl HeadingProps {
    pub fn new(
        level: HeadingLevel,
        content: impl Into<String>,
    ) -> Self {
        Self {
            level,
            content: content.into(),
            variant: level.default_variant(),
            color: colors::TEXT_STRONG,
            fonts: None,
        }
    }

    #[must_use]
    pub fn build(self) -> Node {
        heading(self)
    }
}

#[must_use]
pub fn heading(props: HeadingProps) -> Node {
    let mut text_props =
        TextProps::styled(props.content, props.variant).color(props.color);
    text_props.fonts = props.fonts;
    let node = text(text_props);
    Node {
        tag: props.level.tag(),
        ..node
    }
}
