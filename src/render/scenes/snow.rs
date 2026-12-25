use crate::{
    color::Rgba,
    render::{Canvas, particles, particles::noise},
    theme::Particles,
};

pub fn draw(c: &mut Canvas, t: f32) {
    let (w, h) = (c.width, c.height);
    let street = h * 76 / 100;

    c.vertical_gradient(0, street, Rgba::rgb(0x0d1530), Rgba::rgb(0x40578a));
    for i in 0..60u32 {
        let x = (noise(i, 21) * w as f32) as i32;
        let y = (noise(i, 22) * h as f32 * 0.35) as i32;
        let glow = 90.0 + 90.0 * (t * 1.5 + i as f32).sin();
        c.put(x, y, Rgba::rgb(0xffffff).alpha(glow.clamp(0.0, 255.0) as u8));
    }
    c.disc(w * 16 / 100, h * 16 / 100, 10, Rgba::rgb(0xf1f5ff));
    c.disc(w * 16 / 100 + 5, h * 16 / 100 - 3, 9, Rgba::rgb(0x17233f));

    let mut x = -8;
    for (i, &(width, height, color)) in [
        (58, 66, 0x7a4a5a_u32),
        (46, 86, 0x3f5d73),
        (62, 58, 0x8a6a4f),
        (50, 94, 0x55466e),
        (66, 70, 0x40665c),
        (44, 82, 0x8c4f45),
        (60, 62, 0x4a5578),
        (48, 76, 0x6d5a4a),
    ]
    .iter()
    .enumerate()
    {
        house(c, x, street - 8, width, height, Rgba::rgb(color), i as u32, t);
        x += width + 2;
    }

    // Pavement, road and tyre tracks.
    c.rect(0, street - 8, w, 12, Rgba::rgb(0xe8eefb));
    c.rect(0, street + 4, w, h - street - 4, Rgba::rgb(0x55607d));
    c.rect(0, street + 4, w, 3, Rgba::rgb(0xc9d4ee));
    for row in [street + 18, street + 34] {
        c.rect(0, row, w, 3, Rgba::rgb(0x454f6b));
    }
    c.rect(0, h - 9, w, 9, Rgba::rgb(0xdfe7f8));

    lamp(c, w * 23 / 100, street + 1, t);
    lamp(c, w * 71 / 100, street + 1, t + 2.0);
    particles::draw(c, Particles::Snow, t);
}

#[allow(clippy::too_many_arguments)]
fn house(c: &mut Canvas, x: i32, ground: i32, width: i32, height: i32, wall: Rgba, id: u32, t: f32) {
    let top = ground - height;
    c.rect(x, top, width, height, wall);
    for row in 0..12 {
        let half = width / 2 * row / 12 + 2;
        c.rect(x + width / 2 - half, top - 12 + row, half * 2, 1, Rgba::rgb(0xe8eefb));
    }
    c.rect(x - 2, top, width + 4, 3, Rgba::rgb(0xf7faff));
    c.rect(x + width - 14, top - 14, 6, 10, Rgba::rgb(0x34293a));
    // Chimney smoke.
    for puff in 0..3 {
        let age = (t * 0.35 + puff as f32 / 3.0 + id as f32 * 0.21).fract();
        c.disc(
            x + width - 11 + (age * 9.0) as i32,
            top - 17 - (age * 22.0) as i32,
            2 + (age * 3.0) as i32,
            Rgba::rgb(0xcfd8ee).alpha((110.0 * (1.0 - age)) as u8),
        );
    }
    let mut n = 0;
    let mut wy = top + 9;
    while wy + 12 < ground - 16 {
        let mut wx = x + 7;
        while wx + 9 < x + width - 4 {
            // A few windows switch on and off every several seconds.
            let phase = ((t / 7.0) + noise(id, n) * 3.0) as u32;
            let lit = noise(id * 97 + n, phase) > 0.35;
            let color = if lit { 0xffc877 } else { 0x1c2440 };
            c.rect(wx, wy, 9, 11, Rgba::rgb(color));
            c.rect(wx + 4, wy, 1, 11, wall);
            c.rect(wx - 1, wy + 11, 11, 2, Rgba::rgb(0xf7faff));
            wx += 15;
            n += 1;
        }
        wy += 19;
    }
    c.rect(x + width / 2 - 5, ground - 16, 10, 16, Rgba::rgb(0x3a2a2a));
}

fn lamp(c: &mut Canvas, x: i32, ground: i32, t: f32) {
    let top = ground - 62;
    c.rect(x, top, 3, 62, Rgba::rgb(0x1b2033));
    let radius = 16 + ((t * 2.0).sin() * 1.5) as i32;
    c.disc(x + 1, top, radius, Rgba::rgb(0xffb566).alpha(45));
    c.disc(x + 1, top, radius / 2 + 2, Rgba::rgb(0xffb566).alpha(70));
    c.rect(x - 2, top - 3, 7, 7, Rgba::rgb(0xffe2a8));
    c.rect(x - 3, top - 6, 9, 3, Rgba::rgb(0x1b2033));
    c.ellipse(x + 1, ground + 2, 18, 3, Rgba::rgb(0xffd79a).alpha(90));
}
