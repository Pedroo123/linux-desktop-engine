use crate::color::Rgba;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    pub width: i32,
    pub height: i32,
    /// Straight-alpha RGBA, row by row.
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn new(width: i32, height: i32) -> Self {
        let (width, height) = (width.max(1), height.max(1));
        Self { width, height, pixels: vec![0; (width * height * 4) as usize] }
    }

    pub fn clear(&mut self) {
        self.pixels.fill(0);
    }

    pub fn get(&self, x: i32, y: i32) -> Rgba {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return Rgba(0, 0, 0, 0);
        }
        let i = ((y * self.width + x) * 4) as usize;
        Rgba(self.pixels[i], self.pixels[i + 1], self.pixels[i + 2], self.pixels[i + 3])
    }

    /// Source-over blend; out of bounds is ignored.
    pub fn put(&mut self, x: i32, y: i32, color: Rgba) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height || color.3 == 0 {
            return;
        }
        let out = if color.3 == 255 {
            color
        } else {
            let below = self.get(x, y);
            let (sa, da) = (color.3 as u32, below.3 as u32);
            let under = da * (255 - sa) / 255;
            let a = sa + under;
            let channel = |s: u8, d: u8| ((s as u32 * sa + d as u32 * under) / a) as u8;
            Rgba(
                channel(color.0, below.0),
                channel(color.1, below.1),
                channel(color.2, below.2),
                a as u8,
            )
        };
        let i = ((y * self.width + x) * 4) as usize;
        self.pixels[i..i + 4].copy_from_slice(&[out.0, out.1, out.2, out.3]);
    }

    pub fn rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Rgba) {
        for py in y.max(0)..(y + height).min(self.height) {
            for px in x.max(0)..(x + width).min(self.width) {
                self.put(px, py, color);
            }
        }
    }

    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgba) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for dy in -ry..=ry {
            let ratio = dy as f32 / (ry as f32 + 0.5);
            let half = ((rx as f32 + 0.5) * (1.0 - ratio * ratio).max(0.0).sqrt()) as i32;
            self.rect(cx - half, cy + dy, half * 2 + 1, 1, color);
        }
    }

    pub fn disc(&mut self, cx: i32, cy: i32, radius: i32, color: Rgba) {
        self.ellipse(cx, cy, radius, radius, color);
    }

    pub fn line(&mut self, from: (i32, i32), to: (i32, i32), thickness: i32, color: Rgba) {
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
        for step in 0..=steps {
            let x = from.0 + (to.0 - from.0) * step / steps;
            let y = from.1 + (to.1 - from.1) * step / steps;
            self.rect(x - thickness / 2, y - thickness / 2, thickness, thickness, color);
        }
    }

    pub fn vertical_gradient(&mut self, y: i32, height: i32, top: Rgba, bottom: Rgba) {
        for row in 0..height {
            // Quantised into bands to keep the pixel-art look.
            let amount = (row * 12 / height.max(1)) as f32 / 11.0;
            self.rect(0, y + row, self.width, 1, top.mix(bottom, amount));
        }
    }

    /// Draws `other` with its top-left corner at (x, y).
    pub fn blit(&mut self, other: &Canvas, x: i32, y: i32, flip: bool) {
        for oy in 0..other.height {
            for ox in 0..other.width {
                let sx = if flip { other.width - 1 - ox } else { ox };
                self.put(x + ox, y + oy, other.get(sx, oy));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blends_and_clips() {
        let mut canvas = Canvas::new(2, 2);
        canvas.rect(-5, -5, 100, 100, Rgba::rgb(0x000000));
        canvas.put(0, 0, Rgba::rgb(0xffffff).alpha(128));
        assert_eq!(canvas.get(0, 0), Rgba(128, 128, 128, 255));
        assert_eq!(canvas.get(9, 9).3, 0);
    }
}
