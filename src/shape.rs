use glam::{Vec2, vec2};
use std::f32::consts::TAU;

const CURVE_STEPS: usize = 16;
const ANGLE_STEPS: usize = 2048;

fn catmull_rom(before: Vec2, from: Vec2, to: Vec2, after: Vec2, t: f32) -> Vec2 {
    let linear = (to - before) * t;
    let square = (2.0 * before - 5.0 * from + 4.0 * to - after) * t * t;
    let cube = (3.0 * from - before - 3.0 * to + after) * t * t * t;
    0.5 * (2.0 * from + linear + square + cube)
}

pub fn closed_curve(points: &[Vec2]) -> Vec<Vec2> {
    let count = points.len();
    (0..count * CURVE_STEPS)
        .map(|step| {
            let index = step / CURVE_STEPS;
            let t = (step % CURVE_STEPS) as f32 / CURVE_STEPS as f32;
            let at = |offset: usize| points[(index + offset) % count];
            catmull_rom(at(count - 1), at(0), at(1), at(2), t)
        })
        .collect()
}

pub struct Outline {
    center: Vec2,
    radii: Vec<f32>,
    pub reach: f32,
    half_size: Vec2,
}

impl Outline {
    pub fn mirrored(half: &[(f32, f32)]) -> Self {
        let right: Vec<Vec2> = half.iter().map(|&(x, y)| vec2(x, y)).collect();
        let left = right[1..right.len() - 1].iter().rev().map(|p| vec2(-p.x, p.y));
        let points: Vec<Vec2> = right.iter().copied().chain(left).collect();
        let center = vec2(0.0, (right[0].y + right[right.len() - 1].y) * 0.5);
        Self::from_polygon(center, &closed_curve(&points))
    }

    pub fn ellipse(center: Vec2, radius: Vec2, degrees: f32) -> Self {
        let axis = Vec2::from_angle(degrees.to_radians());
        let polygon: Vec<Vec2> = (0..ANGLE_STEPS)
            .map(|step| {
                let around = Vec2::from_angle(step as f32 / ANGLE_STEPS as f32 * TAU);
                center + axis.rotate(around * radius)
            })
            .collect();
        Self::from_polygon(center, &polygon)
    }

    fn from_polygon(center: Vec2, polygon: &[Vec2]) -> Self {
        let radii: Vec<f32> = (0..ANGLE_STEPS)
            .map(|step| {
                let ray = Vec2::from_angle(step as f32 / ANGLE_STEPS as f32 * TAU);
                ray_reach(center, ray, polygon)
            })
            .collect();
        let reach = radii.iter().copied().fold(0.0, f32::max);
        let extent = |from: usize| (radii[from] + radii[from + ANGLE_STEPS / 2]) * 0.5;
        let half_size = vec2(extent(0), extent(ANGLE_STEPS / 4));
        Self { center, radii, reach, half_size }
    }

    pub fn level(&self, point: Vec2) -> f32 {
        let arm = point - self.center;
        let turn = arm.y.atan2(arm.x).rem_euclid(TAU) / TAU * ANGLE_STEPS as f32;
        let index = turn as usize % ANGLE_STEPS;
        let next = (index + 1) % ANGLE_STEPS;
        let radius = self.radii[index] + (self.radii[next] - self.radii[index]) * turn.fract();
        arm.length() / radius
    }

    pub fn dome_level(&self, point: Vec2) -> f32 {
        let level = self.level(point);
        let round = ((point - self.center) / self.half_size).length();
        let blend = level.min(1.0);
        round + (level - round) * blend * blend * (3.0 - 2.0 * blend)
    }

    pub fn is_near(&self, point: Vec2) -> bool {
        point.distance_squared(self.center) < self.reach * self.reach
    }
}

fn ray_reach(center: Vec2, ray: Vec2, polygon: &[Vec2]) -> f32 {
    let mut reach = f32::EPSILON;
    for (index, &from) in polygon.iter().enumerate() {
        let edge = polygon[(index + 1) % polygon.len()] - from;
        let slope = ray.perp_dot(edge);
        if slope.abs() < f32::EPSILON {
            continue;
        }
        let offset = from - center;
        let distance = offset.perp_dot(edge) / slope;
        let along = offset.perp_dot(ray) / slope;
        if (0.0..=1.0).contains(&along) {
            reach = reach.max(distance);
        }
    }
    reach
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: [(f32, f32); 5] = [(0.0, -2.0), (1.0, -1.5), (1.5, 0.0), (1.0, 1.4), (0.0, 1.9)];

    #[test]
    fn should_mirror_level_when_point_crosses_the_suture() {
        let outline = Outline::mirrored(&HALF);
        for point in [vec2(0.4, -1.0), vec2(1.1, 0.3), vec2(0.7, 1.2)] {
            let opposite = vec2(-point.x, point.y);
            assert!((outline.level(point) - outline.level(opposite)).abs() < 1e-3);
        }
    }

    #[test]
    fn should_reach_one_on_the_edge_when_point_is_a_profile_corner() {
        let outline = Outline::mirrored(&HALF);
        for (x, y) in HALF {
            assert!((outline.level(vec2(x, y)) - 1.0).abs() < 0.01);
        }
    }
}
