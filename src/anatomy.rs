use crate::color::Color;
use crate::noise;
use crate::pattern::{Layer, Mark, coverage, project};
use crate::shape::Outline;
use crate::tone::Tone;
use glam::{Vec2, Vec3, vec2, vec3};

const NORMAL_STEP: f32 = 0.003;
const EDGE_POWER: f32 = 9.0;
const PIT_RADIUS: f32 = 0.42;
const WAVE_FREQUENCY: f32 = 2.2;
const GRAIN_STRETCH: Vec2 = Vec2::new(9.0, 2.0);
const LIP_WIDTH: f32 = 0.055;
const LIP_GROOVE: f32 = 0.012;
const LIP_SHADE: f32 = 0.5;
const LIP_LIGHT: f32 = 0.45;
const SPARKLE_RADIUS: f32 = 0.62;
const STREAK_FREQUENCY: Vec2 = Vec2::new(16.0, 5.0);
const STREAK_LEVEL: f32 = 0.05;
const STREAK_CONTRAST: f32 = 1.8;
const SUTURE_DULLNESS: f32 = 0.85;
const LIP_PATCH_FREQUENCY: f32 = 0.9;
const EDGE_FALLOFF: f32 = 0.42;
const EDGE_FALLOFF_POWER: f32 = 10.0;
const DENSITY_FREQUENCY: f32 = 1.3;
const DENSITY_SHARE: f32 = 0.42;
const SPECKLE_FREQUENCY: f32 = 26.0;
const SPECKLE_SHARE: f32 = 0.6;
const LEATHER_FREQUENCY: f32 = 17.0;
const LEATHER_DEPTH: f32 = 0.0065;
const SUTURE_PATCH_FREQUENCY: f32 = 2.4;
const SUTURE_GLEAM: f32 = 0.22;
const SEGMENT_WAIST: f32 = 0.62;
const SEGMENT_BULGE: f32 = 0.5;
const SEGMENT_BEND: f32 = 0.09;
const TOE_COUNT: f32 = 3.0;
const TOE_WAIST: f32 = 0.86;
const TOE_FLARE: f32 = 0.2;
const BRISTLE_FREQUENCY: f32 = 30.0;
const BRISTLE_LENGTH: f32 = 0.2;
const LIMB_LUMP: f32 = 0.1;
const LIMB_LUMP_FREQUENCY: f32 = 3.0;
const LIMB_ROUGHNESS: f32 = 0.06;
const LIMB_GLINT: f32 = 0.05;
const LIMB_SHADE: f32 = 0.8;
const LIMB_BASE: f32 = 0.78;
const LIMB_DENSITY: f32 = 0.35;
const FIBRE_ACROSS: f32 = 1.7;
const FIBRE_ALONG: f32 = 0.4;
const FIBRE_THRESHOLD: f32 = 0.24;
const FIBRE_BLUR: f32 = 0.14;
const FIBRE_GLOSS: f32 = 0.55;
const GLEAM_DENSITY: f32 = 0.88;
const LIMB_RICHNESS: f32 = 1.12;
const GLEAM_LIGHT: f32 = 1.7;
const JOINT_SHADE: f32 = 0.6;

pub struct Surface {
    pub height: f32,
    pub smooth_normal: Vec3,
    pub bumpy_normal: Vec3,
    pub albedo: Color,
    pub gloss: f32,
    pub glint: f32,
    pub sparkle: Option<f32>,
}

pub struct Pits {
    pub size: f32,
    pub depth: f32,
    pub jitter: f32,
    pub dot: f32,
    pub tint: Option<(Color, f32)>,
}

pub struct Suture {
    pub color: Color,
    pub width: f32,
    pub crease: f32,
}

pub struct Rim {
    pub color: Color,
    pub width: f32,
}

pub struct Shell {
    outline: Outline,
    base: f32,
    height: f32,
    curve: f32,
    color: Color,
    edge: Color,
    layers: Vec<Layer>,
    pits: Option<Pits>,
    suture: Option<Suture>,
    rim: Option<Rim>,
    grain: f32,
    wave: f32,
    gloss: f32,
    glint: f32,
    roll: f32,
    shift: Vec2,
    axis: Vec2,
}

pub fn shell(half: &[(f32, f32)], base: f32, height: f32, hex: u32) -> Shell {
    Shell::new(Outline::mirrored(half), base, height, hex)
}

pub fn dome(x: f32, y: f32, radius_x: f32, radius_y: f32, degrees: f32, hex: u32) -> Shell {
    let outline = Outline::ellipse(vec2(x, y), vec2(radius_x, radius_y), degrees);
    Shell::new(outline, 0.5, radius_x.min(radius_y), hex)
}

impl Shell {
    fn new(outline: Outline, base: f32, height: f32, hex: u32) -> Self {
        let color = Color::hex(hex);
        Shell {
            outline,
            base,
            height,
            curve: 2.2,
            color,
            edge: color,
            layers: Vec::new(),
            pits: None,
            suture: None,
            rim: None,
            grain: 0.08,
            wave: 0.004,
            gloss: 1.0,
            glint: 0.004,
            roll: 0.0,
            shift: Vec2::ZERO,
            axis: Vec2::X,
        }
    }

    pub fn edge(mut self, hex: u32) -> Self {
        self.edge = Color::hex(hex);
        self
    }

    pub fn layers(mut self, layers: Vec<Layer>) -> Self {
        self.layers = layers;
        self
    }

    pub fn pits(mut self, size: f32, depth: f32) -> Self {
        self.pits = Some(Pits { size, depth, jitter: 0.9, dot: 0.0, tint: None });
        self
    }

    pub fn pit_rows(mut self, size: f32, depth: f32, hex: u32, strength: f32) -> Self {
        self.pits = Some(Pits { size, depth, jitter: 0.45, dot: 0.24, tint: Some((Color::hex(hex), strength)) });
        self
    }

    pub fn pit_dots(mut self, size: f32, depth: f32, hex: u32, strength: f32) -> Self {
        self.pits = Some(Pits { size, depth, jitter: 0.95, dot: 0.13, tint: Some((Color::hex(hex), strength)) });
        self
    }

    pub fn suture(mut self, hex: u32, width: f32, crease: f32) -> Self {
        self.suture = Some(Suture { color: Color::hex(hex), width, crease });
        self
    }

    pub fn rim(mut self, hex: u32, width: f32) -> Self {
        self.rim = Some(Rim { color: Color::hex(hex), width });
        self
    }

    pub fn grain(mut self, amount: f32) -> Self {
        self.grain = amount;
        self
    }

    pub fn wave(mut self, amount: f32) -> Self {
        self.wave = amount;
        self
    }

    pub fn glint(mut self, amount: f32) -> Self {
        self.glint = amount;
        self
    }

    pub fn gloss(mut self, amount: f32) -> Self {
        self.gloss = amount;
        self
    }

    pub fn roll(mut self, amount: f32) -> Self {
        self.roll = amount;
        self
    }

    pub fn shift(mut self, x: f32, y: f32) -> Self {
        self.shift = vec2(x, y);
        self
    }

    pub fn turn(mut self, degrees: f32) -> Self {
        self.axis = Vec2::from_angle(-degrees.to_radians());
        self
    }

    pub fn sample(&self, body_point: Vec2, seed: u32) -> Option<Surface> {
        let point = self.axis.rotate(body_point - self.shift);
        if !self.outline.is_near(point) {
            return None;
        }
        let level = self.outline.level(point);
        if level >= 1.0 {
            return None;
        }
        let smooth_normal = self.normal(point, |p| self.smooth_height(p));
        let bumpy_normal = self.normal(point, |p| self.smooth_height(p) + self.relief(p, seed));
        Some(Surface {
            height: self.base + self.smooth_height(point),
            smooth_normal,
            bumpy_normal,
            albedo: self.paint(point, level, seed),
            gloss: self.gloss * self.suture_gloss(point),
            glint: self.glint,
            sparkle: self.sparkle(point, seed),
        })
    }

    fn normal(&self, point: Vec2, height: impl Fn(Vec2) -> f32) -> Vec3 {
        let center = height(point);
        let slope_x = (height(point + vec2(NORMAL_STEP, 0.0)) - center) / NORMAL_STEP;
        let slope_y = (height(point + vec2(0.0, NORMAL_STEP)) - center) / NORMAL_STEP;
        let local = vec3(-slope_x, -slope_y, 1.0).normalize();
        let turned = vec2(self.axis.x, -self.axis.y).rotate(local.truncate());
        turned.extend(local.z)
    }

    fn skin(&self, point: Vec2) -> Vec2 {
        if self.roll == 0.0 {
            return point;
        }
        let across = (point.x / self.outline.reach).clamp(-1.0, 1.0);
        let along = (point.y / self.outline.reach).clamp(-1.0, 1.0);
        vec2(point.x - self.roll * (1.0 - across * across) * (1.0 - along * along), point.y)
    }

    fn smooth_height(&self, point: Vec2) -> f32 {
        let level = self.outline.dome_level(point).clamp(0.0, 1.0);
        let mut height = self.height * (1.0 - level.powf(self.curve)).max(0.0).sqrt();
        if let Some(suture) = &self.suture {
            let across = self.skin(point).x.abs();
            height -= suture.crease * (-across / (suture.width * 4.0)).exp();
        }
        height
    }

    fn relief(&self, point: Vec2, seed: u32) -> f32 {
        let leather = noise::fractal(point * LEATHER_FREQUENCY, 3, seed ^ 0x78) * LEATHER_DEPTH;
        let wave = noise::fractal(point * WAVE_FREQUENCY, 5, seed ^ 0x77) * self.wave + leather;
        let Some(pits) = &self.pits else { return wave };
        let distance = noise::nearest_pit(self.skin(point) / pits.size, pits.jitter, seed ^ 0x99);
        wave - pits.depth * coverage(distance - PIT_RADIUS, PIT_RADIUS)
    }

    fn suture_gloss(&self, point: Vec2) -> f32 {
        self.suture.as_ref().map_or(1.0, |suture| {
            1.0 - SUTURE_DULLNESS * coverage(self.skin(point).x.abs() - suture.width * 2.0, suture.width)
        })
    }

    fn sparkle(&self, point: Vec2, seed: u32) -> Option<f32> {
        let pits = self.pits.as_ref()?;
        let distance = noise::nearest_pit(self.skin(point) / pits.size, pits.jitter, seed ^ 0x99);
        if pits.tint.is_none() {
            return Some((1.0 - distance / SPARKLE_RADIUS).max(0.0));
        }
        let streak = STREAK_LEVEL + STREAK_CONTRAST * noise::fractal(point * STREAK_FREQUENCY, 4, seed ^ 0x88);
        Some(streak * (1.0 - coverage(distance - pits.dot, 0.12)))
    }

    fn paint(&self, point: Vec2, level: f32, seed: u32) -> Color {
        let skin = self.skin(point);
        let mut color = self.color.mix(self.edge, level.powf(EDGE_POWER));
        for (index, layer) in self.layers.iter().enumerate() {
            color = layer.paint(color, skin, seed.wrapping_add(index as u32 * 31));
        }
        if let Some(pits) = &self.pits
            && let Some((tint, strength)) = pits.tint
        {
            let distance = noise::nearest_pit(skin / pits.size, pits.jitter, seed ^ 0x99);
            color = color.mix(color.tint(tint), coverage(distance - pits.dot, 0.12) * strength);
        }
        if let Some(rim) = &self.rim {
            color = color.mix(rim.color, coverage(1.0 - rim.width - level, 0.02));
        }
        if let Some(suture) = &self.suture {
            let patch = noise::value(vec2(skin.y * SUTURE_PATCH_FREQUENCY, 0.5), seed ^ 0x34);
            color = color.mix(suture.color, coverage(skin.x.abs() - suture.width * (0.75 + 0.45 * patch), suture.width * 0.8));
            let gleam = coverage((skin.x - suture.width * 1.7).abs() - suture.width * 0.2, suture.width * 0.5);
            color = color.mix(Color::WHITE, gleam * patch.max(0.0) * SUTURE_GLEAM);
            let from_edge = (1.0 - level) * self.outline.reach;
            let groove = coverage((from_edge - LIP_WIDTH).abs() - LIP_GROOVE, LIP_GROOVE);
            let bead = coverage(from_edge - LIP_WIDTH * 0.6, LIP_WIDTH * 0.3);
            let wear = noise::fractal(point * LIP_PATCH_FREQUENCY, 3, seed ^ 0x35);
            let groove = groove * (0.45 + 1.3 * wear).clamp(0.0, 1.0);
            let bead = bead * (0.3 - 1.6 * wear).clamp(0.0, 1.0);
            color = color * (1.0 - LIP_SHADE * groove + LIP_LIGHT * bead);
        }
        let mottle = noise::fractal(point * 3.0, 4, seed ^ 0x33) + noise::fractal(point * GRAIN_STRETCH, 3, seed ^ 0x44);
        let speckle = noise::fractal(point * SPECKLE_FREQUENCY, 2, seed ^ 0x55) * SPECKLE_SHARE;
        let density = 1.0 + DENSITY_SHARE * noise::fractal(point * DENSITY_FREQUENCY, 5, seed ^ 0x36);
        let falloff = 1.0 - EDGE_FALLOFF * level.powf(EDGE_FALLOFF_POWER);
        color.dense(density) * ((1.0 + mottle * self.grain + speckle * (self.grain + 0.12)) * falloff)
    }
}

pub struct Limb {
    path: Vec<(Vec2, f32)>,
    color: Color,
    tip: Color,
    beads: f32,
    has_claws: bool,
    low: Vec2,
    high: Vec2,
}

const CLAW_LENGTH: f32 = 0.09;
const CLAW_RADIUS: f32 = 0.018;
const CLAW_SPREAD: f32 = 0.38;

pub fn limb(path: &[(f32, f32, f32)], hex: u32, tip_hex: u32) -> Limb {
    let path: Vec<(Vec2, f32)> = path.iter().map(|&(x, y, radius)| (vec2(x, y), radius)).collect();
    let margin = path.iter().map(|joint| joint.1).fold(0.0, f32::max) + CLAW_LENGTH;
    let low = path.iter().map(|joint| joint.0).fold(Vec2::MAX, Vec2::min) - margin;
    let high = path.iter().map(|joint| joint.0).fold(Vec2::MIN, Vec2::max) + margin;
    Limb { path, color: Color::hex(hex), tip: Color::hex(tip_hex), beads: 0.0, has_claws: false, low, high }
}

impl Limb {
    pub fn beads(mut self, count: f32) -> Self {
        self.beads = count;
        self
    }

    pub fn claws(mut self) -> Self {
        self.has_claws = true;
        self
    }

    pub fn sample(&self, point: Vec2, seed: u32) -> Option<Surface> {
        if point.cmplt(self.low).any() || point.cmpgt(self.high).any() {
            return None;
        }
        let last = self.path.len() - 2;
        let body = self.path.windows(2).enumerate().filter_map(|(index, pair)| {
            let lobes = if self.beads > 0.0 {
                self.beads
            } else if index == last && self.has_claws {
                TOE_COUNT
            } else {
                1.0
            };
            let hit = Hit::on_segment(point, pair[0], pair[1], lobes, seed)?;
            Some(Hit { along: (index as f32 + hit.along) / (last + 1) as f32, ..hit })
        });
        let hit = body.chain(self.claw_hits(point, seed)).max_by(|a, b| a.height.total_cmp(&b.height))?;
        Some(self.surface(point, hit, seed))
    }

    fn claw_hits(&self, point: Vec2, seed: u32) -> impl Iterator<Item = Hit> {
        let (tip, _) = self.path[self.path.len() - 1];
        let heading = (tip - self.path[self.path.len() - 2].0).normalize();
        let spreads: &[f32] = if self.has_claws { &[-CLAW_SPREAD, CLAW_SPREAD] } else { &[] };
        spreads.iter().filter_map(move |&spread| {
            let claw = tip + Vec2::from_angle(spread).rotate(heading) * CLAW_LENGTH;
            let hit = Hit::on_segment(point, (tip, CLAW_RADIUS * 1.8), (claw, CLAW_RADIUS), 1.0, seed)?;
            Some(Hit { along: 1.0, ..hit })
        })
    }

    fn surface(&self, point: Vec2, hit: Hit, seed: u32) -> Surface {
        let smooth_normal = hit.lean.extend((1.0 - hit.lean.length_squared()).max(0.0).sqrt());
        let rough = vec2(noise::value(point * 38.0, seed), noise::value(point * 38.0, seed ^ 0x5));
        let across = hit.across + 0.25 * noise::value(point * LIMB_LUMP_FREQUENCY, seed ^ 0x65);
        let fibre = noise::fractal(vec2(across * FIBRE_ACROSS, hit.length * FIBRE_ALONG), 3, seed ^ 0x66);
        let facing = 1.0 - hit.lean.length_squared();
        let gleam = coverage(FIBRE_THRESHOLD - fibre, FIBRE_BLUR) * facing;
        let shade = (LIMB_BASE + 0.9 * fibre).max(0.12) * (1.0 - LIMB_SHADE * (1.0 - facing)) * (1.0 - JOINT_SHADE * hit.joint);
        let pigment = self.color.mix(self.tip, hit.along.powi(3)).dense(LIMB_RICHNESS - LIMB_DENSITY * fibre);
        Surface {
            height: 0.2 + hit.height,
            smooth_normal,
            bumpy_normal: (smooth_normal + (rough * LIMB_ROUGHNESS).extend(0.0)).normalize(),
            albedo: (pigment * shade).mix(pigment.dense(GLEAM_DENSITY) * GLEAM_LIGHT, gleam * FIBRE_GLOSS),
            gloss: 1.0,
            glint: LIMB_GLINT,
            sparkle: Some(0.0),
        }
    }
}

struct Hit {
    height: f32,
    lean: Vec2,
    along: f32,
    across: f32,
    length: f32,
    joint: f32,
}

impl Hit {
    fn on_segment(point: Vec2, from: (Vec2, f32), to: (Vec2, f32), lobes: f32, seed: u32) -> Option<Hit> {
        let along = project(point, from.0, to.0);
        let axis = to.0 - from.0;
        let bend = SEGMENT_BEND * noise::value(from.0 * 7.3, seed ^ 0x72) * (along * std::f32::consts::PI).sin();
        let arm = point - from.0.lerp(to.0, along) - axis.perp() * bend;
        let thickness = from.1 + (to.1 - from.1) * along;
        let lobe = (along * lobes).fract();
        let swell = if lobes > 1.0 {
            TOE_WAIST + TOE_FLARE * lobe.powf(0.8) * (1.0 - lobe.powi(12))
        } else {
            SEGMENT_WAIST + SEGMENT_BULGE * (along.powf(0.75) * std::f32::consts::PI).sin().max(0.0).sqrt()
        };
        let bristle = noise::value(point * BRISTLE_FREQUENCY, seed ^ 0x71).max(0.0).powi(5) * BRISTLE_LENGTH * thickness;
        let lump = 1.0 + LIMB_LUMP * noise::fractal(point * LIMB_LUMP_FREQUENCY, 3, seed ^ 0x73);
        let radius = thickness * swell * lump + bristle;
        let inside = radius * radius - arm.length_squared();
        (inside > 0.0).then(|| Hit {
            height: inside.sqrt(),
            lean: arm / radius,
            along,
            across: arm.dot(axis.perp().normalize()) / radius,
            length: along * axis.length() / from.1.max(to.1),
            joint: (2.0 * lobe - 1.0).powi(6),
        })
    }
}

pub enum Part {
    Shell(Shell),
    Limb(Limb),
}

impl Part {
    pub fn sample(&self, point: Vec2, seed: u32) -> Option<Surface> {
        match self {
            Part::Shell(shell) => shell.sample(point, seed),
            Part::Limb(limb) => limb.sample(point, seed),
        }
    }
}

pub struct Glare {
    pub mark: Mark,
    pub color: Color,
    pub strength: f32,
    pub soft: f32,
    pub scatter: f32,
}

const SHARP_EDGE: f32 = 0.07;
const SHARP_RIPPLE: f32 = 0.07;

impl Glare {
    pub fn ripple(&self) -> f32 {
        if self.soft < SHARP_EDGE { SHARP_RIPPLE } else { 0.0 }
    }
}

pub fn glare(mark: Mark, hex: u32, strength: f32, soft: f32, scatter: f32) -> Glare {
    Glare { mark, color: Color::hex(hex), strength, soft, scatter }
}

pub struct Beetle {
    pub name: &'static str,
    pub place: Vec2,
    pub tilt: f32,
    pub parts: Vec<Part>,
    pub glares: Vec<Glare>,
    pub tone: Tone,
}
