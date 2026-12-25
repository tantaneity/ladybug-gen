use crate::color::Color;
use glam::{Mat3, Vec2, Vec3};

const FIELD_REACH: f32 = 3.0;

#[derive(Clone, Copy)]
pub struct Tone {
    pub matrix: [[f32; 3]; 3],
    pub field: [[f32; 3]; 5],
}

impl Tone {
    pub const NEUTRAL: Tone = Tone { matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], field: [[0.0; 3]; 5] };

    pub fn grade(&self, color: Color, point: Vec2) -> Color {
        let Vec2 { x, y } = (point / FIELD_REACH).clamp(Vec2::NEG_ONE, Vec2::ONE);
        let exposure: Vec3 = [x, y, x * x, x * y, y * y]
            .into_iter()
            .zip(self.field)
            .map(|(basis, weights)| Vec3::from(weights) * basis)
            .sum();
        let mixed = Mat3::from_cols_array_2d(&self.matrix).transpose() * color.0;
        Color((mixed * exposure.exp()).max(Vec3::ZERO))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    #[test]
    fn should_keep_the_color_when_tone_is_neutral() {
        let color = Color::hex(0xd94f1a);
        assert!(Tone::NEUTRAL.grade(color, vec2(1.2, -0.7)).0.distance(color.0) < 1e-6);
    }
}
