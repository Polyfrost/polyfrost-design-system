mod fallback_ring;
mod plugin;
mod prompt;

use std::cell::Cell;
use std::rc::Rc;

use accesskit::Role;
use freya_core::prelude::{Code, GlobalContexts, Key, NamedKey, State, use_hook, use_side_effect};

use crate::controller::Glyphs;
use crate::controller::input::Device;
use crate::controller::nav::KeyPress;
use crate::{ControllerAction, GlyphSetting};

pub use fallback_ring::{FallbackRing, RingFrame, draws_own_ring, ring_frame};
pub use plugin::{ControllerPlugin, is_candidate};
pub use prompt::{ButtonPrompt, use_controller_glyphs};

#[cfg(feature = "gilrs")]
pub use driver::ControllerDriver;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ActionPulse {
    seq: u64,
    action: Option<ControllerAction>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Settings {
    enabled: bool,
    glyphs: GlyphSetting,
    swap: Option<bool>,
}

#[derive(Clone, Copy)]
pub struct ControllerContext {
    pub active: State<bool>,
    pub device: State<Option<Device>>,
    settings: State<Settings>,
    action: State<ActionPulse>,
}

impl ControllerContext {
    pub fn get() -> Self {
        GlobalContexts::get().get_context_or_insert(|| Self {
            active: State::create_global(false),
            device: State::create_global(None),
            settings: State::create_global(Settings::default()),
            action: State::create_global(ActionPulse::default()),
        })
    }

    pub fn enabled(&self) -> bool {
        self.settings.read().enabled
    }

    pub fn glyphs(&self) -> Glyphs {
        let settings = *self.settings.read();
        Glyphs::resolve(settings.glyphs, settings.swap, *self.device.read())
    }

    #[cfg(feature = "gilrs")]
    fn emit(mut self, action: ControllerAction) {
        use freya_core::prelude::WritableUtils;

        let seq = self.action.peek().seq.wrapping_add(1);
        self.action.set(ActionPulse {
            seq,
            action: Some(action),
        });
    }
}

pub fn use_controller_active() -> bool {
    let context = ControllerContext::get();
    context.enabled() && context.device.read().is_some() && *context.active.read()
}

pub fn use_controller_action(mut handler: impl FnMut(ControllerAction) + 'static) {
    let context = ControllerContext::get();
    let seen = use_hook(|| Rc::new(Cell::new(context.action.peek().seq)));
    use_side_effect(move || {
        let pulse = *context.action.read();
        if pulse.seq == seen.get() {
            return;
        }
        seen.set(pulse.seq);
        if let Some(action) = pulse.action {
            handler(action);
        }
    });
}

pub const fn is_scope(role: Role) -> bool {
    matches!(role, Role::Dialog | Role::AlertDialog | Role::Menu)
}

pub fn key_code(press: KeyPress) -> (Key, Code) {
    match press {
        KeyPress::Enter => (Key::Named(NamedKey::Enter), Code::Enter),
        KeyPress::Escape => (Key::Named(NamedKey::Escape), Code::Escape),
        KeyPress::Space => (Key::Character(" ".into()), Code::Space),
        KeyPress::ArrowLeft => (Key::Named(NamedKey::ArrowLeft), Code::ArrowLeft),
        KeyPress::ArrowRight => (Key::Named(NamedKey::ArrowRight), Code::ArrowRight),
        KeyPress::PageUp => (Key::Named(NamedKey::PageUp), Code::PageUp),
        KeyPress::PageDown => (Key::Named(NamedKey::PageDown), Code::PageDown),
    }
}

#[cfg(feature = "gilrs")]
mod driver {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::future::poll_fn;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, PoisonError, Weak};
    use std::task::{Poll, Waker};

    use freya_core::integration::{
        ACCESSIBILITY_ROOT_ID, KeyboardEventName, PlatformEvent, TouchPhase, WheelEventName,
        WheelSource,
    };
    use freya_core::prelude::{
        AccessibilityFocusMovement, AccessibilityFocusStrategy, Component, Event, EventHandlersExt,
        IntoElement, Modifiers, NavigationMode, Platform, PlatformWindow, PointerEventData,
        ScreenReader, UserEvent, WritableUtils, rect, spawn, use_drop, use_hook,
        use_side_effect_with_deps, use_state,
    };
    use freya_winit::extensions::WinitPlatformExt;
    use freya_winit::renderer::{
        NativeEvent, NativeWindowEvent, NativeWindowEventAction, RendererContext,
    };
    use freya_winit::winit::window::WindowId;
    use torin::prelude::CursorPoint;

    use super::{ControllerContext, Settings, key_code, plugin};
    use crate::A11yRole;
    use crate::GlyphSetting;
    use crate::controller::Glyphs;
    use crate::controller::input::{ControllerEvent, InputThread};
    use crate::controller::nav::{self, Command, FocusMemory, FocusTarget, KeyPress};
    use crate::freya::focus_from_controller;
    use crate::spatial::Direction;
    use freya_core::prelude::AccessibilityId;

    const REVEAL_MARGIN: f32 = 8.0;

    #[derive(Default)]
    struct Mailbox {
        events: VecDeque<ControllerEvent>,
        waker: Option<Waker>,
    }

    fn post(mailbox: &Weak<Mutex<Mailbox>>, event: ControllerEvent) -> bool {
        let Some(mailbox) = mailbox.upgrade() else {
            return false;
        };
        let waker = {
            let mut inbox = mailbox.lock().unwrap_or_else(PoisonError::into_inner);
            inbox.events.push_back(event);
            inbox.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        true
    }

    async fn receive(mailbox: &Mutex<Mailbox>) -> ControllerEvent {
        poll_fn(|cx| {
            let mut inbox = mailbox.lock().unwrap_or_else(PoisonError::into_inner);
            match inbox.events.pop_front() {
                Some(event) => Poll::Ready(event),
                None => {
                    inbox.waker = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ControllerDriver {
        enabled: bool,
        glyphs: GlyphSetting,
        swap: Option<bool>,
    }

    impl Default for ControllerDriver {
        fn default() -> Self {
            Self::new()
        }
    }

    impl ControllerDriver {
        pub const fn new() -> Self {
            Self {
                enabled: true,
                glyphs: GlyphSetting::Auto,
                swap: None,
            }
        }

        pub const fn enabled(mut self, enabled: bool) -> Self {
            self.enabled = enabled;
            self
        }

        pub const fn glyphs(mut self, glyphs: GlyphSetting) -> Self {
            self.glyphs = glyphs;
            self
        }

        pub const fn swap_confirm(mut self, swap: Option<bool>) -> Self {
            self.swap = swap;
            self
        }
    }

    fn send_events(window_id: WindowId, events: Vec<PlatformEvent>) {
        let done = Platform::get().post_callback(move |context: &mut RendererContext| {
            for event in events {
                let _ = context
                    .proxy
                    .send_event(NativeEvent::Window(NativeWindowEvent {
                        window_id,
                        action: NativeWindowEventAction::PlatformEvent(event),
                    }));
            }
        });
        drop(done);
    }

    fn press_key(window_id: WindowId, press: KeyPress) {
        let (mut key, mut code) = key_code(press);
        let mut modifiers = Modifiers::empty();
        if press == KeyPress::Enter && cfg!(target_os = "macos") && ScreenReader::get().is_on() {
            (key, code) = key_code(KeyPress::Space);
            modifiers = Modifiers::CONTROL | Modifiers::ALT;
        }
        let event = |name| PlatformEvent::Keyboard {
            name,
            key: key.clone(),
            code,
            modifiers,
        };
        send_events(
            window_id,
            vec![
                event(KeyboardEventName::KeyDown),
                event(KeyboardEventName::KeyUp),
            ],
        );
    }

    fn scroll(window: &PlatformWindow, window_id: WindowId, x: f32, y: f32) {
        let cursor = match window.focused_accessibility_node.peek().bounds() {
            Some(bounds) => {
                CursorPoint::new((bounds.x0 + bounds.x1) / 2.0, (bounds.y0 + bounds.y1) / 2.0)
            }
            None => {
                let size = *window.root_size.peek();
                let scale = *window.scale_factor.peek();
                CursorPoint::new(
                    f64::from(size.width) * scale / 2.0,
                    f64::from(size.height) * scale / 2.0,
                )
            }
        };
        let (dx, dy) = nav::wheel_delta(x, y);
        send_events(
            window_id,
            vec![PlatformEvent::Wheel {
                name: WheelEventName::Wheel,
                scroll: CursorPoint::new(dx, dy),
                cursor,
                source: WheelSource::Pixel,
                phase: TouchPhase::Moved,
            }],
        );
    }

    fn reveal(window: &PlatformWindow, window_id: WindowId, target: &FocusTarget<AccessibilityId>) {
        let scale = *window.scale_factor.peek() as f32;
        let Some((dx, dy)) = nav::reveal(target, REVEAL_MARGIN * scale) else {
            return;
        };
        let (x, y) = nav::anchor(target);
        send_events(
            window_id,
            vec![PlatformEvent::Wheel {
                name: WheelEventName::Wheel,
                scroll: CursorPoint::new(f64::from(dx), f64::from(dy)),
                cursor: CursorPoint::new(f64::from(x), f64::from(y)),
                source: WheelSource::Custom,
                phase: TouchPhase::Moved,
            }],
        );
    }

    fn move_focus(
        window: &PlatformWindow,
        window_id: WindowId,
        direction: Direction,
        memory: &RefCell<FocusMemory<AccessibilityId>>,
    ) {
        let focused = *window.focused_accessibility_id.peek();
        let snapshot = plugin::snapshot_for(window.id).filter(|nav| !nav.targets.is_empty());
        match snapshot {
            Some(nav) => {
                let picked = nav.pick(focused, direction, &memory.borrow());
                if let Some(id) = picked {
                    memory.borrow_mut().record(focused, id, direction);
                    focus_from_controller(id);
                    if let Some(target) = nav.target(id) {
                        reveal(window, window_id, target);
                    }
                }
            }
            None => {
                let movement = AccessibilityFocusMovement::OutsideGroup;
                window.send(UserEvent::FocusAccessibilityNode(
                    if nav::fallback_forward(direction) {
                        AccessibilityFocusStrategy::Forward(movement)
                    } else {
                        AccessibilityFocusStrategy::Backward(movement)
                    },
                ));
            }
        }
    }

    fn reveal_focus(window: &PlatformWindow) -> bool {
        let focused = *window.focused_accessibility_id.peek();
        let keyboard = *window.navigation_mode.peek() == NavigationMode::Keyboard;
        if keyboard || focused == ACCESSIBILITY_ROOT_ID {
            return false;
        }
        focus_from_controller(focused);
        true
    }

    fn handle(
        event: ControllerEvent,
        window: &PlatformWindow,
        window_id: WindowId,
        swap: bool,
        mut context: ControllerContext,
        memory: &RefCell<FocusMemory<AccessibilityId>>,
    ) {
        if let ControllerEvent::Device(device) = event {
            context.device.set_if_modified(device);
            plugin::set_wanted(device.is_some());
            if device.is_none() {
                context.active.set_if_modified(false);
                plugin::set_active(false);
            }
            return;
        }
        if !*window.is_app_focused.peek() {
            return;
        }
        let was_active = *context.active.peek();
        context.active.set_if_modified(true);
        plugin::set_active(true);
        let role = A11yRole::from_accesskit(window.focused_accessibility_node.peek().role());
        match nav::translate(event, role, swap) {
            Some(Command::Focus(direction)) => {
                if was_active || !reveal_focus(window) {
                    move_focus(window, window_id, direction, memory);
                }
            }
            Some(Command::Key(press)) => press_key(window_id, press),
            Some(Command::Scroll { x, y }) => scroll(window, window_id, x, y),
            Some(Command::Action(action)) => context.emit(action),
            None => {}
        }
    }

    fn leave_controller_mode(window: &PlatformWindow, mut context: ControllerContext) {
        if !*context.active.peek() {
            return;
        }
        context.active.set(false);
        plugin::set_active(false);
        let mut mode = window.navigation_mode;
        mode.set_if_modified(NavigationMode::NotKeyboard);
    }

    impl Component for ControllerDriver {
        fn render(&self) -> impl IntoElement {
            let settings = Settings {
                enabled: self.enabled,
                glyphs: self.glyphs,
                swap: self.swap,
            };
            let enabled = settings.enabled;
            let context = ControllerContext::get();
            {
                let mut shared = context.settings;
                use_side_effect_with_deps(&settings, move |settings| {
                    shared.set_if_modified(*settings);
                });
            }
            let window = use_hook(|| Platform::get().current_window());
            let window_id: WindowId = use_hook(|| window.id.into());

            let device = *context.device.read();
            let swap = Glyphs::resolve(settings.glyphs, settings.swap, device).swap;
            let mut swap_state = use_state(|| swap);
            use_side_effect_with_deps(&swap, move |&swap| swap_state.set_if_modified(swap));

            let mailbox = use_hook(|| {
                let mailbox = Arc::new(Mutex::new(Mailbox::default()));
                let weak = Arc::downgrade(&mailbox);
                let window = window.clone();
                let memory = RefCell::new(FocusMemory::default());
                spawn(async move {
                    loop {
                        let event = receive(&mailbox).await;
                        handle(
                            event,
                            &window,
                            window_id,
                            *swap_state.peek(),
                            context,
                            &memory,
                        );
                    }
                });
                weak
            });

            plugin::set_focused(window.id, *window.focused_accessibility_id.read());

            let focused = *window.is_app_focused.read();
            let focus_flag = use_hook(|| Arc::new(AtomicBool::new(focused)));
            {
                let flag = focus_flag.clone();
                use_side_effect_with_deps(&focused, move |&focused| {
                    flag.store(focused, Ordering::Relaxed);
                });
            }

            let thread = use_hook(|| Rc::new(RefCell::new(None::<InputThread>)));
            {
                let thread = thread.clone();
                let mut context = context;
                use_side_effect_with_deps(&enabled, move |&enabled| {
                    if enabled {
                        let mailbox = mailbox.clone();
                        *thread.borrow_mut() =
                            InputThread::start(focus_flag.clone(), move |event| {
                                post(&mailbox, event)
                            })
                            .ok();
                    } else {
                        thread.borrow_mut().take();
                        plugin::set_wanted(false);
                        plugin::set_active(false);
                        context.device.set_if_modified(None);
                        context.active.set_if_modified(false);
                    }
                });
            }
            use_drop(move || {
                thread.borrow_mut().take();
                plugin::set_wanted(false);
            });

            let last_pointer = use_hook(|| Rc::new(Cell::new(None::<(f64, f64)>)));
            let on_move = {
                let window = window.clone();
                move |e: Event<PointerEventData>| {
                    let point = e.global_location();
                    let point = (point.x, point.y);
                    let moved = nav::pointer_moved(last_pointer.get(), point);
                    last_pointer.set(Some(point));
                    if moved {
                        leave_controller_mode(&window, context);
                    }
                }
            };
            let on_down = move |_: Event<PointerEventData>| leave_controller_mode(&window, context);

            rect()
                .on_global_pointer_move(on_move)
                .on_global_pointer_down(on_down)
        }
    }
}
