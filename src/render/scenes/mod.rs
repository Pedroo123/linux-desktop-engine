//! The three built-in moving wallpapers.

mod beach;
mod snow;
mod sunflower;

use super::Canvas;
use crate::theme::SceneKind;

pub const WIDTH: i32 = 384;
pub const HEIGHT: i32 = 216;

/// Draws one frame of a scene at `time` seconds.
pub fn draw(canvas: &mut Canvas, scene: SceneKind, time: f32) {
    match scene {
        SceneKind::Beach => beach::draw(canvas, time),
        SceneKind::Snow => snow::draw(canvas, time),
        SceneKind::Sunflower => sunflower::draw(canvas, time),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_are_opaque_and_move() {
        for scene in [SceneKind::Beach, SceneKind::Snow, SceneKind::Sunflower] {
            let mut first = Canvas::new(WIDTH, HEIGHT);
            let mut later = first.clone();
            draw(&mut first, scene, 0.0);
            draw(&mut later, scene, 1.3);
            assert!(first.pixels.chunks_exact(4).all(|p| p[3] == 255), "{scene:?}");
            assert_ne!(first, later, "{scene:?}");
        }
    }
}
