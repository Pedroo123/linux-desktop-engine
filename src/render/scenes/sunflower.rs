use crate::{color::Rgba, render::Canvas, render::particles::noise};

pub fn draw(c: &mut Canvas, t: f32) {
    let (w, h) = (c.width, c.height);
    let horizon = h * 55 / 100;

    c.vertical_gradient(0, horizon + 12, Rgba::rgb(0x6ec6f2), Rgba::rgb(0xfff6cf));
    c.disc(w * 20 / 100, h * 17 / 100, 16, Rgba::rgb(0xfff3a0).alpha(110));
    c.disc(w * 20 / 100, h * 17 / 100, 11, Rgba::rgb(0xffe566));
    for i in 0..4u32 {
        let x = ((noise(i, 31) * (w + 90) as f32 + t * (2.5 + i as f32)) as i32).rem_euclid(w + 90) - 45;
        let y = 18 + (noise(i, 32) * horizon as f32 * 0.4) as i32;
        let white = Rgba::rgb(0xffffff).alpha(230);
        c.ellipse(x, y, 19, 5, white);
        c.ellipse(x - 4, y - 4, 9, 5, white);
    }

    // Rolling hills.
    c.ellipse(w * 25 / 100, horizon + 34, w * 40 / 100, 44, Rgba::rgb(0x8cc152));
    c.ellipse(w * 78 / 100, horizon + 38, w * 46 / 100, 50, Rgba::rgb(0x76ad43));
    c.rect(0, horizon + 14, w, h - horizon - 14, Rgba::rgb(0x5f9a37));

    // Fence.
    let fence = horizon + 6;
    c.rect(0, fence + 5, w, 2, Rgba::rgb(0xc9a06a));
    c.rect(0, fence + 13, w, 2, Rgba::rgb(0xc9a06a));
    for x in (4..w).step_by(16) {
        c.rect(x, fence, 4, 20, Rgba::rgb(0xdcb985));
    }

    // Three rows of flowers, far to near.
    for (row, &(base, size, gap)) in [(horizon + 30, 3, 17), (horizon + 58, 5, 27), (h + 4, 9, 45)]
        .iter()
        .enumerate()
    {
        let mut i = 0u32;
        let mut x = 6 + row as i32 * 7;
        while x < w + size {
            let id = i + row as u32 * 100;
            let jitter = (noise(id, 41) * size as f32 * 2.0) as i32;
            flower(c, x + jitter, base, size, id, t);
            x += gap;
            i += 1;
        }
    }
}

fn flower(c: &mut Canvas, x: i32, ground: i32, size: i32, id: u32, t: f32) {
    let height = size * 5 + (noise(id, 42) * size as f32 * 2.0) as i32;
    let sway = ((t * 1.4 + noise(id, 43) * 6.0).sin() * size as f32 * 0.5).round() as i32;
    let head = (x + sway, ground - height);
    let stem = Rgba::rgb(0x2f6b25);
    c.line((x, ground), head, (size / 3).max(1), stem);
    c.ellipse(x + size, ground - height / 3, size, size / 2, Rgba::rgb(0x3f8a2f));
    c.ellipse(x - size, ground - height / 2, size, size / 2, Rgba::rgb(0x3f8a2f));
    for petal in 0..10 {
        let angle = petal as f32 / 10.0 * std::f32::consts::TAU;
        let px = head.0 + (angle.cos() * size as f32 * 1.3).round() as i32;
        let py = head.1 + (angle.sin() * size as f32 * 1.3).round() as i32;
        let color = if petal % 2 == 0 { 0xffc81e } else { 0xf5a800 };
        c.disc(px, py, (size * 6 / 10).max(1), Rgba::rgb(color));
    }
    c.disc(head.0, head.1, size, Rgba::rgb(0x6b3f1c));
    c.disc(head.0 - size / 4, head.1 - size / 4, size / 2, Rgba::rgb(0x875325));
}
