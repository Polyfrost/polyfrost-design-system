use polyfrost_design::ControllerButton;
use polyfrost_design::ControllerButton as B;
use polyfrost_design::controller::STICK_DEADZONE;
use polyfrost_design::controller::input::{RawInput, Stick};
use polyfrost_design::controller::sony::{Bus, PadState, diff, diff_reports, parse, supported};

const DUALSENSE: u16 = 0x0ce6;
const DS4: u16 = 0x05c4;

fn report(id: u8, len: usize, bytes: &[(usize, u8)]) -> Vec<u8> {
    let mut report = vec![0u8; len];
    report[0] = id;
    for &(at, value) in bytes {
        report[at] = value;
    }
    report
}

fn centred(base: usize, hat_at: usize) -> Vec<(usize, u8)> {
    vec![
        (base, 0x80),
        (base + 1, 0x80),
        (base + 2, 0x80),
        (base + 3, 0x80),
        (hat_at, 0x08),
    ]
}

fn buttons(state: &PadState) -> Vec<ControllerButton> {
    ControllerButton::ALL
        .into_iter()
        .filter(|button| state.pressed(*button))
        .collect()
}

fn near(value: f32, expected: f32) -> bool {
    (value - expected).abs() < 0.02
}

#[test]
fn idle_bluetooth_simple_sample_is_neutral() {
    let mut idle = vec![0x01, 0x82, 0x86, 0x80, 0x85, 0x08, 0x00, 0x20, 0x00, 0x00];
    idle.resize(78, 0);
    let state = parse(&idle, DUALSENSE, Bus::Bluetooth).unwrap();
    assert!(buttons(&state).is_empty());
    assert!(state.left.0.hypot(state.left.1) < STICK_DEADZONE);
    assert!(state.left.1 < 0.0);
    assert!(state.right.0.hypot(state.right.1) < STICK_DEADZONE);
    assert_eq!(state.triggers, (0.0, 0.0));
}

#[test]
fn bluetooth_simple_layout_reads_every_field() {
    let mut bytes = centred(1, 5);
    bytes.extend([
        (1, 0x00),
        (2, 0x00),
        (3, 0xff),
        (4, 0xff),
        (5, 0x32),
        (6, 0x21),
        (7, 0x01),
        (8, 0xff),
        (9, 0x80),
    ]);
    let state = parse(&report(0x01, 78, &bytes), DUALSENSE, Bus::Bluetooth).unwrap();
    assert_eq!(
        buttons(&state),
        vec![B::South, B::West, B::LeftBumper, B::Start, B::DpadRight]
    );
    assert!(near(state.left.0, -1.0));
    assert!(near(state.left.1, 1.0));
    assert!(near(state.right.0, 1.0));
    assert!(near(state.right.1, -1.0));
    assert!(near(state.triggers.0, 1.0));
    assert!(near(state.triggers.1, 0.5));
}

#[test]
fn dualsense_usb_layout_moves_triggers_before_buttons() {
    let mut bytes = centred(1, 8);
    bytes.extend([(5, 0xff), (6, 0x00), (7, 0x5c), (8, 0xc8), (9, 0x90)]);
    let state = parse(&report(0x01, 64, &bytes), DUALSENSE, Bus::Usb).unwrap();
    assert_eq!(
        buttons(&state),
        vec![B::East, B::North, B::Back, B::RightStick]
    );
    assert!(near(state.triggers.0, 1.0));
    assert_eq!(state.triggers.1, 0.0);
}

#[test]
fn dualsense_bluetooth_full_report_is_shifted_by_one() {
    let mut bytes = centred(2, 9);
    bytes.extend([(2, 0xff), (6, 0x40), (9, 0x28), (10, 0x02)]);
    let state = parse(&report(0x31, 78, &bytes), DUALSENSE, Bus::Bluetooth).unwrap();
    assert_eq!(buttons(&state), vec![B::South, B::RightBumper]);
    assert!(near(state.left.0, 1.0));
    assert!(near(state.triggers.0, 0.25));
}

#[test]
fn ds4_usb_report_uses_the_simple_layout() {
    let mut bytes = centred(1, 5);
    bytes.extend([(5, 0x88), (6, 0x10), (8, 0x00), (9, 0xff)]);
    let state = parse(&report(0x01, 64, &bytes), DS4, Bus::Usb).unwrap();
    assert_eq!(buttons(&state), vec![B::North, B::Back]);
    assert!(near(state.triggers.1, 1.0));
}

#[test]
fn ds4_bluetooth_full_report_is_shifted_by_two() {
    let mut bytes = centred(3, 7);
    bytes.extend([(4, 0x00), (7, 0x44), (8, 0x40)]);
    let state = parse(&report(0x11, 78, &bytes), 0x09cc, Bus::Bluetooth).unwrap();
    assert_eq!(buttons(&state), vec![B::East, B::LeftStick, B::DpadDown]);
    assert!(near(state.left.1, 1.0));
}

#[test]
fn dualsense_with_unknown_bus_goes_by_length() {
    let mut usb = centred(1, 8);
    usb.push((8, 0x28));
    let state = parse(&report(0x01, 64, &usb), 0x0df2, Bus::Unknown).unwrap();
    assert_eq!(buttons(&state), vec![B::South]);
    let mut simple = centred(1, 5);
    simple.push((5, 0x28));
    let state = parse(&report(0x01, 78, &simple), 0x0df2, Bus::Unknown).unwrap();
    assert_eq!(buttons(&state), vec![B::South]);
}

#[test]
fn hat_covers_diagonals_and_release() {
    let hat = |value: u8| {
        let mut bytes = centred(1, 5);
        bytes.push((5, value));
        buttons(&parse(&report(0x01, 78, &bytes), DUALSENSE, Bus::Bluetooth).unwrap())
    };
    assert_eq!(hat(0), vec![B::DpadUp]);
    assert_eq!(hat(1), vec![B::DpadUp, B::DpadRight]);
    assert_eq!(hat(3), vec![B::DpadDown, B::DpadRight]);
    assert_eq!(hat(4), vec![B::DpadDown]);
    assert_eq!(hat(5), vec![B::DpadDown, B::DpadLeft]);
    assert_eq!(hat(6), vec![B::DpadLeft]);
    assert_eq!(hat(7), vec![B::DpadUp, B::DpadLeft]);
    assert!(hat(8).is_empty());
    assert!(hat(0x0f).is_empty());
}

#[test]
fn rejects_foreign_or_short_reports() {
    assert_eq!(parse(&report(0x01, 78, &[]), 0x1234, Bus::Usb), None);
    assert_eq!(parse(&report(0x05, 78, &[]), DUALSENSE, Bus::Usb), None);
    assert_eq!(parse(&[0x01, 0x80, 0x80], DUALSENSE, Bus::Bluetooth), None);
    assert_eq!(parse(&[], DS4, Bus::Usb), None);
    assert!(supported(0x0ba0));
    assert!(!supported(0x0000));
}

#[test]
fn diff_emits_the_same_inputs_as_gilrs() {
    let previous = PadState::default();
    let mut next = PadState {
        left: (0.0, 1.0),
        triggers: (0.0, 0.75),
        ..PadState::default()
    };
    next.set(B::South, true);
    next.set(B::DpadUp, true);
    let mut out = Vec::new();
    diff(&previous, &next, &mut out);
    assert_eq!(
        out,
        vec![
            RawInput::Button {
                button: B::South,
                pressed: true
            },
            RawInput::Button {
                button: B::DpadUp,
                pressed: true
            },
            RawInput::stick(Stick::Left, true, 1.0),
            RawInput::Trigger {
                button: B::RightTrigger,
                value: 0.75
            },
        ]
    );
    assert!(matches!(
        out[2],
        RawInput::Axis { vertical: true, value, .. } if value < 0.0
    ));

    let mut released = Vec::new();
    diff(&next, &previous, &mut released);
    assert!(released.contains(&RawInput::Button {
        button: B::South,
        pressed: false
    }));
    let mut same = Vec::new();
    diff(&next, &next, &mut same);
    assert!(same.is_empty());
}

#[test]
fn set_presses_and_releases_one_button() {
    let mut state = PadState::default();
    state.set(B::North, true);
    state.set(B::Start, true);
    state.set(B::North, false);
    assert_eq!(buttons(&state), vec![B::Start]);
}

#[test]
fn every_buffered_report_is_diffed_in_order() {
    let mut pressed = PadState::default();
    pressed.set(B::South, true);
    let released = PadState::default();
    let mut last = PadState::default();
    let mut out = Vec::new();
    diff_reports(&mut last, &[pressed, released], true, &mut out);
    assert_eq!(
        out,
        vec![
            RawInput::Button {
                button: B::South,
                pressed: true,
            },
            RawInput::Button {
                button: B::South,
                pressed: false,
            },
        ]
    );
    assert_eq!(last, released);
}

#[test]
fn unfocused_reports_only_track_the_state() {
    let mut pressed = PadState::default();
    pressed.set(B::South, true);
    let mut last = PadState::default();
    let mut out = Vec::new();
    diff_reports(&mut last, &[pressed], false, &mut out);
    assert!(out.is_empty());
    assert_eq!(last, pressed);
}
