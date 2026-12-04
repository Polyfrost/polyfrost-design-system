#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::themes::{DARK, LIGHT};
use crate::{Color, Scheme, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Palette {
    #[cfg_attr(feature = "serde", serde(default))]
    pub light: bool,
    pub page: Color,
    pub page_elevated: Color,
    pub card: Color,
    pub component: Color,
    pub border: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub accent: Color,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub danger: Option<Color>,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub success: Option<Color>,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub warning: Option<Color>,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub info: Option<Color>,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub border_control: Option<Color>,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub on_accent: Option<Color>,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub focus_ring: Option<Color>,
}

impl Palette {
    pub fn with_defaults(self) -> Self {
        let fallback = Palette::from(if self.light { &LIGHT } else { &DARK });
        Self {
            danger: self.danger.or(fallback.danger),
            success: self.success.or(fallback.success),
            warning: self.warning.or(fallback.warning),
            info: self.info.or(fallback.info),
            border_control: self.border_control.or(fallback.border_control),
            on_accent: self.on_accent.or(fallback.on_accent),
            focus_ring: self.focus_ring.or(fallback.focus_ring),
            ..self
        }
    }
}

impl From<&Theme> for Palette {
    fn from(theme: &Theme) -> Self {
        let c = &theme.colors;
        Self {
            light: theme.scheme == Scheme::Light,
            page: c.bg_page,
            page_elevated: c.bg_chrome,
            card: c.bg_surface,
            component: c.bg_control,
            border: c.border_subtle,
            text: c.text_primary,
            text_secondary: c.text_secondary,
            accent: c.accent_solid,
            danger: Some(c.status_danger_text),
            success: Some(c.status_success_text),
            warning: Some(c.status_warning_text),
            info: Some(c.status_info_text),
            border_control: Some(c.border_control),
            on_accent: Some(c.accent_on_solid),
            focus_ring: Some(c.accent_ring),
        }
    }
}
