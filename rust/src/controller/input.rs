use std::collections::VecDeque;
use std::future::poll_fn;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::task::{Poll, Waker};
use std::time::{Duration, Instant};

use crate::controller::{
    STICK_DEADZONE, TRIGGER_THRESHOLD, family_from_ids, product_kind, repeat_count, stick_direction,
};
use crate::spatial::Direction;
use crate::{ControllerButton, ControllerFamily, ProductKind};

#[cfg(feature = "gilrs")]
pub use gilrs_source::{InputThread, map_axis, map_button, map_event};

pub const TICK: Duration = Duration::from_millis(16);
pub const JITTER: f32 = 0.01;

pub fn jitter_drops(previous: Option<f32>, value: f32, other: f32) -> bool {
    let Some(previous) = previous else {
        return false;
    };
    let engaged = |axis: f32| axis.hypot(other) >= STICK_DEADZONE;
    value != 0.0 && (value - previous).abs() < JITTER && engaged(previous) == engaged(value)
}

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
    pub fn engaged(&self) -> bool {
        match *self {
            RawInput::Button { pressed, .. } => pressed,
            RawInput::Trigger { value, .. } => value >= TRIGGER_THRESHOLD,
            RawInput::Axis { value, .. } => value.abs() >= STICK_DEADZONE,
        }
    }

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
    StickMove(Direction),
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
    stick: bool,
    since: Instant,
    repeats: u32,
}

impl Held {
    const fn event(&self) -> ControllerEvent {
        if self.stick {
            ControllerEvent::StickMove(self.direction)
        } else {
            ControllerEvent::Move(self.direction)
        }
    }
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
                out.push(held.event());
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

    fn direction(&self) -> Option<(Direction, bool)> {
        match self.dpad.last() {
            Some(direction) => Some((*direction, false)),
            None => stick_direction(self.left.0, self.left.1).map(|direction| (direction, true)),
        }
    }

    fn update_held(&mut self, now: Instant, out: &mut Vec<ControllerEvent>) {
        let Some((direction, stick)) = self.direction() else {
            self.held = None;
            return;
        };
        if let Some(held) = self
            .held
            .as_mut()
            .filter(|held| held.direction == direction)
        {
            held.stick = stick;
            return;
        }
        let held = Held {
            direction,
            stick,
            since: now,
            repeats: 0,
        };
        self.held = Some(held);
        out.push(held.event());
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
            if !input.engaged() {
                return;
            }
            self.active = Some(source);
            self.state = InputState::default();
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

#[derive(Default)]
struct Queue {
    events: VecDeque<ControllerEvent>,
    generation: u64,
    waker: Option<Waker>,
}

#[derive(Default)]
pub struct EventQueue {
    queue: Mutex<Queue>,
}

pub struct EventSender {
    queue: Weak<EventQueue>,
    generation: u64,
}

impl EventQueue {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn sender(self: &Arc<Self>) -> EventSender {
        EventSender {
            queue: Arc::downgrade(self),
            generation: self.lock().generation,
        }
    }

    pub fn retire(&self) {
        let mut queue = self.lock();
        queue.generation = queue.generation.wrapping_add(1);
        queue.events.clear();
    }

    pub fn try_next(&self) -> Option<ControllerEvent> {
        self.lock().events.pop_front()
    }

    pub async fn next(&self) -> ControllerEvent {
        poll_fn(|cx| {
            let mut queue = self.lock();
            match queue.events.pop_front() {
                Some(event) => Poll::Ready(event),
                None => {
                    queue.waker = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
}

impl EventSender {
    pub fn send(&self, event: ControllerEvent) -> bool {
        let Some(queue) = self.queue.upgrade() else {
            return false;
        };
        let waker = {
            let mut inbox = queue.lock();
            if inbox.generation != self.generation {
                return false;
            }
            inbox.events.push_back(event);
            inbox.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        true
    }
}

#[cfg(feature = "gilrs")]
mod gilrs_source {
    use std::io;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread::Builder;
    use std::time::Instant;

    use gilrs::ev::filter::axis_dpad_to_button;
    use gilrs::ev::state::AxisData;
    use gilrs::{Axis, Button, Event, EventType, Filter, GamepadId, Gilrs, GilrsBuilder};

    use super::{ControllerEvent, Device, Pump, RawInput, Source, Stick, TICK, jitter_drops};
    use crate::ControllerButton;
    #[cfg(all(windows, feature = "hid"))]
    use crate::controller::hid::{PadChange, SonyReader};
    #[cfg(all(windows, feature = "hid"))]
    use crate::controller::sony::SONY_VENDOR;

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
            Builder::new()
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
    fn gilrs_sony_products(gilrs: &Gilrs) -> Vec<u16> {
        gilrs
            .gamepads()
            .filter(|(_, gamepad)| gamepad.vendor_id() == Some(SONY_VENDOR))
            .filter_map(|(_, gamepad)| gamepad.product_id())
            .collect()
    }

    #[cfg(all(windows, feature = "hid"))]
    fn poll_hid(
        reader: &mut SonyReader,
        gilrs: &Gilrs,
        pump: &mut Pump,
        inputs: &mut Vec<RawInput>,
        out: &mut Vec<ControllerEvent>,
    ) {
        let now = Instant::now();
        let sony = |product| Device::from_ids(Some(SONY_VENDOR), Some(product));
        let seen = gilrs_sony_products(gilrs);
        match reader.poll(now, &seen, pump.focused(), inputs) {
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

    const fn partner(axis: Axis) -> Option<Axis> {
        match axis {
            Axis::LeftStickX => Some(Axis::LeftStickY),
            Axis::LeftStickY => Some(Axis::LeftStickX),
            Axis::RightStickX => Some(Axis::RightStickY),
            Axis::RightStickY => Some(Axis::RightStickX),
            _ => None,
        }
    }

    fn jitter(event: Option<Event>, gilrs: &mut Gilrs) -> Option<Event> {
        let Some(Event {
            id,
            event: EventType::AxisChanged(axis, value, code),
            ..
        }) = event
        else {
            return event;
        };
        let gamepad = gilrs.gamepad(id);
        let previous = gamepad.state().axis_data(code).map(AxisData::value);
        let other = partner(axis)
            .and_then(|partner| gamepad.axis_data(partner))
            .map_or(0.0, AxisData::value);
        if jitter_drops(previous, value, other) {
            Some(Event::new(id, EventType::Dropped))
        } else {
            event
        }
    }

    fn next_event(gilrs: &mut Gilrs) -> Option<Event> {
        let event = gilrs
            .next_event_blocking(Some(TICK))
            .filter_ev(&axis_dpad_to_button, gilrs)
            .filter_ev(&jitter, gilrs)
            .filter(|event| !event.is_dropped())?;
        gilrs.update(&event);
        Some(event)
    }

    fn run(mut emit: impl FnMut(ControllerEvent) -> bool, stop: &AtomicBool, focused: &AtomicBool) {
        let built = GilrsBuilder::new()
            .with_default_filters(false)
            .set_update_state(false)
            .build();
        let Ok(mut gilrs) = built else {
            return;
        };
        let mut pump = Pump::default();
        let mut out = vec![ControllerEvent::Device(None)];
        if let Some((source, device)) = gilrs_fallback(&gilrs, None) {
            out.clear();
            pump.connected(source, device, &mut out);
        }
        #[cfg(all(windows, feature = "hid"))]
        let mut reader = SonyReader::new();
        #[cfg(all(windows, feature = "hid"))]
        let mut inputs = Vec::new();

        while !stop.load(Ordering::Relaxed) {
            pump.set_focused(focused.load(Ordering::Relaxed));
            if let Some(event) = next_event(&mut gilrs) {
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
            gilrs.inc();
            pump.tick(Instant::now(), &mut out);
            for event in out.drain(..) {
                if !emit(event) {
                    return;
                }
            }
        }
    }
}
