mod a11y;
mod announce;
mod color;
#[rustfmt::skip]
mod generated;
mod helpers;
#[cfg(feature = "os-prefs")]
mod os;
mod palette;
mod prefs;
mod types;

pub mod controller;
#[cfg(feature = "freya-0_5")]
pub mod freya;
pub mod spatial;
#[cfg(feature = "serde")]
pub mod theme;

pub use a11y::{A11yRole, A11yState, Check, Range, TOOLTIP_DELAY_MS, describe};
pub use announce::Announcer;
pub use color::Color;
pub use controller::{
    ControllerAction, ControllerAxis, ControllerButton, ControllerFamily, GlyphSetting, ProductKind,
};
pub use generated::foundation::*;
pub use generated::primitives;
pub use generated::themes::{self, Colors, Contrast, Scheme, Shadows, Style, Theme};
pub use generated::typography::*;
pub use helpers::{on_color, rounded, with_alpha};
#[cfg(feature = "os-prefs")]
pub use os::OsWatch;
pub use palette::Palette;
pub use prefs::{
    InputMode, Motion, OsPrefs, Prefs, RingSpec, Transition, concentric, focus_ring, focus_visible,
};
pub use types::{ControlSize, CubicBezier, ShadowLayer, TypeRole};
