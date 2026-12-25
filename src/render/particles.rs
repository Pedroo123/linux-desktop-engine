//! Stateless particles: every position is a pure function of time.

use super::Canvas;
use crate::{color::Rgba, theme::Particles};

/// Cheap deterministic hash in 0..1.
pub fn noise(a: u32, b: u32) -> f32 {
    let mut n = a.wrapping_mul(374_761_393) ^ b.wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) % 10_000) as f32 / 10_000.0
}

pub fn draw(canvas: &mut Canvas, kind: Particles, time: f32) {
    let (w, h) = (canvas.width as f32, canvas.height as f32);
    let count = (canvas.width * canvas.height / 700) as u32;
    for i in 0..count {
        let depth = noise(i, 3);
        let (speed, drift) = match kind {
            Particles::Snow => (8.0 + depth * 18.0, 6.0),
            Particles::Petals => (6.0 + depth * 10.0, 16.0),
            Particles::Bubbles => (-(6.0 + depth * 12.0), 4.0),
        };
        let y = (noise(i, 1) * h + time * speed).rem_euclid(h);
        let x = (noise(i, 2) * w + (time * (0.4 + depth) + i as f32).sin() * drift).rem_euclid(w);
        let (x, y) = (x as i32, y as i32);
        match kind {
            Particles::Snow => {
                let size = if depth > 0.8 { 2 } else { 1 };
                canvas.rect(x, y, size, size, Rgba::rgb(0xffffff).alpha(150 + (depth * 100.0) as u8));
            }
            Particles::Petals if i % 4 == 0 => {
                canvas.rect(x, y, 2, 1, Rgba::rgb(0xffc2d4));
                canvas.put(x + 1, y + 1, Rgba::rgb(0xf497b6));
            }
            Particles::Bubbles if i % 4 == 0 => {
                canvas.disc(x, y, 2, Rgba::rgb(0xffffff).alpha(70));
                canvas.put(x - 1, y - 1, Rgba::rgb(0xffffff));
            }
            _ => {}
        }
    }
}
