mod fallback_ring;
mod plugin;
mod prompt;

use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;

use accesskit::Orientation as NodeOrientation;
use accesskit::{Node, Role};
use freya_core::prelude::{
    AccessibilityId, Code, GlobalContexts, Key, NamedKey, State, use_hook, use_provide_context,
    use_side_effect, use_try_consume,
};

use crate::controller::Glyphs;
use crate::controller::input::Device;
use crate::controller::nav::{KeyPress, Orientation};
use crate::{ControllerAction, GlyphSetting};

pub use fallback_ring::{FallbackRing, RingFrame, draws_own_ring, ring_frame};
pub use plugin::{ControllerPlugin, is_candidate};
pub use prompt::{ButtonPrompt, use_controller_glyphs};

#[cfg(feature = "gilrs")]
pub use driver::ControllerDriver;

const ACTION_BACKLOG: usize = 64;

type ScopedAction = (ControllerAction, Option<AccessibilityId>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ControllerScope(AccessibilityId);

#[derive(Clone, Debug, Default, PartialEq)]
struct ActionLog {
    seq: u64,
    recent: VecDeque<ScopedAction>,
}

impl ActionLog {
    fn push(&mut self, action: ControllerAction, scope: Option<AccessibilityId>) {
        self.seq = self.seq.wrapping_add(1);
        if self.recent.len() >= ACTION_BACKLOG {
            self.recent.pop_front();
        }
        self.recent.push_back((action, scope));
    }

    fn since(&self, seen: u64) -> Vec<ScopedAction> {
        let fresh = usize::try_from(self.seq.wrapping_sub(seen)).unwrap_or(usize::MAX);
        let skip = self.recent.len().saturating_sub(fresh);
        self.recent.iter().skip(skip).copied().collect()
    }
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
    action: State<ActionLog>,
}

impl ControllerContext {
    pub fn get() -> Self {
        GlobalContexts::get().get_context_or_insert(|| Self {
            active: State::create_global(false),
            device: State::create_global(None),
            settings: State::create_global(Settings::default()),
            action: State::create_global(ActionLog::default()),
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
    fn swap(&self) -> bool {
        let settings = *self.settings.peek();
        Glyphs::resolve(settings.glyphs, settings.swap, *self.device.peek()).swap
    }

    pub fn emit(self, action: ControllerAction) {
        self.emit_in(action, None);
    }

    pub fn emit_in(mut self, action: ControllerAction, scope: Option<AccessibilityId>) {
        self.action.write().push(action, scope);
    }
}

pub fn use_controller_active() -> bool {
    let context = ControllerContext::get();
    context.enabled() && context.device.read().is_some() && *context.active.read()
}

pub fn use_controller_action(mut handler: impl FnMut(ControllerAction) + 'static) {
    let context = ControllerContext::get();
    let seen = use_hook(|| Rc::new(Cell::new(context.action.peek().seq)));
    let own = use_try_consume::<ControllerScope>().map(|ControllerScope(scope)| scope);
    use_side_effect(move || {
        let (seq, fresh) = {
            let log = context.action.read();
            (log.seq, log.since(seen.get()))
        };
        if seq == seen.get() {
            return;
        }
        seen.set(seq);
        for (action, scope) in fresh {
            if scope.is_none() || scope == own {
                handler(action);
            }
        }
    });
}

pub fn use_controller_scope(scope: AccessibilityId) {
    use_provide_context(|| ControllerScope(scope));
}

pub fn slider_orientation(node: &Node) -> Option<Orientation> {
    if let Some(orientation) = node.orientation() {
        return Some(match orientation {
            NodeOrientation::Horizontal => Orientation::Horizontal,
            NodeOrientation::Vertical => Orientation::Vertical,
        });
    }
    let bounds = node.bounds()?;
    Some(if bounds.height() > bounds.width() {
        Orientation::Vertical
    } else {
        Orientation::Horizontal
    })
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
        KeyPress::ArrowUp => (Key::Named(NamedKey::ArrowUp), Code::ArrowUp),
        KeyPress::ArrowDown => (Key::Named(NamedKey::ArrowDown), Code::ArrowDown),
        KeyPress::PageUp => (Key::Named(NamedKey::PageUp), Code::PageUp),
        KeyPress::PageDown => (Key::Named(NamedKey::PageDown), Code::PageDown),
    }
}

#[cfg(feature = "gilrs")]
mod driver {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Weak};

    use accesskit::Role;
    use freya_core::integration::{
        ACCESSIBILITY_ROOT_ID, KeyboardEventName, MouseEventName, PlatformEvent, TouchPhase,
        WheelEventName, WheelSource,
    };
    use freya_core::prelude::{
        AccessibilityFocusMovement, AccessibilityFocusStrategy, Component, Event, EventHandlersExt,
        IntoElement, Modifiers, MouseButton, NavigationMode, Platform, PlatformWindow,
        PointerEventData, ScreenReader, UserEvent, WritableUtils, rect, spawn, use_drop, use_hook,
        use_side_effect_with_deps,
    };
    use freya_winit::extensions::WinitPlatformExt;
    use freya_winit::renderer::{
        NativeEvent, NativeWindowEvent, NativeWindowEventAction, RendererContext,
    };
    use freya_winit::winit::window::WindowId;
    use torin::prelude::CursorPoint;

    use super::{ControllerContext, Settings, key_code, plugin, slider_orientation};
    use crate::controller::input::{ControllerEvent, EventQueue, InputThread};
    use crate::controller::nav::{self, Command, FocusMemory, FocusTarget, KeyPress};
    use crate::freya::focus_from_controller;
    use crate::spatial::Direction;
    use crate::{A11yRole, ControllerAction, GlyphSetting};
    use freya_core::prelude::AccessibilityId;

    thread_local! {
        static CONTEXT_POINT: Cell<Option<(f64, f64)>> = const { Cell::new(None) };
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

    fn reader_press() -> bool {
        cfg!(target_os = "macos") && ScreenReader::get().is_on()
    }

    fn press_key(window_id: WindowId, press: KeyPress, times: u32) {
        send_events(window_id, key_events(press, times));
    }

    fn key_events(press: KeyPress, times: u32) -> Vec<PlatformEvent> {
        let (mut key, mut code) = key_code(press);
        let mut modifiers = Modifiers::empty();
        if press == KeyPress::Enter && reader_press() {
            (key, code) = key_code(KeyPress::Space);
            modifiers = Modifiers::CONTROL | Modifiers::ALT;
        }
        let event = |name| PlatformEvent::Keyboard {
            name,
            key: key.clone(),
            code,
            modifiers,
        };
        (0..times)
            .flat_map(|_| {
                [
                    event(KeyboardEventName::KeyDown),
                    event(KeyboardEventName::KeyUp),
                ]
            })
            .collect()
    }

    fn toggle_press() -> KeyPress {
        if reader_press() {
            KeyPress::Enter
        } else {
            KeyPress::Space
        }
    }

    fn parked_field(window: &PlatformWindow) -> Option<AccessibilityId> {
        if *window.focused_accessibility_id.peek() != ACCESSIBILITY_ROOT_ID {
            return None;
        }
        let parked = plugin::parked(window.id)?;
        plugin::snapshot_for(window.id)?
            .target(parked)
            .map(|target| target.id)
    }

    fn confirm(window: &PlatformWindow, window_id: WindowId) {
        if let Some(field) = parked_field(window) {
            focus_from_controller(field);
            return;
        }
        let enter = key_events(KeyPress::Enter, 1);
        let sent = u8::try_from(enter.len()).unwrap_or(u8::MAX);
        send_events(window_id, enter);
        let focused = *window.focused_accessibility_id.peek();
        let Some(nav) = plugin::snapshot_for(window.id) else {
            return;
        };
        if let Some(owner) = nav.popup_owner(focused) {
            plugin::close_popup(window.id, owner, key_events(toggle_press(), 1), sent);
        } else if let Some((menu, depth)) = nav.menu_close(focused) {
            plugin::close_menu(window.id, menu, key_events(KeyPress::Escape, depth), sent);
        }
    }

    fn cancel(window: &PlatformWindow, window_id: WindowId) {
        let focused = *window.focused_accessibility_id.peek();
        let closer = plugin::snapshot_for(window.id).and_then(|nav| nav.popup_closer(focused));
        let Some(owner) = closer else {
            press_key(window_id, KeyPress::Escape, 1);
            return;
        };
        plugin::close_popup(window.id, owner, key_events(toggle_press(), 1), 0);
        window.send(UserEvent::RequestRedraw);
    }

    fn blur(window: &PlatformWindow) {
        let focused = *window.focused_accessibility_id.peek();
        if focused == ACCESSIBILITY_ROOT_ID {
            return;
        }
        plugin::park(window.id, focused);
        window.send(UserEvent::FocusAccessibilityNode(
            AccessibilityFocusStrategy::Node(ACCESSIBILITY_ROOT_ID),
        ));
    }

    fn scroll(window: &PlatformWindow, window_id: WindowId, x: f32, y: f32) {
        let focused = *window.focused_accessibility_id.peek();
        let cursor = match (
            plugin::wheel_point(window.id, focused),
            window.focused_accessibility_node.peek().bounds(),
        ) {
            (Some(Some((x, y))), _) => CursorPoint::new(f64::from(x), f64::from(y)),
            (Some(None), _) => return,
            (None, Some(bounds)) => {
                CursorPoint::new((bounds.x0 + bounds.x1) / 2.0, (bounds.y0 + bounds.y1) / 2.0)
            }
            (None, None) => {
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
        let Some((dx, dy)) = nav::reveal_logical(target, scale) else {
            return;
        };
        let Some((x, y)) = target
            .scroller
            .and_then(|scroller| plugin::scroller_point(window.id, scroller))
        else {
            return;
        };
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
        let parked = parked_field(window);
        let focused = parked.unwrap_or(*window.focused_accessibility_id.peek());
        let snapshot = plugin::snapshot_for(window.id).filter(|nav| !nav.is_empty());
        match snapshot {
            Some(nav) => {
                if let Some(press) = nav.menu_key(focused, direction) {
                    press_key(window_id, press, 1);
                    return;
                }
                let picked = nav.pick(focused, direction, &memory.borrow());
                if let Some(id) = picked {
                    memory.borrow_mut().record(focused, id, direction);
                    focus_from_controller(id);
                    if let Some(target) = nav.target(id) {
                        reveal(window, window_id, target);
                    }
                } else if let Some(field) = parked {
                    focus_from_controller(field);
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

    fn context_click(window: &PlatformWindow) -> Option<Vec<PlatformEvent>> {
        let focused = *window.focused_accessibility_id.peek();
        if focused == ACCESSIBILITY_ROOT_ID || plugin::traps(window.id, focused) {
            return None;
        }
        let node = window.focused_accessibility_node.peek();
        if node.is_disabled() {
            return None;
        }
        let anchor = plugin::snapshot_for(window.id)
            .and_then(|snapshot| snapshot.target(focused).map(nav::anchor));
        let (x, y) = match anchor {
            Some((x, y)) => (f64::from(x), f64::from(y)),
            None => {
                let bounds = node.bounds()?;
                ((bounds.x0 + bounds.x1) / 2.0, (bounds.y0 + bounds.y1) / 2.0)
            }
        };
        let scale = *window.scale_factor.peek();
        let scale = if scale > 0.0 { scale } else { 1.0 };
        CONTEXT_POINT.set(Some((x / scale, y / scale)));
        let cursor = CursorPoint::new(x, y);
        let click = |name| PlatformEvent::Mouse {
            name,
            cursor,
            button: Some(MouseButton::Right),
        };
        Some(vec![
            PlatformEvent::Mouse {
                name: MouseEventName::MouseMove,
                cursor,
                button: None,
            },
            click(MouseEventName::MouseDown),
            click(MouseEventName::MouseUp),
        ])
    }

    fn synthetic_move(at: (f64, f64)) -> bool {
        CONTEXT_POINT
            .get()
            .is_some_and(|point| !nav::pointer_moved(Some(point), at))
    }

    fn synthetic_click(event: &PointerEventData) -> bool {
        let Some(point) = CONTEXT_POINT.take() else {
            return false;
        };
        let at = event.global_location();
        event.button() == Some(MouseButton::Right) && !nav::pointer_moved(Some(point), (at.x, at.y))
    }

    fn select_tab(window: &PlatformWindow, window_id: WindowId, action: ControllerAction) -> bool {
        let focused = *window.focused_accessibility_id.peek();
        let Some(nav) = plugin::snapshot_for(window.id) else {
            return false;
        };
        let Some(tab) = nav.tab_for(focused, action) else {
            return false;
        };
        focus_from_controller(tab);
        if let Some(target) = nav.target(tab) {
            reveal(window, window_id, target);
        }
        plugin::press_when_focused(window.id, tab, key_events(KeyPress::Enter, 1));
        true
    }

    fn command(
        event: ControllerEvent,
        window: &PlatformWindow,
        mut context: ControllerContext,
    ) -> Option<Command> {
        if let ControllerEvent::Device(device) = event {
            context.device.set_if_modified(device);
            plugin::set_wanted(device.is_some());
            if device.is_none() {
                context.active.set_if_modified(false);
                plugin::set_active(false);
            }
            return None;
        }
        if !*window.is_app_focused.peek() {
            return None;
        }
        context.active.set_if_modified(true);
        plugin::set_active(true);
        let mut mode = window.navigation_mode;
        mode.set_if_modified(NavigationMode::Keyboard);
        let focused = parked_field(window).unwrap_or(*window.focused_accessibility_id.peek());
        let trapped = plugin::traps(window.id, focused);
        let disabled = window.focused_accessibility_node.peek().is_disabled();
        let blocked = trapped || disabled;
        let (role, orientation) = if blocked {
            (None, None)
        } else {
            let node = window.focused_accessibility_node.peek();
            let role = nav_role(node.role());
            let orientation = if role == Some(A11yRole::Slider) {
                slider_orientation(&node)
            } else {
                None
            };
            (role, orientation)
        };
        nav::translate(event, role, orientation, context.swap())
            .and_then(|command| nav::guard(command, blocked))
    }

    fn nav_role(role: Role) -> Option<A11yRole> {
        match role {
            Role::TextInput
            | Role::MultilineTextInput
            | Role::SearchInput
            | Role::DateInput
            | Role::DateTimeInput
            | Role::WeekInput
            | Role::MonthInput
            | Role::TimeInput
            | Role::EmailInput
            | Role::NumberInput
            | Role::PasswordInput
            | Role::PhoneNumberInput
            | Role::UrlInput => Some(A11yRole::TextField),
            role => A11yRole::from_accesskit(role),
        }
    }

    fn handle(
        event: ControllerEvent,
        window: &PlatformWindow,
        window_id: WindowId,
        context: ControllerContext,
        memory: &RefCell<FocusMemory<AccessibilityId>>,
    ) {
        let resting = !*context.active.peek()
            && *window.navigation_mode.peek() != NavigationMode::Keyboard
            && *window.focused_accessibility_id.peek() != ACCESSIBILITY_ROOT_ID;
        match command(event, window, context) {
            Some(Command::Focus(direction)) => {
                if !resting {
                    move_focus(window, window_id, direction, memory);
                }
            }
            Some(Command::Key(KeyPress::Enter)) => confirm(window, window_id),
            Some(Command::Key(KeyPress::Escape)) => cancel(window, window_id),
            Some(Command::Key(press)) => press_key(window_id, press, 1),
            Some(Command::Keys(press, times)) => press_key(window_id, press, times),
            Some(Command::Scroll { x, y }) => scroll(window, window_id, x, y),
            Some(Command::Action(action)) => {
                if select_tab(window, window_id, action) {
                    return;
                }
                if action == ControllerAction::Options
                    && let Some(click) = context_click(window)
                {
                    send_events(window_id, click);
                }
                context.emit_in(action, plugin::top_scope(window.id));
            }
            Some(Command::Blur) => blur(window),
            None => {}
        }
    }

    fn stop_input(thread: &RefCell<Option<InputThread>>, queue: &Weak<EventQueue>) {
        thread.borrow_mut().take();
        if let Some(queue) = queue.upgrade() {
            queue.retire();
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

            let queue = use_hook(|| {
                let queue = EventQueue::new();
                let weak = Arc::downgrade(&queue);
                let window = window.clone();
                let memory = RefCell::new(FocusMemory::default());
                spawn(async move {
                    loop {
                        let event = queue.next().await;
                        handle(event, &window, window_id, context, &memory);
                    }
                });
                weak
            });

            plugin::set_focused(window.id, *window.focused_accessibility_id.read());
            plugin::set_layout_scale(window.id, *window.scale_factor.read());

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
                let queue = queue.clone();
                use_side_effect_with_deps(&enabled, move |&enabled| {
                    if enabled {
                        let Some(sender) = queue.upgrade().map(|queue| queue.sender()) else {
                            return;
                        };
                        *thread.borrow_mut() =
                            InputThread::start(focus_flag.clone(), move |event| sender.send(event))
                                .ok();
                    } else {
                        stop_input(&thread, &queue);
                        plugin::set_wanted(false);
                        plugin::set_active(false);
                        context.device.set_if_modified(None);
                        context.active.set_if_modified(false);
                    }
                });
            }
            use_drop(move || {
                stop_input(&thread, &queue);
                plugin::set_wanted(false);
            });

            let last_pointer = use_hook(|| Rc::new(Cell::new(None::<(f64, f64)>)));
            let on_move = {
                let window = window.clone();
                move |e: Event<PointerEventData>| {
                    let point = e.global_location();
                    let point = (point.x, point.y);
                    if synthetic_move(point) {
                        return;
                    }
                    let moved = nav::pointer_moved(last_pointer.get(), point);
                    last_pointer.set(Some(point));
                    if moved {
                        leave_controller_mode(&window, context);
                    }
                }
            };
            let on_down = move |e: Event<PointerEventData>| {
                if !synthetic_click(&e) {
                    leave_controller_mode(&window, context);
                }
            };

            rect()
                .on_global_pointer_move(on_move)
                .on_global_pointer_down(on_down)
        }
    }

    #[cfg(test)]
    mod tests {
        use std::cell::{Cell, RefCell};

        use freya_core::integration::{ACCESSIBILITY_ROOT_ID, PlatformEvent};
        use freya_core::prelude::{
            AccessibilityExt, AccessibilityId, AccessibilityIdExt, AccessibilityRole, ChildrenExt,
            ContainerSizeExt, Event, EventHandlersExt, IntoElement, NavigationMode, Platform,
            PointerEventData, State, WritableUtils, rect, use_a11y, use_state,
        };
        use freya_testing::prelude::{TestingRunner, launch_test};
        use freya_winit::winit::window::WindowId;
        use torin::prelude::{CursorPoint, Size, Size2D};

        use accesskit::Role;

        use super::{
            ControllerDriver, command, context_click, handle, key_events, nav_role, plugin,
        };
        use crate::controller::input::{ControllerEvent, Device};
        use crate::controller::nav::{Command, FocusMemory, FocusTarget, KeyPress, NavSnapshot};
        use crate::freya::controller::ControllerContext;
        use crate::spatial::{Direction, Rect};
        use crate::{A11yRole, ControllerButton, ControllerFamily};

        thread_local! {
            static CONTROLS: Cell<Option<([AccessibilityId; 3], State<bool>)>> =
                const { Cell::new(None) };
        }

        thread_local! {
            static MENU: Cell<Option<AccessibilityId>> = const { Cell::new(None) };
            static OPENED: Cell<u32> = const { Cell::new(0) };
            static POINTER: Cell<Option<(f64, f64)>> = const { Cell::new(None) };
        }

        fn app() -> impl IntoElement {
            rect()
        }

        fn menu_app() -> impl IntoElement {
            let id = use_a11y();
            MENU.set(Some(id));
            rect()
                .on_global_pointer_move(|e: Event<PointerEventData>| {
                    let at = e.global_location();
                    POINTER.set(Some((at.x, at.y)));
                })
                .child(ControllerDriver::new().enabled(false))
                .child(
                    rect()
                        .width(Size::px(120.))
                        .height(Size::px(40.))
                        .a11y_id(id)
                        .a11y_role(AccessibilityRole::Button)
                        .a11y_focusable(true)
                        .on_secondary_down(|_| OPENED.set(OPENED.get() + 1)),
                )
        }

        fn active(test: &TestingRunner) -> bool {
            test.run_in(|| *ControllerContext::get().active.peek())
        }

        #[test]
        fn west_points_at_the_focused_control_then_right_clicks_it_in_controller_mode() {
            let mut test = launch_test(menu_app);
            settle(&mut test);
            let id = MENU.get().expect("app rendered");
            test.run_in(|| id.request_focus());
            settle(&mut test);
            OPENED.set(0);
            let before = action_seq(&test);
            drive(&mut test, ControllerEvent::Button(ControllerButton::West));
            assert_eq!(action_seq(&test), before + 1);
            let center = test.run_in(|| {
                let window = Platform::get().current_window();
                let bounds = window
                    .focused_accessibility_node
                    .peek()
                    .bounds()
                    .expect("laid out");
                ((bounds.x0 + bounds.x1) / 2.0, (bounds.y0 + bounds.y1) / 2.0)
            });
            POINTER.set(None);
            let events = test
                .run_in(|| context_click(&Platform::get().current_window()))
                .expect("a focused control gets a right click");
            for event in events {
                test.send_event(event);
            }
            settle(&mut test);
            assert_eq!(POINTER.get(), Some(center));
            assert_eq!(OPENED.get(), 1);
            assert!(active(&test));
            assert_eq!(navigation_mode(&test), NavigationMode::Keyboard);
            test.move_cursor(CursorPoint::new(300.0, 300.0));
            settle(&mut test);
            assert!(!active(&test));
            test.run_in(|| ACCESSIBILITY_ROOT_ID.request_focus());
            settle(&mut test);
            assert_eq!(
                test.run_in(|| context_click(&Platform::get().current_window())),
                None
            );
        }

        fn driver_app() -> impl IntoElement {
            rect().child(ControllerDriver::new().enabled(false))
        }

        #[test]
        fn popup_entry_reveals_use_the_scale_freya_lays_out_with() {
            let (mut test, ()) =
                TestingRunner::new(driver_app, Size2D::new(500., 500.), |_| {}, 2.5);
            settle(&mut test);
            let window = test.run_in(|| Platform::get().current_window().id);
            assert_eq!(plugin::layout_scale(window, 1.0), 2.5);
        }

        fn controls_app() -> impl IntoElement {
            let ids = [use_a11y(), use_a11y(), use_a11y()];
            let disabled = use_state(|| false);
            CONTROLS.set(Some((ids, disabled)));
            let off = disabled();
            rect()
                .child(
                    rect()
                        .width(Size::px(120.))
                        .height(Size::px(40.))
                        .a11y_id(ids[0])
                        .a11y_role(AccessibilityRole::CheckBox)
                        .a11y_focusable(true)
                        .a11y_builder(move |node| {
                            if off {
                                node.set_disabled();
                            }
                        }),
                )
                .child(
                    rect()
                        .width(Size::px(120.))
                        .height(Size::px(40.))
                        .a11y_id(ids[1])
                        .a11y_role(AccessibilityRole::TextInput)
                        .a11y_focusable(true),
                )
                .child(
                    rect()
                        .width(Size::px(120.))
                        .height(Size::px(40.))
                        .a11y_id(ids[2])
                        .a11y_role(AccessibilityRole::Slider)
                        .a11y_focusable(true),
                )
        }

        fn slot(id: AccessibilityId, row: f32) -> FocusTarget<AccessibilityId> {
            FocusTarget::new(id, Rect::new(0.0, row * 40.0, 120.0, 40.0))
        }

        fn remember(test: &TestingRunner, targets: Vec<FocusTarget<AccessibilityId>>) {
            test.run_in(|| {
                let window = Platform::get().current_window();
                plugin::remember(
                    window.id,
                    NavSnapshot {
                        viewport: Rect::new(0.0, 0.0, 500.0, 500.0),
                        top_scope: targets.iter().find_map(|target| target.scope),
                        targets,
                        focus: None,
                    },
                );
            });
        }

        fn drive(test: &mut TestingRunner, event: ControllerEvent) {
            test.run_in(|| {
                let window = Platform::get().current_window();
                let window_id: WindowId = window.id.into();
                let context = ControllerContext::get();
                handle(
                    ControllerEvent::Device(pad(ControllerFamily::Xbox)),
                    &window,
                    window_id,
                    context,
                    &RefCell::new(FocusMemory::default()),
                );
                handle(
                    event,
                    &window,
                    window_id,
                    context,
                    &RefCell::new(FocusMemory::default()),
                );
            });
            settle(test);
        }

        fn park_field(test: &mut TestingRunner, field: AccessibilityId) {
            test.run_in(|| field.request_focus());
            settle(test);
            test.run_in(|| {
                let window = Platform::get().current_window();
                plugin::park(window.id, field);
                ACCESSIBILITY_ROOT_ID.request_focus();
            });
            settle(test);
            assert_eq!(focused_node(test).0, ACCESSIBILITY_ROOT_ID);
        }

        fn navigation_mode(test: &TestingRunner) -> NavigationMode {
            test.run_in(|| *Platform::get().current_window().navigation_mode.peek())
        }

        fn action_seq(test: &TestingRunner) -> u64 {
            test.run_in(|| ControllerContext::get().action.peek().seq)
        }

        #[test]
        fn confirm_returns_to_a_parked_text_field() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            park_field(&mut test, ids[1]);
            remember(&test, vec![slot(ids[1], 1.0)]);
            drive(&mut test, ControllerEvent::Button(ControllerButton::South));
            assert_eq!(focused_node(&test).0, ids[1]);
        }

        #[test]
        fn confirm_returns_to_a_parked_text_field_inside_a_dialog() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            park_field(&mut test, ids[1]);
            let dialog = AccessibilityId(9_999);
            remember(
                &test,
                vec![FocusTarget {
                    scope: Some(dialog),
                    ..slot(ids[1], 1.0)
                }],
            );
            assert_eq!(
                press(&test, ControllerEvent::Button(ControllerButton::South)),
                Some(Command::Key(KeyPress::Enter))
            );
            drive(&mut test, ControllerEvent::Button(ControllerButton::South));
            assert_eq!(focused_node(&test).0, ids[1]);
        }

        #[test]
        fn a_move_with_no_neighbour_returns_to_a_parked_text_field() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            park_field(&mut test, ids[1]);
            remember(&test, vec![slot(ids[1], 1.0)]);
            drive(&mut test, ControllerEvent::Move(Direction::Down));
            assert_eq!(focused_node(&test).0, ids[1]);
        }

        #[test]
        fn any_first_controller_press_shows_keyboard_focus() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            test.run_in(|| ids[2].request_focus());
            settle(&mut test);
            assert_eq!(navigation_mode(&test), NavigationMode::NotKeyboard);
            assert_eq!(
                press(&test, ControllerEvent::Move(Direction::Right)),
                Some(Command::Key(KeyPress::ArrowRight))
            );
            assert_eq!(navigation_mode(&test), NavigationMode::Keyboard);
        }

        #[test]
        fn the_first_move_after_a_click_only_reveals_focus() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            test.run_in(|| ids[0].request_focus());
            settle(&mut test);
            remember(&test, vec![slot(ids[0], 0.0), slot(ids[1], 1.0)]);
            drive(&mut test, ControllerEvent::Move(Direction::Down));
            assert_eq!(focused_node(&test).0, ids[0]);
            assert_eq!(navigation_mode(&test), NavigationMode::Keyboard);
            drive(&mut test, ControllerEvent::Move(Direction::Down));
            assert_eq!(focused_node(&test).0, ids[1]);
        }

        #[test]
        fn bumpers_on_a_tab_focus_the_next_tab_instead_of_emitting_an_action() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            let group = AccessibilityId(9_998);
            let tab = |id, row| FocusTarget {
                tab: true,
                tab_group: Some(group),
                ..slot(id, row)
            };
            remember(&test, vec![tab(ids[0], 0.0), tab(ids[1], 1.0)]);
            test.run_in(|| ids[0].request_focus());
            settle(&mut test);
            let before = action_seq(&test);
            drive(
                &mut test,
                ControllerEvent::Button(ControllerButton::RightBumper),
            );
            assert_eq!(focused_node(&test).0, ids[1]);
            assert_eq!(action_seq(&test), before);
            drive(
                &mut test,
                ControllerEvent::Button(ControllerButton::RightBumper),
            );
            assert_eq!(focused_node(&test).0, ids[0]);
        }

        #[test]
        fn bumpers_outside_a_tab_group_emit_their_action() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            remember(&test, vec![slot(ids[0], 0.0), slot(ids[1], 1.0)]);
            test.run_in(|| ids[0].request_focus());
            settle(&mut test);
            let before = action_seq(&test);
            drive(
                &mut test,
                ControllerEvent::Button(ControllerButton::RightBumper),
            );
            assert_eq!(focused_node(&test).0, ids[0]);
            assert_eq!(action_seq(&test), before + 1);
        }

        fn picked_menu_item(test: &mut TestingRunner, item: FocusTarget<AccessibilityId>) {
            remember(test, vec![item]);
            test.run_in(|| item.id.request_focus());
            settle(test);
            drive(test, ControllerEvent::Button(ControllerButton::South));
        }

        fn closing_keys(test: &TestingRunner) -> Option<(AccessibilityId, Vec<PlatformEvent>)> {
            test.run_in(|| plugin::closing_keys(Platform::get().current_window().id))
        }

        #[test]
        fn confirm_on_a_submenu_item_closes_every_menu_after_the_press() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            let submenu = AccessibilityId(9_996);
            picked_menu_item(
                &mut test,
                FocusTarget {
                    scope: Some(submenu),
                    menu_depth: 2,
                    ..slot(ids[0], 0.0)
                },
            );
            assert_eq!(
                closing_keys(&test),
                Some((submenu, key_events(KeyPress::Escape, 2)))
            );
        }

        #[test]
        fn confirm_on_a_submenu_opener_leaves_the_menu_open() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            picked_menu_item(
                &mut test,
                FocusTarget {
                    scope: Some(AccessibilityId(9_996)),
                    menu_depth: 1,
                    opens_menu: true,
                    ..slot(ids[0], 0.0)
                },
            );
            assert_eq!(closing_keys(&test), None);
        }

        fn settle(test: &mut TestingRunner) {
            for _ in 0..4 {
                test.sync_and_update();
            }
        }

        fn press(test: &TestingRunner, event: ControllerEvent) -> Option<Command> {
            test.run_in(|| {
                let window = Platform::get().current_window();
                let context = ControllerContext::get();
                command(
                    ControllerEvent::Device(pad(ControllerFamily::Xbox)),
                    &window,
                    context,
                );
                command(event, &window, context)
            })
        }

        fn focused_node(test: &TestingRunner) -> (AccessibilityId, bool) {
            test.run_in(|| {
                let window = Platform::get().current_window();
                let id = *window.focused_accessibility_id.peek();
                (id, window.focused_accessibility_node.peek().is_disabled())
            })
        }

        #[test]
        fn a_focused_control_that_turns_disabled_takes_no_activation() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, mut disabled) = CONTROLS.get().expect("app rendered");
            test.run_in(|| ids[0].request_focus());
            settle(&mut test);
            assert_eq!(
                press(&test, ControllerEvent::Button(ControllerButton::South)),
                Some(Command::Key(KeyPress::Enter))
            );
            test.run_in(|| disabled.set(true));
            settle(&mut test);
            assert_eq!(focused_node(&test), (ids[0], true));
            assert_eq!(
                press(&test, ControllerEvent::Button(ControllerButton::South)),
                None
            );
            assert_ne!(
                press(&test, ControllerEvent::Button(ControllerButton::North)),
                Some(Command::Key(KeyPress::Space))
            );
            assert_eq!(
                press(&test, ControllerEvent::Move(Direction::Right)),
                Some(Command::Focus(Direction::Right))
            );
            assert_eq!(
                press(&test, ControllerEvent::Button(ControllerButton::East)),
                Some(Command::Key(KeyPress::Escape))
            );
        }

        #[test]
        fn cancel_in_a_focused_text_input_blurs_it() {
            let mut test = launch_test(controls_app);
            settle(&mut test);
            let (ids, _) = CONTROLS.get().expect("app rendered");
            test.run_in(|| ids[1].request_focus());
            settle(&mut test);
            assert_eq!(focused_node(&test), (ids[1], false));
            assert_eq!(
                press(&test, ControllerEvent::Button(ControllerButton::East)),
                Some(Command::Blur)
            );
        }

        fn pad(family: ControllerFamily) -> Option<Device> {
            Some(Device {
                family: Some(family),
                kind: None,
            })
        }

        #[test]
        fn every_text_input_counts_as_a_text_field() {
            for role in [
                Role::TextInput,
                Role::MultilineTextInput,
                Role::PasswordInput,
                Role::SearchInput,
            ] {
                assert_eq!(nav_role(role), Some(A11yRole::TextField), "{role:?}");
            }
            assert_eq!(nav_role(Role::Button), Some(A11yRole::Button));
        }

        #[test]
        fn a_pad_switch_maps_its_first_button_with_the_new_layout() {
            let test = launch_test(app);
            let presses = test.run_in(|| {
                let window = Platform::get().current_window();
                let context = ControllerContext::get();
                let east = ControllerEvent::Button(ControllerButton::East);
                command(
                    ControllerEvent::Device(pad(ControllerFamily::Xbox)),
                    &window,
                    context,
                );
                let before = command(east, &window, context);
                command(
                    ControllerEvent::Device(pad(ControllerFamily::Nintendo)),
                    &window,
                    context,
                );
                let after = command(east, &window, context);
                (before, after)
            });
            assert_eq!(
                presses,
                (
                    Some(Command::Key(KeyPress::Escape)),
                    Some(Command::Key(KeyPress::Enter))
                )
            );
        }
    }
}
