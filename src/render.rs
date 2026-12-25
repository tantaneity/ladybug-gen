use crate::anatomy::{Beetle, Surface};
use crate::color::Color;
use crate::noise;
use crate::pattern::coverage;
use glam::{Vec2, Vec3, ivec2, vec2, vec3};
use rayon::prelude::*;

const REFERENCE_FRAME: f32 = 1080.0;
const CLARITY_FLOOR: f32 = 0.12;
const PIXELS_PER_UNIT: f32 = 100.0;
const SUBSAMPLES: usize = 3;
const KEY_LIGHT: Vec3 = Vec3::new(-0.18, -0.3, 0.936);
const GLINT_LIGHT: Vec3 = Vec3::new(-0.22, -0.34, 0.914);
const GLINT_SHARPNESS: f32 = 70.0;
const FILL: f32 = 0.5;
const KEY: f32 = 0.62;
const SHEEN: f32 = 0.0006;
const FRESNEL: f32 = 0.01;
const BODY_WARP: [(f32, f32); 2] = [(0.4, 0.085), (2.1, 0.014)];
const BREAK_FREQUENCY: Vec2 = Vec2::new(13.0, 8.0);
const BREAK_DEPTH: f32 = 1.5;
const BREAK_BLUR: f32 = 0.7;
const BREAK_SHARE: f32 = 0.6;
const CLARITY_RADIUS: f32 = 1.1;
const CLARITY: f32 = 0.7;
const FILM_GRAIN: f32 = 0.05;
const GLARE_CORE: f32 = 2.0;
const FILM_FREQUENCY: Vec2 = Vec2::new(7.0, 3.0);
const FILM_SHARE: f32 = 0.5;
const GLARE_SHEEN: f32 = 0.12;
const SPARKLE_BLUR: f32 = 0.3;
const SPARKLE_REACH: f32 = 8.0;
const CRISPNESS: f32 = 2.2;
const RIPPLE_FREQUENCY: f32 = 9.0;
const OCCLUSION_RADII: [f32; 2] = [0.05, 0.16];
const OCCLUSION_STRENGTH: f32 = 2.6;

pub struct Image {
    pub size: usize,
    pub pixels: Vec<Color>,
}

pub struct Shot<'a> {
    pub beetle: &'a Beetle,
    pub size: usize,
    pub rise: f32,
    pub seed: u32,
}

impl Shot<'_> {
    pub fn render(&self) -> Image {
        let span = self.size * SUBSAMPLES;
        let surfaces: Vec<Option<Surface>> = (0..span * span)
            .into_par_iter()
            .map(|index| self.trace(self.body_point(index % span, index / span)))
            .collect();
        let occlusion = Occlusion::from_surfaces(&surfaces, self.size, self.pixels_per_unit());
        let pixels = (0..self.size * self.size)
            .into_par_iter()
            .map(|index| {
                let (column, row) = (index % self.size, index / self.size);
                let mut total = Color::BLACK;
                for sub in 0..SUBSAMPLES * SUBSAMPLES {
                    let x = column * SUBSAMPLES + sub % SUBSAMPLES;
                    let y = row * SUBSAMPLES + sub / SUBSAMPLES;
                    if let Some(surface) = &surfaces[y * span + x] {
                        let light = occlusion.light(index, surface.height);
                        total = total + self.shade(surface, self.body_point(x, y), light);
                    }
                }
                total * (1.0 / (SUBSAMPLES * SUBSAMPLES) as f32)
            })
            .collect();
        self.develop(pixels)
    }

    fn develop(&self, pixels: Vec<Color>) -> Image {
        let glow: Vec<f32> = pixels.iter().map(|pixel| pixel.luminance().sqrt()).collect();
        let blurred = blur(&glow, self.size, CLARITY_RADIUS * self.size as f32 / REFERENCE_FRAME);
        let pixels = pixels
            .into_iter()
            .enumerate()
            .map(|(index, pixel)| {
                let cell = ivec2((index % self.size) as i32, (index / self.size) as i32);
                let grain = (noise::random(cell, self.seed ^ 0x6) - 0.5) * FILM_GRAIN;
                let detail = CLARITY * (glow[index] - blurred[index]) / glow[index].max(CLARITY_FLOOR);
                pixel * (1.0 + detail * 2.0 + grain).max(0.0)
            })
            .collect();
        Image { size: self.size, pixels }
    }

    fn pixels_per_unit(&self) -> f32 {
        PIXELS_PER_UNIT * self.size as f32 / REFERENCE_FRAME
    }

    fn body_point(&self, x: usize, y: usize) -> Vec2 {
        let scale = REFERENCE_FRAME / (self.size * SUBSAMPLES) as f32;
        let frame = (vec2(x as f32, y as f32) + 0.5) * scale;
        let offset = frame - self.beetle.place + vec2(0.0, self.rise);
        let point = Vec2::from_angle(-self.beetle.tilt.to_radians()).rotate(offset) / PIXELS_PER_UNIT;
        BODY_WARP.iter().fold(point, |warped, &(frequency, reach)| {
            warped + noise::drift(point * frequency, 2, self.seed ^ 0x3) * reach
        })
    }

    fn trace(&self, point: Vec2) -> Option<Surface> {
        let part_count = self.beetle.parts.len();
        self.beetle.parts.iter().rev().enumerate().find_map(|(order, part)| {
            part.sample(point, self.seed.wrapping_mul(97).wrapping_add((part_count - order) as u32))
        })
    }

    fn shade(&self, surface: &Surface, point: Vec2, light: f32) -> Color {
        let normal = surface.bumpy_normal;
        let diffuse = FILL + KEY * normal.dot(KEY_LIGHT).max(0.0);
        let mut color = surface.albedo * (diffuse * light);

        let halfway = (GLINT_LIGHT + Vec3::Z).normalize();
        let glint = normal.dot(halfway).max(0.0).powf(GLINT_SHARPNESS) * surface.glint;
        let grazing = (1.0 - surface.smooth_normal.z).powi(3) * FRESNEL + SHEEN;
        color = color + Color(vec3(0.9, 0.95, 1.0)) * ((grazing * surface.gloss + glint) * light);

        let lean = (surface.bumpy_normal - surface.smooth_normal).truncate();
        let ripple = vec2(
            noise::fractal(point * RIPPLE_FREQUENCY, 3, self.seed),
            noise::fractal(point * RIPPLE_FREQUENCY, 3, self.seed ^ 0x1),
        );
        let film = 1.0 + FILM_SHARE * noise::fractal(point * FILM_FREQUENCY, 5, self.seed ^ 0x2);
        let breakup = noise::fractal(point * BREAK_FREQUENCY, 3, self.seed ^ 0x4);
        for glare in &self.beetle.glares {
            let distance = glare.mark.distance(point + lean * glare.scatter + ripple * glare.ripple());
            let amount = glitter(shatter(coverage(distance, glare.soft), breakup), surface.sparkle, glare.strength) * film * glare.strength * surface.gloss;
            color = color + glare.color * (amount * light);
        }
        self.beetle.tone.grade(color, point)
    }
}

fn shatter(profile: f32, breakup: f32) -> f32 {
    let torn = ((profile * 2.0 - 1.0 + breakup * BREAK_DEPTH) / BREAK_BLUR + 0.5).clamp(0.0, 1.0);
    profile + (torn * profile.sqrt() - profile) * BREAK_SHARE
}

fn glitter(profile: f32, sparkle: Option<f32>, strength: f32) -> f32 {
    let Some(sparkle) = sparkle else { return profile };
    let lit = ((profile * GLARE_CORE + sparkle - 1.0) / SPARKLE_BLUR).clamp(0.0, 1.0) * (profile * SPARKLE_REACH).min(1.0);
    let crisp = profile * GLARE_SHEEN + lit * (1.0 - GLARE_SHEEN);
    profile + (crisp - profile) * (strength * CRISPNESS).min(1.0)
}

struct Occlusion {
    blurred: [Vec<f32>; 2],
}

impl Occlusion {
    fn from_surfaces(surfaces: &[Option<Surface>], size: usize, pixels_per_unit: f32) -> Self {
        let span = size * SUBSAMPLES;
        let heights: Vec<f32> = (0..size * size)
            .into_par_iter()
            .map(|index| {
                let middle = SUBSAMPLES / 2;
                let x = (index % size) * SUBSAMPLES + middle;
                let y = (index / size) * SUBSAMPLES + middle;
                surfaces[y * span + x].as_ref().map_or(0.0, |surface| surface.height)
            })
            .collect();
        let blurred = OCCLUSION_RADII.map(|radius| blur(&heights, size, (radius * pixels_per_unit).max(1.0)));
        Self { blurred }
    }

    fn light(&self, index: usize, height: f32) -> f32 {
        self.blurred
            .iter()
            .map(|blurred| 1.0 / (1.0 + OCCLUSION_STRENGTH * (blurred[index] - height).max(0.0)))
            .product()
    }
}

fn blur(heights: &[f32], size: usize, sigma: f32) -> Vec<f32> {
    let reach = (sigma * 2.5).ceil() as i32;
    let weights: Vec<f32> = (-reach..=reach).map(|step| (-(step * step) as f32 / (2.0 * sigma * sigma)).exp()).collect();
    let total: f32 = weights.iter().sum();
    let pass = |source: &[f32], stride_x: usize, stride_y: usize| -> Vec<f32> {
        (0..size * size)
            .into_par_iter()
            .map(|index| {
                let along = if stride_x == 1 { index % size } else { index / size } as i32;
                let start = index - along as usize * stride_x.max(stride_y);
                let sum: f32 = weights
                    .iter()
                    .zip(-reach..=reach)
                    .map(|(weight, step)| {
                        let position = (along + step).clamp(0, size as i32 - 1) as usize;
                        source[start + position * stride_x.max(stride_y)] * weight
                    })
                    .sum();
                sum / total
            })
            .collect()
    };
    let horizontal = pass(heights, 1, 0);
    pass(&horizontal, 0, size)
}
