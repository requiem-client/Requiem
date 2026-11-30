use serde::{
    Deserialize,
    Serialize,
};

use super::id::{
    Id,
    marker::{
        EmojiMarker,
        GuildMarker,
        RoleMarker,
        UserMarker,
    },
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guild {
    pub id: Id<GuildMarker>,
    pub name: String,
    pub icon: Option<String>,

    #[serde(default)]
    pub owner_id: Option<Id<UserMarker>>,

    #[serde(default)]
    pub banner: Option<String>,

    #[serde(default)]
    pub features: Vec<String>,

    #[serde(default)]
    pub premium_tier: u8,
    #[serde(default)]
    pub premium_subscription_count: u32,
    #[serde(default)]
    pub description: Option<String>,

    #[serde(default)]
    pub splash: Option<String>,
    #[serde(default)]
    pub discovery_splash: Option<String>,

    #[serde(default)]
    pub default_message_notifications: u8,

    /// The server's custom invite link (`discord.gg/<code>`), if it has one.
    #[serde(default)]
    pub vanity_url_code: Option<String>,
}

impl Guild {
    pub fn new(
        id: Id<GuildMarker>,
        name: impl Into<String>,
        icon: Option<String>,
        owner_id: Option<Id<UserMarker>>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            icon,
            owner_id,
            banner: None,
            features: Vec::new(),
            premium_tier: 0,
            premium_subscription_count: 0,
            description: None,
            splash: None,
            discovery_splash: None,
            default_message_notifications: 0,
            vanity_url_code: None,
        }
    }

    #[must_use]
    pub fn has_feature(
        &self,
        feature: &str,
    ) -> bool {
        self.features
            .iter()
            .any(|f| f == feature)
    }

    #[must_use]
    pub fn is_verified(&self) -> bool {
        self.has_feature("VERIFIED")
    }

    #[must_use]
    pub fn is_partnered(&self) -> bool {
        self.has_feature("PARTNERED")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CustomEmoji {
    pub id: Id<EmojiMarker>,
    pub name: String,
    #[serde(default)]
    pub animated: bool,

    #[serde(default = "available_by_default")]
    pub available: bool,

    #[serde(default)]
    pub roles: Vec<Id<RoleMarker>>,
}

const fn available_by_default() -> bool {
    true
}

impl CustomEmoji {
    #[must_use]
    pub fn markup(&self) -> String {
        format!(
            "<{}:{}:{}>",
            if self.animated { "a" } else { "" },
            self.name,
            self.id
        )
    }
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub struct RoleColors {
    #[serde(default)]
    pub primary_color: i64,
    #[serde(default)]
    pub secondary_color: Option<i64>,
    #[serde(default)]
    pub tertiary_color: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleStyle {
    Solid,
    Gradient,
    Holographic,
}

impl RoleStyle {
    #[must_use]
    pub const fn defaults(
        self,
        solid: i64,
    ) -> (i64, Option<i64>, Option<i64>) {
        match self {
            Self::Solid => (solid, None, None),
            Self::Gradient => (0x9E6BFF, Some(0x9FC1FF), None),
            Self::Holographic => {
                (0xA9C9FF, Some(0xFFBBEC), Some(0xFFC3A0))
            }
        }
    }

    #[must_use]
    pub const fn of(
        secondary: Option<i64>,
        tertiary: Option<i64>,
    ) -> Self {
        match (secondary, tertiary) {
            (_, Some(_)) => Self::Holographic,
            (Some(_), None) => Self::Gradient,
            _ => Self::Solid,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Role {
    pub id: Id<RoleMarker>,

    #[serde(default)]
    pub colors: RoleColors,
    pub name: String,

    #[serde(default)]
    pub color: i64,
    #[serde(default)]
    pub position: i32,

    #[serde(default)]
    pub icon: Option<String>,

    #[serde(default)]
    pub unicode_emoji: Option<String>,

    #[serde(default)]
    pub managed: bool,

    #[serde(default)]
    pub hoist: bool,

    #[serde(default)]
    pub mentionable: bool,

    #[serde(
        default,
        deserialize_with = "super::permissions::deserialize_bits"
    )]
    pub permissions: super::Permissions,
}
