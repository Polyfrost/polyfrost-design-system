#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

const OVERLAP_TOLERANCE: f32 = 0.3;
const ORTHOGONAL_WEIGHT_SIDEWAYS: f32 = 30.0;
const ORTHOGONAL_WEIGHT_VERTICAL: f32 = 4.0;
const OUT_OF_BEAM_PENALTY: f32 = 2.0;
const CENTRE_WEIGHT: f32 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub const fn vertical(self) -> bool {
        matches!(self, Direction::Up | Direction::Down)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        }
    }

    pub const fn from_ltrb(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn width(&self) -> f32 {
        self.right - self.left
    }

    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }

    pub fn center_x(&self) -> f32 {
        (self.left + self.right) / 2.0
    }

    pub fn center_y(&self) -> f32 {
        (self.top + self.bottom) / 2.0
    }

    pub fn is_empty(&self) -> bool {
        self.width() <= 0.0 || self.height() <= 0.0
    }
}

pub fn score(from: Rect, to: Rect, dir: Direction) -> Option<f32> {
    let vertical = dir.vertical();
    let tolerance = OVERLAP_TOLERANCE
        * if vertical {
            from.height().min(to.height())
        } else {
            from.width().min(to.width())
        };
    let primary = match dir {
        Direction::Down => to.top - from.bottom,
        Direction::Up => from.top - to.bottom,
        Direction::Right => to.left - from.right,
        Direction::Left => from.left - to.right,
    };
    if primary < -tolerance {
        return None;
    }
    let ahead = match dir {
        Direction::Down => to.center_y() > from.center_y(),
        Direction::Up => to.center_y() < from.center_y(),
        Direction::Right => to.center_x() > from.center_x(),
        Direction::Left => to.center_x() < from.center_x(),
    };
    if !ahead {
        return None;
    }
    let gap = primary.max(0.0);
    let overlap = if vertical {
        from.right.min(to.right) - from.left.max(to.left)
    } else {
        from.bottom.min(to.bottom) - from.top.max(to.top)
    };
    let orthogonal = if overlap > 0.0 { 0.0 } else { -overlap };
    let centre_offset = if vertical {
        (to.center_x() - from.center_x()).abs()
    } else {
        (to.center_y() - from.center_y()).abs()
    };
    let weight = if vertical {
        ORTHOGONAL_WEIGHT_VERTICAL
    } else {
        ORTHOGONAL_WEIGHT_SIDEWAYS
    };
    let euclid = (gap * gap + orthogonal * orthogonal).sqrt();
    let beam_penalty = if overlap > 0.0 {
        0.0
    } else {
        OUT_OF_BEAM_PENALTY * from.width().max(from.height())
    };
    Some(
        euclid + gap + orthogonal * weight + centre_offset * CENTRE_WEIGHT
            - overlap.max(0.0).sqrt()
            + beam_penalty,
    )
}

pub fn ranked<K: Clone>(from: Rect, candidates: &[(K, Rect)], dir: Direction) -> Vec<K> {
    let mut scored: Vec<(f32, &K)> = candidates
        .iter()
        .filter(|(_, rect)| !rect.is_empty())
        .filter_map(|(key, rect)| score(from, *rect, dir).map(|s| (s, key)))
        .collect();
    scored.sort_by(|a, b| a.0.total_cmp(&b.0));
    scored.into_iter().map(|(_, key)| key.clone()).collect()
}

pub fn next<K: Clone>(from: Rect, candidates: &[(K, Rect)], dir: Direction) -> Option<K> {
    candidates
        .iter()
        .filter(|(_, rect)| !rect.is_empty())
        .filter_map(|(key, rect)| score(from, *rect, dir).map(|s| (s, key)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, key)| key.clone())
}

pub fn enter<K: Clone>(from: Rect, inside: &[(K, Rect)], dir: Direction) -> Option<K> {
    inside
        .iter()
        .filter(|(_, rect)| !rect.is_empty())
        .map(|(key, to)| {
            let edge = match dir {
                Direction::Down => to.top,
                Direction::Up => -to.bottom,
                Direction::Right => to.left,
                Direction::Left => -to.right,
            };
            let offset = if dir.vertical() {
                (to.center_x() - from.center_x()).abs()
            } else {
                (to.center_y() - from.center_y()).abs()
            };
            (edge, offset, key)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|(_, _, key)| key.clone())
}
