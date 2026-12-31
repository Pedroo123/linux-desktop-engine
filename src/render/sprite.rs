//! Pet artwork, drawn as character maps. The art faces right.

use super::Canvas;
use crate::{color::Rgba, theme::PetStyle};

/// Which drawing of the pet to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Step,
    Stand,
    Sit,
}

const DOG_HEAD_AND_BODY: [&str; 11] = [
    "............ee......",
    "...........eooo.....",
    "..t........eooooo...",
    ".tt........eoooko...",
    ".tt........eooooonn.",
    "..ttoooooooooccccc..",
    "...tooooooooooccc...",
    "....ooooooooooo.....",
    "....oooooooocco.....",
    "....ooccccccooo.....",
    "....oo.......oo.....",
];
const DOG_STAND: [&str; 3] = [
    "....oo.......oo.....",
    "....oo.......oo.....",
    "....cc.......cc.....",
];
const DOG_STEP: [&str; 3] = [
    "...oo.........oo....",
    "..oo...........oo...",
    "..cc...........cc...",
];
const DOG_SIT: [&str; 14] = [
    "....................",
    "............ee......",
    "...........eooo.....",
    "...........eooooo...",
    "...........eoooko...",
    "...........eooooonn.",
    "..........ooooccccc.",
    ".........ooooooccc..",
    "........ooooooccc...",
    ".......oooooocco....",
    "......ooooooocco....",
    ".....oooooooocco....",
    "..ttoooooooo.oo.....",
    ".tttccccc...cccc....",
];
/// Drawn over the dog's head.
const BEANIE: [&str; 6] = [
    "..............w.....",
    ".............www....",
    "............bbbbb...",
    "...........bbbbbbb..",
    "...........wwwwwww..",
    "....................",
];

const BEE_UP: [&str; 14] = [
    "....................",
    "......ww...ww.......",
    ".....wwww.wwww......",
    ".....wwww.wwww..a...",
    "......wwwwwww...a...",
    ".......wwwww...a....",
    ".....yykkyykkkkk....",
    "...yyykkyykkyykkk...",
    "..syyykkyykkyykkkk..",
    ".ssyyykkyykkyyykkk..",
    "..syyykkyykkyyyyy...",
    "...yyykkyykkyyyy....",
    ".....ykkyykk........",
    "....................",
];
const BEE_DOWN: [&str; 14] = [
    "....................",
    "....................",
    "....................",
    "................a...",
    "................a...",
    "...wwwww.wwwww.a....",
    "..wwwwwwwwwwwwkk....",
    "...wwwwwwwwwwyykkk..",
    "..syyykkyykkyykkkk..",
    ".ssyyykkyykkyyykkk..",
    "..syyykkyykkyyyyy...",
    "...yyykkyykkyyyy....",
    ".....ykkyykk........",
    "....................",
];

const CAT_HEAD_AND_BODY: [&str; 11] = [
    "....................",
    ".g.........g....g...",
    "gg.........gg..gg...",
    "gd.........gpggpg...",
    "gg.........gggggg...",
    ".gg........ggkggkg..",
    ".ggggggggggggggpgg..",
    "..gdggdggdgggwwww...",
    "...ggggggggggggg....",
    "...gggwwwwwwggg.....",
    "...gg.......gg......",
];
const CAT_STAND: [&str; 3] = [
    "...gg.......gg......",
    "...gg.......gg......",
    "...ww.......ww......",
];
const CAT_STEP: [&str; 3] = [
    "..gg.........gg.....",
    ".gg...........gg....",
    ".ww...........ww....",
];
const CAT_SIT: [&str; 14] = [
    "....................",
    "...........g....g...",
    "...........gg..gg...",
    "...........gpggpg...",
    "...........gggggg...",
    "...........ggkggkg..",
    "...........ggggpgg..",
    "..........gggwwww...",
    ".........ggggwww....",
    "g.......gggggww.....",
    "g......ggdgggww.....",
    "gg....gggggggww.....",
    ".gg..gdggggg.gg.....",
    "..ggggggg...wwww....",
];
const BUNNY_HEAD_AND_BODY: [&str; 11] = [
    "...........hh.hh....",
    "...........hp.hp....",
    "...........hp.hp....",
    "...........hp.hp....",
    "...........hhhhhh...",
    "...........hhhkhhh..",
    "...........hhhhhhp..",
    ".hh..hhhhhhhhhhhh...",
    "hhhhhhhhhhhhhhhh....",
    "hh.hhhhhhhhllhhh....",
    "...hhhhlllllhhh.....",
];
const BUNNY_STAND: [&str; 3] = [
    "...hhh......hh......",
    "...hhh......hh......",
    "..llll......lll.....",
];
const BUNNY_STEP: [&str; 3] = [
    "..hhh.........hh....",
    ".hhh...........hh...",
    "llll...........lll..",
];
const BUNNY_SIT: [&str; 14] = [
    "...........hh.hh....",
    "...........hp.hp....",
    "...........hp.hp....",
    "...........hp.hp....",
    "...........hhhhhh...",
    "...........hhhkhhh..",
    "...........hhhhhhp..",
    "..........hhhhhhh...",
    "........hhhhhhhh....",
    "......hhhhhhhhhl....",
    ".....hhhhhhhhhll....",
    ".hh.hhhlhhhhhhl.....",
    "hhhhhhhlhhhh.hh.....",
    ".hhhlllllll.llll....",
];
/// Floats, so only its hem moves.
const GHOST_A: [&str; 14] = [
    "........hhhhh.......",
    "......hhhhhhhhh.....",
    ".....hhhhhhhhhhh....",
    ".....hhhhhhhhhhh....",
    "....hhhhhkkhhkkhl...",
    "....hhhhhkkhhkkhl...",
    "...hhhhhhhhhhhhhl...",
    "..hhhhhhpphhkkhpl...",
    ".hh.hhhhhhhhkkhhl...",
    "....lhhhhhhhhhhhl...",
    "....lhhhhhhhhhhhl...",
    "....lhhhhhhhhhhhl...",
    "....hhh.hhh.hhh.h...",
    ".....h...h...h......",
];
const GHOST_B: [&str; 14] = [
    "........hhhhh.......",
    "......hhhhhhhhh.....",
    ".....hhhhhhhhhhh....",
    ".....hhhhhhhhhhh....",
    "....hhhhhkkhhkkhl...",
    "....hhhhhkkhhkkhl...",
    "...hhhhhhhhhhhhhl...",
    ".hhhhhhhpphhkkhpl...",
    "....hhhhhhhhkkhhl...",
    "....lhhhhhhhhhhhl...",
    "....lhhhhhhhhhhhl...",
    "....lhhhhhhhhhhhl...",
    "....h.hhh.hhh.hhh...",
    ".......h...h...h....",
];

pub const WIDTH: i32 = 20;
pub const HEIGHT: i32 = 16;

fn color(code: u8) -> Option<Rgba> {
    let value = match code {
        b'o' => 0xd98f4e,
        b'e' => 0x8a5030,
        b't' => 0xc07a40,
        b'c' => 0xf7e3c4,
        b'k' => 0x2a1c14,
        b'n' => 0x3a2418,
        b'y' => 0xffc81e,
        b'a' => 0x3a2a20,
        b's' => 0x6b5a4a,
        b'b' => 0xd1495b,
        b'w' => 0xf6f8ff,
        b'g' => 0x8d8f9e,
        b'd' => 0x5d5f70,
        b'p' => 0xf28aa0,
        b'h' => 0xf4f5ff,
        b'l' => 0xbcc3e6,
        _ => return None,
    };
    Some(Rgba::rgb(value))
}

fn paint(canvas: &mut Canvas, rows: &[&str], top: i32) {
    for (y, row) in rows.iter().enumerate() {
        for (x, code) in row.bytes().enumerate() {
            if let Some(color) = color(code) {
                canvas.put(x as i32, top + y as i32, color);
            }
        }
    }
}

pub fn dog(style: &PetStyle, pose: Pose) -> Canvas {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    match pose {
        Pose::Sit => paint(&mut canvas, &DOG_SIT, 2),
        Pose::Stand => {
            paint(&mut canvas, &DOG_HEAD_AND_BODY, 2);
            paint(&mut canvas, &DOG_STAND, 13);
        }
        Pose::Step => {
            paint(&mut canvas, &DOG_HEAD_AND_BODY, 2);
            paint(&mut canvas, &DOG_STEP, 13);
        }
    }
    if style.beanie {
        // The sitting head is one row lower than the standing one.
        paint(&mut canvas, &BEANIE, if pose == Pose::Sit { 1 } else { 0 });
    }
    canvas
}

/// A pet with sitting and walking drawings, placed like the dog's.
fn walker(style: &PetStyle, pose: Pose, sit: &[&str], body: &[&str], stand: &[&str], step: &[&str]) -> Canvas {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    match pose {
        Pose::Sit => paint(&mut canvas, sit, 2),
        Pose::Stand => {
            paint(&mut canvas, body, 2);
            paint(&mut canvas, stand, 13);
        }
        Pose::Step => {
            paint(&mut canvas, body, 2);
            paint(&mut canvas, step, 13);
        }
    }
    if style.beanie {
        paint(&mut canvas, &BEANIE, if pose == Pose::Sit { 1 } else { 0 });
    }
    canvas
}

pub fn cat(style: &PetStyle, pose: Pose) -> Canvas {
    walker(style, pose, &CAT_SIT, &CAT_HEAD_AND_BODY, &CAT_STAND, &CAT_STEP)
}

pub fn bunny(style: &PetStyle, pose: Pose) -> Canvas {
    // The ears leave no room for a beanie.
    let style = PetStyle { beanie: false, ..style.clone() };
    walker(&style, pose, &BUNNY_SIT, &BUNNY_HEAD_AND_BODY, &BUNNY_STAND, &BUNNY_STEP)
}

pub fn ghost(pose: Pose) -> Canvas {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    paint(&mut canvas, if pose == Pose::Step { &GHOST_B } else { &GHOST_A }, 1);
    canvas
}

pub fn bee(pose: Pose) -> Canvas {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let rows = if pose == Pose::Step { &BEE_DOWN } else { &BEE_UP };
    paint(&mut canvas, rows, 1);
    canvas
}

/// Cuts a horizontal strip into `frames` equally wide pictures.
pub fn split_sheet(sheet: &Canvas, frames: u32) -> Vec<Canvas> {
    let frames = (frames.max(1) as i32).min(sheet.width);
    let width = sheet.width / frames;
    (0..frames)
        .map(|index| {
            let mut frame = Canvas::new(width, sheet.height);
            frame.blit(sheet, -index * width, 0, false);
            frame
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::PetKind;

    #[test]
    fn art_rows_fit_and_poses_differ() {
        for rows in [&DOG_HEAD_AND_BODY[..], &DOG_STAND, &DOG_STEP, &DOG_SIT, &BEANIE, &BEE_UP, &BEE_DOWN, &CAT_HEAD_AND_BODY, &CAT_STAND, &CAT_STEP, &CAT_SIT,
            &BUNNY_HEAD_AND_BODY, &BUNNY_STAND, &BUNNY_STEP, &BUNNY_SIT, &GHOST_A, &GHOST_B] {
            assert!(rows.iter().all(|row| row.len() == WIDTH as usize), "{rows:?}");
        }
        let style = PetStyle { kind: PetKind::Dog, ..Default::default() };
        let winter = PetStyle { beanie: true, ..style.clone() };
        assert_ne!(dog(&style, Pose::Stand), dog(&style, Pose::Step));
        assert_ne!(dog(&style, Pose::Stand), dog(&winter, Pose::Stand));
        assert_ne!(bee(Pose::Stand), bee(Pose::Step));
        assert_ne!(cat(&style, Pose::Stand), cat(&style, Pose::Step));
        assert_ne!(bunny(&style, Pose::Stand), bunny(&style, Pose::Step));
        assert_ne!(ghost(Pose::Stand), ghost(Pose::Step));
    }

    #[test]
    fn splits_sheets() {
        let frames = split_sheet(&Canvas::new(30, 10), 3);
        assert_eq!((frames.len(), frames[0].width), (3, 10));
    }
}
