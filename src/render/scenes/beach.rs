use crate::{color::Rgba, render::Canvas, render::particles::noise};

pub fn draw(c: &mut Canvas, t: f32) {
    let (w, h) = (c.width, c.height);
    let horizon = h * 52 / 100;
    let shore = h * 74 / 100;

    c.vertical_gradient(0, horizon, Rgba::rgb(0x3aa7e0), Rgba::rgb(0xffe3b0));
    c.disc(w * 76 / 100, h * 18 / 100, 17, Rgba::rgb(0xffd166).alpha(90));
    c.disc(w * 76 / 100, h * 18 / 100, 12, Rgba::rgb(0xfff1b8));

    for i in 0..5u32 {
        let x = ((noise(i, 7) * (w + 80) as f32 + t * (3.0 + i as f32)) as i32).rem_euclid(w + 80) - 40;
        let y = 16 + (noise(i, 8) * horizon as f32 * 0.5) as i32;
        let white = Rgba::rgb(0xffffff).alpha(225);
        c.ellipse(x, y, 17, 4, white);
        c.ellipse(x - 5, y - 3, 7, 4, white);
        c.ellipse(x + 6, y - 2, 8, 3, white);
    }

    // Sea, with glints that drift sideways.
    c.vertical_gradient(horizon, shore - horizon, Rgba::rgb(0x0b6f9c), Rgba::rgb(0x35c3c1));
    for row in (horizon + 3..shore).step_by(4) {
        for i in 0..9u32 {
            let speed = 6.0 + (row - horizon) as f32 * 0.4;
            let x = ((noise(i, row as u32) * w as f32 + t * speed) as i32).rem_euclid(w);
            c.rect(x, row, 3 + (i % 4) as i32, 1, Rgba::rgb(0xbdf2ea).alpha(150));
        }
    }

    c.rect(0, shore, w, h - shore, Rgba::rgb(0xf2d59a));
    for i in 0..260u32 {
        let x = (noise(i, 11) * w as f32) as i32;
        let y = shore + (noise(i, 12) * (h - shore) as f32) as i32;
        c.put(x, y, Rgba::rgb(0xd9b36c));
    }

    // Surf rolling in and out over the sand.
    let tide = ((t * 0.9).sin() * 4.0) as i32;
    for x in 0..w {
        let edge = shore + tide + ((x as f32 * 0.07 + t * 1.6).sin() * 2.5) as i32;
        c.rect(x, shore - 1, 1, edge - shore + 1, Rgba::rgb(0x6fd6cf));
        c.rect(x, edge, 1, 2, Rgba::rgb(0xf4fffd));
    }

    palm(c, w * 10 / 100, h * 90 / 100, 74, 14, t);
    palm(c, w * 19 / 100, h * 96 / 100, 52, -6, t + 1.7);

    // Umbrella and towel.
    let (ux, uy) = (w * 78 / 100, h * 86 / 100);
    c.rect(ux - 26, uy + 6, 40, 7, Rgba::rgb(0x2a9d8f));
    c.rect(ux - 26, uy + 9, 40, 2, Rgba::rgb(0xf4fffd));
    c.line((ux, uy - 24), (ux + 3, uy + 8), 2, Rgba::rgb(0x6b4a2f));
    for dx in -24..=24 {
        let height = (12.0 * (1.0 - (dx as f32 / 24.5).powi(2)).sqrt()) as i32;
        let color = if ((dx + 24) / 8) % 2 == 0 { 0xff6f59 } else { 0xfff4e0 };
        c.rect(ux + dx, uy - 24 - height, 1, height, Rgba::rgb(color));
    }
}

fn palm(c: &mut Canvas, x: i32, ground: i32, height: i32, lean: i32, t: f32) {
    let sway = (t * 1.1).sin() * 2.5;
    let trunk = Rgba::rgb(0x8a5a34);
    let top = (x + lean + sway as i32, ground - height);
    let mid = (x + lean / 3, ground - height / 2);
    c.line((x, ground), mid, 5, trunk);
    c.line(mid, top, 4, trunk);
    for (dx, dy) in [(-28, 8), (-22, -9), (-4, -16), (17, -11), (29, 6), (8, 12)] {
        let tip = (top.0 + dx + sway as i32, top.1 + dy);
        let bend = (top.0 + dx / 2, top.1 + dy / 2 - 7);
        for (shift, color) in [(2, 0x1f7a4d), (0, 0x2fa866)] {
            c.line((top.0, top.1 + shift), (bend.0, bend.1 + shift), 3, Rgba::rgb(color));
            c.line((bend.0, bend.1 + shift), (tip.0, tip.1 + shift), 2, Rgba::rgb(color));
        }
    }
    c.disc(top.0 - 2, top.1 + 3, 2, Rgba::rgb(0x5b3a1e));
    c.disc(top.0 + 3, top.1 + 2, 2, Rgba::rgb(0x6f4723));
}
