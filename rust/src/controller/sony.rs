use crate::ControllerButton;
use crate::controller::input::{RawInput, Stick};

pub const SONY_VENDOR: u16 = 0x054c;
pub const DS4_PRODUCTS: [u16; 3] = [0x05c4, 0x09cc, 0x0ba0];
pub const DUALSENSE_PRODUCTS: [u16; 2] = [0x0ce6, 0x0df2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bus {
    Usb,
    Bluetooth,
    Unknown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadState {
    pub buttons: u32,
    pub left: (f32, f32),
    pub right: (f32, f32),
    pub triggers: (f32, f32),
}

impl PadState {
    pub fn pressed(&self, button: ControllerButton) -> bool {
        self.buttons & bit(button) != 0
    }

    pub fn set(&mut self, button: ControllerButton, pressed: bool) {
        if pressed {
            self.buttons |= bit(button);
        } else {
            self.buttons &= !bit(button);
        }
    }
}

pub fn supported(product: u16) -> bool {
    DS4_PRODUCTS.contains(&product) || DUALSENSE_PRODUCTS.contains(&product)
}

fn bit(button: ControllerButton) -> u32 {
    ControllerButton::ALL
        .iter()
        .position(|candidate| *candidate == button)
        .map_or(0, |index| 1 << index)
}

#[derive(Clone, Copy)]
struct Layout {
    sticks: usize,
    face: usize,
    shoulders: usize,
    triggers: usize,
}

const fn simple(base: usize) -> Layout {
    Layout {
        sticks: base,
        face: base + 4,
        shoulders: base + 5,
        triggers: base + 7,
    }
}

const fn dualsense(base: usize) -> Layout {
    Layout {
        sticks: base,
        face: base + 7,
        shoulders: base + 8,
        triggers: base + 4,
    }
}

const DUALSENSE_USB_LEN: usize = 64;

fn layout(report: &[u8], product: u16, bus: Bus) -> Option<Layout> {
    let id = *report.first()?;
    let is_dualsense = DUALSENSE_PRODUCTS.contains(&product);
    if !is_dualsense && !DS4_PRODUCTS.contains(&product) {
        return None;
    }
    match (id, is_dualsense) {
        (0x01, false) => Some(simple(1)),
        (0x11, false) => Some(simple(3)),
        (0x31, true) => Some(dualsense(2)),
        (0x01, true) => {
            let usb = match bus {
                Bus::Usb => true,
                Bus::Bluetooth => false,
                Bus::Unknown => report.len() == DUALSENSE_USB_LEN,
            };
            Some(if usb { dualsense(1) } else { simple(1) })
        }
        _ => None,
    }
}

fn axis(raw: u8) -> f32 {
    ((f32::from(raw) - 128.0) / 127.0).clamp(-1.0, 1.0)
}

const FACE: [(u8, ControllerButton); 4] = [
    (0x10, ControllerButton::West),
    (0x20, ControllerButton::South),
    (0x40, ControllerButton::East),
    (0x80, ControllerButton::North),
];

const SHOULDERS: [(u8, ControllerButton); 6] = [
    (0x01, ControllerButton::LeftBumper),
    (0x02, ControllerButton::RightBumper),
    (0x10, ControllerButton::Back),
    (0x20, ControllerButton::Start),
    (0x40, ControllerButton::LeftStick),
    (0x80, ControllerButton::RightStick),
];

fn hat(value: u8) -> &'static [ControllerButton] {
    use ControllerButton::{DpadDown, DpadLeft, DpadRight, DpadUp};
    match value {
        0 => &[DpadUp],
        1 => &[DpadUp, DpadRight],
        2 => &[DpadRight],
        3 => &[DpadDown, DpadRight],
        4 => &[DpadDown],
        5 => &[DpadDown, DpadLeft],
        6 => &[DpadLeft],
        7 => &[DpadUp, DpadLeft],
        _ => &[],
    }
}

pub fn parse(report: &[u8], product: u16, bus: Bus) -> Option<PadState> {
    let layout = layout(report, product, bus)?;
    let end = layout
        .sticks
        .max(layout.face)
        .max(layout.shoulders)
        .max(layout.triggers + 1);
    if report.len() <= end {
        return None;
    }
    let face = report[layout.face];
    let shoulders = report[layout.shoulders];
    let mut buttons = hat(face & 0x0f)
        .iter()
        .fold(0, |bits, button| bits | bit(*button));
    for (mask, button) in FACE {
        if face & mask != 0 {
            buttons |= bit(button);
        }
    }
    for (mask, button) in SHOULDERS {
        if shoulders & mask != 0 {
            buttons |= bit(button);
        }
    }
    let stick = |at: usize| (axis(report[at]), -axis(report[at + 1]));
    Some(PadState {
        buttons,
        left: stick(layout.sticks),
        right: stick(layout.sticks + 2),
        triggers: (
            f32::from(report[layout.triggers]) / 255.0,
            f32::from(report[layout.triggers + 1]) / 255.0,
        ),
    })
}

pub fn diff(previous: &PadState, next: &PadState, out: &mut Vec<RawInput>) {
    for button in ControllerButton::ALL {
        if matches!(
            button,
            ControllerButton::LeftTrigger | ControllerButton::RightTrigger
        ) {
            continue;
        }
        let pressed = next.pressed(button);
        if pressed != previous.pressed(button) {
            out.push(RawInput::Button { button, pressed });
        }
    }
    let axes = [
        (Stick::Left, false, previous.left.0, next.left.0),
        (Stick::Left, true, previous.left.1, next.left.1),
        (Stick::Right, false, previous.right.0, next.right.0),
        (Stick::Right, true, previous.right.1, next.right.1),
    ];
    for (stick, vertical, before, after) in axes {
        if before != after {
            out.push(RawInput::stick(stick, vertical, after));
        }
    }
    let triggers = [
        (
            ControllerButton::LeftTrigger,
            previous.triggers.0,
            next.triggers.0,
        ),
        (
            ControllerButton::RightTrigger,
            previous.triggers.1,
            next.triggers.1,
        ),
    ];
    for (button, before, after) in triggers {
        if before != after {
            out.push(RawInput::Trigger {
                button,
                value: after,
            });
        }
    }
}

pub fn diff_reports(
    last: &mut PadState,
    reports: &[PadState],
    focused: bool,
    out: &mut Vec<RawInput>,
) {
    for state in reports {
        if focused {
            diff(last, state, out);
        }
        *last = *state;
    }
}
