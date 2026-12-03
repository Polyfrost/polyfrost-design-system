use std::time::{Duration, Instant};

use crate::controller::{
    STICK_DEADZONE, TRIGGER_THRESHOLD, family_from_ids, product_kind, repeat_count, stick_direction,
};
use crate::spatial::Direction;
use crate::{ControllerButton, ControllerFamily, ProductKind};

#[cfg(feature = "gilrs")]
pub use gilrs_source::{InputThread, map_axis, map_button, map_event};

pub const TICK: Duration = Duration::from_millis(16);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Device {
    pub family: Option<ControllerFamily>,
    pub kind: Option<ProductKind>,
}

impl Device {
    pub fn from_ids(vendor: Option<u16>, product: Option<u16>) -> Self {
        let Some(vendor) = vendor else {
            return Self::default();
        };
        let product = product.unwrap_or_default();
        Self {
            family: family_from_ids(vendor, product),
            kind: product_kind(vendor, product),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stick {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RawInput {
    Button {
        button: ControllerButton,
        pressed: bool,
    },
    Trigger {
        button: ControllerButton,
        value: f32,
    },
    Axis {
        stick: Stick,
        vertical: bool,
        value: f32,
    },
}

impl RawInput {
    pub fn stick(stick: Stick, vertical: bool, value: f32) -> Self {
        let value = if vertical { -value } else { value };
        RawInput::Axis {
            stick,
            vertical,
            value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ControllerEvent {
    Device(Option<Device>),
    Button(ControllerButton),
    Move(Direction),
    Scroll { x: f32, y: f32 },
}

pub fn scroll_vector(x: f32, y: f32) -> Option<(f32, f32)> {
    let magnitude = x.hypot(y);
    if magnitude < STICK_DEADZONE {
        return None;
    }
    let scaled = ((magnitude - STICK_DEADZONE) / (1.0 - STICK_DEADZONE)).min(1.0);
    let factor = scaled / magnitude;
    Some((x * factor, y * factor))
}

#[derive(Clone, Copy, Debug)]
struct Held {
    direction: Direction,
    since: Instant,
    repeats: u32,
}

#[derive(Debug, Default)]
pub struct InputState {
    dpad: Vec<Direction>,
    left: (f32, f32),
    right: (f32, f32),
    triggers: [bool; 2],
    held: Option<Held>,
    last_scroll: Option<Instant>,
}

impl InputState {
    pub fn feed(&mut self, input: RawInput, now: Instant, out: &mut Vec<ControllerEvent>) {
        match input {
            RawInput::Button { button, pressed } => match button.direction() {
                Some(direction) => {
                    self.dpad.retain(|held| *held != direction);
                    if pressed {
                        self.dpad.push(direction);
                    }
                    self.update_held(now, out);
                }
                None if pressed => out.push(ControllerEvent::Button(button)),
                None => {}
            },
            RawInput::Trigger { button, value } => {
                let slot = usize::from(button == ControllerButton::RightTrigger);
                let down = value >= TRIGGER_THRESHOLD;
                if down && !self.triggers[slot] {
                    out.push(ControllerEvent::Button(button));
                }
                self.triggers[slot] = down;
            }
            RawInput::Axis {
                stick,
                vertical,
                value,
            } => {
                let target = match stick {
                    Stick::Left => &mut self.left,
                    Stick::Right => &mut self.right,
                };
                if vertical {
                    target.1 = value;
                } else {
                    target.0 = value;
                }
                if stick == Stick::Left {
                    self.update_held(now, out);
                }
            }
        }
    }

    pub fn tick(&mut self, now: Instant, out: &mut Vec<ControllerEvent>) {
        if let Some(held) = &mut self.held {
            let count = repeat_count(now.saturating_duration_since(held.since));
            if count > held.repeats {
                held.repeats = count;
                out.push(ControllerEvent::Move(held.direction));
            }
        }
        match scroll_vector(self.right.0, self.right.1) {
            Some((x, y)) => {
                let due = self
                    .last_scroll
                    .is_none_or(|last| now.saturating_duration_since(last) >= TICK);
                if due {
                    self.last_scroll = Some(now);
                    out.push(ControllerEvent::Scroll { x, y });
                }
            }
            None => self.last_scroll = None,
        }
    }

    fn direction(&self) -> Option<Direction> {
        self.dpad
            .last()
            .copied()
            .or_else(|| stick_direction(self.left.0, self.left.1))
    }

    fn update_held(&mut self, now: Instant, out: &mut Vec<ControllerEvent>) {
        let Some(direction) = self.direction() else {
            self.held = None;
            return;
        };
        if self.held.is_some_and(|held| held.direction == direction) {
            return;
        }
        self.held = Some(Held {
            direction,
            since: now,
            repeats: 0,
        });
        out.push(ControllerEvent::Move(direction));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Gilrs(usize),
    Hid(u16),
}

#[derive(Debug, Default)]
pub struct Pump {
    state: InputState,
    active: Option<Source>,
    unfocused: bool,
}

impl Pump {
    pub fn set_focused(&mut self, focused: bool) {
        if !focused && !self.unfocused {
            self.state = InputState::default();
        }
        self.unfocused = !focused;
    }

    pub const fn focused(&self) -> bool {
        !self.unfocused
    }

    pub fn connected(&mut self, source: Source, device: Device, out: &mut Vec<ControllerEvent>) {
        if self.active.is_none() {
            self.active = Some(source);
            out.push(ControllerEvent::Device(Some(device)));
        }
    }

    pub fn disconnected(
        &mut self,
        source: Source,
        fallback: Option<(Source, Device)>,
        out: &mut Vec<ControllerEvent>,
    ) {
        if self.active != Some(source) {
            return;
        }
        self.state = InputState::default();
        self.active = fallback.map(|(source, _)| source);
        out.push(ControllerEvent::Device(fallback.map(|(_, device)| device)));
    }

    pub fn input(
        &mut self,
        source: Source,
        device: impl FnOnce() -> Device,
        input: RawInput,
        now: Instant,
        out: &mut Vec<ControllerEvent>,
    ) {
        if self.unfocused {
            return;
        }
        if self.active != Some(source) {
            self.active = Some(source);
            out.push(ControllerEvent::Device(Some(device())));
        }
        self.state.feed(input, now, out);
    }

    pub fn tick(&mut self, now: Instant, out: &mut Vec<ControllerEvent>) {
        if !self.unfocused {
            self.state.tick(now, out);
        }
    }
}

#[cfg(feature = "gilrs")]
mod gilrs_source {
    use std::io;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;

    use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};

    use super::{ControllerEvent, Device, Pump, RawInput, Source, Stick, TICK};
    use crate::ControllerButton;

    pub fn map_button(button: Button) -> Option<ControllerButton> {
        Some(match button {
            Button::South => ControllerButton::South,
            Button::East => ControllerButton::East,
            Button::West => ControllerButton::West,
            Button::North => ControllerButton::North,
            Button::LeftTrigger => ControllerButton::LeftBumper,
            Button::RightTrigger => ControllerButton::RightBumper,
            Button::LeftTrigger2 => ControllerButton::LeftTrigger,
            Button::RightTrigger2 => ControllerButton::RightTrigger,
            Button::Select => ControllerButton::Back,
            Button::Start => ControllerButton::Start,
            Button::LeftThumb => ControllerButton::LeftStick,
            Button::RightThumb => ControllerButton::RightStick,
            Button::DPadUp => ControllerButton::DpadUp,
            Button::DPadDown => ControllerButton::DpadDown,
            Button::DPadLeft => ControllerButton::DpadLeft,
            Button::DPadRight => ControllerButton::DpadRight,
            Button::C | Button::Z | Button::Mode | Button::Unknown => return None,
        })
    }

    pub fn map_axis(axis: Axis, value: f32) -> Option<RawInput> {
        let (stick, vertical) = match axis {
            Axis::LeftStickX => (Stick::Left, false),
            Axis::LeftStickY => (Stick::Left, true),
            Axis::RightStickX => (Stick::Right, false),
            Axis::RightStickY => (Stick::Right, true),
            _ => return None,
        };
        Some(RawInput::stick(stick, vertical, value))
    }

    const fn is_trigger(button: ControllerButton) -> bool {
        matches!(
            button,
            ControllerButton::LeftTrigger | ControllerButton::RightTrigger
        )
    }

    pub fn map_event(event: &EventType) -> Option<RawInput> {
        match *event {
            EventType::ButtonPressed(button, _) | EventType::ButtonReleased(button, _) => {
                let button = map_button(button).filter(|b| !is_trigger(*b))?;
                Some(RawInput::Button {
                    button,
                    pressed: matches!(event, EventType::ButtonPressed(..)),
                })
            }
            EventType::ButtonChanged(button, value, _) => {
                let button = map_button(button).filter(|b| is_trigger(*b))?;
                Some(RawInput::Trigger { button, value })
            }
            EventType::AxisChanged(axis, value, _) => map_axis(axis, value),
            _ => None,
        }
    }

    pub struct InputThread {
        stop: Arc<AtomicBool>,
    }

    impl InputThread {
        pub fn start(
            focused: Arc<AtomicBool>,
            emit: impl FnMut(ControllerEvent) -> bool + Send + 'static,
        ) -> io::Result<Self> {
            let stop = Arc::new(AtomicBool::new(false));
            let flag = stop.clone();
            std::thread::Builder::new()
                .name("controller-input".to_owned())
                .spawn(move || run(emit, &flag, &focused))?;
            Ok(Self { stop })
        }
    }

    impl Drop for InputThread {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
        }
    }

    fn device_of(gilrs: &Gilrs, id: GamepadId) -> Device {
        let gamepad = gilrs.gamepad(id);
        Device::from_ids(gamepad.vendor_id(), gamepad.product_id())
    }

    fn gilrs_fallback(gilrs: &Gilrs, except: Option<GamepadId>) -> Option<(Source, Device)> {
        gilrs
            .gamepads()
            .map(|(id, _)| id)
            .find(|id| Some(*id) != except)
            .map(|id| (Source::Gilrs(id.into()), device_of(gilrs, id)))
    }

    #[cfg(all(windows, feature = "hid"))]
    fn gilrs_has_sony(gilrs: &Gilrs) -> bool {
        gilrs
            .gamepads()
            .any(|(_, gamepad)| gamepad.vendor_id() == Some(crate::controller::sony::SONY_VENDOR))
    }

    #[cfg(all(windows, feature = "hid"))]
    fn poll_hid(
        reader: &mut crate::controller::hid::SonyReader,
        gilrs: &Gilrs,
        pump: &mut Pump,
        inputs: &mut Vec<RawInput>,
        out: &mut Vec<ControllerEvent>,
    ) {
        use crate::controller::hid::PadChange;
        use crate::controller::sony::SONY_VENDOR;

        let now = Instant::now();
        let sony = |product| Device::from_ids(Some(SONY_VENDOR), Some(product));
        match reader.poll(now, gilrs_has_sony(gilrs), pump.focused(), inputs) {
            Some(PadChange::Opened(product)) => {
                pump.connected(Source::Hid(product), sony(product), out)
            }
            Some(PadChange::Closed(product)) => {
                pump.disconnected(Source::Hid(product), gilrs_fallback(gilrs, None), out);
            }
            None => {}
        }
        if let Some(product) = reader.product() {
            for input in inputs.drain(..) {
                pump.input(Source::Hid(product), || sony(product), input, now, out);
            }
        }
        inputs.clear();
    }

    fn run(mut emit: impl FnMut(ControllerEvent) -> bool, stop: &AtomicBool, focused: &AtomicBool) {
        let Ok(mut gilrs) = Gilrs::new() else {
            return;
        };

        let mut pump = Pump::default();
        let mut out = vec![ControllerEvent::Device(None)];
        if let Some((source, device)) = gilrs_fallback(&gilrs, None) {
            out.clear();
            pump.connected(source, device, &mut out);
        }
        #[cfg(all(windows, feature = "hid"))]
        let mut reader = crate::controller::hid::SonyReader::new();
        #[cfg(all(windows, feature = "hid"))]
        let mut inputs = Vec::new();

        while !stop.load(Ordering::Relaxed) {
            pump.set_focused(focused.load(Ordering::Relaxed));
            if let Some(event) = gilrs.next_event_blocking(Some(TICK)) {
                let now = Instant::now();
                let source = Source::Gilrs(event.id.into());
                match event.event {
                    EventType::Connected => {
                        pump.connected(source, device_of(&gilrs, event.id), &mut out);
                    }
                    EventType::Disconnected => {
                        let fallback = gilrs_fallback(&gilrs, Some(event.id));
                        pump.disconnected(source, fallback, &mut out);
                    }
                    ref other => {
                        if let Some(input) = map_event(other) {
                            pump.input(
                                source,
                                || device_of(&gilrs, event.id),
                                input,
                                now,
                                &mut out,
                            );
                        }
                    }
                }
            }
            #[cfg(all(windows, feature = "hid"))]
            poll_hid(&mut reader, &gilrs, &mut pump, &mut inputs, &mut out);
            pump.tick(Instant::now(), &mut out);
            for event in out.drain(..) {
                if !emit(event) {
                    return;
                }
            }
        }
    }
}
