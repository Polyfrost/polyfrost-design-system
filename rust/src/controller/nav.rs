use crate::controller::input::ControllerEvent;
use crate::controller::{cancel_button, confirm_button};
use crate::spatial::{self, Direction, Rect};
use crate::{A11yRole, ControllerAction, ControllerButton};

pub const SCROLL_SPEED: f32 = 22.0;
const POINTER_SLOP: f64 = 0.5;
const EDGE_SLOP: f32 = 1.0;
const MEMORY_LIMIT: usize = 64;
const POINT_INSET: f32 = 0.5;
pub const LARGE_STEP: u32 = 10;
pub const REVEAL_MARGIN: f32 = 8.0;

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
    pub selected: bool,
    pub radius: f32,
    pub opens_menu: bool,
    pub in_submenu: bool,
    pub menu_depth: u32,
    pub tab: bool,
    pub tab_group: Option<Id>,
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
            selected: false,
            radius: 0.0,
            opens_menu: false,
            in_submenu: false,
            menu_depth: 0,
            tab: false,
            tab_group: None,
        }
    }

    fn visible(&self) -> bool {
        self.view.is_none_or(|view| intersects(self.rect, view))
    }

    fn revealable(&self) -> bool {
        self.visible() || self.scroller.is_some()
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
        let selected = self
            .pool(Some(scope), None)
            .into_iter()
            .find(|target| target.selected && target.revealable())
            .map(|target| target.id);
        selected.or_else(|| self.pick_from(None, Direction::Down, &FocusMemory::default()))
    }

    pub fn traps(&self, focused: Id) -> bool {
        let Some(scope) = self.top_scope else {
            return false;
        };
        let inside = self
            .target(focused)
            .or(self.focus.as_ref().filter(|focus| focus.id == focused))
            .is_some_and(|target| target.scope == Some(scope));
        focused != scope && !inside
    }

    pub fn is_empty(&self) -> bool {
        self.targets.is_empty() && self.top_scope.is_none()
    }

    pub fn target(&self, id: Id) -> Option<&FocusTarget<Id>> {
        self.targets.iter().find(|target| target.id == id)
    }

    pub fn popup_owner(&self, id: Id) -> Option<Id> {
        let scope = self.current(id)?.scope?;
        self.owner(scope)
    }

    pub fn popup_closer(&self, focused: Id) -> Option<Id> {
        self.popup_owner(focused).or_else(|| {
            self.top_scope
                .filter(|top| *top == focused && self.owner(*top) == Some(focused))
        })
    }

    pub fn menu_key(&self, focused: Id, direction: Direction) -> Option<KeyPress> {
        let target = self
            .target(focused)
            .filter(|target| self.top_scope.is_some() && target.scope == self.top_scope)?;
        match direction {
            Direction::Right if target.opens_menu => Some(KeyPress::Enter),
            Direction::Left if target.in_submenu => Some(KeyPress::Escape),
            _ => None,
        }
    }

    pub fn menu_close(&self, focused: Id) -> Option<(Id, u32)> {
        let target = self
            .target(focused)
            .filter(|target| self.top_scope.is_some() && target.scope == self.top_scope)?;
        if target.opens_menu || target.menu_depth == 0 {
            return None;
        }
        Some((target.scope?, target.menu_depth))
    }

    pub fn tab_for(&self, focused: Id, action: ControllerAction) -> Option<Id> {
        let forward = match action {
            ControllerAction::NextSection => true,
            ControllerAction::PreviousSection => false,
            _ => return None,
        };
        let current = self
            .current(focused)
            .filter(|target| target.scope == self.top_scope)?;
        let group = current.tab_group?;
        let at = self
            .targets
            .iter()
            .position(|target| target.id == focused)?;
        let pool = self.pool(current.scope, None);
        let tabs: Vec<(usize, Id)> = self
            .targets
            .iter()
            .enumerate()
            .filter(|(_, target)| target.tab && target.tab_group == Some(group))
            .filter(|(_, target)| pool.iter().any(|kept| kept.id == target.id))
            .map(|(index, target)| (index, target.id))
            .collect();
        let after = tabs.iter().find(|(index, _)| *index > at);
        let before = tabs.iter().rev().find(|(index, _)| *index < at);
        let picked = if forward {
            after.or(tabs.first())
        } else {
            before.or(tabs.last())
        };
        picked
            .map(|(_, id)| *id)
            .filter(|picked| *picked != focused)
    }

    fn owner(&self, scope: Id) -> Option<Id> {
        self.target(scope)
            .filter(|target| target.scope != Some(scope))
            .map(|target| target.id)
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

pub fn reveal_logical<Id>(target: &FocusTarget<Id>, scale: f32) -> Option<(f32, f32)> {
    let (dx, dy) = reveal(target, REVEAL_MARGIN * scale)?;
    Some((dx / scale, dy / scale))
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
    ArrowUp,
    ArrowDown,
    PageUp,
    PageDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Key(KeyPress),
    Keys(KeyPress, u32),
    Focus(Direction),
    Scroll { x: f32, y: f32 },
    Action(ControllerAction),
    Blur,
}

const fn toggles(role: Option<A11yRole>) -> bool {
    matches!(
        role,
        Some(A11yRole::Switch | A11yRole::Checkbox | A11yRole::Radio)
    )
}

const fn arrow(direction: Direction) -> KeyPress {
    match direction {
        Direction::Up => KeyPress::ArrowUp,
        Direction::Down => KeyPress::ArrowDown,
        Direction::Left => KeyPress::ArrowLeft,
        Direction::Right => KeyPress::ArrowRight,
    }
}

fn slider_move(direction: Direction, orientation: Option<Orientation>) -> Command {
    let along = match orientation {
        Some(Orientation::Horizontal) => matches!(direction, Direction::Left | Direction::Right),
        Some(Orientation::Vertical) => matches!(direction, Direction::Up | Direction::Down),
        None => true,
    };
    if along {
        Command::Key(arrow(direction))
    } else {
        Command::Focus(direction)
    }
}

fn slider_key(direction: Direction, orientation: Option<Orientation>) -> KeyPress {
    let along = match (orientation, direction) {
        (Some(Orientation::Horizontal), Direction::Up) => Direction::Right,
        (Some(Orientation::Horizontal), Direction::Down) => Direction::Left,
        (Some(Orientation::Vertical), Direction::Right) => Direction::Up,
        (Some(Orientation::Vertical), Direction::Left) => Direction::Down,
        _ => direction,
    };
    arrow(along)
}

fn slider_step(increment: bool, orientation: Option<Orientation>) -> Command {
    let direction = match (orientation, increment) {
        (None, true) => return Command::Key(KeyPress::PageUp),
        (None, false) => return Command::Key(KeyPress::PageDown),
        (Some(Orientation::Horizontal), true) => Direction::Right,
        (Some(Orientation::Horizontal), false) => Direction::Left,
        (Some(Orientation::Vertical), true) => Direction::Up,
        (Some(Orientation::Vertical), false) => Direction::Down,
    };
    Command::Keys(arrow(direction), LARGE_STEP)
}

pub fn translate(
    event: ControllerEvent,
    role: Option<A11yRole>,
    orientation: Option<Orientation>,
    swap: bool,
) -> Option<Command> {
    let slider = role == Some(A11yRole::Slider);
    match event {
        ControllerEvent::Device(_) => None,
        ControllerEvent::Scroll { x, y } => Some(Command::Scroll { x, y }),
        ControllerEvent::Move(direction) if slider => {
            Some(Command::Key(slider_key(direction, orientation)))
        }
        ControllerEvent::StickMove(direction) if slider => {
            Some(slider_move(direction, orientation))
        }
        ControllerEvent::Move(direction) | ControllerEvent::StickMove(direction) => {
            Some(Command::Focus(direction))
        }
        ControllerEvent::Button(button) => {
            if button == confirm_button(swap) {
                return (role != Some(A11yRole::TextField))
                    .then_some(Command::Key(KeyPress::Enter));
            }
            if button == cancel_button(swap) {
                return Some(if role == Some(A11yRole::TextField) {
                    Command::Blur
                } else {
                    Command::Key(KeyPress::Escape)
                });
            }
            match button {
                ControllerButton::North if toggles(role) => Some(Command::Key(KeyPress::Space)),
                ControllerButton::LeftTrigger if slider => Some(slider_step(false, orientation)),
                ControllerButton::RightTrigger if slider => Some(slider_step(true, orientation)),
                button => button.action().map(Command::Action),
            }
        }
    }
}

pub fn guard(command: Command, trapped: bool) -> Option<Command> {
    match command {
        Command::Key(press) | Command::Keys(press, _) if trapped && press != KeyPress::Escape => {
            None
        }
        command => Some(command),
    }
}

pub fn free_point(region: Rect, blockers: &[Rect]) -> Option<(f32, f32)> {
    if region.is_empty() {
        return None;
    }
    let blockers: Vec<Rect> = blockers
        .iter()
        .copied()
        .filter(|blocker| intersects(*blocker, region))
        .collect();
    let edges = |start: f32, end: f32, middle: f32, sides: &dyn Fn(&Rect) -> (f32, f32)| {
        let mut points = vec![middle, start + POINT_INSET, end - POINT_INSET];
        for blocker in &blockers {
            let (low, high) = sides(blocker);
            points.push(low - POINT_INSET);
            points.push(high + POINT_INSET);
        }
        points.retain(|point| *point >= start && *point < end);
        points
    };
    let xs = edges(region.left, region.right, region.center_x(), &|rect| {
        (rect.left, rect.right)
    });
    let ys = edges(region.top, region.bottom, region.center_y(), &|rect| {
        (rect.top, rect.bottom)
    });
    let center = (region.center_x(), region.center_y());
    xs.iter()
        .flat_map(|x| ys.iter().map(move |y| (*x, *y)))
        .filter(|&(x, y)| {
            !blockers.iter().any(|blocker| {
                blocker.left <= x && x < blocker.right && blocker.top <= y && y < blocker.bottom
            })
        })
        .min_by(|a, b| {
            let distance = |point: &(f32, f32)| (point.0 - center.0).hypot(point.1 - center.1);
            distance(a).total_cmp(&distance(b))
        })
}

pub fn scroll_point(region: Rect, blockers: &[Rect], scrollers: &[Rect]) -> Option<(f32, f32)> {
    let all: Vec<Rect> = blockers.iter().chain(scrollers).copied().collect();
    free_point(region, &all).or_else(|| free_point(region, blockers))
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScopeHistory<Id> {
    open: Vec<(Id, Id)>,
    last: Option<Id>,
}

impl<Id> Default for ScopeHistory<Id> {
    fn default() -> Self {
        Self {
            open: Vec::new(),
            last: None,
        }
    }
}

impl<Id: Copy + Eq> ScopeHistory<Id> {
    pub fn track(&mut self, nav: &NavSnapshot<Id>, open: &[Id]) -> Option<Id> {
        let focused = nav.focus.map(|focus| focus.id);
        let mut restore = None;
        if let Some(closed) = self
            .open
            .iter()
            .position(|(scope, _)| !open.contains(scope))
        {
            let opener = self.open[closed].1;
            self.open.truncate(closed);
            if focused.is_none() && nav.target(opener).is_some() {
                restore = Some(opener);
            }
        }
        if let Some(top) = nav.top_scope
            && !self.open.iter().any(|(scope, _)| *scope == top)
        {
            let inside = nav.focus.is_some_and(|focus| focus.scope == Some(top));
            let opener = if inside { self.last } else { focused };
            let owned = nav.owner(top);
            if let Some(opener) = opener.filter(|opener| *opener != top || owned == Some(top)) {
                self.open.push((top, opener));
            }
        }
        if focused.is_some() {
            self.last = focused;
        }
        restore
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
