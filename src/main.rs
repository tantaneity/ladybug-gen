mod anatomy;
mod color;
mod noise;
mod pattern;
mod render;
mod shape;
mod species;
mod tone;

use anatomy::Beetle;
use render::{Image, Shot};
use std::error::Error;
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::Path;

const REEL_ORDER: [usize; 100] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 18, 2, 19, 15, 3, 20, 1, 0, 16, 14, 4, 17, 13, 5, 6, 10,
    12, 11, 9, 7, 8, 10, 13, 4, 5, 6, 9, 8, 11, 12, 16, 15, 2, 3, 14, 17, 19, 21, 20, 0, 1, 18, 7, 20, 1, 19, 15, 18, 0, 2, 21, 16, 17, 14,
    3, 4, 10, 5, 13, 12, 11, 9, 7, 6, 8, 9, 10, 13, 14, 15, 18, 20, 1, 0, 17, 20, 0, 4,
];
const RISE_PER_SLOT: f32 = 0.78;
const DEFAULT_SIZE: usize = 1080;
const USAGE: &str = "usage: ladybug-gen stills <directory> [size] [name]\n       ladybug-gen reel <directory> [size]";

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (Some(command), Some(directory)) = (arguments.first(), arguments.get(1)) else {
        return Err(USAGE.into());
    };
    let size = arguments.get(2).map_or(Ok(DEFAULT_SIZE), |text| text.parse())?;
    let directory = Path::new(directory);
    fs::create_dir_all(directory)?;
    let beetles = species::all();
    match command.as_str() {
        "stills" => write_stills(&beetles, directory, size, arguments.get(3)),
        "reel" => write_reel(&beetles, directory, size),
        _ => Err(USAGE.into()),
    }
}

fn write_stills(beetles: &[Beetle], directory: &Path, size: usize, only: Option<&String>) -> Result<(), Box<dyn Error>> {
    for (index, beetle) in beetles.iter().enumerate() {
        if only.is_some_and(|name| name != beetle.name) {
            continue;
        }
        let rise = RISE_PER_SLOT * index as f32;
        let image = Shot { beetle, size, rise, seed: index as u32 }.render();
        save(&image, &directory.join(format!("{index:02}-{}.png", beetle.name)))?;
    }
    Ok(())
}

fn write_reel(beetles: &[Beetle], directory: &Path, size: usize) -> Result<(), Box<dyn Error>> {
    for (slot, &index) in REEL_ORDER.iter().enumerate() {
        let rise = RISE_PER_SLOT * slot as f32;
        let image = Shot { beetle: &beetles[index], size, rise, seed: slot as u32 }.render();
        save(&image, &directory.join(format!("{slot:03}.png")))?;
    }
    Ok(())
}

fn save(image: &Image, path: &Path) -> Result<(), Box<dyn Error>> {
    let side = image.size as u32;
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), side, side);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let bytes: Vec<u8> = image.pixels.iter().flat_map(|pixel| pixel.to_bytes()).collect();
    encoder.write_header()?.write_image_data(&bytes)?;
    Ok(())
}
