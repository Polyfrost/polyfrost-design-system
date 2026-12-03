use polyfrost_design::controller::input::ControllerEvent;
use polyfrost_design::controller::nav::{
    Command, FocusMemory, FocusTarget, KeyPress, NavSnapshot, Roving, fallback_forward,
    pointer_moved, reveal, translate, wheel_delta,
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

#[test]
fn confirm_and_cancel_follow_the_swap() {
    let south = ControllerEvent::Button(ControllerButton::South);
    let east = ControllerEvent::Button(ControllerButton::East);
    assert_eq!(
        translate(south, BUTTON, false),
        Some(Command::Key(KeyPress::Enter))
    );
    assert_eq!(
        translate(east, BUTTON, false),
        Some(Command::Key(KeyPress::Escape))
    );
    assert_eq!(
        translate(south, BUTTON, true),
        Some(Command::Key(KeyPress::Escape))
    );
    assert_eq!(
        translate(east, BUTTON, true),
        Some(Command::Key(KeyPress::Enter))
    );
}

#[test]
fn bumpers_and_menu_buttons_become_actions() {
    assert_eq!(
        translate(
            ControllerEvent::Button(ControllerButton::LeftBumper),
            BUTTON,
            false
        ),
        Some(Command::Action(ControllerAction::PreviousSection))
    );
    assert_eq!(
        translate(
            ControllerEvent::Button(ControllerButton::RightBumper),
            None,
            false
        ),
        Some(Command::Action(ControllerAction::NextSection))
    );
    assert_eq!(
        translate(
            ControllerEvent::Button(ControllerButton::North),
            BUTTON,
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
            false
        ),
        Some(Command::Key(KeyPress::Space))
    );
    assert_eq!(
        translate(ControllerEvent::Move(Left), SLIDER, false),
        Some(Command::Key(KeyPress::ArrowLeft))
    );
    assert_eq!(
        translate(ControllerEvent::Move(Down), SLIDER, false),
        Some(Command::Focus(Down))
    );
    assert_eq!(
        translate(
            ControllerEvent::Button(ControllerButton::RightTrigger),
            SLIDER,
            false
        ),
        Some(Command::Key(KeyPress::PageUp))
    );
    assert_eq!(
        translate(ControllerEvent::Move(Left), BUTTON, false),
        Some(Command::Focus(Left))
    );
}

#[test]
fn device_events_are_not_commands() {
    assert_eq!(
        translate(ControllerEvent::Device(None), BUTTON, false),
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
    assert_eq!(reveal(&clipped(500.0, 40.0), 8.0), None);
    let unscrolled = FocusTarget {
        scroller: None,
        ..clipped(380.0, 40.0)
    };
    assert_eq!(reveal(&unscrolled, 8.0), None);
}
