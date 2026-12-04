use std::time::{Duration, Instant};

use polyfrost_design::ControllerButton;
use polyfrost_design::controller::input::{
    ControllerEvent, Device, EventQueue, InputState, JITTER, Pump, RawInput, Source, Stick, TICK,
    jitter_drops, scroll_vector,
};
use polyfrost_design::controller::{
    REPEAT_DELAY_MS, REPEAT_INTERVAL_MS, STICK_DEADZONE, TRIGGER_THRESHOLD,
};
use polyfrost_design::spatial::Direction;
use polyfrost_design::{ControllerFamily, ProductKind};

fn feed(state: &mut InputState, input: RawInput, now: Instant) -> Vec<ControllerEvent> {
    let mut out = Vec::new();
    state.feed(input, now, &mut out);
    out
}

fn tick(state: &mut InputState, now: Instant) -> Vec<ControllerEvent> {
    let mut out = Vec::new();
    state.tick(now, &mut out);
    out
}

fn press(button: ControllerButton) -> RawInput {
    RawInput::Button {
        button,
        pressed: true,
    }
}

fn release(button: ControllerButton) -> RawInput {
    RawInput::Button {
        button,
        pressed: false,
    }
}

fn left(vertical: bool, value: f32) -> RawInput {
    RawInput::Axis {
        stick: Stick::Left,
        vertical,
        value,
    }
}

fn right(vertical: bool, value: f32) -> RawInput {
    RawInput::Axis {
        stick: Stick::Right,
        vertical,
        value,
    }
}

#[cfg(feature = "gilrs")]
mod gilrs_mapping {
    use gilrs::{Axis, Button};
    use polyfrost_design::ControllerButton;
    use polyfrost_design::controller::input::{map_axis, map_button};

    use super::{left, right};

    #[test]
    fn gilrs_buttons_map_to_design_buttons() {
        assert_eq!(map_button(Button::South), Some(ControllerButton::South));
        assert_eq!(
            map_button(Button::LeftTrigger),
            Some(ControllerButton::LeftBumper)
        );
        assert_eq!(
            map_button(Button::RightTrigger2),
            Some(ControllerButton::RightTrigger)
        );
        assert_eq!(map_button(Button::Select), Some(ControllerButton::Back));
        assert_eq!(
            map_button(Button::DPadLeft),
            Some(ControllerButton::DpadLeft)
        );
        assert_eq!(map_button(Button::Mode), None);
        assert_eq!(map_button(Button::Unknown), None);
    }

    #[test]
    fn stick_y_is_flipped_to_screen_down() {
        assert_eq!(map_axis(Axis::LeftStickY, 0.8), Some(left(true, -0.8)));
        assert_eq!(map_axis(Axis::RightStickX, 0.5), Some(right(false, 0.5)));
        assert_eq!(map_axis(Axis::LeftZ, 1.0), None);
    }
}

#[test]
fn raw_stick_input_flips_only_the_vertical_axis() {
    assert_eq!(RawInput::stick(Stick::Left, true, 0.8), left(true, -0.8));
    assert_eq!(RawInput::stick(Stick::Right, false, 0.5), right(false, 0.5));
}

#[test]
fn device_family_comes_from_ids() {
    let pad = Device::from_ids(Some(0x054c), Some(0x05c4));
    assert_eq!(pad.family, Some(ControllerFamily::PlayStation));
    assert_eq!(pad.kind, Some(ProductKind::DualShock4));
    let steam = Device::from_ids(Some(0x28de), Some(0x11ff));
    assert_eq!(steam, Device::default());
    assert_eq!(Device::from_ids(None, None), Device::default());
}

#[test]
fn action_buttons_fire_once_on_press() {
    let mut state = InputState::default();
    let now = Instant::now();
    assert_eq!(
        feed(&mut state, press(ControllerButton::South), now),
        vec![ControllerEvent::Button(ControllerButton::South)]
    );
    assert!(feed(&mut state, release(ControllerButton::South), now).is_empty());
    assert!(tick(&mut state, now + Duration::from_secs(2)).is_empty());
}

#[test]
fn dpad_moves_then_repeats_on_schedule() {
    let mut state = InputState::default();
    let start = Instant::now();
    assert_eq!(
        feed(&mut state, press(ControllerButton::DpadDown), start),
        vec![ControllerEvent::Move(Direction::Down)]
    );
    let before = start + Duration::from_millis(REPEAT_DELAY_MS - 1);
    assert!(tick(&mut state, before).is_empty());
    let first = start + Duration::from_millis(REPEAT_DELAY_MS);
    assert_eq!(
        tick(&mut state, first),
        vec![ControllerEvent::Move(Direction::Down)]
    );
    assert!(tick(&mut state, first + Duration::from_millis(10)).is_empty());
    let second = first + Duration::from_millis(REPEAT_INTERVAL_MS);
    assert_eq!(
        tick(&mut state, second),
        vec![ControllerEvent::Move(Direction::Down)]
    );
    assert!(feed(&mut state, release(ControllerButton::DpadDown), second).is_empty());
    assert!(tick(&mut state, second + Duration::from_secs(1)).is_empty());
}

#[test]
fn newest_dpad_press_wins_and_release_falls_back() {
    let mut state = InputState::default();
    let now = Instant::now();
    feed(&mut state, press(ControllerButton::DpadDown), now);
    assert_eq!(
        feed(&mut state, press(ControllerButton::DpadRight), now),
        vec![ControllerEvent::Move(Direction::Right)]
    );
    assert_eq!(
        feed(&mut state, release(ControllerButton::DpadRight), now),
        vec![ControllerEvent::Move(Direction::Down)]
    );
}

#[test]
fn left_stick_respects_deadzone() {
    let mut state = InputState::default();
    let now = Instant::now();
    assert!(feed(&mut state, left(false, STICK_DEADZONE * 0.5), now).is_empty());
    assert_eq!(
        feed(&mut state, left(false, 0.9), now),
        vec![ControllerEvent::StickMove(Direction::Right)]
    );
    assert!(feed(&mut state, left(false, 0.95), now).is_empty());
    assert!(feed(&mut state, left(false, 0.0), now).is_empty());
    assert_eq!(
        feed(&mut state, left(true, -0.9), now),
        vec![ControllerEvent::StickMove(Direction::Up)]
    );
}

#[test]
fn triggers_fire_when_crossing_threshold() {
    let mut state = InputState::default();
    let now = Instant::now();
    let trigger = |value| RawInput::Trigger {
        button: ControllerButton::LeftTrigger,
        value,
    };
    assert!(feed(&mut state, trigger(TRIGGER_THRESHOLD - 0.1), now).is_empty());
    assert_eq!(
        feed(&mut state, trigger(TRIGGER_THRESHOLD + 0.1), now),
        vec![ControllerEvent::Button(ControllerButton::LeftTrigger)]
    );
    assert!(feed(&mut state, trigger(1.0), now).is_empty());
    assert!(feed(&mut state, trigger(0.0), now).is_empty());
    assert_eq!(
        feed(&mut state, trigger(1.0), now),
        vec![ControllerEvent::Button(ControllerButton::LeftTrigger)]
    );
}

#[test]
fn scroll_vector_rescales_past_deadzone() {
    assert_eq!(scroll_vector(0.05, 0.05), None);
    let (x, y) = scroll_vector(0.0, 1.0).unwrap();
    assert!(x.abs() < f32::EPSILON);
    assert!((y - 1.0).abs() < 1e-5);
    let (_, half) = scroll_vector(0.0, 0.5).unwrap();
    assert!(half > 0.0 && half < 0.5);
}

#[test]
fn right_stick_scrolls_once_per_tick() {
    let mut state = InputState::default();
    let now = Instant::now();
    assert!(feed(&mut state, right(true, 1.0), now).is_empty());
    assert!(matches!(
        tick(&mut state, now)[..],
        [ControllerEvent::Scroll { y, .. }] if y > 0.9
    ));
    assert!(tick(&mut state, now + TICK / 2).is_empty());
    assert_eq!(tick(&mut state, now + TICK).len(), 1);
    feed(&mut state, right(true, 0.0), now + TICK);
    assert!(tick(&mut state, now + TICK * 3).is_empty());
}

fn pad() -> Device {
    Device::from_ids(Some(0x054c), Some(0x0ce6))
}

#[test]
fn unfocused_input_is_dropped() {
    let mut pump = Pump::default();
    let now = Instant::now();
    let mut out = Vec::new();
    pump.set_focused(false);
    pump.input(
        Source::Hid(0x0ce6),
        pad,
        press(ControllerButton::South),
        now,
        &mut out,
    );
    pump.tick(now, &mut out);
    assert!(out.is_empty());
    pump.set_focused(true);
    pump.input(
        Source::Hid(0x0ce6),
        pad,
        press(ControllerButton::South),
        now,
        &mut out,
    );
    assert_eq!(
        out,
        vec![
            ControllerEvent::Device(Some(pad())),
            ControllerEvent::Button(ControllerButton::South),
        ]
    );
}

#[test]
fn losing_focus_stops_held_repeats() {
    let mut pump = Pump::default();
    let start = Instant::now();
    let mut out = Vec::new();
    pump.input(
        Source::Gilrs(0),
        Device::default,
        press(ControllerButton::DpadDown),
        start,
        &mut out,
    );
    out.clear();
    pump.set_focused(false);
    pump.set_focused(true);
    pump.tick(start + Duration::from_secs(2), &mut out);
    assert!(out.is_empty());
}

#[test]
fn switching_pads_reports_the_new_device_once() {
    let mut pump = Pump::default();
    let now = Instant::now();
    let mut out = Vec::new();
    pump.connected(Source::Gilrs(0), Device::default(), &mut out);
    pump.connected(Source::Hid(0x0ce6), pad(), &mut out);
    assert_eq!(out, vec![ControllerEvent::Device(Some(Device::default()))]);
    out.clear();
    pump.input(
        Source::Hid(0x0ce6),
        pad,
        press(ControllerButton::East),
        now,
        &mut out,
    );
    pump.input(
        Source::Hid(0x0ce6),
        pad,
        press(ControllerButton::North),
        now,
        &mut out,
    );
    assert_eq!(
        out,
        vec![
            ControllerEvent::Device(Some(pad())),
            ControllerEvent::Button(ControllerButton::East),
            ControllerEvent::Button(ControllerButton::North),
        ]
    );
}

#[test]
fn disconnecting_the_active_pad_falls_back() {
    let mut pump = Pump::default();
    let mut out = Vec::new();
    pump.connected(Source::Hid(0x0ce6), pad(), &mut out);
    out.clear();
    pump.disconnected(Source::Gilrs(3), None, &mut out);
    assert!(out.is_empty());
    pump.disconnected(
        Source::Hid(0x0ce6),
        Some((Source::Gilrs(1), Device::default())),
        &mut out,
    );
    assert_eq!(out, vec![ControllerEvent::Device(Some(Device::default()))]);
    out.clear();
    pump.disconnected(Source::Gilrs(1), None, &mut out);
    assert_eq!(out, vec![ControllerEvent::Device(None)]);
}

#[test]
fn switching_pads_drops_the_old_pads_held_input() {
    let mut pump = Pump::default();
    let start = Instant::now();
    let mut out = Vec::new();
    pump.input(
        Source::Gilrs(0),
        Device::default,
        press(ControllerButton::DpadDown),
        start,
        &mut out,
    );
    pump.input(
        Source::Gilrs(0),
        Device::default,
        right(true, 1.0),
        start,
        &mut out,
    );
    pump.input(
        Source::Gilrs(0),
        Device::default,
        RawInput::Trigger {
            button: ControllerButton::LeftTrigger,
            value: 1.0,
        },
        start,
        &mut out,
    );
    out.clear();
    pump.input(
        Source::Hid(0x0ce6),
        pad,
        press(ControllerButton::South),
        start,
        &mut out,
    );
    pump.input(
        Source::Hid(0x0ce6),
        pad,
        RawInput::Trigger {
            button: ControllerButton::LeftTrigger,
            value: 1.0,
        },
        start,
        &mut out,
    );
    pump.tick(start + Duration::from_secs(2), &mut out);
    assert_eq!(
        out,
        vec![
            ControllerEvent::Device(Some(pad())),
            ControllerEvent::Button(ControllerButton::South),
            ControllerEvent::Button(ControllerButton::LeftTrigger),
        ]
    );
}

#[test]
fn resting_noise_from_another_pad_does_not_take_over() {
    let mut pump = Pump::default();
    let now = Instant::now();
    let mut out = Vec::new();
    pump.connected(Source::Gilrs(0), Device::default(), &mut out);
    out.clear();
    let noise = STICK_DEADZONE * 0.5;
    pump.input(Source::Gilrs(1), pad, left(false, noise), now, &mut out);
    pump.input(Source::Gilrs(1), pad, right(true, noise), now, &mut out);
    pump.input(
        Source::Gilrs(1),
        pad,
        RawInput::Trigger {
            button: ControllerButton::RightTrigger,
            value: TRIGGER_THRESHOLD * 0.5,
        },
        now,
        &mut out,
    );
    pump.input(
        Source::Gilrs(1),
        pad,
        release(ControllerButton::South),
        now,
        &mut out,
    );
    assert!(out.is_empty());
    pump.input(Source::Gilrs(1), pad, left(false, 0.9), now, &mut out);
    assert_eq!(
        out,
        vec![
            ControllerEvent::Device(Some(pad())),
            ControllerEvent::StickMove(Direction::Right),
        ]
    );
}

#[test]
fn a_retired_queue_drops_queued_and_late_events() {
    let queue = EventQueue::new();
    let sender = queue.sender();
    assert!(sender.send(ControllerEvent::Device(Some(pad()))));
    queue.retire();
    assert_eq!(queue.try_next(), None);
    assert!(!sender.send(ControllerEvent::Button(ControllerButton::South)));
    assert_eq!(queue.try_next(), None);
    let fresh = queue.sender();
    assert!(fresh.send(ControllerEvent::Button(ControllerButton::East)));
    assert_eq!(
        queue.try_next(),
        Some(ControllerEvent::Button(ControllerButton::East))
    );
}

#[test]
fn a_dropped_queue_stops_its_senders() {
    let queue = EventQueue::new();
    let sender = queue.sender();
    drop(queue);
    assert!(!sender.send(ControllerEvent::Button(ControllerButton::South)));
}

#[test]
fn jitter_never_hides_a_deadzone_crossing() {
    assert!(!jitter_drops(Some(0.121), 0.119, 0.0));
    assert!(!jitter_drops(Some(0.119), 0.121, 0.0));
    assert!(!jitter_drops(Some(-0.121), -0.119, 0.0));
    assert!(!jitter_drops(Some(0.1), 0.095, 0.07));
    assert!(jitter_drops(Some(0.5), 0.5 + JITTER * 0.5, 0.0));
    assert!(jitter_drops(Some(0.05), 0.052, 0.0));
    assert!(!jitter_drops(Some(0.005), 0.0, 0.0));
    assert!(!jitter_drops(None, 0.3, 0.0));
}

#[test]
fn stick_moves_stay_apart_from_dpad_moves() {
    let mut state = InputState::default();
    let now = Instant::now();
    assert_eq!(
        feed(&mut state, left(false, 0.9), now),
        vec![ControllerEvent::StickMove(Direction::Right)]
    );
    assert_eq!(
        feed(&mut state, press(ControllerButton::DpadRight), now),
        Vec::new()
    );
    let later = now + Duration::from_millis(REPEAT_DELAY_MS);
    assert_eq!(
        tick(&mut state, later),
        vec![ControllerEvent::Move(Direction::Right)]
    );
    assert_eq!(
        feed(&mut state, release(ControllerButton::DpadRight), later),
        Vec::new()
    );
    let next = later + Duration::from_millis(REPEAT_INTERVAL_MS);
    assert_eq!(
        tick(&mut state, next),
        vec![ControllerEvent::StickMove(Direction::Right)]
    );
}
