use std::cell::RefCell;
use std::collections::HashMap;
use std::iter::successors;
use std::sync::atomic::{AtomicBool, Ordering};

use accesskit::{Action, HasPopup, Node, Role};
use freya_core::integration::{
    ACCESSIBILITY_ROOT_ID, AccessibilityState, EventName, NodeId, PlatformEvent, TouchPhase, Tree,
    WheelEventName, WheelSource,
};
use freya_core::prelude::{
    AccessibilityFocusStrategy, AccessibilityId, Focusable, Interactive, Layer, UserEvent,
};
use freya_winit::plugins::{FreyaPlugin, PluginEvent, PluginHandle};
use freya_winit::renderer::{NativeEvent, NativeWindowEvent, NativeWindowEventAction};
use freya_winit::winit::window::WindowId;
use torin::prelude::{Area, CursorPoint};

use super::is_scope;
use crate::controller::nav::{
    FocusTarget, NavSnapshot, Roving, ScopeHistory, reveal_logical, scroll_point,
};
use crate::spatial::Rect;

const SCROLL_CLIP_DEPTH: usize = 3;
const RESTORE_FRAMES: u8 = 4;
const CLOSE_FRAMES: u8 = 30;
const FOCUS_FRAMES: u8 = 8;

type Snapshot = NavSnapshot<AccessibilityId>;

#[cfg_attr(not(feature = "gilrs"), allow(dead_code))]
#[derive(Clone, Debug, Default)]
struct WheelArea {
    region: Rect,
    blockers: Vec<Rect>,
    scrollers: Vec<Rect>,
}

impl WheelArea {
    fn point(&self) -> Option<(f32, f32)> {
        scroll_point(self.region, &self.blockers, &self.scrollers)
    }
}

#[cfg_attr(not(feature = "gilrs"), allow(dead_code))]
#[derive(Clone, Debug, PartialEq)]
enum Closing {
    Pending {
        owner: AccessibilityId,
        keys: Vec<PlatformEvent>,
        events: u8,
    },
    Focusing {
        owner: AccessibilityId,
        keys: Vec<PlatformEvent>,
        frames: u8,
    },
    Releasing {
        owner: AccessibilityId,
        keys: Vec<PlatformEvent>,
        events: u8,
        before: Vec<AccessibilityId>,
    },
    Waiting(AccessibilityId, u8),
}

#[derive(Clone, Debug, PartialEq)]
enum CloseStep {
    Hold,
    Focus(AccessibilityId),
    Press(Vec<PlatformEvent>),
    Redraw,
}

impl Closing {
    fn measured(&mut self) -> bool {
        match self {
            Closing::Pending { events, .. } | Closing::Releasing { events, .. } if *events > 0 => {
                *events -= 1;
                *events == 0
            }
            _ => false,
        }
    }

    fn advance(
        self,
        open: &[AccessibilityId],
        focused: AccessibilityId,
    ) -> Option<(Closing, CloseStep)> {
        match self {
            Closing::Pending { owner, .. }
            | Closing::Focusing { owner, .. }
            | Closing::Releasing { owner, .. }
            | Closing::Waiting(owner, _)
                if !open.contains(&owner) =>
            {
                None
            }
            Closing::Releasing { owner, before, .. }
                if open
                    .iter()
                    .any(|scope| *scope != owner && !before.contains(scope)) =>
            {
                None
            }
            Closing::Releasing {
                owner,
                keys,
                events,
                before,
            } if events > 0 => Some((
                Closing::Releasing {
                    owner,
                    keys,
                    events,
                    before,
                },
                CloseStep::Hold,
            )),
            Closing::Releasing { owner, keys, .. } => Some((
                Closing::Waiting(owner, CLOSE_FRAMES),
                CloseStep::Press(keys),
            )),
            Closing::Pending {
                owner,
                keys,
                events,
            } if events > 0 => Some((
                Closing::Pending {
                    owner,
                    keys,
                    events,
                },
                CloseStep::Hold,
            )),
            Closing::Pending { owner, keys, .. } => Some((
                Closing::Focusing {
                    owner,
                    keys,
                    frames: FOCUS_FRAMES,
                },
                CloseStep::Focus(owner),
            )),
            Closing::Focusing { owner, keys, .. } if focused == owner => Some((
                Closing::Waiting(owner, CLOSE_FRAMES),
                CloseStep::Press(keys),
            )),
            Closing::Focusing { frames: 0, .. } | Closing::Waiting(_, 0) => None,
            Closing::Focusing {
                owner,
                keys,
                frames,
            } => Some((
                Closing::Focusing {
                    owner,
                    keys,
                    frames: frames - 1,
                },
                CloseStep::Redraw,
            )),
            Closing::Waiting(owner, left) => {
                Some((Closing::Waiting(owner, left - 1), CloseStep::Hold))
            }
        }
    }
}

#[cfg_attr(not(feature = "gilrs"), allow(dead_code))]
#[derive(Clone, Debug, PartialEq)]
struct Pressing {
    target: AccessibilityId,
    keys: Vec<PlatformEvent>,
    frames: u8,
}

impl Pressing {
    fn advance(self, focused: AccessibilityId) -> Option<(Option<Pressing>, CloseStep)> {
        if focused == self.target {
            return Some((None, CloseStep::Press(self.keys)));
        }
        if self.frames == 0 {
            return None;
        }
        Some((
            Some(Pressing {
                frames: self.frames - 1,
                ..self
            }),
            CloseStep::Redraw,
        ))
    }
}

#[cfg_attr(not(feature = "gilrs"), allow(dead_code))]
#[derive(Clone, Debug, Default)]
struct Frame {
    nav: Snapshot,
    scrollers: HashMap<AccessibilityId, WheelArea>,
    page: WheelArea,
    open: Vec<AccessibilityId>,
}

static WANTED: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);

thread_local! {
    static FRAMES: RefCell<HashMap<u64, Frame>> = RefCell::new(HashMap::new());
    static FOCUSED: RefCell<HashMap<u64, AccessibilityId>> = RefCell::new(HashMap::new());
    static ENTERED: RefCell<HashMap<u64, (AccessibilityId, AccessibilityId)>> =
        RefCell::new(HashMap::new());
    static HISTORY: RefCell<HashMap<u64, ScopeHistory<AccessibilityId>>> =
        RefCell::new(HashMap::new());
    static RESTORING: RefCell<HashMap<u64, (AccessibilityId, u8)>> =
        RefCell::new(HashMap::new());
    static CLOSING: RefCell<HashMap<u64, Closing>> = RefCell::new(HashMap::new());
    static PARKED: RefCell<HashMap<u64, AccessibilityId>> = RefCell::new(HashMap::new());
    static PRESSING: RefCell<HashMap<u64, Pressing>> = RefCell::new(HashMap::new());
    static SCALES: RefCell<HashMap<u64, f64>> = RefCell::new(HashMap::new());
}

#[cfg(feature = "gilrs")]
pub(super) fn set_wanted(wanted: bool) {
    WANTED.store(wanted, Ordering::Relaxed);
}

#[cfg(feature = "gilrs")]
pub(super) fn set_active(active: bool) {
    ACTIVE.store(active, Ordering::Relaxed);
}

pub(super) fn layout_scale(window: u64, native: f64) -> f32 {
    SCALES
        .with_borrow(|all| all.get(&window).copied())
        .filter(|scale| *scale > 0.0)
        .unwrap_or(native) as f32
}

#[cfg(feature = "gilrs")]
pub(super) fn set_layout_scale(window: u64, scale: f64) {
    SCALES.with_borrow_mut(|all| all.insert(window, scale));
}

#[cfg(feature = "gilrs")]
pub(super) fn set_focused(window: u64, focused: AccessibilityId) {
    FOCUSED.with_borrow_mut(|all| all.insert(window, focused));
}

pub(super) fn snapshot_for(window: u64) -> Option<Snapshot> {
    FRAMES.with_borrow(|frames| frames.get(&window).map(|frame| frame.nav.clone()))
}

#[cfg(feature = "gilrs")]
pub(super) fn traps(window: u64, focused: AccessibilityId) -> bool {
    FRAMES.with_borrow(|frames| {
        frames
            .get(&window)
            .is_some_and(|frame| frame.nav.traps(focused))
    })
}

#[cfg(feature = "gilrs")]
pub(super) fn top_scope(window: u64) -> Option<AccessibilityId> {
    FRAMES.with_borrow(|frames| frames.get(&window)?.nav.top_scope)
}

#[cfg(feature = "gilrs")]
pub(super) fn close_popup(
    window: u64,
    owner: AccessibilityId,
    keys: Vec<PlatformEvent>,
    events: u8,
) {
    CLOSING.with_borrow_mut(|all| {
        all.insert(
            window,
            Closing::Pending {
                owner,
                keys,
                events,
            },
        )
    });
}

#[cfg(feature = "gilrs")]
pub(super) fn close_menu(
    window: u64,
    owner: AccessibilityId,
    keys: Vec<PlatformEvent>,
    events: u8,
) {
    let before = FRAMES.with_borrow(|frames| {
        frames
            .get(&window)
            .map(|frame| frame.open.clone())
            .unwrap_or_default()
    });
    CLOSING.with_borrow_mut(|all| {
        all.insert(
            window,
            Closing::Releasing {
                owner,
                keys,
                events,
                before,
            },
        )
    });
}

#[cfg(all(test, feature = "gilrs"))]
pub(super) fn closing_keys(window: u64) -> Option<(AccessibilityId, Vec<PlatformEvent>)> {
    CLOSING.with_borrow(|all| match all.get(&window)? {
        Closing::Pending { owner, keys, .. } | Closing::Releasing { owner, keys, .. } => {
            Some((*owner, keys.clone()))
        }
        _ => None,
    })
}

#[cfg(feature = "gilrs")]
pub(super) fn press_when_focused(window: u64, target: AccessibilityId, keys: Vec<PlatformEvent>) {
    PRESSING.with_borrow_mut(|all| {
        all.insert(
            window,
            Pressing {
                target,
                keys,
                frames: FOCUS_FRAMES,
            },
        )
    });
}

#[cfg(all(test, feature = "gilrs"))]
pub(super) fn remember(window: u64, nav: Snapshot) {
    FRAMES.with_borrow_mut(|frames| {
        frames.insert(
            window,
            Frame {
                nav,
                ..Frame::default()
            },
        )
    });
}

#[cfg(feature = "gilrs")]
pub(super) fn park(window: u64, id: AccessibilityId) {
    PARKED.with_borrow_mut(|all| all.insert(window, id));
}

#[cfg(feature = "gilrs")]
pub(super) fn parked(window: u64) -> Option<AccessibilityId> {
    PARKED.with_borrow(|all| all.get(&window).copied())
}

#[cfg(feature = "gilrs")]
pub(super) fn wheel_point(window: u64, focused: AccessibilityId) -> Option<Option<(f32, f32)>> {
    FRAMES.with_borrow(|frames| {
        let frame = frames.get(&window)?;
        let nav = &frame.nav;
        let scroller = if nav.traps(focused) {
            None
        } else {
            nav.target(focused)
                .or(nav.focus.as_ref().filter(|focus| focus.id == focused))
                .and_then(|target| target.scroller)
        };
        let area = scroller
            .and_then(|scroller| frame.scrollers.get(&scroller))
            .unwrap_or(&frame.page);
        Some(area.point())
    })
}

#[cfg(feature = "gilrs")]
pub(super) fn scroller_point(window: u64, scroller: AccessibilityId) -> Option<(f32, f32)> {
    FRAMES.with_borrow(|frames| frames.get(&window)?.scrollers.get(&scroller)?.point())
}

fn forget(window: u64) {
    FRAMES.with_borrow_mut(|frames| frames.remove(&window));
    ENTERED.with_borrow_mut(|entered| entered.remove(&window));
    HISTORY.with_borrow_mut(|history| history.remove(&window));
    RESTORING.with_borrow_mut(|restoring| restoring.remove(&window));
    CLOSING.with_borrow_mut(|closing| closing.remove(&window));
    PARKED.with_borrow_mut(|parked| parked.remove(&window));
    PRESSING.with_borrow_mut(|pressing| pressing.remove(&window));
}

pub fn is_candidate(focusable: &Focusable, node: &Node) -> bool {
    let wanted = match focusable {
        Focusable::Enabled => true,
        Focusable::Disabled => false,
        Focusable::Unknown => node.supports_action(Action::Click),
    };
    wanted && !node.is_disabled()
}

pub struct ControllerPlugin;

impl FreyaPlugin for ControllerPlugin {
    fn plugin_id(&self) -> &'static str {
        "polyfrost-controller-navigation"
    }

    fn on_event(&mut self, event: &mut PluginEvent, handle: PluginHandle) {
        match event {
            PluginEvent::AfterAccessibility { window, tree, .. } => {
                let id = u64::from(window.id());
                if !WANTED.load(Ordering::Relaxed) {
                    forget(id);
                    return;
                }
                let focused = FOCUSED
                    .with_borrow(|all| all.get(&id).copied())
                    .unwrap_or(ACCESSIBILITY_ROOT_ID);
                let frame = frame(tree, focused);
                let restore = HISTORY.with_borrow_mut(|all| {
                    all.entry(id).or_default().track(&frame.nav, &frame.open)
                });
                let parked = settle_parked(id, focused);
                if ACTIVE.load(Ordering::Relaxed) {
                    let scale = layout_scale(id, window.scale_factor());
                    if let Some(opener) = restore {
                        RESTORING.with_borrow_mut(|all| all.insert(id, (opener, RESTORE_FRAMES)));
                        focus_node(window.id(), opener, &handle);
                    } else if closing(window.id(), &frame.open, focused, &handle) {
                        ENTERED.with_borrow_mut(|entered| entered.remove(&id));
                    } else if pressing(window.id(), focused, &handle) {
                        ENTERED.with_borrow_mut(|entered| entered.remove(&id));
                    } else if !restoring(id, &frame.nav, focused)
                        && !parked.is_some_and(|parked| holds(&frame.nav, parked))
                    {
                        enter_popout(window.id(), &frame, focused, scale, &handle);
                    }
                }
                FRAMES.with_borrow_mut(|frames| frames.insert(id, frame));
            }
            PluginEvent::FinishedMeasuringEvents { window, .. } => {
                let id = u64::from(window.id());
                let ready =
                    CLOSING.with_borrow_mut(|all| all.get_mut(&id).is_some_and(Closing::measured));
                if ready {
                    request_redraw(window.id(), &handle);
                }
            }
            PluginEvent::WindowClosed { window, .. } => {
                let id = u64::from(window.id());
                forget(id);
                FOCUSED.with_borrow_mut(|all| all.remove(&id));
                SCALES.with_borrow_mut(|all| all.remove(&id));
            }
            _ => {}
        }
    }
}

fn enter_popout(
    window_id: WindowId,
    frame: &Frame,
    focused: AccessibilityId,
    scale: f32,
    handle: &PluginHandle,
) {
    let window = u64::from(window_id);
    let nav = &frame.nav;
    let Some(target) = nav.entry() else {
        ENTERED.with_borrow_mut(|entered| entered.remove(&window));
        return;
    };
    let attempt = (focused, target);
    let repeated =
        ENTERED.with_borrow_mut(|entered| entered.insert(window, attempt)) == Some(attempt);
    if repeated {
        return;
    }
    focus_node(window_id, target, handle);
    if let Some(target) = nav.target(target) {
        reveal_entry(window_id, frame, target, scale, handle);
    }
}

fn settle_parked(window: u64, focused: AccessibilityId) -> Option<AccessibilityId> {
    PARKED.with_borrow_mut(|all| {
        let parked = all.get(&window).copied()?;
        if focused != ACCESSIBILITY_ROOT_ID && focused != parked {
            all.remove(&window);
            return None;
        }
        Some(parked)
    })
}

fn holds(nav: &Snapshot, parked: AccessibilityId) -> bool {
    nav.top_scope.is_some()
        && nav
            .target(parked)
            .is_some_and(|target| target.scope == nav.top_scope)
}

fn reveal_entry(
    window_id: WindowId,
    frame: &Frame,
    target: &FocusTarget<AccessibilityId>,
    scale: f32,
    handle: &PluginHandle,
) {
    let Some((dx, dy)) = reveal_logical(target, scale) else {
        return;
    };
    let Some((x, y)) = target
        .scroller
        .and_then(|scroller| frame.scrollers.get(&scroller))
        .and_then(WheelArea::point)
    else {
        return;
    };
    send_platform_event(
        window_id,
        PlatformEvent::Wheel {
            name: WheelEventName::Wheel,
            scroll: CursorPoint::new(f64::from(dx), f64::from(dy)),
            cursor: CursorPoint::new(f64::from(x), f64::from(y)),
            source: WheelSource::Custom,
            phase: TouchPhase::Moved,
        },
        handle,
    );
}

fn closing(
    window_id: WindowId,
    open: &[AccessibilityId],
    focused: AccessibilityId,
    handle: &PluginHandle,
) -> bool {
    let window = u64::from(window_id);
    let Some(state) = CLOSING.with_borrow_mut(|all| all.remove(&window)) else {
        return false;
    };
    let Some((next, step)) = state.advance(open, focused) else {
        return false;
    };
    CLOSING.with_borrow_mut(|all| all.insert(window, next));
    match step {
        CloseStep::Hold => {}
        CloseStep::Focus(owner) => focus_node(window_id, owner, handle),
        CloseStep::Press(keys) => {
            for key in keys {
                send_platform_event(window_id, key, handle);
            }
        }
        CloseStep::Redraw => request_redraw(window_id, handle),
    }
    true
}

fn pressing(window_id: WindowId, focused: AccessibilityId, handle: &PluginHandle) -> bool {
    let window = u64::from(window_id);
    let Some(state) = PRESSING.with_borrow_mut(|all| all.remove(&window)) else {
        return false;
    };
    let Some((next, step)) = state.advance(focused) else {
        return false;
    };
    if let Some(next) = next {
        PRESSING.with_borrow_mut(|all| all.insert(window, next));
    }
    match step {
        CloseStep::Press(keys) => {
            for key in keys {
                send_platform_event(window_id, key, handle);
            }
        }
        CloseStep::Redraw => request_redraw(window_id, handle),
        CloseStep::Hold | CloseStep::Focus(_) => {}
    }
    true
}

fn request_redraw(window_id: WindowId, handle: &PluginHandle) {
    handle.send_event_loop_event(NativeEvent::Window(NativeWindowEvent {
        window_id,
        action: NativeWindowEventAction::User(UserEvent::RequestRedraw),
    }));
}

fn send_platform_event(window_id: WindowId, event: PlatformEvent, handle: &PluginHandle) {
    handle.send_event_loop_event(NativeEvent::Window(NativeWindowEvent {
        window_id,
        action: NativeWindowEventAction::PlatformEvent(event),
    }));
}

fn restoring(window: u64, nav: &Snapshot, focused: AccessibilityId) -> bool {
    RESTORING.with_borrow_mut(|all| {
        let Some((opener, left)) = all.get_mut(&window) else {
            return false;
        };
        let settled = focused == *opener
            || *left == 0
            || nav.focus.is_some()
            || nav.target(*opener).is_none();
        if settled {
            all.remove(&window);
            return false;
        }
        *left -= 1;
        true
    })
}

fn focus_node(window_id: WindowId, target: AccessibilityId, handle: &PluginHandle) {
    handle.send_event_loop_event(NativeEvent::Window(NativeWindowEvent {
        window_id,
        action: NativeWindowEventAction::User(UserEvent::FocusAccessibilityNode(
            AccessibilityFocusStrategy::Node(target),
        )),
    }));
}

fn rect_of(area: &Area) -> Rect {
    Rect::from_ltrb(area.min_x(), area.min_y(), area.max_x(), area.max_y())
}

fn frame(tree: &Tree, focused: AccessibilityId) -> Frame {
    let viewport = tree
        .layout
        .get(&NodeId::ROOT)
        .map(|node| rect_of(&node.visible_area()))
        .unwrap_or_default();
    let selects = selects(tree);
    let mut targets = Vec::new();
    let mut focus = None;
    let mut top: Option<(usize, AccessibilityId, Option<Rect>)> = None;
    let mut open = Vec::new();
    let mut scrollers: Vec<(AccessibilityId, NodeId)> = Vec::new();
    tree.traverse_depth(|node_id| {
        let Some(state) = tree.accessibility_state.get(&node_id) else {
            return;
        };
        let is_focus = state.a11y_id == focused && node_id != NodeId::ROOT;
        let Some(element) = tree.elements.get(&node_id) else {
            return;
        };
        let data = element.accessibility();
        let candidate = is_candidate(&state.a11y_focusable, &data.builder);
        let opens_scope = is_scope(data.builder.role());
        let popup = popup_of(tree, node_id, state, &selects);
        for scope in popup
            .into_iter()
            .chain(opens_scope.then_some(state.a11y_id))
        {
            if !open.contains(&scope) {
                open.push(scope);
            }
        }
        if !candidate && !is_focus && !opens_scope {
            return;
        }
        let Some(layout) = tree.layout.get(&node_id) else {
            return;
        };
        let area = layout.visible_area();
        let (mut scope, mut depth) = scope_of(tree, node_id);
        if popup.is_some() {
            scope = popup;
            depth += 1;
        }
        let deeper = |top: Option<(usize, AccessibilityId, Option<Rect>)>| {
            top.is_none_or(|(at, _, _)| depth >= at)
        };
        if opens_scope && deeper(top) && reachable(tree, node_id, &area) {
            top = scope.map(|scope| (depth, scope, Some(rect_of(&area))));
        }
        if !candidate && !is_focus {
            return;
        }
        let scroller = scroller_of(tree, node_id);
        if let Some(scroller) = scroller.filter(|scroller| !scrollers.contains(scroller)) {
            scrollers.push(scroller);
        }
        let selected = popup.is_some_and(|popup| {
            data.builder.is_selected() == Some(true)
                || selects
                    .get(&popup)
                    .is_some_and(|select| same_name(tree, node_id, *select))
        });
        let target = FocusTarget {
            scope,
            view: view_of(tree, node_id),
            scroller: scroller.map(|(id, _)| id),
            roving: roving_of(tree, node_id, state, data.builder.role()),
            enabled: state.a11y_focusable == Focusable::Enabled,
            selected,
            radius: element.style().corner_radius.top_left(),
            opens_menu: data.builder.role() == Role::MenuItem && opens_menu(tree, node_id),
            in_submenu: in_submenu(tree, node_id),
            menu_depth: if data.builder.role() == Role::MenuItem && !expands(&data.builder) {
                menu_depth(tree, node_id)
            } else {
                0
            },
            tab: data.builder.role() == Role::Tab,
            tab_group: tab_group_of(data.builder.role(), ancestors(tree, node_id)),
            ..FocusTarget::new(state.a11y_id, rect_of(&area))
        };
        if is_focus {
            focus = Some(target);
        }
        if candidate && reachable(tree, node_id, &area) {
            if let Some(scope) = scope.filter(|_| deeper(top)) {
                let kept = top
                    .filter(|(_, at, _)| *at == scope)
                    .and_then(|(_, _, area)| area);
                top = Some((depth, scope, kept));
            }
            targets.push(target);
        }
    });
    let listeners = tree
        .listeners
        .get(&EventName::Wheel)
        .cloned()
        .unwrap_or_default();
    let scrollers = scrollers
        .into_iter()
        .filter_map(|(id, node)| Some((id, scroller_area(tree, node, &listeners)?)))
        .collect();
    let page = page_area(
        tree,
        top.and_then(|(_, _, area)| area).unwrap_or(viewport),
        &listeners,
    );
    let nav = NavSnapshot {
        viewport,
        targets,
        top_scope: top.map(|(_, scope, _)| scope),
        focus,
    };
    Frame {
        nav,
        scrollers,
        page,
        open,
    }
}

fn selects(tree: &Tree) -> HashMap<AccessibilityId, NodeId> {
    tree.elements
        .iter()
        .filter(|(_, element)| {
            matches!(
                element.accessibility().builder.role(),
                Role::ListBox | Role::ComboBox
            )
        })
        .filter_map(|(node_id, _)| {
            let state = tree.accessibility_state.get(node_id)?;
            Some((state.a11y_id, *node_id))
        })
        .collect()
}

fn popup_of(
    tree: &Tree,
    node_id: NodeId,
    state: &AccessibilityState,
    selects: &HashMap<AccessibilityId, NodeId>,
) -> Option<AccessibilityId> {
    let group = state
        .a11y_member_of
        .filter(|group| *group != state.a11y_id)?;
    let select = *selects.get(&group)?;
    pops_up(tree, select, node_id).then_some(group)
}

fn pops_up(tree: &Tree, select: NodeId, option: NodeId) -> bool {
    let expanded = tree
        .elements
        .get(&select)
        .is_some_and(|element| element.accessibility().builder.is_expanded() == Some(true));
    expanded || overlay_of(tree, option) != overlay_of(tree, select)
}

fn overlay_of(tree: &Tree, node_id: NodeId) -> Option<NodeId> {
    successors(Some(node_id), |node| tree.parents.get(node).copied()).find(|node| {
        tree.elements
            .get(node)
            .is_some_and(|element| !matches!(element.layer(), Layer::Relative(_)))
    })
}

fn name_of(tree: &Tree, node_id: NodeId) -> Option<String> {
    let finished = |node_id: &NodeId| {
        let element = tree.elements.get(node_id)?;
        let mut builder = element.accessibility().builder.clone();
        element.finish_accessibility(&mut builder);
        Some(builder)
    };
    let builder = finished(&node_id)?;
    builder
        .value()
        .map(String::from)
        .or_else(|| {
            tree.children
                .get(&node_id)?
                .iter()
                .find_map(|child| finished(child).and_then(|child| child.value().map(String::from)))
        })
        .or_else(|| builder.label().map(String::from))
        .filter(|name| !name.is_empty())
}

fn same_name(tree: &Tree, option: NodeId, select: NodeId) -> bool {
    name_of(tree, option).is_some_and(|name| name_of(tree, select) == Some(name))
}

fn visible_rect(tree: &Tree, node_id: NodeId) -> Option<Rect> {
    let area = tree.layout.get(&node_id)?.visible_area();
    if !reachable(tree, node_id, &area) {
        return None;
    }
    let rect = rect_of(&area);
    Some(view_of(tree, node_id).map_or(rect, |view| intersection(rect, view)))
}

fn is_scroller(tree: &Tree, node: NodeId) -> bool {
    tree.effect_state
        .get(&node)
        .is_some_and(|effect| effect.scrollables.last() == Some(&node))
}

fn scroller_area(tree: &Tree, scroller: NodeId, listeners: &[NodeId]) -> Option<WheelArea> {
    let region = visible_rect(tree, scroller)?;
    let mut ancestors = vec![scroller];
    while let Some(parent) = tree.parents.get(ancestors.last()?).copied() {
        ancestors.push(parent);
    }
    let (nested, blockers): (Vec<NodeId>, Vec<NodeId>) = listeners
        .iter()
        .copied()
        .filter(|listener| !ancestors.contains(listener))
        .partition(|listener| is_scroller(tree, *listener));
    let rects = |nodes: Vec<NodeId>| {
        nodes
            .into_iter()
            .filter_map(|node| visible_rect(tree, node))
            .collect()
    };
    Some(WheelArea {
        region,
        blockers: rects(blockers),
        scrollers: rects(nested),
    })
}

fn page_area(tree: &Tree, region: Rect, listeners: &[NodeId]) -> WheelArea {
    let blockers = listeners
        .iter()
        .filter(|listener| !is_scroller(tree, **listener))
        .filter_map(|listener| visible_rect(tree, *listener))
        .filter(|blocker| intersection(*blocker, region) != region)
        .collect();
    WheelArea {
        region,
        blockers,
        scrollers: Vec::new(),
    }
}

fn intersection(a: Rect, b: Rect) -> Rect {
    Rect::from_ltrb(
        a.left.max(b.left),
        a.top.max(b.top),
        a.right.min(b.right),
        a.bottom.min(b.bottom),
    )
}

fn reachable(tree: &Tree, node_id: NodeId, area: &Area) -> bool {
    let Some(effect) = tree.effect_state.get(&node_id) else {
        return true;
    };
    if effect.interactive == Interactive::No {
        return false;
    }
    if effect.opacities.iter().any(|opacity| *opacity <= 0.0) {
        return false;
    }
    effect.clips.iter().all(|clip| {
        let visible = tree
            .layout
            .get(clip)
            .is_none_or(|viewport| viewport.visible_area().intersects(area));
        visible || scrolls(tree, *clip, &effect.scrollables)
    })
}

fn scrolls(tree: &Tree, clip: NodeId, scrollables: &[NodeId]) -> bool {
    let mut node = Some(clip);
    for _ in 0..SCROLL_CLIP_DEPTH {
        let Some(current) = node else {
            return false;
        };
        if scrollables.contains(&current) {
            return true;
        }
        node = tree.parents.get(&current).copied();
    }
    false
}

fn view_of(tree: &Tree, node_id: NodeId) -> Option<Rect> {
    let effect = tree.effect_state.get(&node_id)?;
    effect
        .clips
        .iter()
        .filter_map(|clip| tree.layout.get(clip))
        .map(|layout| rect_of(&layout.visible_area()))
        .reduce(intersection)
}

fn scroller_of(tree: &Tree, node_id: NodeId) -> Option<(AccessibilityId, NodeId)> {
    let effect = tree.effect_state.get(&node_id)?;
    let scroller = effect.scrollables.last()?;
    tree.accessibility_state
        .get(scroller)
        .map(|state| (state.a11y_id, *scroller))
}

fn roving_of(
    tree: &Tree,
    node_id: NodeId,
    state: &AccessibilityState,
    role: Role,
) -> Option<Roving<AccessibilityId>> {
    if !matches!(role, Role::Tab | Role::RadioButton) || state.a11y_focusable == Focusable::Disabled
    {
        return None;
    }
    let parent = tree.parents.get(&node_id)?;
    let group = tree.accessibility_state.get(parent)?.a11y_id;
    Some(Roving {
        group,
        stop: state.a11y_focusable == Focusable::Enabled,
    })
}

fn ancestors(tree: &Tree, node_id: NodeId) -> impl Iterator<Item = (Role, AccessibilityId)> + '_ {
    successors(tree.parents.get(&node_id).copied(), |node| {
        tree.parents.get(node).copied()
    })
    .map_while(|node| {
        Some((
            role_of(tree, node)?,
            tree.accessibility_state.get(&node)?.a11y_id,
        ))
    })
}

fn tab_group_of(
    role: Role,
    ancestors: impl IntoIterator<Item = (Role, AccessibilityId)>,
) -> Option<AccessibilityId> {
    let mut parent = None;
    for (ancestor, id) in ancestors {
        parent = parent.or(Some(id));
        if ancestor == Role::TabList {
            return Some(id);
        }
        if is_scope(ancestor) {
            break;
        }
    }
    parent.filter(|_| role == Role::Tab)
}

fn role_of(tree: &Tree, node_id: NodeId) -> Option<Role> {
    tree.elements
        .get(&node_id)
        .map(|element| element.accessibility().builder.role())
}

fn opens_menu(tree: &Tree, node_id: NodeId) -> bool {
    let mut stack = vec![node_id];
    while let Some(node) = stack.pop() {
        let Some(element) = tree.elements.get(&node) else {
            continue;
        };
        let builder = &element.accessibility().builder;
        if builder.has_popup() == Some(HasPopup::Menu) || builder.role() == Role::Menu {
            return true;
        }
        if let Some(children) = tree.children.get(&node) {
            stack.extend(children.iter().copied());
        }
    }
    false
}

fn expands(node: &Node) -> bool {
    node.has_popup().is_some() || node.is_expanded().is_some()
}

fn menu_depth(tree: &Tree, node_id: NodeId) -> u32 {
    let mut depth = 0;
    let mut node = tree.parents.get(&node_id).copied();
    while let Some(current) = node {
        match role_of(tree, current) {
            Some(Role::Menu) => depth += 1,
            Some(role) if is_scope(role) => break,
            _ => {}
        }
        node = tree.parents.get(&current).copied();
    }
    depth
}

fn in_submenu(tree: &Tree, node_id: NodeId) -> bool {
    let mut in_menu = false;
    let mut node = tree.parents.get(&node_id).copied();
    while let Some(current) = node {
        match role_of(tree, current) {
            Some(Role::Menu) if !in_menu => in_menu = true,
            Some(Role::MenuItem) if in_menu => return true,
            Some(role) if is_scope(role) => return false,
            _ => {}
        }
        node = tree.parents.get(&current).copied();
    }
    false
}

fn scope_of(tree: &Tree, node_id: NodeId) -> (Option<AccessibilityId>, usize) {
    let mut closest = None;
    let mut depth = 0;
    let mut node = Some(node_id);
    while let Some(current) = node {
        let role = tree
            .elements
            .get(&current)
            .map(|element| element.accessibility().builder.role());
        if role.is_some_and(is_scope) {
            depth += 1;
            if closest.is_none() {
                closest = tree
                    .accessibility_state
                    .get(&current)
                    .map(|state| state.a11y_id);
            }
        }
        node = tree.parents.get(&current).copied();
    }
    (closest, depth)
}

#[cfg(test)]
mod tests {
    use freya_core::integration::{
        ACCESSIBILITY_ROOT_ID, KeyboardEventName, PlatformEvent, Runner, Tree,
    };
    use freya_core::prelude::{
        AccessibilityExt, AccessibilityId, AccessibilityRole, ChildrenExt, Code, Element,
        IntoElement, Key, Layer, LayerExt, Modifiers, Rect, rect,
    };

    use accesskit::Role;

    use super::{
        CLOSE_FRAMES, CloseStep, Closing, FOCUS_FRAMES, Pressing, frame, menu_depth, tab_group_of,
    };

    const SELECT: AccessibilityId = AccessibilityId(9);
    const OPTION: AccessibilityId = AccessibilityId(4);
    const MENU: AccessibilityId = AccessibilityId(12);
    const SUBMENU: AccessibilityId = AccessibilityId(13);
    const DIALOG: AccessibilityId = AccessibilityId(14);
    const LIST: AccessibilityId = AccessibilityId(1_000_040);
    const ITEM: AccessibilityId = AccessibilityId(1_000_041);

    fn tree_of(app: fn() -> Element) -> Tree {
        let mut runner = Runner::new(app);
        let mut tree = Tree::default();
        runner.provide_root_context(|| tree.accessibility_generator.clone());
        let mutations = runner.sync_and_update();
        runner.run_in(|| tree.apply_mutations(mutations, 1.0));
        tree
    }

    fn list(role: AccessibilityRole) -> Element {
        rect()
            .a11y_id(LIST)
            .a11y_member_of(LIST)
            .a11y_role(role)
            .a11y_focusable(true)
            .into_element()
    }

    fn option() -> Element {
        rect()
            .a11y_id(ITEM)
            .a11y_member_of(LIST)
            .a11y_role(AccessibilityRole::ListBoxOption)
            .a11y_focusable(true)
            .into_element()
    }

    fn inline_list_box() -> Element {
        rect()
            .child(
                rect()
                    .a11y_id(LIST)
                    .a11y_role(AccessibilityRole::ListBox)
                    .a11y_focusable(true)
                    .child(option()),
            )
            .into_element()
    }

    fn select_popup() -> Element {
        rect()
            .child(list(AccessibilityRole::ListBox))
            .child(rect().layer(Layer::Overlay).child(option()))
            .into_element()
    }

    fn expanded_combo_box() -> Element {
        rect()
            .child(
                rect()
                    .a11y_id(LIST)
                    .a11y_role(AccessibilityRole::ComboBox)
                    .a11y_focusable(true)
                    .a11y_builder(|node| node.set_expanded(true))
                    .child(option()),
            )
            .into_element()
    }

    fn open_scopes(app: fn() -> Element) -> Vec<AccessibilityId> {
        frame(&tree_of(app), ACCESSIBILITY_ROOT_ID).open
    }

    fn item(id: u64) -> Rect {
        rect()
            .a11y_id(AccessibilityId(id))
            .a11y_role(AccessibilityRole::MenuItem)
            .a11y_focusable(true)
    }

    fn menu(id: u64) -> Rect {
        rect()
            .a11y_id(AccessibilityId(id))
            .a11y_role(AccessibilityRole::Menu)
            .a11y_focusable(true)
    }

    fn nested_menus() -> Element {
        rect()
            .a11y_id(AccessibilityId(1_000_050))
            .a11y_role(AccessibilityRole::Dialog)
            .child(
                menu(1_000_051).child(item(1_000_052)).child(
                    item(1_000_053).child(rect().child(menu(1_000_054).child(item(1_000_055)))),
                ),
            )
            .into_element()
    }

    fn depth_of(tree: &Tree, id: u64) -> u32 {
        let node = tree
            .accessibility_state
            .iter()
            .find(|(_, state)| state.a11y_id == AccessibilityId(id))
            .map(|(node, _)| *node)
            .expect("rendered");
        menu_depth(tree, node)
    }

    #[test]
    fn menu_items_count_the_menus_they_sit_in_up_to_the_nearest_dialog() {
        let tree = tree_of(nested_menus);
        assert_eq!(depth_of(&tree, 1_000_052), 1);
        assert_eq!(depth_of(&tree, 1_000_055), 2);
        assert_eq!(depth_of(&tree, 1_000_051), 0);
    }

    #[test]
    fn an_inline_list_box_is_not_a_popup() {
        assert!(!open_scopes(inline_list_box).contains(&LIST));
    }

    #[test]
    fn select_popups_and_expanded_combo_boxes_are_popups() {
        assert!(open_scopes(select_popup).contains(&LIST));
        assert!(open_scopes(expanded_combo_box).contains(&LIST));
    }

    fn space() -> Vec<PlatformEvent> {
        vec![PlatformEvent::Keyboard {
            name: KeyboardEventName::KeyDown,
            key: Key::Character(" ".into()),
            code: Code::Space,
            modifiers: Modifiers::empty(),
        }]
    }

    fn pending(events: u8) -> Closing {
        Closing::Pending {
            owner: SELECT,
            keys: space(),
            events,
        }
    }

    #[test]
    fn a_close_waits_for_its_enter_then_asks_for_a_redraw() {
        let mut closing = pending(2);
        assert!(!closing.measured());
        assert_eq!(
            closing.clone().advance(&[SELECT], OPTION),
            Some((pending(1), CloseStep::Hold))
        );
        assert!(closing.measured());
        assert!(!closing.measured());
        assert_eq!(closing, pending(0));
    }

    fn releasing(events: u8, before: Vec<AccessibilityId>) -> Closing {
        Closing::Releasing {
            owner: MENU,
            keys: space(),
            events,
            before,
        }
    }

    #[test]
    fn a_picked_menu_item_presses_its_keys_once_the_enter_lands() {
        let mut closing = releasing(1, vec![MENU]);
        assert_eq!(
            closing.clone().advance(&[MENU], OPTION),
            Some((releasing(1, vec![MENU]), CloseStep::Hold))
        );
        assert!(closing.measured());
        assert_eq!(
            closing.advance(&[MENU], OPTION),
            Some((
                Closing::Waiting(MENU, CLOSE_FRAMES),
                CloseStep::Press(space())
            ))
        );
        assert_eq!(
            releasing(0, vec![DIALOG, MENU]).advance(&[DIALOG, MENU], OPTION),
            Some((
                Closing::Waiting(MENU, CLOSE_FRAMES),
                CloseStep::Press(space())
            ))
        );
    }

    #[test]
    fn a_picked_menu_item_that_closed_its_menu_or_opened_a_scope_sends_nothing() {
        assert_eq!(releasing(0, vec![MENU]).advance(&[], OPTION), None);
        assert_eq!(
            releasing(0, vec![MENU]).advance(&[MENU, SUBMENU], OPTION),
            None
        );
        assert_eq!(
            releasing(0, vec![MENU]).advance(&[DIALOG, MENU], OPTION),
            None
        );
    }

    #[test]
    fn a_ready_close_focuses_the_select_before_pressing_it() {
        let (focusing, step) = pending(0).advance(&[SELECT], OPTION).expect("still open");
        assert_eq!(step, CloseStep::Focus(SELECT));
        let (still, step) = focusing
            .clone()
            .advance(&[SELECT], OPTION)
            .expect("still open");
        assert_eq!(step, CloseStep::Redraw);
        assert_eq!(
            still,
            Closing::Focusing {
                owner: SELECT,
                keys: space(),
                frames: FOCUS_FRAMES - 1,
            }
        );
        assert_eq!(
            focusing.advance(&[SELECT], SELECT),
            Some((
                Closing::Waiting(SELECT, CLOSE_FRAMES),
                CloseStep::Press(space())
            ))
        );
    }

    #[test]
    fn a_close_stops_once_the_popup_is_gone_or_focus_never_lands() {
        assert_eq!(pending(0).advance(&[], OPTION), None);
        assert_eq!(pending(2).advance(&[], OPTION), None);
        let stuck = Closing::Focusing {
            owner: SELECT,
            keys: space(),
            frames: 0,
        };
        assert_eq!(stuck.advance(&[SELECT], OPTION), None);
        assert_eq!(Closing::Waiting(SELECT, 0).advance(&[SELECT], OPTION), None);
        assert_eq!(
            Closing::Waiting(SELECT, 3).advance(&[SELECT], OPTION),
            Some((Closing::Waiting(SELECT, 2), CloseStep::Hold))
        );
    }

    #[test]
    fn a_tab_press_waits_for_focus_then_presses_once() {
        let tab = AccessibilityId(5);
        let waiting = Pressing {
            target: tab,
            keys: space(),
            frames: 2,
        };
        let (next, step) = waiting.advance(OPTION).expect("still waiting");
        assert_eq!(step, CloseStep::Redraw);
        let next = next.expect("keeps waiting");
        assert_eq!(next.frames, 1);
        assert_eq!(next.advance(tab), Some((None, CloseStep::Press(space()))));
        let stuck = Pressing {
            target: tab,
            keys: space(),
            frames: 0,
        };
        assert_eq!(stuck.advance(OPTION), None);
    }

    #[test]
    fn tabs_group_by_their_tab_list_or_their_parent() {
        let list = AccessibilityId(20);
        let row = AccessibilityId(21);
        let dialog = AccessibilityId(22);
        let page = AccessibilityId(23);
        assert_eq!(
            tab_group_of(
                Role::Tab,
                [(Role::GenericContainer, row), (Role::TabList, list)]
            ),
            Some(list)
        );
        assert_eq!(
            tab_group_of(
                Role::Tab,
                [(Role::GenericContainer, row), (Role::Window, page)]
            ),
            Some(row)
        );
        assert_eq!(
            tab_group_of(Role::Button, [(Role::Tab, row), (Role::TabList, list)]),
            Some(list)
        );
        assert_eq!(
            tab_group_of(
                Role::Button,
                [(Role::GenericContainer, row), (Role::Window, page)]
            ),
            None
        );
        assert_eq!(
            tab_group_of(
                Role::Button,
                [(Role::Dialog, dialog), (Role::TabList, list)]
            ),
            None
        );
    }
}
