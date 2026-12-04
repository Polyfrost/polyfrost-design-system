use std::time::Duration;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::controller::input::Device;
use crate::spatial::Direction;

#[cfg(all(windows, feature = "hid"))]
pub mod hid;
pub mod input;
pub mod nav;
pub mod sony;

pub const STICK_DEADZONE: f32 = 0.12;
pub const TRIGGER_THRESHOLD: f32 = 0.5;
pub const REPEAT_DELAY_MS: u64 = 500;
pub const REPEAT_INTERVAL_MS: u64 = 150;
pub const CONFIRM: ControllerButton = ControllerButton::South;
pub const CANCEL: ControllerButton = ControllerButton::East;
pub const FALLBACK_FAMILY: ControllerFamily = ControllerFamily::Xbox;
pub const VIRTUAL_GAMEPADS: [(u16, u16); 1] = [(0x28de, 0x11ff)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ControllerButton {
    South,
    East,
    West,
    North,
    LeftBumper,
    RightBumper,
    LeftTrigger,
    RightTrigger,
    Start,
    Back,
    LeftStick,
    RightStick,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
}

impl ControllerButton {
    pub const ALL: [ControllerButton; 16] = [
        ControllerButton::South,
        ControllerButton::East,
        ControllerButton::West,
        ControllerButton::North,
        ControllerButton::LeftBumper,
        ControllerButton::RightBumper,
        ControllerButton::LeftTrigger,
        ControllerButton::RightTrigger,
        ControllerButton::Start,
        ControllerButton::Back,
        ControllerButton::LeftStick,
        ControllerButton::RightStick,
        ControllerButton::DpadUp,
        ControllerButton::DpadDown,
        ControllerButton::DpadLeft,
        ControllerButton::DpadRight,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ControllerButton::South => "South",
            ControllerButton::East => "East",
            ControllerButton::West => "West",
            ControllerButton::North => "North",
            ControllerButton::LeftBumper => "LeftBumper",
            ControllerButton::RightBumper => "RightBumper",
            ControllerButton::LeftTrigger => "LeftTrigger",
            ControllerButton::RightTrigger => "RightTrigger",
            ControllerButton::Start => "Start",
            ControllerButton::Back => "Back",
            ControllerButton::LeftStick => "LeftStick",
            ControllerButton::RightStick => "RightStick",
            ControllerButton::DpadUp => "DpadUp",
            ControllerButton::DpadDown => "DpadDown",
            ControllerButton::DpadLeft => "DpadLeft",
            ControllerButton::DpadRight => "DpadRight",
        }
    }

    pub fn from_id(id: &str) -> Option<ControllerButton> {
        ControllerButton::ALL.into_iter().find(|b| b.id() == id)
    }

    pub const fn action(self) -> Option<ControllerAction> {
        Some(match self {
            ControllerButton::South => ControllerAction::Activate,
            ControllerButton::East => ControllerAction::Back,
            ControllerButton::West => ControllerAction::Options,
            ControllerButton::North => ControllerAction::Toggle,
            ControllerButton::LeftBumper => ControllerAction::PreviousSection,
            ControllerButton::RightBumper => ControllerAction::NextSection,
            ControllerButton::LeftTrigger => ControllerAction::DecrementLarge,
            ControllerButton::RightTrigger => ControllerAction::IncrementLarge,
            ControllerButton::Start => ControllerAction::Menu,
            ControllerButton::Back => ControllerAction::Shortcuts,
            ControllerButton::LeftStick
            | ControllerButton::RightStick
            | ControllerButton::DpadUp
            | ControllerButton::DpadDown
            | ControllerButton::DpadLeft
            | ControllerButton::DpadRight => return None,
        })
    }

    pub const fn axis(self) -> Option<ControllerAxis> {
        match self {
            ControllerButton::DpadUp
            | ControllerButton::DpadDown
            | ControllerButton::DpadLeft
            | ControllerButton::DpadRight => Some(ControllerAxis::Dpad),
            _ => None,
        }
    }

    pub const fn direction(self) -> Option<Direction> {
        match self {
            ControllerButton::DpadUp => Some(Direction::Up),
            ControllerButton::DpadDown => Some(Direction::Down),
            ControllerButton::DpadLeft => Some(Direction::Left),
            ControllerButton::DpadRight => Some(Direction::Right),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ControllerAxis {
    Dpad,
    LeftStick,
    RightStick,
}

impl ControllerAxis {
    pub const ALL: [ControllerAxis; 3] = [
        ControllerAxis::Dpad,
        ControllerAxis::LeftStick,
        ControllerAxis::RightStick,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ControllerAxis::Dpad => "Dpad",
            ControllerAxis::LeftStick => "LeftStick",
            ControllerAxis::RightStick => "RightStick",
        }
    }

    pub const fn action(self) -> ControllerAction {
        match self {
            ControllerAxis::Dpad | ControllerAxis::LeftStick => ControllerAction::MoveFocus,
            ControllerAxis::RightStick => ControllerAction::Scroll,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum ControllerAction {
    Activate,
    Back,
    Options,
    Toggle,
    PreviousSection,
    NextSection,
    DecrementLarge,
    IncrementLarge,
    Menu,
    Shortcuts,
    MoveFocus,
    Scroll,
}

impl ControllerAction {
    pub const fn id(self) -> &'static str {
        match self {
            ControllerAction::Activate => "activate",
            ControllerAction::Back => "back",
            ControllerAction::Options => "options",
            ControllerAction::Toggle => "toggle",
            ControllerAction::PreviousSection => "previous-section",
            ControllerAction::NextSection => "next-section",
            ControllerAction::DecrementLarge => "decrement-large",
            ControllerAction::IncrementLarge => "increment-large",
            ControllerAction::Menu => "menu",
            ControllerAction::Shortcuts => "shortcuts",
            ControllerAction::MoveFocus => "move-focus",
            ControllerAction::Scroll => "scroll",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum ControllerFamily {
    Xbox,
    #[cfg_attr(feature = "serde", serde(rename = "playstation"))]
    PlayStation,
    Nintendo,
    SteamDeck,
}

impl ControllerFamily {
    pub const ALL: [ControllerFamily; 4] = [
        ControllerFamily::Xbox,
        ControllerFamily::PlayStation,
        ControllerFamily::Nintendo,
        ControllerFamily::SteamDeck,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ControllerFamily::Xbox => "xbox",
            ControllerFamily::PlayStation => "playstation",
            ControllerFamily::Nintendo => "nintendo",
            ControllerFamily::SteamDeck => "steam-deck",
        }
    }

    pub const fn vendors(self) -> &'static [u16] {
        match self {
            ControllerFamily::Xbox => &[0x045e],
            ControllerFamily::PlayStation => &[0x054c],
            ControllerFamily::Nintendo => &[0x057e],
            ControllerFamily::SteamDeck => &[0x28de],
        }
    }

    pub const fn swaps_by_default(self) -> bool {
        matches!(self, ControllerFamily::Nintendo)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum ProductKind {
    #[cfg_attr(feature = "serde", serde(rename = "dualshock4"))]
    DualShock4,
    #[cfg_attr(feature = "serde", serde(rename = "dualsense"))]
    DualSense,
    #[cfg_attr(feature = "serde", serde(rename = "dualsense-edge"))]
    DualSenseEdge,
    SteamDeck,
}

impl ProductKind {
    pub const ALL: [ProductKind; 4] = [
        ProductKind::DualShock4,
        ProductKind::DualSense,
        ProductKind::DualSenseEdge,
        ProductKind::SteamDeck,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ProductKind::DualShock4 => "dualshock4",
            ProductKind::DualSense => "dualsense",
            ProductKind::DualSenseEdge => "dualsense-edge",
            ProductKind::SteamDeck => "steam-deck",
        }
    }

    pub const fn family(self) -> ControllerFamily {
        match self {
            ProductKind::DualShock4 | ProductKind::DualSense | ProductKind::DualSenseEdge => {
                ControllerFamily::PlayStation
            }
            ProductKind::SteamDeck => ControllerFamily::SteamDeck,
        }
    }

    pub const fn products(self) -> &'static [u16] {
        match self {
            ProductKind::DualShock4 => &[0x05c4, 0x09cc],
            ProductKind::DualSense => &[0x0ce6],
            ProductKind::DualSenseEdge => &[0x0df2],
            ProductKind::SteamDeck => &[0x1205],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum GlyphSetting {
    #[default]
    Auto,
    Xbox,
    #[cfg_attr(feature = "serde", serde(rename = "playstation"))]
    PlayStation,
    Nintendo,
    SteamDeck,
}

impl GlyphSetting {
    pub const ALL: [GlyphSetting; 5] = [
        GlyphSetting::Auto,
        GlyphSetting::Xbox,
        GlyphSetting::PlayStation,
        GlyphSetting::Nintendo,
        GlyphSetting::SteamDeck,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            GlyphSetting::Auto => "auto",
            GlyphSetting::Xbox => "xbox",
            GlyphSetting::PlayStation => "playstation",
            GlyphSetting::Nintendo => "nintendo",
            GlyphSetting::SteamDeck => "steam-deck",
        }
    }

    pub fn from_id(id: &str) -> Option<GlyphSetting> {
        GlyphSetting::ALL
            .into_iter()
            .find(|setting| setting.id() == id)
    }

    pub const fn family(self) -> Option<ControllerFamily> {
        match self {
            GlyphSetting::Auto => None,
            GlyphSetting::Xbox => Some(ControllerFamily::Xbox),
            GlyphSetting::PlayStation => Some(ControllerFamily::PlayStation),
            GlyphSetting::Nintendo => Some(ControllerFamily::Nintendo),
            GlyphSetting::SteamDeck => Some(ControllerFamily::SteamDeck),
        }
    }

    pub const fn resolve(self, detected: Option<ControllerFamily>) -> ControllerFamily {
        match (self.family(), detected) {
            (Some(family), _) | (None, Some(family)) => family,
            (None, None) => FALLBACK_FAMILY,
        }
    }
}

pub fn is_virtual(vendor: u16, product: u16) -> bool {
    VIRTUAL_GAMEPADS.contains(&(vendor, product))
}

pub fn family_from_ids(vendor: u16, product: u16) -> Option<ControllerFamily> {
    if is_virtual(vendor, product) {
        return None;
    }
    ControllerFamily::ALL
        .into_iter()
        .find(|family| family.vendors().contains(&vendor))
}

pub fn product_kind(vendor: u16, product: u16) -> Option<ProductKind> {
    let family = family_from_ids(vendor, product)?;
    ProductKind::ALL
        .into_iter()
        .find(|kind| kind.family() == family && kind.products().contains(&product))
}

pub const fn glyph(
    button: ControllerButton,
    family: ControllerFamily,
    kind: Option<ProductKind>,
) -> &'static str {
    use ControllerButton as B;
    use ControllerFamily as F;
    if let (B::Back, F::PlayStation, Some(ProductKind::DualShock4)) = (button, family, kind) {
        return "Share";
    }
    match (family, button) {
        (_, B::DpadUp) => "D-pad Up",
        (_, B::DpadDown) => "D-pad Down",
        (_, B::DpadLeft) => "D-pad Left",
        (_, B::DpadRight) => "D-pad Right",
        (F::Xbox, B::South) => "A",
        (F::Xbox, B::East) => "B",
        (F::Xbox, B::West) => "X",
        (F::Xbox, B::North) => "Y",
        (F::Xbox, B::LeftBumper) => "LB",
        (F::Xbox, B::RightBumper) => "RB",
        (F::Xbox, B::LeftTrigger) => "LT",
        (F::Xbox, B::RightTrigger) => "RT",
        (F::Xbox, B::Start) => "Menu",
        (F::Xbox, B::Back) => "View",
        (F::Xbox, B::LeftStick) => "LS",
        (F::Xbox, B::RightStick) => "RS",
        (F::PlayStation, B::South) => "Cross",
        (F::PlayStation, B::East) => "Circle",
        (F::PlayStation, B::West) => "Square",
        (F::PlayStation, B::North) => "Triangle",
        (F::PlayStation, B::LeftBumper) => "L1",
        (F::PlayStation, B::RightBumper) => "R1",
        (F::PlayStation, B::LeftTrigger) => "L2",
        (F::PlayStation, B::RightTrigger) => "R2",
        (F::PlayStation, B::Start) => "Options",
        (F::PlayStation, B::Back) => "Create",
        (F::PlayStation, B::LeftStick) => "L3",
        (F::PlayStation, B::RightStick) => "R3",
        (F::Nintendo, B::South) => "B",
        (F::Nintendo, B::East) => "A",
        (F::Nintendo, B::West) => "Y",
        (F::Nintendo, B::North) => "X",
        (F::Nintendo, B::LeftBumper) => "L",
        (F::Nintendo, B::RightBumper) => "R",
        (F::Nintendo, B::LeftTrigger) => "ZL",
        (F::Nintendo, B::RightTrigger) => "ZR",
        (F::Nintendo, B::Start) => "+",
        (F::Nintendo, B::Back) => "-",
        (F::Nintendo, B::LeftStick) => "LS",
        (F::Nintendo, B::RightStick) => "RS",
        (F::SteamDeck, B::South) => "A",
        (F::SteamDeck, B::East) => "B",
        (F::SteamDeck, B::West) => "X",
        (F::SteamDeck, B::North) => "Y",
        (F::SteamDeck, B::LeftBumper) => "L1",
        (F::SteamDeck, B::RightBumper) => "R1",
        (F::SteamDeck, B::LeftTrigger) => "L2",
        (F::SteamDeck, B::RightTrigger) => "R2",
        (F::SteamDeck, B::Start) => "Menu",
        (F::SteamDeck, B::Back) => "View",
        (F::SteamDeck, B::LeftStick) => "L3",
        (F::SteamDeck, B::RightStick) => "R3",
    }
}

pub const fn swap_confirm_cancel(family: ControllerFamily, user: Option<bool>) -> bool {
    match user {
        Some(swap) => swap,
        None => family.swaps_by_default(),
    }
}

pub const fn confirm_button(swap: bool) -> ControllerButton {
    if swap { CANCEL } else { CONFIRM }
}

pub const fn cancel_button(swap: bool) -> ControllerButton {
    if swap { CONFIRM } else { CANCEL }
}

pub fn stick_direction(x: f32, y: f32) -> Option<Direction> {
    if x.hypot(y) < STICK_DEADZONE {
        return None;
    }
    Some(if x.abs() > y.abs() {
        if x > 0.0 {
            Direction::Right
        } else {
            Direction::Left
        }
    } else if y > 0.0 {
        Direction::Down
    } else {
        Direction::Up
    })
}

pub fn repeat_count(held: Duration) -> u32 {
    let delay = Duration::from_millis(REPEAT_DELAY_MS);
    if held < delay {
        return 0;
    }
    let extra = (held - delay).as_millis() / u128::from(REPEAT_INTERVAL_MS);
    u32::try_from(extra + 1).unwrap_or(u32::MAX)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyphs {
    pub family: ControllerFamily,
    pub kind: Option<ProductKind>,
    pub swap: bool,
}

impl Glyphs {
    pub fn resolve(setting: GlyphSetting, swap: Option<bool>, device: Option<Device>) -> Self {
        let detected = device.and_then(|device| device.family);
        let family = setting.resolve(detected);
        let kind = device
            .and_then(|device| device.kind)
            .filter(|kind| kind.family() == family);
        Self {
            family,
            kind,
            swap: swap_confirm_cancel(detected.unwrap_or(family), swap),
        }
    }

    pub const fn button(&self, button: PromptButton) -> ControllerButton {
        match button {
            PromptButton::Confirm => confirm_button(self.swap),
            PromptButton::Cancel => cancel_button(self.swap),
            PromptButton::Button(button) => button,
        }
    }

    pub const fn label(&self, button: PromptButton) -> &'static str {
        glyph(self.button(button), self.family, self.kind)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptButton {
    Confirm,
    Cancel,
    Button(ControllerButton),
}
