use skia_safe::Color;

#[must_use]
pub fn token(
    name: &str,
    fallback: Color,
) -> Color {
    crate::theme_color(name, fallback)
}

const TEXT_STRONG_DARK: Color = Color::from_argb(255, 0xFB, 0xFB, 0xFB);
const TEXT_DEFAULT_DARK: Color = Color::from_argb(255, 0xEF, 0xEF, 0xF1);
const TEXT_SECONDARY_DARK: Color = Color::from_argb(255, 0xAB, 0xAC, 0xB2);
const TEXT_MUTED_DARK: Color = Color::from_argb(255, 0x96, 0x97, 0x9E);
const TEXT_SUBTLE_DARK: Color = Color::from_argb(255, 0x81, 0x82, 0x8A);
const TEXT_CRITICAL_DARK: Color = Color::from_argb(255, 0xF8, 0x7E, 0x7A);
const TEXT_LINK_DARK: Color = Color::from_argb(255, 0x79, 0x8D, 0xF9);
const TEXT_ANCHOR_DARK: Color = Color::from_argb(255, 0x4D, 0x96, 0xEE);
const TEXT_POSITIVE_DARK: Color = Color::from_argb(255, 0x5E, 0xB4, 0x79);
const WARNING_DARK: Color = Color::from_argb(255, 0xEA, 0x98, 0x00);
const SURFACE_HIGH_DARK: Color = Color::from_argb(255, 0x24, 0x24, 0x29);
const SURFACE_LOWEST_DARK: Color = Color::from_argb(255, 0x12, 0x12, 0x14);
const ICON_MUTED_DARK: Color = Color::from_argb(255, 0x96, 0x97, 0x9E);
const SPINE_DEFAULT_DARK: Color = Color::from_argb(255, 0x47, 0x48, 0x51);

#[must_use]
pub fn text_strong() -> Color {
    token("text-strong", TEXT_STRONG_DARK)
}

#[must_use]
pub fn text_default() -> Color {
    token("text-default", TEXT_DEFAULT_DARK)
}

#[must_use]
pub fn text_secondary() -> Color {
    token("text-subtle", TEXT_SECONDARY_DARK)
}

#[must_use]
pub fn text_muted() -> Color {
    token("text-muted", TEXT_MUTED_DARK)
}

#[must_use]
pub fn text_subtle() -> Color {
    token("channels-default", TEXT_SUBTLE_DARK)
}

#[must_use]
pub fn text_critical() -> Color {
    token("text-feedback-critical", TEXT_CRITICAL_DARK)
}

#[must_use]
pub fn text_link() -> Color {
    token("text-brand", TEXT_LINK_DARK)
}

#[must_use]
pub fn text_anchor() -> Color {
    token("text-link", TEXT_ANCHOR_DARK)
}

#[must_use]
pub fn text_positive() -> Color {
    token("text-feedback-positive", TEXT_POSITIVE_DARK)
}

#[must_use]
pub fn warning() -> Color {
    token("text-feedback-warning", WARNING_DARK)
}

#[must_use]
pub fn surface_high() -> Color {
    token("background-surface-high", SURFACE_HIGH_DARK)
}

#[must_use]
pub fn surface_lowest() -> Color {
    token("background-base-lowest", SURFACE_LOWEST_DARK)
}

#[must_use]
pub fn icon_muted() -> Color {
    token("icon-muted", ICON_MUTED_DARK)
}
fn code_palette() -> bool {
    crate::theme_name() == "light"
}

fn code(
    dark: Color,
    light: Color,
) -> Color {
    if code_palette() { light } else { dark }
}

#[must_use]
pub fn text_code() -> Color {
    code(TEXT_CODE, Color::from_rgb(0x2E, 0x2E, 0x34))
}

#[must_use]
pub fn text_code_keyword() -> Color {
    code(TEXT_CODE_KEYWORD, Color::from_rgb(0xC4, 0x1A, 0x16))
}

#[must_use]
pub fn text_code_string() -> Color {
    code(TEXT_CODE_STRING, Color::from_rgb(0x1A, 0x7F, 0x37))
}

#[must_use]
pub fn text_code_comment() -> Color {
    code(TEXT_CODE_COMMENT, Color::from_rgb(0x6E, 0x77, 0x81))
}

#[must_use]
pub fn text_code_number() -> Color {
    code(TEXT_CODE_NUMBER, Color::from_rgb(0x95, 0x3C, 0x00))
}

#[must_use]
pub fn text_code_type() -> Color {
    code(TEXT_CODE_TYPE, Color::from_rgb(0x82, 0x50, 0xDF))
}

#[must_use]
pub fn text_code_title() -> Color {
    code(TEXT_CODE_TITLE, Color::from_rgb(0x05, 0x50, 0xAE))
}

#[must_use]
pub fn text_code_property() -> Color {
    code(TEXT_CODE_PROPERTY, Color::from_rgb(0x05, 0x5D, 0x67))
}

#[must_use]
pub fn text_code_builtin() -> Color {
    code(TEXT_CODE_BUILTIN, Color::from_rgb(0x95, 0x53, 0x00))
}

#[must_use]
pub fn text_code_addition() -> Color {
    code(TEXT_CODE_ADDITION, Color::from_rgb(0x1A, 0x7F, 0x37))
}

#[must_use]
pub fn text_code_deletion() -> Color {
    code(TEXT_CODE_DELETION, Color::from_rgb(0xC4, 0x1A, 0x16))
}

#[must_use]
pub fn background_code() -> Color {
    code(BACKGROUND_CODE, Color::from_argb(20, 0x58, 0x65, 0xF2))
}
#[must_use]
pub fn live(color: Color) -> Color {
    match (color.a(), color.r(), color.g(), color.b()) {
        (255, 0xFB, 0xFB, 0xFB) => text_strong(),
        (255, 0xEF, 0xEF, 0xF1) => text_default(),
        (255, 0xAB, 0xAC, 0xB2) => text_secondary(),
        (255, 0x96, 0x97, 0x9E) => text_muted(),
        (255, 0x81, 0x82, 0x8A) => text_subtle(),
        (255, 0xF8, 0x7E, 0x7A) => text_critical(),
        (255, 0x79, 0x8D, 0xF9) => text_link(),
        (255, 0x4D, 0x96, 0xEE) => text_anchor(),
        (255, 0x5E, 0xB4, 0x79) => text_positive(),
        (255, 0xEA, 0x98, 0x00) => warning(),
        (255, 0x24, 0x24, 0x29) => surface_high(),
        (255, 0x12, 0x12, 0x14) => surface_lowest(),
        (255, 0x1A, 0x1A, 0x1E) => token("background-base-lower", color),
        (255, 0x20, 0x20, 0x24) => token("background-base-low", color),
        (255, 0x4F, 0x56, 0x60) => icon_muted(),
        (255, 0x47, 0x48, 0x51) => token("spine-default", color),
        (0x33, 0x97, 0x97, 0x9F) => token("border-normal", color),
        (0x14, 0x97, 0x97, 0x9F) => token("background-mod-muted", color),
        _ => color,
    }
}

pub const TEXT_STRONG: Color = TEXT_STRONG_DARK;
pub const TEXT_DEFAULT: Color = TEXT_DEFAULT_DARK;
pub const TEXT_SECONDARY: Color = TEXT_SECONDARY_DARK;
pub const TEXT_MUTED: Color = TEXT_MUTED_DARK;
pub const TEXT_SUBTLE: Color = TEXT_SUBTLE_DARK;
pub const TEXT_CRITICAL: Color = TEXT_CRITICAL_DARK;
pub const TEXT_LINK: Color = TEXT_LINK_DARK;
pub const TEXT_ANCHOR: Color = TEXT_ANCHOR_DARK;
pub const TEXT_POSITIVE: Color = TEXT_POSITIVE_DARK;
pub const WARNING: Color = WARNING_DARK;
pub const SURFACE_HIGH: Color = SURFACE_HIGH_DARK;
pub const SPINE_DEFAULT: Color = SPINE_DEFAULT_DARK;

pub const TEXT_PLACEHOLDER: Color = Color::from_argb(255, 0x6C, 0x6D, 0x76);

pub const INPUT_PLACEHOLDER: Color = Color::from_argb(255, 0x8F, 0x90, 0x97);

pub const RED_400: Color = Color::from_argb(255, 0xDA, 0x3E, 0x44);

pub const TEXT_MENTION: Color = Color::from_argb(255, 0xA9, 0xBB, 0xFF);

pub const BADGE_NOTIFICATION: Color = Color::from_argb(255, 0xD2, 0x2D, 0x39);

pub const GREEN_360: Color = Color::from_argb(255, 0x3D, 0x9E, 0x60);

pub const BRAND: Color = Color::from_argb(255, 0x58, 0x65, 0xF2);

pub const DEFAULT_ROLE: Color = Color::from_argb(255, 0x99, 0xAA, 0xB5);

pub const BACKGROUND_MOD_SUBTLE: Color =
    Color::from_argb(0x1F, 0x97, 0x97, 0x9F);

pub const BACKGROUND_MOD_MUTED: Color =
    Color::from_argb(0x14, 0x97, 0x97, 0x9F);

pub const BACKGROUND_MOD_NORMAL: Color =
    Color::from_argb(0x29, 0x97, 0x97, 0x9F);

pub const SCROLLBAR_THIN_THUMB: Color = Color::from_argb(255, 0x5F, 0x60, 0x6A);

pub const SCROLLBAR_AUTO_THUMB: Color = Color::from_argb(255, 0x66, 0x67, 0x70);

pub const MENTION_BACKGROUND: Color = Color::from_argb(0x3D, 0x58, 0x64, 0xF2);

pub const TEXT_CODE: Color = Color::from_argb(255, 0xE4, 0xE4, 0xE6);

pub const TEXT_CODE_KEYWORD: Color = Color::from_argb(255, 0xFF, 0x96, 0x91);

pub const TEXT_CODE_STRING: Color = Color::from_argb(255, 0x73, 0xC4, 0x8B);

pub const TEXT_CODE_COMMENT: Color = Color::from_argb(255, 0x99, 0x9A, 0xA1);

pub const TEXT_CODE_NUMBER: Color = Color::from_argb(255, 0xEF, 0xA2, 0x75);

pub const TEXT_CODE_TYPE: Color = Color::from_argb(255, 0xFF, 0x8B, 0xE2);

pub const TEXT_CODE_TITLE: Color = Color::from_argb(255, 0x9D, 0xB0, 0xFF);

pub const TEXT_CODE_PROPERTY: Color = Color::from_argb(255, 0x63, 0xC1, 0xCA);

pub const TEXT_CODE_BUILTIN: Color = Color::from_argb(255, 0xF4, 0x9F, 0x00);

pub const TEXT_CODE_ADDITION: Color = Color::from_argb(255, 0x7A, 0xC9, 0x91);

pub const TEXT_CODE_DELETION: Color = Color::from_argb(255, 0xFF, 0x96, 0x91);

pub const BACKGROUND_CODE: Color = Color::from_argb(20, 0x58, 0x65, 0xF2);

pub const BORDER_NORMAL: Color = Color::from_argb(0x33, 0x97, 0x97, 0x9F);

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn a_known_dark_color_follows_the_theme_and_white_does_not() {
        crate::set_theme_name("light");
        crate::install_theme_tokens(HashMap::from([(
            "text-strong".into(),
            "#28282d".into(),
        )]));
        assert_eq!(live(TEXT_STRONG), Color::from_rgb(0x28, 0x28, 0x2D));
        assert_eq!(live(Color::WHITE), Color::WHITE);
        crate::install_theme_tokens(HashMap::new());
        crate::set_theme_name("dark");
    }
}
