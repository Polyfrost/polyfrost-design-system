use polyfrost_design::controller::input::ControllerEvent;
use polyfrost_design::controller::nav::{
    Command, FocusMemory, FocusTarget, KeyPress, LARGE_STEP, NavSnapshot, Orientation, Roving,
    ScopeHistory, fallback_forward, free_point, guard, pointer_moved, reveal, reveal_logical,
    scroll_point, translate, wheel_delta,
};
use polyfrost_design::spatial::Direction::{self, Down, Left, Right, Up};
use polyfrost_design::spatial::Rect;
use polyfrost_design::{A11yRole, ControllerAction, ControllerButton};

fn target(n: u64, x: f32, y: f32, scope: Option<u64>) -> FocusTarget<u64> {
    FocusTarget {
        scope,
        ..at(n, x, y, 100.0, 40.0)
    }
}

fn at(n: u64, x: f32, y: f32, width: f32, height: f32) -> FocusTarget<u64> {
    FocusTarget::new(n, Rect::new(x, y, width, height))
}

fn snapshot(targets: Vec<FocusTarget<u64>>) -> NavSnapshot<u64> {
    NavSnapshot {
        viewport: Rect::new(0.0, 0.0, 1000.0, 800.0),
        top_scope: targets.iter().rev().find_map(|target| target.scope),
        targets,
        focus: None,
    }
}

fn walk(nav: &NavSnapshot<u64>, from: u64, moves: &[Direction]) -> Vec<Option<u64>> {
    let mut memory = FocusMemory::default();
    let mut at = from;
    let mut path = Vec::new();
    for &direction in moves {
        let next = nav.pick(at, direction, &memory);
        if let Some(next) = next {
            memory.record(at, next, direction);
            at = next;
        }
        path.push(next);
    }
    path
}

fn pick(nav: &NavSnapshot<u64>, from: u64, direction: Direction) -> Option<u64> {
    nav.pick(from, direction, &FocusMemory::default())
}

#[test]
fn moves_to_the_spatial_neighbour() {
    let nav = snapshot(vec![
        target(1, 0.0, 0.0, None),
        target(2, 200.0, 0.0, None),
        target(3, 0.0, 100.0, None),
    ]);
    assert_eq!(pick(&nav, 1, Right), Some(2));
    assert_eq!(pick(&nav, 1, Down), Some(3));
    assert_eq!(pick(&nav, 1, Up), None);
}

#[test]
fn without_focus_enters_from_the_edge() {
    let nav = snapshot(vec![target(1, 0.0, 300.0, None), target(2, 0.0, 0.0, None)]);
    assert_eq!(pick(&nav, 0, Down), Some(2));
    assert_eq!(pick(&nav, 0, Up), Some(1));
}

#[test]
fn focus_stays_inside_its_dialog() {
    let nav = snapshot(vec![
        target(1, 0.0, 0.0, None),
        target(2, 0.0, 200.0, Some(9)),
        target(3, 0.0, 300.0, Some(9)),
    ]);
    assert_eq!(pick(&nav, 2, Up), None);
    assert_eq!(pick(&nav, 2, Down), Some(3));
}

#[test]
fn focus_outside_an_open_dialog_enters_it() {
    let nav = snapshot(vec![
        target(1, 0.0, 0.0, None),
        target(4, 0.0, 600.0, None),
        target(2, 0.0, 200.0, Some(9)),
        target(3, 0.0, 300.0, Some(9)),
    ]);
    assert_eq!(pick(&nav, 1, Down), Some(2));
    assert_eq!(pick(&nav, 4, Up), Some(3));
}

const BUTTON: Option<A11yRole> = Some(A11yRole::Button);
const SLIDER: Option<A11yRole> = Some(A11yRole::Slider);
const HORIZONTAL: Option<Orientation> = Some(Orientation::Horizontal);
const VERTICAL: Option<Orientation> = Some(Orientation::Vertical);

#[test]
fn confirm_and_cancel_follow_the_swap() {
    let south = ControllerEvent::Button(ControllerButton::South);
    let east = ControllerEvent::Button(ControllerButton::East);
    assert_eq!(
        translate(south, BUTTON, None, false),
        Some(Command::Key(KeyPress::Enter))
    );
    assert_eq!(
        translate(east, BUTTON, None, false),
        Some(Command::Key(KeyPress::Escape))
    );
    assert_eq!(
        translate(south, BUTTON, None, true),
        Some(Command::Key(KeyPress::Escape))
    );
    assert_eq!(
        translate(east, BUTTON, None, true),
        Some(Command::Key(KeyPress::Enter))
    );
}

#[test]
fn confirm_on_a_text_field_does_not_submit() {
    let field = Some(A11yRole::TextField);
    let south = ControllerEvent::Button(ControllerButton::South);
    let east = ControllerEvent::Button(ControllerButton::East);
    assert_eq!(translate(south, field, None, false), None);
    assert_eq!(translate(east, field, None, true), None);
}

#[test]
fn cancel_in_a_text_field_only_blurs_it() {
    let field = Some(A11yRole::TextField);
    let south = ControllerEvent::Button(ControllerButton::South);
    let east = ControllerEvent::Button(ControllerButton::East);
    assert_eq!(translate(east, field, None, false), Some(Command::Blur));
    assert_eq!(translate(south, field, None, true), Some(Command::Blur));
    assert_eq!(guard(Command::Blur, true), Some(Command::Blur));
}

#[test]
fn bumpers_and_menu_buttons_become_actions() {
    assert_eq!(
        translate(
            ControllerEvent::Button(ControllerButton::LeftBumper),
            BUTTON,
            None,
            false
        ),
        Some(Command::Action(ControllerAction::PreviousSection))
    );
    assert_eq!(
        translate(
            ControllerEvent::Button(ControllerButton::RightBumper),
            None,
            None,
            false
        ),
        Some(Command::Action(ControllerAction::NextSection))
    );
    assert_eq!(
        translate(
            ControllerEvent::Button(ControllerButton::North),
            BUTTON,
            None,
            false
        ),
        Some(Command::Action(ControllerAction::Toggle))
    );
}

#[test]
fn controls_get_their_own_keys() {
    assert_eq!(
        translate(
            ControllerEvent::Button(ControllerButton::North),
            Some(A11yRole::Switch),
            None,
            false
        ),
        Some(Command::Key(KeyPress::Space))
    );
    assert_eq!(
        translate(ControllerEvent::Move(Left), SLIDER, HORIZONTAL, false),
        Some(Command::Key(KeyPress::ArrowLeft))
    );
    assert_eq!(
        translate(ControllerEvent::StickMove(Down), SLIDER, HORIZONTAL, false),
        Some(Command::Focus(Down))
    );
    assert_eq!(
        translate(
            ControllerEvent::Button(ControllerButton::RightTrigger),
            SLIDER,
            HORIZONTAL,
            false
        ),
        Some(Command::Keys(KeyPress::ArrowRight, LARGE_STEP))
    );
    assert_eq!(
        translate(ControllerEvent::Move(Left), BUTTON, None, false),
        Some(Command::Focus(Left))
    );
}

fn slider(event: ControllerEvent, orientation: Option<Orientation>) -> Option<Command> {
    translate(event, SLIDER, orientation, false)
}

fn trigger(button: ControllerButton) -> ControllerEvent {
    ControllerEvent::Button(button)
}

#[test]
fn slider_triggers_send_a_large_step_of_arrow_keys() {
    let lt = trigger(ControllerButton::LeftTrigger);
    let rt = trigger(ControllerButton::RightTrigger);
    assert_eq!(
        slider(lt, HORIZONTAL),
        Some(Command::Keys(KeyPress::ArrowLeft, LARGE_STEP))
    );
    assert_eq!(
        slider(rt, HORIZONTAL),
        Some(Command::Keys(KeyPress::ArrowRight, LARGE_STEP))
    );
    assert_eq!(
        slider(lt, VERTICAL),
        Some(Command::Keys(KeyPress::ArrowDown, LARGE_STEP))
    );
    assert_eq!(
        slider(rt, VERTICAL),
        Some(Command::Keys(KeyPress::ArrowUp, LARGE_STEP))
    );
    assert_eq!(LARGE_STEP, 10);
}

#[test]
fn the_left_stick_leaves_a_slider_across_its_axis() {
    let go = ControllerEvent::StickMove;
    assert_eq!(slider(go(Up), HORIZONTAL), Some(Command::Focus(Up)));
    assert_eq!(
        slider(go(Right), HORIZONTAL),
        Some(Command::Key(KeyPress::ArrowRight))
    );
    assert_eq!(
        slider(go(Up), VERTICAL),
        Some(Command::Key(KeyPress::ArrowUp))
    );
    assert_eq!(
        slider(go(Down), VERTICAL),
        Some(Command::Key(KeyPress::ArrowDown))
    );
    assert_eq!(slider(go(Left), VERTICAL), Some(Command::Focus(Left)));
}

#[test]
fn every_dpad_direction_changes_a_slider_value() {
    let dpad = ControllerEvent::Move;
    let key = |press| Some(Command::Key(press));
    assert_eq!(slider(dpad(Up), HORIZONTAL), key(KeyPress::ArrowRight));
    assert_eq!(slider(dpad(Down), HORIZONTAL), key(KeyPress::ArrowLeft));
    assert_eq!(slider(dpad(Left), HORIZONTAL), key(KeyPress::ArrowLeft));
    assert_eq!(slider(dpad(Right), HORIZONTAL), key(KeyPress::ArrowRight));
    assert_eq!(slider(dpad(Up), VERTICAL), key(KeyPress::ArrowUp));
    assert_eq!(slider(dpad(Down), VERTICAL), key(KeyPress::ArrowDown));
    assert_eq!(slider(dpad(Left), VERTICAL), key(KeyPress::ArrowDown));
    assert_eq!(slider(dpad(Right), VERTICAL), key(KeyPress::ArrowUp));
}

#[test]
fn a_slider_of_unknown_orientation_follows_the_spec_keys() {
    let go = ControllerEvent::Move;
    assert_eq!(slider(go(Up), None), Some(Command::Key(KeyPress::ArrowUp)));
    assert_eq!(
        slider(go(Down), None),
        Some(Command::Key(KeyPress::ArrowDown))
    );
    assert_eq!(
        slider(go(Left), None),
        Some(Command::Key(KeyPress::ArrowLeft))
    );
    assert_eq!(
        slider(trigger(ControllerButton::RightTrigger), None),
        Some(Command::Key(KeyPress::PageUp))
    );
    assert_eq!(
        slider(trigger(ControllerButton::LeftTrigger), None),
        Some(Command::Key(KeyPress::PageDown))
    );
}

#[test]
fn an_open_dialog_without_candidates_still_holds_focus() {
    let nav = NavSnapshot {
        viewport: Rect::new(0.0, 0.0, 1000.0, 800.0),
        targets: vec![target(1, 0.0, 0.0, None), target(2, 0.0, 200.0, None)],
        top_scope: Some(9),
        focus: None,
    };
    assert_eq!(pick(&nav, 1, Down), None);
    assert_eq!(nav.entry(), None);
    let alone = NavSnapshot::<u64> {
        targets: Vec::new(),
        ..nav
    };
    assert!(!alone.is_empty());
    assert!(NavSnapshot::<u64>::default().is_empty());
}

#[test]
fn device_events_are_not_commands() {
    assert_eq!(
        translate(ControllerEvent::Device(None), BUTTON, None, false),
        None
    );
}

#[test]
fn stick_down_scrolls_content_down() {
    let (x, y) = wheel_delta(0.0, 1.0);
    assert_eq!(x, 0.0);
    assert!(y < 0.0);
}

#[test]
fn fallback_maps_directions_to_tab_order() {
    assert!(fallback_forward(Down));
    assert!(fallback_forward(Right));
    assert!(!fallback_forward(Up));
    assert!(!fallback_forward(Left));
}

#[test]
fn only_real_pointer_moves_count() {
    assert!(pointer_moved(None, (10.0, 10.0)));
    assert!(!pointer_moved(Some((10.0, 10.0)), (10.0, 10.0)));
    assert!(pointer_moved(Some((10.0, 10.0)), (14.0, 10.0)));
}

#[test]
fn navbar_row_above_content() {
    let nav = snapshot(vec![
        at(1, 300.0, 20.0, 80.0, 36.0),
        at(2, 390.0, 20.0, 80.0, 36.0),
        at(3, 480.0, 20.0, 80.0, 36.0),
        at(4, 880.0, 20.0, 36.0, 36.0),
        at(5, 924.0, 20.0, 36.0, 36.0),
        at(10, 40.0, 300.0, 920.0, 60.0),
        at(11, 40.0, 380.0, 920.0, 60.0),
    ]);
    assert_eq!(
        walk(&nav, 1, &[Right, Right, Right, Right, Right]),
        vec![Some(2), Some(3), Some(4), Some(5), None]
    );
    assert_eq!(walk(&nav, 2, &[Down, Up]), vec![Some(10), Some(2)]);
    assert_eq!(
        walk(&nav, 4, &[Down, Down, Up, Up]),
        vec![Some(10), Some(11), Some(10), Some(4)]
    );
}

#[test]
fn sidebar_list_beside_a_content_grid() {
    let mut targets: Vec<FocusTarget<u64>> = (1..=6)
        .map(|n| at(n, 0.0, 60.0 + 50.0 * (n - 1) as f32, 200.0, 40.0))
        .collect();
    targets.extend([
        at(20, 220.0, 60.0, 200.0, 150.0),
        at(21, 440.0, 60.0, 200.0, 150.0),
        at(22, 660.0, 60.0, 200.0, 150.0),
        at(23, 220.0, 230.0, 200.0, 150.0),
        at(24, 440.0, 230.0, 200.0, 150.0),
        at(25, 660.0, 230.0, 200.0, 150.0),
    ]);
    let nav = snapshot(targets);
    assert_eq!(pick(&nav, 2, Right), Some(20));
    assert_eq!(pick(&nav, 6, Right), Some(23));
    assert_eq!(pick(&nav, 21, Left), Some(20));
    assert_eq!(pick(&nav, 20, Down), Some(23));
    assert_eq!(walk(&nav, 6, &[Right, Left]), vec![Some(23), Some(6)]);
    assert_eq!(
        walk(&nav, 3, &[Right, Right, Left, Left]),
        vec![Some(20), Some(21), Some(20), Some(3)]
    );
}

fn tab(n: u64, x: f32, stop: bool) -> FocusTarget<u64> {
    FocusTarget {
        roving: Some(Roving { group: 100, stop }),
        enabled: stop,
        ..at(n, x, 0.0, 80.0, 32.0)
    }
}

fn tabs_above_a_list() -> NavSnapshot<u64> {
    let view = Some(Rect::new(20.0, 100.0, 780.0, 300.0));
    let scrolled = |n: u64, y: f32| FocusTarget {
        view,
        scroller: Some(200),
        enabled: false,
        ..at(n, 20.0, y, 780.0, 40.0)
    };
    snapshot(vec![
        tab(1, 20.0, true),
        tab(2, 110.0, false),
        tab(3, 200.0, false),
        tab(4, 290.0, false),
        tab(5, 380.0, false),
        scrolled(9, 50.0),
        scrolled(10, 100.0),
        scrolled(11, 150.0),
    ])
}

#[test]
fn moving_down_from_a_tab_reaches_the_list_below() {
    let nav = tabs_above_a_list();
    assert_eq!(pick(&nav, 4, Down), Some(10));
    assert_eq!(pick(&nav, 1, Down), Some(10));
    assert_eq!(pick(&nav, 3, Right), Some(4));
    assert_eq!(pick(&nav, 10, Up), Some(9));
}

#[test]
fn moving_up_from_the_list_returns_to_the_tab_you_came_from() {
    let nav = tabs_above_a_list();
    assert_eq!(walk(&nav, 4, &[Down, Up]), vec![Some(10), Some(4)]);
    assert_eq!(
        walk(&nav, 2, &[Down, Down, Up, Up]),
        vec![Some(10), Some(11), Some(10), Some(2)]
    );
}

#[test]
fn entering_a_tab_row_from_elsewhere_lands_on_its_stop() {
    let nav = snapshot(vec![
        tab(1, 20.0, false),
        tab(2, 110.0, true),
        tab(3, 200.0, false),
        tab(4, 290.0, false),
        tab(5, 380.0, false),
        at(10, 20.0, 100.0, 780.0, 40.0),
    ]);
    assert_eq!(pick(&nav, 10, Up), Some(2));
}

fn in_tabs(target: FocusTarget<u64>, group: u64, is_tab: bool) -> FocusTarget<u64> {
    FocusTarget {
        tab: is_tab,
        tab_group: Some(group),
        ..target
    }
}

fn tab_strip() -> NavSnapshot<u64> {
    snapshot(vec![
        at(1, 0.0, 0.0, 80.0, 32.0),
        in_tabs(tab(2, 100.0, true), 100, true),
        in_tabs(at(3, 180.0, 0.0, 24.0, 24.0), 100, false),
        in_tabs(tab(4, 220.0, true), 100, true),
        in_tabs(tab(5, 310.0, true), 100, true),
        at(10, 20.0, 100.0, 780.0, 40.0),
    ])
}

#[test]
fn bumpers_on_a_tab_select_its_neighbour_and_wrap() {
    let nav = tab_strip();
    let next = ControllerAction::NextSection;
    let previous = ControllerAction::PreviousSection;
    assert_eq!(nav.tab_for(2, next), Some(4));
    assert_eq!(nav.tab_for(4, next), Some(5));
    assert_eq!(nav.tab_for(5, next), Some(2));
    assert_eq!(nav.tab_for(2, previous), Some(5));
    assert_eq!(nav.tab_for(5, previous), Some(4));
}

#[test]
fn bumpers_inside_a_tab_list_step_from_where_focus_sits() {
    let nav = tab_strip();
    assert_eq!(nav.tab_for(3, ControllerAction::NextSection), Some(4));
    assert_eq!(nav.tab_for(3, ControllerAction::PreviousSection), Some(2));
}

#[test]
fn bumpers_outside_a_tab_group_stay_generic() {
    let nav = tab_strip();
    assert_eq!(nav.tab_for(1, ControllerAction::NextSection), None);
    assert_eq!(nav.tab_for(10, ControllerAction::PreviousSection), None);
    assert_eq!(nav.tab_for(2, ControllerAction::Toggle), None);
    let lone = snapshot(vec![in_tabs(tab(2, 100.0, true), 100, true)]);
    assert_eq!(lone.tab_for(2, ControllerAction::NextSection), None);
}

#[test]
fn bumpers_leave_tabs_behind_an_open_dialog_alone() {
    let mut nav = tab_strip();
    nav.targets.push(target(20, 300.0, 300.0, Some(90)));
    nav.top_scope = Some(90);
    assert_eq!(nav.tab_for(2, ControllerAction::NextSection), None);
}

#[test]
fn wide_element_above_two_narrow_ones() {
    let nav = snapshot(vec![
        at(1, 0.0, 0.0, 800.0, 100.0),
        at(2, 0.0, 120.0, 390.0, 50.0),
        at(3, 410.0, 120.0, 390.0, 50.0),
    ]);
    assert_eq!(pick(&nav, 1, Down), Some(2));
    assert_eq!(pick(&nav, 2, Right), Some(3));
    assert_eq!(pick(&nav, 3, Up), Some(1));
    assert_eq!(walk(&nav, 3, &[Up, Down]), vec![Some(1), Some(3)]);
}

#[test]
fn items_of_very_different_sizes() {
    let nav = snapshot(vec![
        FocusTarget {
            enabled: false,
            ..at(1, 0.0, 0.0, 1000.0, 800.0)
        },
        FocusTarget {
            enabled: false,
            ..at(2, 200.0, 150.0, 700.0, 500.0)
        },
        at(3, 220.0, 170.0, 500.0, 400.0),
        at(4, 740.0, 170.0, 80.0, 30.0),
        at(5, 740.0, 210.0, 80.0, 30.0),
        at(6, 740.0, 540.0, 80.0, 30.0),
    ]);
    assert_eq!(pick(&nav, 0, Down), Some(3));
    assert_eq!(pick(&nav, 0, Right), Some(3));
    assert_eq!(pick(&nav, 5, Down), Some(6));
    assert_eq!(pick(&nav, 6, Left), Some(3));
    assert_eq!(pick(&nav, 6, Up), Some(5));
    assert_eq!(pick(&nav, 4, Up), None);
}

#[test]
fn twins_prefer_the_focusable_one() {
    let nav = snapshot(vec![
        at(1, 0.0, 0.0, 100.0, 40.0),
        FocusTarget {
            enabled: false,
            ..at(2, 200.0, 0.0, 100.0, 40.0)
        },
        at(3, 200.0, 0.0, 100.0, 40.0),
        at(4, 400.0, 0.0, 100.0, 40.0),
    ]);
    assert_eq!(walk(&nav, 1, &[Right, Right]), vec![Some(3), Some(4)]);
}

#[test]
fn dpad_stays_in_the_topmost_popout() {
    let nav = NavSnapshot {
        top_scope: Some(8),
        ..snapshot(vec![
            target(1, 0.0, 0.0, Some(9)),
            target(2, 0.0, 100.0, Some(9)),
            target(3, 300.0, 300.0, Some(8)),
            target(4, 300.0, 400.0, Some(8)),
            target(5, 0.0, 200.0, Some(9)),
        ])
    };
    assert_eq!(pick(&nav, 1, Down), Some(3));
    assert_eq!(pick(&nav, 3, Down), Some(4));
    assert_eq!(pick(&nav, 4, Up), Some(3));
    assert_eq!(pick(&nav, 3, Left), None);
}

#[test]
fn focus_enters_an_open_popout() {
    let sentinel = FocusTarget {
        scope: Some(9),
        ..at(7, 600.0, 500.0, 0.0, 0.0)
    };
    let mut nav = snapshot(vec![
        target(1, 0.0, 0.0, None),
        target(2, 0.0, 100.0, None),
        sentinel,
        target(4, 640.0, 160.0, Some(9)),
        target(3, 600.0, 100.0, Some(9)),
        target(5, 600.0, 220.0, Some(9)),
    ]);
    assert_eq!(nav.entry(), Some(3));
    nav.focus = Some(target(1, 0.0, 0.0, None));
    assert_eq!(nav.entry(), Some(3));
    nav.focus = Some(sentinel);
    assert_eq!(nav.entry(), Some(3));
    assert_eq!(pick(&nav, 7, Down), Some(3));
    nav.focus = Some(target(5, 600.0, 220.0, Some(9)));
    assert_eq!(nav.entry(), None);
    nav.focus = Some(FocusTarget {
        scope: Some(9),
        ..at(6, 600.0, 300.0, 200.0, 100.0)
    });
    assert_eq!(nav.entry(), None);
    nav.top_scope = None;
    nav.focus = None;
    assert_eq!(nav.entry(), None);
}

fn clipped(y: f32, height: f32) -> FocusTarget<u64> {
    FocusTarget {
        view: Some(Rect::new(0.0, 0.0, 500.0, 400.0)),
        scroller: Some(50),
        ..at(1, 10.0, y, 100.0, height)
    }
}

#[test]
fn partly_clipped_targets_scroll_fully_into_view() {
    assert_eq!(reveal(&clipped(380.0, 40.0), 0.0), Some((0.0, -20.0)));
    assert_eq!(reveal(&clipped(380.0, 40.0), 8.0), Some((0.0, -28.0)));
    assert_eq!(reveal(&clipped(-10.0, 40.0), 8.0), Some((0.0, 18.0)));
    assert_eq!(reveal(&clipped(300.0, 600.0), 8.0), Some((0.0, -292.0)));
    assert_eq!(reveal(&clipped(100.0, 40.0), 8.0), None);
    let unscrolled = FocusTarget {
        scroller: None,
        ..clipped(380.0, 40.0)
    };
    assert_eq!(reveal(&unscrolled, 8.0), None);
}

#[test]
fn reveal_scrolls_by_logical_pixels_at_any_scale() {
    assert_eq!(
        reveal_logical(&clipped(380.0, 40.0), 1.0),
        Some((0.0, -28.0))
    );
    assert_eq!(
        reveal_logical(&clipped(380.0, 40.0), 2.0),
        Some((3.0, -18.0))
    );
    assert_eq!(
        reveal_logical(&clipped(-10.0, 40.0), 2.0),
        Some((3.0, 13.0))
    );
    assert_eq!(reveal_logical(&clipped(100.0, 40.0), 2.0), Some((3.0, 0.0)));
}

#[test]
fn fully_clipped_targets_scroll_into_view_too() {
    assert_eq!(reveal(&clipped(500.0, 40.0), 8.0), Some((0.0, -148.0)));
    assert_eq!(reveal(&clipped(-100.0, 40.0), 8.0), Some((0.0, 108.0)));
    let nav = NavSnapshot {
        viewport: Rect::new(0.0, 0.0, 1000.0, 800.0),
        targets: vec![
            FocusTarget {
                view: Some(Rect::new(0.0, 0.0, 500.0, 400.0)),
                scroller: Some(50),
                ..at(1, 10.0, 300.0, 100.0, 40.0)
            },
            FocusTarget {
                id: 2,
                ..clipped(500.0, 40.0)
            },
        ],
        top_scope: None,
        focus: None,
    };
    assert_eq!(pick(&nav, 1, Down), Some(2));
    assert!(reveal(nav.target(2).unwrap(), 8.0).is_some());
}

fn select_popup(selected: Option<u64>) -> NavSnapshot<u64> {
    let option = |n: u64, y: f32| FocusTarget {
        scope: Some(9),
        selected: selected == Some(n),
        ..at(n, 0.0, y, 200.0, 30.0)
    };
    NavSnapshot {
        viewport: Rect::new(0.0, 0.0, 1000.0, 800.0),
        targets: vec![
            target(1, 0.0, 0.0, None),
            target(2, 300.0, 0.0, None),
            option(3, 50.0),
            option(4, 80.0),
            option(5, 110.0),
        ],
        top_scope: Some(9),
        focus: Some(target(1, 0.0, 0.0, None)),
    }
}

#[test]
fn an_open_select_enters_its_selected_option() {
    assert_eq!(select_popup(Some(5)).entry(), Some(5));
    assert_eq!(select_popup(Some(4)).entry(), Some(4));
    assert_eq!(select_popup(None).entry(), Some(3));
    let nav = select_popup(Some(5));
    assert_eq!(pick(&nav, 5, Right), None);
    assert_eq!(pick(&nav, 3, Up), None);
}

#[test]
fn an_open_select_enters_its_selected_option_even_when_clipped() {
    let mut nav = select_popup(Some(5));
    for option in nav
        .targets
        .iter_mut()
        .filter(|target| target.scope == Some(9))
    {
        option.view = Some(Rect::new(0.0, 40.0, 200.0, 60.0));
        option.scroller = Some(50);
    }
    assert_eq!(nav.entry(), Some(5));
    assert!(reveal(nav.target(5).unwrap(), 8.0).is_some());
}

fn select_with_popup(open: bool, focus: Option<u64>) -> NavSnapshot<u64> {
    let mut targets = page();
    targets.push(target(9, 0.0, 200.0, None));
    if open {
        for (row, id) in [3, 4, 5].into_iter().enumerate() {
            targets.push(target(id, 0.0, 250.0 + 40.0 * row as f32, Some(9)));
        }
    }
    let mut nav = frame(targets, focus);
    nav.top_scope = open.then_some(9);
    nav
}

#[test]
fn a_select_owns_its_popup_but_a_menu_does_not() {
    let nav = select_with_popup(true, Some(4));
    assert_eq!(nav.popup_owner(4), Some(9));
    assert_eq!(nav.popup_owner(9), None);
    assert_eq!(nav.popup_owner(1), None);
    let mut menu = with_menu(8, &[3, 4]);
    menu.push(target(8, 400.0, 0.0, Some(8)));
    assert_eq!(frame(menu, Some(3)).popup_owner(3), None);
}

#[test]
fn cancel_closes_a_select_popup_through_its_select() {
    let open = select_with_popup(true, Some(4));
    assert_eq!(open.popup_closer(4), Some(9));
    assert_eq!(open.popup_closer(9), Some(9));
    assert_eq!(open.popup_closer(1), None);
    assert_eq!(select_with_popup(false, Some(9)).popup_closer(9), None);
    let mut menu = with_menu(8, &[3, 4]);
    menu.push(target(8, 400.0, 0.0, Some(8)));
    let menu = frame(menu, Some(3));
    assert_eq!(menu.popup_closer(3), None);
    assert_eq!(menu.popup_closer(8), None);
}

fn menu_with_submenu(open: bool) -> NavSnapshot<u64> {
    let mut targets = with_menu(8, &[3, 4]);
    targets[2].opens_menu = true;
    if open {
        for (row, id) in [5, 6].into_iter().enumerate() {
            targets.push(FocusTarget {
                in_submenu: true,
                ..target(id, 600.0, 50.0 * row as f32, Some(9))
            });
        }
    }
    let mut nav = frame(targets, Some(if open { 5 } else { 3 }));
    nav.top_scope = Some(if open { 9 } else { 8 });
    nav
}

#[test]
fn dpad_right_opens_a_submenu_and_left_closes_it() {
    let closed = menu_with_submenu(false);
    assert_eq!(closed.menu_key(3, Right), Some(KeyPress::Enter));
    assert_eq!(closed.menu_key(3, Left), None);
    assert_eq!(closed.menu_key(4, Right), None);
    assert_eq!(closed.menu_key(1, Right), None);
    let open = menu_with_submenu(true);
    assert_eq!(open.menu_key(5, Left), Some(KeyPress::Escape));
    assert_eq!(open.menu_key(6, Left), Some(KeyPress::Escape));
    assert_eq!(open.menu_key(5, Right), None);
    assert_eq!(open.menu_key(3, Right), None);
    let mut page_item = page();
    page_item[0].opens_menu = true;
    assert_eq!(frame(page_item, Some(1)).menu_key(1, Right), None);
}

fn picked_menu(open: bool) -> NavSnapshot<u64> {
    let mut nav = menu_with_submenu(open);
    for target in &mut nav.targets {
        target.menu_depth = match target.scope {
            Some(8) => 1,
            Some(9) => 2,
            _ => 0,
        };
    }
    nav
}

#[test]
fn picking_a_menu_item_closes_every_menu_it_sits_in() {
    let closed = picked_menu(false);
    assert_eq!(closed.menu_close(4), Some((8, 1)));
    assert_eq!(closed.menu_close(3), None);
    assert_eq!(closed.menu_close(1), None);
    let open = picked_menu(true);
    assert_eq!(open.menu_close(5), Some((9, 2)));
    assert_eq!(open.menu_close(4), None);
    assert_eq!(select_with_popup(true, Some(4)).menu_close(4), None);
}

#[test]
fn closing_a_select_popup_returns_focus_to_the_select() {
    let mut history = ScopeHistory::default();
    assert_eq!(history.track(&select_with_popup(false, Some(9)), &[]), None);
    assert_eq!(history.track(&select_with_popup(true, Some(9)), &[9]), None);
    assert_eq!(history.track(&select_with_popup(true, Some(4)), &[9]), None);
    assert_eq!(history.track(&select_with_popup(false, None), &[]), Some(9));
}

#[test]
fn a_scope_that_is_not_a_target_is_never_its_own_opener() {
    let mut history = ScopeHistory::default();
    let mut dialog = frame(with_menu(9, &[3]), None);
    dialog.focus = Some(target(9, 400.0, 0.0, None));
    history.track(&dialog, &[9]);
    let mut closed = page();
    closed.push(target(9, 400.0, 0.0, None));
    assert_eq!(history.track(&frame(closed, None), &[]), None);
}

#[test]
fn keys_do_not_reach_a_control_behind_an_open_modal() {
    let nav = NavSnapshot {
        viewport: Rect::new(0.0, 0.0, 1000.0, 800.0),
        targets: vec![target(1, 0.0, 0.0, None), target(2, 0.0, 200.0, None)],
        top_scope: Some(9),
        focus: Some(target(1, 0.0, 0.0, None)),
    };
    assert!(nav.traps(1));
    assert!(!nav.traps(9));
    assert!(select_popup(None).traps(1));
    assert!(!select_popup(None).traps(4));
    let open = NavSnapshot {
        top_scope: None,
        ..nav.clone()
    };
    assert!(!open.traps(1));

    assert_eq!(guard(Command::Key(KeyPress::Enter), true), None);
    assert_eq!(guard(Command::Key(KeyPress::Space), true), None);
    assert_eq!(
        guard(Command::Keys(KeyPress::ArrowLeft, LARGE_STEP), true),
        None
    );
    assert_eq!(
        guard(Command::Key(KeyPress::Escape), true),
        Some(Command::Key(KeyPress::Escape))
    );
    assert_eq!(
        guard(Command::Focus(Down), true),
        Some(Command::Focus(Down))
    );
    assert_eq!(
        guard(Command::Key(KeyPress::Enter), false),
        Some(Command::Key(KeyPress::Enter))
    );
}

fn inside(point: (f32, f32), rect: Rect) -> bool {
    rect.left <= point.0 && point.0 < rect.right && rect.top <= point.1 && point.1 < rect.bottom
}

#[test]
fn scroll_wheel_lands_beside_controls_that_take_the_wheel() {
    let region = Rect::new(0.0, 0.0, 400.0, 300.0);
    assert_eq!(free_point(region, &[]), Some((200.0, 150.0)));
    let sliders = [
        Rect::new(0.0, 0.0, 400.0, 140.0),
        Rect::new(0.0, 144.0, 400.0, 156.0),
    ];
    let point = free_point(region, &sliders).expect("a gap between sliders");
    assert!(inside(point, region));
    assert!(sliders.iter().all(|slider| !inside(point, *slider)));
    assert_eq!(free_point(region, &[region]), None);
    assert_eq!(free_point(Rect::new(0.0, 0.0, 0.0, 300.0), &[]), None);
}

#[test]
fn scroll_wheel_falls_back_onto_a_nested_scroller_but_never_a_slider() {
    let region = Rect::new(0.0, 0.0, 400.0, 300.0);
    let slider = Rect::new(0.0, 100.0, 400.0, 40.0);
    let point = scroll_point(region, &[slider], &[region]).expect("a point on the nested scroller");
    assert!(inside(point, region));
    assert!(!inside(point, slider));
    assert_eq!(scroll_point(region, &[region], &[]), None);
    assert_eq!(scroll_point(region, &[], &[]), Some((200.0, 150.0)));
    let side = Rect::new(0.0, 0.0, 200.0, 300.0);
    let free = scroll_point(region, &[], &[side]).expect("a free point");
    assert!(!inside(free, side));
}

fn frame(targets: Vec<FocusTarget<u64>>, focus: Option<u64>) -> NavSnapshot<u64> {
    let focus = focus.and_then(|id| targets.iter().find(|target| target.id == id).copied());
    NavSnapshot {
        viewport: Rect::new(0.0, 0.0, 1000.0, 800.0),
        top_scope: targets.iter().rev().find_map(|target| target.scope),
        targets,
        focus,
    }
}

fn page() -> Vec<FocusTarget<u64>> {
    vec![target(1, 0.0, 0.0, None), target(2, 0.0, 100.0, None)]
}

fn with_menu(scope: u64, items: &[u64]) -> Vec<FocusTarget<u64>> {
    let mut targets = page();
    for (row, id) in items.iter().enumerate() {
        targets.push(target(*id, 400.0, 50.0 * row as f32, Some(scope)));
    }
    targets
}

#[test]
fn closing_a_popout_returns_focus_to_its_opener() {
    let mut history = ScopeHistory::default();
    assert_eq!(history.track(&frame(page(), Some(2)), &[]), None);
    assert_eq!(
        history.track(&frame(with_menu(9, &[3, 4]), Some(2)), &[9]),
        None
    );
    assert_eq!(
        history.track(&frame(with_menu(9, &[3, 4]), Some(4)), &[9]),
        None
    );
    assert_eq!(history.track(&frame(page(), None), &[]), Some(2));
    assert_eq!(history.track(&frame(page(), None), &[]), None);
}

#[test]
fn a_popout_that_focuses_itself_still_restores_its_opener() {
    let mut history = ScopeHistory::default();
    history.track(&frame(page(), Some(1)), &[]);
    history.track(&frame(with_menu(9, &[3, 4]), Some(3)), &[9]);
    assert_eq!(history.track(&frame(page(), None), &[]), Some(1));
}

#[test]
fn focus_the_app_moved_elsewhere_is_left_alone() {
    let mut history = ScopeHistory::default();
    history.track(&frame(page(), Some(2)), &[]);
    history.track(&frame(with_menu(9, &[3]), Some(3)), &[9]);
    assert_eq!(history.track(&frame(page(), Some(1)), &[]), None);
    let mut gone = ScopeHistory::default();
    gone.track(&frame(page(), Some(2)), &[]);
    gone.track(&frame(with_menu(9, &[3]), Some(3)), &[9]);
    let without_opener = vec![target(1, 0.0, 0.0, None)];
    assert_eq!(gone.track(&frame(without_opener, None), &[]), None);
}

#[test]
fn nested_popouts_restore_one_level_at_a_time() {
    let mut nested = with_menu(8, &[3, 4]);
    nested.push(target(5, 600.0, 0.0, Some(9)));
    let mut history = ScopeHistory::default();
    history.track(&frame(page(), Some(1)), &[]);
    history.track(&frame(with_menu(8, &[3, 4]), Some(3)), &[8]);
    history.track(&frame(nested.clone(), Some(4)), &[8, 9]);
    history.track(&frame(nested.clone(), Some(5)), &[8, 9]);
    assert_eq!(
        history.track(&frame(with_menu(8, &[3, 4]), None), &[8]),
        Some(4)
    );
    assert_eq!(history.track(&frame(page(), None), &[]), Some(1));

    let mut both = ScopeHistory::default();
    both.track(&frame(page(), Some(1)), &[]);
    both.track(&frame(with_menu(8, &[3, 4]), Some(3)), &[8]);
    both.track(&frame(nested.clone(), Some(4)), &[8, 9]);
    both.track(&frame(nested, Some(5)), &[8, 9]);
    assert_eq!(both.track(&frame(page(), None), &[]), Some(1));
}
