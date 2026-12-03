use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use accesskit::{Action, Node, Role};
use freya_core::integration::{ACCESSIBILITY_ROOT_ID, AccessibilityState, NodeId, Tree};
use freya_core::prelude::{
    AccessibilityFocusStrategy, AccessibilityId, Focusable, Interactive, UserEvent,
};
use freya_winit::plugins::{FreyaPlugin, PluginEvent, PluginHandle};
use freya_winit::renderer::{NativeEvent, NativeWindowEvent, NativeWindowEventAction};
use freya_winit::winit::window::WindowId;
use torin::prelude::Area;

use super::is_scope;
use crate::controller::nav::{FocusTarget, NavSnapshot, Roving};
use crate::spatial::Rect;

const SCROLL_CLIP_DEPTH: usize = 3;

type Snapshot = NavSnapshot<AccessibilityId>;

static WANTED: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);

thread_local! {
    static SNAPSHOTS: RefCell<HashMap<u64, Snapshot>> = RefCell::new(HashMap::new());
    static FOCUSED: RefCell<HashMap<u64, AccessibilityId>> = RefCell::new(HashMap::new());
    static ENTERED: RefCell<HashMap<u64, (AccessibilityId, AccessibilityId)>> =
        RefCell::new(HashMap::new());
}

#[cfg(feature = "gilrs")]
pub(super) fn set_wanted(wanted: bool) {
    WANTED.store(wanted, Ordering::Relaxed);
}

#[cfg(feature = "gilrs")]
pub(super) fn set_active(active: bool) {
    ACTIVE.store(active, Ordering::Relaxed);
}

#[cfg(feature = "gilrs")]
pub(super) fn set_focused(window: u64, focused: AccessibilityId) {
    FOCUSED.with_borrow_mut(|all| all.insert(window, focused));
}

pub(super) fn snapshot_for(window: u64) -> Option<Snapshot> {
    SNAPSHOTS.with_borrow(|snapshots| snapshots.get(&window).cloned())
}

pub fn is_candidate(focusable: &Focusable, node: &Node) -> bool {
    match focusable {
        Focusable::Enabled => true,
        Focusable::Disabled => false,
        Focusable::Unknown => node.supports_action(Action::Click) && !node.is_disabled(),
    }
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
                if WANTED.load(Ordering::Relaxed) {
                    let focused = FOCUSED
                        .with_borrow(|all| all.get(&id).copied())
                        .unwrap_or(ACCESSIBILITY_ROOT_ID);
                    let snapshot = snapshot(tree, focused);
                    if ACTIVE.load(Ordering::Relaxed) {
                        enter_popout(window.id(), &snapshot, focused, &handle);
                    }
                    SNAPSHOTS.with_borrow_mut(|snapshots| snapshots.insert(id, snapshot));
                } else {
                    SNAPSHOTS.with_borrow_mut(|snapshots| snapshots.remove(&id));
                    ENTERED.with_borrow_mut(|entered| entered.remove(&id));
                }
            }
            PluginEvent::WindowClosed { window, .. } => {
                let id = u64::from(window.id());
                SNAPSHOTS.with_borrow_mut(|snapshots| snapshots.remove(&id));
                FOCUSED.with_borrow_mut(|all| all.remove(&id));
                ENTERED.with_borrow_mut(|entered| entered.remove(&id));
            }
            _ => {}
        }
    }
}

fn enter_popout(
    window_id: WindowId,
    nav: &Snapshot,
    focused: AccessibilityId,
    handle: &PluginHandle,
) {
    let window = u64::from(window_id);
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

fn snapshot(tree: &Tree, focused: AccessibilityId) -> Snapshot {
    let viewport = tree
        .layout
        .get(&NodeId::ROOT)
        .map(|node| rect_of(&node.visible_area()))
        .unwrap_or_default();
    let mut targets = Vec::new();
    let mut focus = None;
    let mut top: Option<(usize, AccessibilityId)> = None;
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
        if !candidate && !is_focus {
            return;
        }
        let Some(layout) = tree.layout.get(&node_id) else {
            return;
        };
        let area = layout.visible_area();
        let (scope, depth) = scope_of(tree, node_id);
        let target = FocusTarget {
            scope,
            view: view_of(tree, node_id),
            scroller: scroller_of(tree, node_id),
            roving: roving_of(tree, node_id, state, data.builder.role()),
            enabled: state.a11y_focusable == Focusable::Enabled,
            radius: element.style().corner_radius.top_left(),
            ..FocusTarget::new(state.a11y_id, rect_of(&area))
        };
        if is_focus {
            focus = Some(target);
        }
        if candidate && reachable(tree, node_id, &area) {
            if let Some(scope) = scope.filter(|_| top.is_none_or(|(deepest, _)| depth >= deepest)) {
                top = Some((depth, scope));
            }
            targets.push(target);
        }
    });
    NavSnapshot {
        viewport,
        targets,
        top_scope: top.map(|(_, scope)| scope),
        focus,
    }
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
        .reduce(|a, b| {
            Rect::from_ltrb(
                a.left.max(b.left),
                a.top.max(b.top),
                a.right.min(b.right),
                a.bottom.min(b.bottom),
            )
        })
}

fn scroller_of(tree: &Tree, node_id: NodeId) -> Option<AccessibilityId> {
    let effect = tree.effect_state.get(&node_id)?;
    let scroller = effect.scrollables.last()?;
    tree.accessibility_state
        .get(scroller)
        .map(|state| state.a11y_id)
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
