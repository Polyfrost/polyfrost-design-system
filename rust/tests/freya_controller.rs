#![cfg(feature = "freya-0_5")]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use accesskit::{Action, Node, Role, Toggled};
use freya_core::integration::ACCESSIBILITY_ROOT_ID;
use freya_testing::prelude::*;
use polyfrost_design::controller::nav::KeyPress;
use polyfrost_design::freya::controller::{
    RingFrame, draws_own_ring, is_candidate, is_scope, key_code, ring_frame,
};
use polyfrost_design::freya::{
    FocusRing, FocusRingExt, PressableExt, has_own_ring, mark_own_ring, ring_visible,
};
use polyfrost_design::themes::DARK;
use polyfrost_design::{A11yRole, A11yState, Check, Prefs};
use torin::prelude::Size;

thread_local! {
    static PRESSES: Cell<u32> = const { Cell::new(0) };
    static IDS: RefCell<Vec<AccessibilityId>> = const { RefCell::new(Vec::new()) };
    static MOUNTED: Cell<Option<State<bool>>> = const { Cell::new(None) };
}

fn sized() -> Rect {
    rect().width(Size::px(120.)).height(Size::px(40.))
}

fn ring() -> FocusRing {
    FocusRing::of(&DARK, &Prefs::default())
}

fn candidate(mut element: Rect) -> bool {
    let data = element.accessibility_data_mut();
    is_candidate(&data.a11y_focusable, &data.builder)
}

#[test]
fn anything_with_a_press_handler_is_a_candidate() {
    assert!(candidate(rect().on_press(|_| {})));
    assert!(candidate(rect().on_all_press(|_| {})));
    assert!(candidate(rect().a11y_focusable(true)));
    assert!(candidate(
        rect().a11y_role(AccessibilityRole::Tab).on_press(|_| {})
    ));
}

#[test]
fn plain_disabled_and_opted_out_rects_are_not_candidates() {
    assert!(!candidate(rect()));
    assert!(!candidate(rect().on_pointer_down(|_| {})));
    assert!(!candidate(rect().on_press(|_| {}).a11y_focusable(false)));
    assert!(!candidate(
        rect()
            .on_press(|_| {})
            .a11y_builder(|node| node.set_disabled())
    ));
}

#[test]
fn menus_are_popout_scopes() {
    assert!(is_scope(Role::Menu));
    assert!(is_scope(Role::Dialog));
    assert!(!is_scope(Role::ListBox));
}

#[test]
fn roles_map_back_from_accesskit() {
    for role in A11yRole::ALL {
        assert_eq!(A11yRole::from_accesskit(role.accesskit()), Some(role));
    }
    assert_eq!(A11yRole::from_accesskit(Role::GenericContainer), None);
}

#[test]
fn key_presses_become_freya_keys() {
    assert_eq!(
        key_code(KeyPress::Enter),
        (Key::Named(NamedKey::Enter), Code::Enter)
    );
    assert_eq!(
        key_code(KeyPress::Space),
        (Key::Character(" ".into()), Code::Space)
    );
}

#[test]
fn focus_ring_marks_the_element_as_drawing_its_own() {
    let mut shown = rect().focus_ring(&ring(), true);
    assert!(has_own_ring(&shown.accessibility_data_mut().builder));
    let mut hidden = rect().focus_ring(&ring(), false);
    assert!(has_own_ring(&hidden.accessibility_data_mut().builder));
    assert!(!has_own_ring(&rect().accessibility_data_mut().builder));
}

fn ring_app() -> impl IntoElement {
    let ids: [AccessibilityId; 6] = std::array::from_fn(|_| use_a11y());
    IDS.with_borrow_mut(|slot| *slot = ids.to_vec());
    let ring = ring();
    rect()
        .child(
            sized()
                .a11y_id(ids[0])
                .pressable("Plain", A11yRole::Button)
                .on_press(|_| PRESSES.set(PRESSES.get() + 1)),
        )
        .child(
            sized()
                .a11y_id(ids[1])
                .a11y_focusable(true)
                .focus_ring(&ring, ring_visible(Focus::Not, false)),
        )
        .child(
            sized()
                .a11y_id(ids[2])
                .pressable("Save", A11yRole::Button)
                .focus_ring(&ring, false)
                .on_press(|_| {}),
        )
        .child(
            sized()
                .a11y_id(ids[3])
                .pressable("Tab 1", A11yRole::Tab)
                .focus_ring(&ring, false)
                .on_press(|_| {}),
        )
        .child(
            sized()
                .a11y_id(ids[4])
                .pressable_with(
                    "Remember me",
                    A11yRole::Checkbox,
                    A11yState::new().checked(false),
                )
                .focus_ring(&ring, false)
                .on_press(|_| {}),
        )
        .child(
            sized()
                .a11y_id(ids[5])
                .pressable("Search mods", A11yRole::TextField),
        )
}

fn ids() -> Vec<AccessibilityId> {
    IDS.with_borrow(Clone::clone)
}

fn settle(test: &mut TestingRunner) {
    for _ in 0..4 {
        test.sync_and_update();
    }
}

fn focus(test: &mut TestingRunner, id: AccessibilityId) -> Node {
    test.run_in(|| id.request_focus());
    settle(test);
    let (focused, node) = test.run_in(|| {
        let window = Platform::get().current_window();
        let id = *window.focused_accessibility_id.peek();
        (id, window.focused_accessibility_node.peek().clone())
    });
    assert_eq!(focused, id);
    node
}

#[test]
fn a_plain_pressable_can_be_focused_and_pressed_with_enter() {
    let mut test = launch_test(ring_app);
    settle(&mut test);
    let plain = ids()[0];
    PRESSES.set(0);
    focus(&mut test, plain);
    test.press_key(Key::Named(NamedKey::Enter));
    settle(&mut test);
    assert_eq!(PRESSES.get(), 1);
}

#[test]
fn a_focusable_pressable_still_gets_the_fallback_ring() {
    let mut test = launch_test(ring_app);
    settle(&mut test);
    let plain = ids()[0];
    let node = focus(&mut test, plain);
    assert!(node.supports_action(Action::Focus));
    assert!(!draws_own_ring(&node));
    assert!(ring_frame(true, plain, &node, 1.).is_some());
}

#[test]
fn a_focus_ring_element_draws_its_own() {
    let mut test = launch_test(ring_app);
    settle(&mut test);
    let ringed = ids()[1];
    let node = focus(&mut test, ringed);
    assert!(draws_own_ring(&node));
    assert_eq!(ring_frame(true, ringed, &node, 1.), None);
}

#[test]
fn ring_drawing_elements_never_get_a_second_ring() {
    let mut test = launch_test(ring_app);
    settle(&mut test);
    for id in ids().into_iter().skip(2) {
        let node = focus(&mut test, id);
        assert!(
            draws_own_ring(&node),
            "{:?} {:?} would get a second ring",
            node.role(),
            node.label()
        );
    }
}

fn node_at(x0: f64, y0: f64, x1: f64, y1: f64) -> Node {
    let mut node = Node::new(Role::GenericContainer);
    node.add_action(Action::Click);
    node.set_bounds(accesskit::Rect { x0, y0, x1, y1 });
    node
}

#[test]
fn the_ring_frame_is_in_logical_pixels_and_only_for_keyboard_focus() {
    let node = node_at(20., 40., 220., 120.);
    let id = AccessibilityId(77);
    assert_eq!(
        ring_frame(true, id, &node, 2.),
        Some(RingFrame {
            x: 10.,
            y: 20.,
            width: 100.,
            height: 40.,
        })
    );
    assert_eq!(ring_frame(false, id, &node, 2.), None);
    assert_eq!(ring_frame(true, ACCESSIBILITY_ROOT_ID, &node, 2.), None);
    assert_eq!(ring_frame(true, id, &node_at(5., 5., 5., 30.), 1.), None);
    let mut focusable = node_at(20., 40., 220., 120.);
    focusable.add_action(Action::Focus);
    assert!(ring_frame(true, id, &focusable, 1.).is_some());
    mark_own_ring(&mut focusable);
    assert_eq!(ring_frame(true, id, &focusable, 1.), None);
}

fn pressables_app() -> impl IntoElement {
    let mounted = use_state(|| false);
    MOUNTED.set(Some(mounted));
    let ids: [AccessibilityId; 6] = std::array::from_fn(|_| use_a11y());
    IDS.with_borrow_mut(|slot| *slot = ids.to_vec());
    if !mounted() {
        return rect().into_element();
    }
    rect()
        .child(
            sized()
                .a11y_id(ids[0])
                .pressable("Open settings", A11yRole::Button)
                .on_press(|_| PRESSES.set(PRESSES.get() + 1)),
        )
        .child(
            sized()
                .a11y_id(ids[1])
                .pressable_with(
                    "Delete instance",
                    A11yRole::Button,
                    A11yState::new().disabled(true),
                )
                .child(label().text("Delete")),
        )
        .child(
            sized()
                .a11y_id(ids[2])
                .pressable("Edit Fabulously Optimized", A11yRole::Button)
                .child(label().text("Edit")),
        )
        .child(
            sized()
                .a11y_id(ids[3])
                .pressable("Edit Fabulously Optimized", A11yRole::Button)
                .child(rect().child(label().text("Edit"))),
        )
        .child(
            sized()
                .a11y_id(ids[4])
                .pressable("Modrinth page", A11yRole::Link)
                .on_press(|_| {}),
        )
        .child(
            sized()
                .a11y_id(ids[5])
                .pressable_with(
                    "Show snapshots",
                    A11yRole::Checkbox,
                    A11yState::new().checked(Check::On),
                )
                .on_press(|_| {}),
        )
        .into_element()
}

fn settle_nodes(test: &mut TestingRunner, nodes: &mut HashMap<AccessibilityId, Node>) {
    for _ in 0..4 {
        nodes.extend(test.sync_and_update().nodes);
    }
}

fn launch_pressables() -> (TestingRunner, HashMap<AccessibilityId, Node>) {
    let mut test = launch_test(pressables_app);
    let mut mounted = MOUNTED.get().expect("app rendered");
    test.run_in(|| mounted.set(true));
    let mut nodes = HashMap::new();
    settle_nodes(&mut test, &mut nodes);
    (test, nodes)
}

#[test]
fn pressable_sets_the_name_role_and_focusability() {
    let (_, nodes) = launch_pressables();
    let ids = ids();
    let open = &nodes[&ids[0]];
    assert_eq!(open.role(), Role::Button);
    assert_eq!(open.label(), Some("Open settings"));
    assert!(open.supports_action(Action::Focus));
    assert!(open.supports_action(Action::Click));
    assert!(!open.is_disabled());
    assert!(!has_own_ring(open));

    let link = &nodes[&ids[4]];
    assert_eq!(link.role(), Role::Link);
    assert_eq!(link.label(), Some("Modrinth page"));
    assert!(link.supports_action(Action::Focus));

    let check = &nodes[&ids[5]];
    assert_eq!(check.role(), Role::CheckBox);
    assert_eq!(check.toggled(), Some(Toggled::True));
    assert!(check.supports_action(Action::Focus));
}

#[test]
fn a_disabled_pressable_is_named_but_not_focusable() {
    let (mut test, mut nodes) = launch_pressables();
    let ids = ids();
    let delete = &nodes[&ids[1]];
    assert_eq!(delete.role(), Role::Button);
    assert!(delete.is_disabled());
    assert!(!delete.supports_action(Action::Focus));
    test.run_in(|| ids[1].request_focus());
    settle_nodes(&mut test, &mut nodes);
    assert_ne!(test.sync_and_update().focus, ids[1]);
}

#[test]
fn a_direct_text_child_replaces_the_label_but_a_wrapped_one_does_not() {
    let (_, nodes) = launch_pressables();
    let ids = ids();
    assert_eq!(nodes[&ids[2]].label(), Some("Edit"));
    assert_eq!(nodes[&ids[3]].label(), Some("Edit Fabulously Optimized"));
}

#[test]
fn enter_and_space_press_a_focused_pressable() {
    let (mut test, mut nodes) = launch_pressables();
    let ids = ids();
    PRESSES.set(0);
    test.run_in(|| ids[0].request_focus());
    settle_nodes(&mut test, &mut nodes);
    assert_eq!(test.sync_and_update().focus, ids[0]);
    test.press_key(Key::Named(NamedKey::Enter));
    settle_nodes(&mut test, &mut nodes);
    test.press_key(Key::Character(" ".into()));
    settle_nodes(&mut test, &mut nodes);
    assert_eq!(PRESSES.get(), 2);
}
