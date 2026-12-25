use crate::color::Color;
use crate::noise;
use crate::shape::closed_curve;
use glam::{Vec2, vec2};

const WARP_FREQUENCY: f32 = 1.3;
const WARP_REACH: f32 = 0.09;
const EDGE_FREQUENCY: f32 = 5.0;
const EDGE_OCTAVES: u32 = 5;
const EDGE_SHARE: f32 = 2.6;
const CRUMB_FREQUENCY: f32 = 30.0;
const CRUMB_SHARE: f32 = 2.4;
const FOCUS_FREQUENCY: f32 = 1.4;
const FOCUS_SHARE: f32 = 0.7;
const HALO_WOBBLE: f32 = 38.0;
const HALO_RAGGED: f32 = 0.35;
const HALO_SOFT: f32 = 0.45;
const MARK_SHIFT: f32 = 0.025;
const MERGE_RADIUS: f32 = 0.05;

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Both,
    Left,
    Right,
}

#[derive(Clone)]
pub enum Mark {
    Spot { center: Vec2, radius: Vec2, axis: Vec2 },
    Blob { polygon: Vec<Vec2>, low: Vec2, high: Vec2 },
    Stroke { path: Vec<(Vec2, f32)> },
}

pub fn spot(x: f32, y: f32, radius_x: f32, radius_y: f32, degrees: f32) -> Mark {
    Mark::Spot {
        center: vec2(x, y),
        radius: vec2(radius_x, radius_y),
        axis: Vec2::from_angle(-degrees.to_radians()),
    }
}

pub fn blob(points: &[(f32, f32)]) -> Mark {
    let corners: Vec<Vec2> = points.iter().map(|&(x, y)| vec2(x, y)).collect();
    let polygon = closed_curve(&corners);
    let low = polygon.iter().copied().fold(Vec2::MAX, Vec2::min);
    let high = polygon.iter().copied().fold(Vec2::MIN, Vec2::max);
    Mark::Blob { polygon, low, high }
}

pub fn stroke(path: &[(f32, f32, f32)]) -> Mark {
    Mark::Stroke { path: path.iter().map(|&(x, y, radius)| (vec2(x, y), radius)).collect() }
}

impl Mark {
    pub fn distance(&self, point: Vec2) -> f32 {
        match self {
            Mark::Spot { center, radius, axis } => {
                let local = axis.rotate(point - *center);
                let scaled = (local / *radius).length();
                let slope = (local / (*radius * *radius)).length();
                if slope < f32::EPSILON { -radius.min_element() } else { scaled * (scaled - 1.0) / slope }
            }
            Mark::Blob { polygon, low, high } => {
                let outside = (*low - point).max(point - *high).max_element();
                if outside > 0.5 { outside } else { polygon_distance(polygon, point) }
            }
            Mark::Stroke { path } => path
                .windows(2)
                .map(|pair| {
                    let (from, to) = (pair[0], pair[1]);
                    let along = project(point, from.0, to.0);
                    let radius = from.1 + (to.1 - from.1) * along;
                    point.distance(from.0.lerp(to.0, along)) - radius
                })
                .fold(f32::MAX, f32::min),
        }
    }
}

pub fn project(point: Vec2, from: Vec2, to: Vec2) -> f32 {
    let edge = to - from;
    ((point - from).dot(edge) / edge.length_squared()).clamp(0.0, 1.0)
}

fn polygon_distance(polygon: &[Vec2], point: Vec2) -> f32 {
    let mut nearest = f32::MAX;
    let mut is_inside = false;
    let mut from = polygon[polygon.len() - 1];
    for &to in polygon {
        let along = project(point, from, to);
        nearest = nearest.min(point.distance_squared(from.lerp(to, along)));
        if (from.y > point.y) != (to.y > point.y)
            && point.x < (to.x - from.x) * (point.y - from.y) / (to.y - from.y) + from.x
        {
            is_inside = !is_inside;
        }
        from = to;
    }
    if is_inside { -nearest.sqrt() } else { nearest.sqrt() }
}

fn smooth_union(left: f32, right: f32) -> f32 {
    let overlap = (MERGE_RADIUS - (left - right).abs()).max(0.0) / MERGE_RADIUS;
    left.min(right) - overlap * overlap * MERGE_RADIUS * 0.25
}

pub struct Halo {
    pub color: Color,
    pub width: f32,
}

pub struct Layer {
    color: Color,
    marks: Vec<Mark>,
    side: Side,
    ragged: f32,
    soft: f32,
    halo: Option<Halo>,
    opacity: f32,
}

pub fn layer(hex: u32, marks: Vec<Mark>) -> Layer {
    Layer { color: Color::hex(hex), marks, side: Side::Both, ragged: 0.011, soft: 0.022, halo: None, opacity: 1.0 }
}

impl Layer {
    pub fn on(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn ragged(mut self, amount: f32) -> Self {
        self.ragged = amount;
        self
    }

    pub fn soft(mut self, width: f32) -> Self {
        self.soft = width;
        self
    }

    pub fn halo(mut self, hex: u32, width: f32) -> Self {
        self.halo = Some(Halo { color: Color::hex(hex), width });
        self
    }

    pub fn opacity(mut self, amount: f32) -> Self {
        self.opacity = amount;
        self
    }

    pub fn paint(&self, under: Color, point: Vec2, seed: u32) -> Color {
        let is_wrong_side = match self.side {
            Side::Both => false,
            Side::Left => point.x > 0.0,
            Side::Right => point.x < 0.0,
        };
        if is_wrong_side {
            return under;
        }
        let distance = self.distance(point, seed);
        let mut color = under;
        if let Some(halo) = &self.halo {
            let ragged = noise::value(point * HALO_WOBBLE, seed ^ 0x23) * HALO_RAGGED;
            let reach = distance + (ragged - 1.0) * halo.width;
            color = color.mix(halo.color, coverage(reach, halo.width * HALO_SOFT));
        }
        let focus = 1.0 + FOCUS_SHARE * noise::value(point * FOCUS_FREQUENCY, seed ^ 0x24);
        color.mix(self.color, coverage(distance, self.soft * focus) * self.opacity)
    }

    fn distance(&self, point: Vec2, seed: u32) -> f32 {
        let folded = if self.side == Side::Both { vec2(point.x.abs(), point.y) } else { point };
        let flank = if point.x < 0.0 { 1 } else { 0 };
        let folded = folded + noise::drift(point * WARP_FREQUENCY, 2, seed ^ 0x25) * WARP_REACH;
        let mut nearest = f32::MAX;
        for (index, mark) in self.marks.iter().enumerate() {
            let shift = noise::random_offset(index as i32 * 2 + flank, seed) * MARK_SHIFT;
            nearest = smooth_union(nearest, mark.distance(folded + shift));
        }
        let edge = noise::fractal(point * EDGE_FREQUENCY, EDGE_OCTAVES, seed ^ 0x11) * EDGE_SHARE;
        let patchy = noise::value(point * FOCUS_FREQUENCY, seed ^ 0x26).max(0.0);
        let crumbs = noise::fractal(point * CRUMB_FREQUENCY, 2, seed ^ 0x22) * CRUMB_SHARE * patchy;
        nearest + (edge + crumbs) * self.ragged
    }
}

pub fn coverage(distance: f32, soft: f32) -> f32 {
    let t = (0.5 - distance / (2.0 * soft)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_be_negative_only_inside_when_measuring_any_mark() {
        let marks = [
            spot(1.0, 0.0, 0.5, 0.3, 20.0),
            blob(&[(0.5, -0.5), (1.5, -0.5), (1.5, 0.5), (0.5, 0.5)]),
            stroke(&[(0.5, 0.0, 0.2), (1.5, 0.0, 0.2)]),
        ];
        for mark in marks {
            assert!(mark.distance(vec2(1.0, 0.0)) < 0.0);
            assert!(mark.distance(vec2(3.0, 0.0)) > 0.0);
        }
    }
}
