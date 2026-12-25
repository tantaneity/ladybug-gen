mod banded;
mod dark_spots;
mod leaf_beetles;
mod pale_spots;

use crate::anatomy::{Beetle, Glare, Part, Shell, dome, limb};
use glam::vec2;

const TIP_TAPER: f32 = 0.45;
const CLUB_SWELL: f32 = 2.0;
const ANTENNA_BEADS: f32 = 4.0;

pub fn all() -> Vec<Beetle> {
    vec![
        dark_spots::ashy(),
        dark_spots::twenty_two_spot(),
        pale_spots::twice_stabbed(),
        banded::three_banded(),
        dark_spots::pink_spotted(),
        banded::spotless(),
        dark_spots::lime(),
        leaf_beetles::lilac_calligrapha(),
        leaf_beetles::lime_calligrapha(),
        leaf_beetles::pink_cross(),
        dark_spots::harlequin(),
        dark_spots::fading_harlequin(),
        pale_spots::cream_streaked(),
        dark_spots::eyed(),
        dark_spots::netted(),
        banded::red_striped(),
        dark_spots::seven_spot(),
        pale_spots::cream_spot(),
        pale_spots::orange_patched(),
        pale_spots::fourteen_spot(),
        banded::white_striped(),
        dark_spots::squash(),
    ]
}

fn beetle(name: &'static str, place: (f32, f32), tilt: f32, parts: Vec<Vec<Part>>, glares: Vec<Glare>) -> Beetle {
    Beetle { name, place: vec2(place.0, place.1), tilt, parts: parts.into_iter().flatten().collect(), glares }
}

fn one(shell: Shell) -> Vec<Part> {
    vec![Part::Shell(shell)]
}

fn leg(joints: &[(f32, f32)], thickness: f32, hex: u32, tip_hex: u32) -> Vec<Part> {
    let last = (joints.len() - 1) as f32;
    let path: Vec<(f32, f32, f32)> = joints
        .iter()
        .enumerate()
        .map(|(index, &(x, y))| (x, y, thickness * (1.0 - TIP_TAPER * index as f32 / last)))
        .collect();
    vec![Part::Limb(limb(&path, hex, tip_hex).claws())]
}

fn leg_pair(joints: &[(f32, f32)], thickness: f32, hex: u32, tip_hex: u32) -> Vec<Part> {
    let opposite: Vec<(f32, f32)> = joints.iter().map(|&(x, y)| (-x, y)).collect();
    let mut pair = leg(joints, thickness, hex, tip_hex);
    pair.extend(leg(&opposite, thickness, hex, tip_hex));
    pair
}

fn antenna(joints: &[(f32, f32)], thickness: f32, hex: u32) -> Vec<Part> {
    let last = joints.len() - 1;
    let path: Vec<(f32, f32, f32)> = joints
        .iter()
        .enumerate()
        .map(|(index, &(x, y))| (x, y, if index == last { thickness * CLUB_SWELL } else { thickness }))
        .collect();
    vec![Part::Limb(limb(&path, hex, hex).beads(ANTENNA_BEADS))]
}

fn eye_pair(x: f32, y: f32, radius_x: f32, radius_y: f32, degrees: f32) -> Vec<Part> {
    [(x, degrees), (-x, -degrees)]
        .into_iter()
        .map(|(x, degrees)| Part::Shell(eye(x, y, radius_x, radius_y, degrees)))
        .collect()
}

fn eye(x: f32, y: f32, radius_x: f32, radius_y: f32, degrees: f32) -> Shell {
    dome(x, y, radius_x, radius_y, degrees, 0x121115).edge(0x35312f).glint(0.3)
}
