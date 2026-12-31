//! Writes one frame of every scene and pet pose to a folder, scaled up.
//! Usage: cargo run --no-default-features --example render-art -- <folder>

use std::path::PathBuf;

use linux_desktop_engine::{
    Result,
    color::Rgba,
    render::{Canvas, image::save_png, scenes, sprite},
    theme::{PetKind, PetStyle, SceneKind},
};

fn scale(source: &Canvas, factor: i32) -> Canvas {
    let mut out = Canvas::new(source.width * factor, source.height * factor);
    for y in 0..out.height {
        for x in 0..out.width {
            out.put(x, y, source.get(x / factor, y / factor));
        }
    }
    out
}

fn main() -> Result<()> {
    let folder = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "art".into()));
    std::fs::create_dir_all(&folder)?;
    for (name, scene) in [("beach", SceneKind::Beach), ("snow", SceneKind::Snow), ("sunflower", SceneKind::Sunflower)] {
        let mut canvas = Canvas::new(scenes::WIDTH, scenes::HEIGHT);
        scenes::draw(&mut canvas, scene, 3.0);
        save_png(&scale(&canvas, 3), &folder.join(format!("{name}.png")))?;
    }
    let dog = PetStyle { kind: PetKind::Dog, ..Default::default() };
    let winter = PetStyle { beanie: true, ..dog.clone() };
    let poses = [sprite::Pose::Sit, sprite::Pose::Stand, sprite::Pose::Step];
    let mut sheet = Canvas::new(sprite::WIDTH * 3, sprite::HEIGHT * 6);
    sheet.rect(0, 0, sheet.width, sheet.height, Rgba::rgb(0x9fc6d8));
    for (column, pose) in poses.into_iter().enumerate() {
        for (row, picture) in [
            sprite::dog(&dog, pose),
            sprite::dog(&winter, pose),
            sprite::cat(&winter, pose),
            sprite::bunny(&dog, pose),
            sprite::ghost(pose),
            sprite::bee(pose),
        ].iter().enumerate() {
            sheet.blit(picture, column as i32 * sprite::WIDTH, row as i32 * sprite::HEIGHT, false);
        }
    }
    save_png(&scale(&sheet, 12), &folder.join("pets.png"))
}
