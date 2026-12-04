#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::duration;
use crate::focus::{GAP, RING, RING_HIGH_CONTRAST};

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Prefs {
    pub animations_enabled: bool,
    pub reduced_motion: bool,
    pub reduce_transparency: bool,
    pub high_contrast: bool,
    pub ui_scale: f32,
}

impl Prefs {
    pub const DEFAULT: Prefs = Prefs {
        animations_enabled: true,
        reduced_motion: false,
        reduce_transparency: false,
        high_contrast: false,
        ui_scale: 1.0,
    };

    pub const fn merge_os(self, os: OsPrefs) -> Self {
        Self {
            reduced_motion: self.reduced_motion || os.reduced_motion,
            reduce_transparency: self.reduce_transparency || os.reduce_transparency,
            high_contrast: self.high_contrast || os.high_contrast,
            ..self
        }
    }

    pub const fn motion(&self) -> Motion {
        Motion {
            enabled: self.animations_enabled,
            reduced: self.reduced_motion,
        }
    }
}

impl Default for Prefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct OsPrefs {
    pub reduced_motion: bool,
    pub reduce_transparency: bool,
    pub high_contrast: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Transition {
    Full,
    Fade(u64),
    Instant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Motion {
    pub enabled: bool,
    pub reduced: bool,
}

impl Motion {
    pub const fn snaps(self) -> bool {
        !self.enabled || self.reduced
    }

    pub const fn duration(self, ms: u64) -> u64 {
        if self.snaps() { 0 } else { ms }
    }

    pub const fn enter(self) -> Transition {
        if !self.enabled {
            Transition::Instant
        } else if self.reduced {
            Transition::Fade(duration::STANDARD_MS)
        } else {
            Transition::Full
        }
    }

    pub const fn exit(self) -> Transition {
        self.enter()
    }
}

impl Default for Motion {
    fn default() -> Self {
        Prefs::DEFAULT.motion()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingSpec {
    pub width: f32,
    pub gap: f32,
}

impl RingSpec {
    pub const fn outset(self) -> f32 {
        self.gap + self.width
    }
}

pub const fn focus_ring(prefs: &Prefs, high_contrast: bool) -> RingSpec {
    RingSpec {
        width: if prefs.high_contrast || high_contrast {
            RING_HIGH_CONTRAST
        } else {
            RING
        },
        gap: GAP,
    }
}

pub fn concentric(radius: f32, offset: f32) -> f32 {
    if radius > 0.0 { radius + offset } else { 0.0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum InputMode {
    Keyboard,
    Controller,
    Pointer,
}

impl InputMode {
    pub const fn id(self) -> &'static str {
        match self {
            InputMode::Keyboard => "keyboard",
            InputMode::Controller => "controller",
            InputMode::Pointer => "pointer",
        }
    }
}

pub const fn focus_visible(mode: InputMode, text_field: bool) -> bool {
    match mode {
        InputMode::Keyboard | InputMode::Controller => true,
        InputMode::Pointer => text_field,
    }
}
