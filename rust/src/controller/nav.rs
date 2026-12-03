use crate::controller::input::ControllerEvent;
use crate::controller::{cancel_button, confirm_button};
use crate::spatial::{self, Direction, Rect};
use crate::{A11yRole, ControllerAction, ControllerButton};

pub const SCROLL_SPEED: f32 = 22.0;
const POINTER_SLOP: f64 = 0.5;
const EDGE_SLOP: f32 = 1.0;
const MEMORY_LIMIT: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roving<Id> {
    pub group: Id,
    pub stop: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusTarget<Id> {
    pub id: Id,
    pub rect: Rect,
    pub scope: Option<Id>,
    pub view: Option<Rect>,
    pub scroller: Option<Id>,
    pub roving: Option<Roving<Id>>,
    pub enabled: bool,
    pub radius: f32,
}

impl<Id> FocusTarget<Id> {
    pub const fn new(id: Id, rect: Rect) -> Self {
        Self {
            id,
            rect,
            scope: None,
            view: None,
            scroller: None,
            roving: None,
            enabled: true,
            radius: 0.0,
        }
    }

    fn visible(&self) -> bool {
        self.view.is_none_or(|view| intersects(self.rect, view))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NavSnapshot<Id> {
    pub viewport: Rect,
    pub targets: Vec<FocusTarget<Id>>,
    pub top_scope: Option<Id>,
    pub focus: Option<FocusTarget<Id>>,
}

impl<Id> Default for NavSnapshot<Id> {
    fn default() -> Self {
        Self {
            viewport: Rect::default(),
            targets: Vec::new(),
            top_scope: None,
            focus: None,
        }
    }
}

impl<Id: Copy + Eq> NavSnapshot<Id> {
    pub fn pick(&self, focused: Id, direction: Direction, memory: &FocusMemory<Id>) -> Option<Id> {
        self.pick_from(Some(focused), direction, memory)
    }

    pub fn entry(&self) -> Option<Id> {
        let scope = self.top_scope?;
        let inside = self
            .focus
            .is_some_and(|focus| focus.scope == Some(scope) && !focus.rect.is_empty());
        if inside {
            return None;
        }
        self.pick_from(None, Direction::Down, &FocusMemory::default())
    }

    pub fn target(&self, id: Id) -> Option<&FocusTarget<Id>> {
        self.targets.iter().find(|target| target.id == id)
    }

    fn pick_from(
        &self,
        focused: Option<Id>,
        direction: Direction,
        memory: &FocusMemory<Id>,
    ) -> Option<Id> {
        let scope = self.top_scope;
        let pool = self.pool(scope, focused);
        let Some(current) = focused
            .and_then(|focused| self.current(focused))
            .filter(|target| target.scope == scope)
        else {
            let leaves: Vec<&FocusTarget<Id>> = pool
                .iter()
                .copied()
                .filter(|target| target.visible())
                .filter(|target| !contains_other(target, &pool))
                .collect();
            let from = bounds(&leaves).unwrap_or(self.viewport);
            let picked = spatial::enter(from, &keyed(&leaves), direction)?;
            return Some(settle_roving(picked, None, &pool));
        };
        let options: Vec<&FocusTarget<Id>> = pool
            .iter()
            .copied()
            .filter(|target| !contains(target.rect, current.rect))
            .filter(|target| {
                target.visible()
                    || (target.scroller.is_some() && target.scroller == current.scroller)
            })
            .collect();
        let remembered = memory.recall(current.id, direction).filter(|remembered| {
            options.iter().any(|target| {
                target.id == *remembered
                    && spatial::score(current.rect, target.rect, direction).is_some()
            })
        });
        if remembered.is_some() {
            return remembered;
        }
        let picked = spatial::next(current.rect, &keyed(&options), direction)?;
        Some(settle_roving(picked, Some(current), &pool))
    }

    fn current(&self, focused: Id) -> Option<&FocusTarget<Id>> {
        self.target(focused)
            .or(self.focus.as_ref().filter(|focus| focus.id == focused))
            .filter(|target| !target.rect.is_empty())
    }

    fn pool(&self, scope: Option<Id>, focused: Option<Id>) -> Vec<&FocusTarget<Id>> {
        let live: Vec<&FocusTarget<Id>> = self
            .targets
            .iter()
            .filter(|target| target.scope == scope && Some(target.id) != focused)
            .filter(|target| !target.rect.is_empty())
            .collect();
        live.iter()
            .enumerate()
            .filter(|(index, target)| {
                !live.iter().enumerate().any(|(other, twin)| {
                    other != *index
                        && same_rect(twin.rect, target.rect)
                        && (twin.enabled, other < *index) > (target.enabled, false)
                })
            })
            .map(|(_, target)| *target)
            .collect()
    }
}

fn keyed<Id: Copy>(targets: &[&FocusTarget<Id>]) -> Vec<(Id, Rect)> {
    targets
        .iter()
        .map(|target| (target.id, target.rect))
        .collect()
}

fn settle_roving<Id: Copy + Eq>(
    picked: Id,
    from: Option<&FocusTarget<Id>>,
    pool: &[&FocusTarget<Id>],
) -> Id {
    let Some(roving) = pool
        .iter()
        .find(|target| target.id == picked)
        .and_then(|target| target.roving)
    else {
        return picked;
    };
    let same_group = from
        .and_then(|from| from.roving)
        .is_some_and(|from| from.group == roving.group);
    if roving.stop || same_group {
        return picked;
    }
    pool.iter()
        .find(|target| {
            target.roving
                == Some(Roving {
                    group: roving.group,
                    stop: true,
                })
        })
        .map_or(picked, |target| target.id)
}

fn contains_other<Id: Copy + Eq>(target: &FocusTarget<Id>, pool: &[&FocusTarget<Id>]) -> bool {
    pool.iter().any(|other| {
        other.id != target.id
            && contains(target.rect, other.rect)
            && !same_rect(target.rect, other.rect)
    })
}

fn bounds<Id>(targets: &[&FocusTarget<Id>]) -> Option<Rect> {
    targets.iter().map(|target| target.rect).reduce(|a, b| {
        Rect::from_ltrb(
            a.left.min(b.left),
            a.top.min(b.top),
            a.right.max(b.right),
            a.bottom.max(b.bottom),
        )
    })
}

fn contains(outer: Rect, inner: Rect) -> bool {
    outer.left <= inner.left + EDGE_SLOP
        && outer.top <= inner.top + EDGE_SLOP
        && outer.right + EDGE_SLOP >= inner.right
        && outer.bottom + EDGE_SLOP >= inner.bottom
}

fn same_rect(a: Rect, b: Rect) -> bool {
    contains(a, b) && contains(b, a)
}

fn intersects(a: Rect, b: Rect) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

#[derive(Clone, Debug, PartialEq)]
pub struct FocusMemory<Id> {
    trail: Vec<(Id, Direction, Id)>,
}

impl<Id> Default for FocusMemory<Id> {
    fn default() -> Self {
        Self { trail: Vec::new() }
    }
}

impl<Id: Copy + Eq> FocusMemory<Id> {
    pub fn record(&mut self, from: Id, to: Id, direction: Direction) {
        let back = opposite(direction);
        self.trail
            .retain(|(at, way, _)| !(*at == to && *way == back));
        if self.trail.len() >= MEMORY_LIMIT {
            self.trail.remove(0);
        }
        self.trail.push((to, back, from));
    }

    pub fn recall(&self, at: Id, direction: Direction) -> Option<Id> {
        self.trail
            .iter()
            .rev()
            .find(|(from, way, _)| *from == at && *way == direction)
            .map(|(_, _, to)| *to)
    }
}

const fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::Up => Direction::Down,
        Direction::Down => Direction::Up,
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
    }
}

pub fn reveal<Id>(target: &FocusTarget<Id>, margin: f32) -> Option<(f32, f32)> {
    target.scroller.as_ref()?;
    let view = target.view?;
    if !intersects(target.rect, view) {
        return None;
    }
    let dx = axis_reveal(
        target.rect.left,
        target.rect.right,
        view.left,
        view.right,
        margin,
    );
    let dy = axis_reveal(
        target.rect.top,
        target.rect.bottom,
        view.top,
        view.bottom,
        margin,
    );
    (dx != 0.0 || dy != 0.0).then_some((dx, dy))
}

pub fn anchor<Id>(target: &FocusTarget<Id>) -> (f32, f32) {
    let rect = target.rect;
    let shown = target.view.map_or(rect, |view| {
        Rect::from_ltrb(
            rect.left.max(view.left),
            rect.top.max(view.top),
            rect.right.min(view.right),
            rect.bottom.min(view.bottom),
        )
    });
    (shown.center_x(), shown.center_y())
}

fn axis_reveal(start: f32, end: f32, view_start: f32, view_end: f32, margin: f32) -> f32 {
    let low = view_start + margin;
    let high = view_end - margin;
    if end - start >= high - low {
        if start <= low && end >= high {
            0.0
        } else if start > low {
            low - start
        } else {
            high - end
        }
    } else if start < low {
        low - start
    } else if end > high {
        high - end
    } else {
        0.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyPress {
    Enter,
    Escape,
    Space,
    ArrowLeft,
    ArrowRight,
    PageUp,
    PageDown,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Key(KeyPress),
    Focus(Direction),
    Scroll { x: f32, y: f32 },
    Action(ControllerAction),
}

const fn toggles(role: Option<A11yRole>) -> bool {
    matches!(
        role,
        Some(A11yRole::Switch | A11yRole::Checkbox | A11yRole::Radio)
    )
}

pub fn translate(event: ControllerEvent, role: Option<A11yRole>, swap: bool) -> Option<Command> {
    let slider = role == Some(A11yRole::Slider);
    match event {
        ControllerEvent::Device(_) => None,
        ControllerEvent::Scroll { x, y } => Some(Command::Scroll { x, y }),
        ControllerEvent::Move(direction) => Some(match (slider, direction) {
            (true, Direction::Left) => Command::Key(KeyPress::ArrowLeft),
            (true, Direction::Right) => Command::Key(KeyPress::ArrowRight),
            _ => Command::Focus(direction),
        }),
        ControllerEvent::Button(button) => {
            if button == confirm_button(swap) {
                return Some(Command::Key(KeyPress::Enter));
            }
            if button == cancel_button(swap) {
                return Some(Command::Key(KeyPress::Escape));
            }
            match button {
                ControllerButton::North if toggles(role) => Some(Command::Key(KeyPress::Space)),
                ControllerButton::LeftTrigger if slider => Some(Command::Key(KeyPress::PageDown)),
                ControllerButton::RightTrigger if slider => Some(Command::Key(KeyPress::PageUp)),
                button => button.action().map(Command::Action),
            }
        }
    }
}

pub fn fallback_forward(direction: Direction) -> bool {
    matches!(direction, Direction::Down | Direction::Right)
}

pub fn wheel_delta(x: f32, y: f32) -> (f64, f64) {
    (f64::from(-x * SCROLL_SPEED), f64::from(-y * SCROLL_SPEED))
}

pub fn pointer_moved(last: Option<(f64, f64)>, now: (f64, f64)) -> bool {
    last.is_none_or(|(x, y)| (now.0 - x).abs() > POINTER_SLOP || (now.1 - y).abs() > POINTER_SLOP)
}
