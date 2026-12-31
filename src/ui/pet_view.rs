//! The pet: its pictures, and how it moves along its lane.

use std::{cell::RefCell, rc::Rc};

use gtk4::prelude::*;

use super::pixel::PixelView;
use crate::{
    pet::{Pet, State},
    render::{Canvas, image::load_png, sprite},
    theme::{PetKind, Theme},
};

pub const SCALE: i32 = 3;

struct Art {
    sit: Canvas,
    stand: Canvas,
    step: Canvas,
    flies: bool,
}

fn art(theme: &Theme) -> Option<Art> {
    use sprite::Pose;
    let style = &theme.pet;
    let drawn = |draw: &dyn Fn(Pose) -> Canvas, flies| Art {
        sit: draw(Pose::Sit),
        stand: draw(Pose::Stand),
        step: draw(Pose::Step),
        flies,
    };
    match style.kind {
        PetKind::Dog => Some(drawn(&|pose| sprite::dog(style, pose), false)),
        PetKind::Bee => Some(drawn(&sprite::bee, true)),
        PetKind::Cat => Some(drawn(&|pose| sprite::cat(style, pose), false)),
        PetKind::Bunny => Some(drawn(&|pose| sprite::bunny(style, pose), false)),
        PetKind::Ghost => Some(drawn(&sprite::ghost, true)),
        PetKind::Sheet => {
            let sheet = load_png(&theme.asset(style.sheet.as_deref()?))
                .inspect_err(|error| eprintln!("cannot load pet sprite sheet: {error}"))
                .ok()?;
            // Frame 0 sits, the rest walk.
            let frames = sprite::split_sheet(&sheet, style.frames);
            let frame = |index: usize| frames[index.min(frames.len() - 1)].clone();
            Some(Art { sit: frame(0), stand: frame(1), step: frame(2), flies: false })
        }
        PetKind::None => None,
    }
}

#[derive(Clone)]
pub struct PetView {
    pub view: PixelView,
    pub pet: Rc<RefCell<Pet>>,
    art: Rc<Art>,
}

impl PetView {
    pub fn new(theme: &Theme) -> Option<Self> {
        let art = Rc::new(art(theme)?);
        let (width, height) = (art.sit.width * SCALE, art.sit.height * SCALE);
        // Large custom sheets are shrunk to the size of the built-in pets.
        let max = sprite::WIDTH * SCALE;
        let shrink = (max as f32 / width.max(height) as f32).min(1.0);
        let view = PixelView::new(
            (width as f32 * shrink) as i32,
            (height as f32 * shrink) as i32,
            false,
        );
        view.set_size_request((width as f32 * shrink) as i32, (height as f32 * shrink) as i32);
        view.show(&art.sit);
        let pet = Rc::new(RefCell::new(Pet::new(if art.flies { 90.0 } else { 60.0 })));
        let hover = gtk4::EventControllerMotion::new();
        let entered = Rc::clone(&pet);
        hover.connect_enter(move |_, _, _| entered.borrow_mut().set_hovered(true));
        let left = Rc::clone(&pet);
        hover.connect_leave(move |_| left.borrow_mut().set_hovered(false));
        view.add_controller(hover);
        Some(Self { view, pet, art })
    }

    pub fn size(&self) -> (i32, i32) {
        (self.view.width_request(), self.view.height_request())
    }

    pub fn flies(&self) -> bool {
        self.art.flies
    }

    pub fn is_home(&self) -> bool {
        self.pet.borrow().state == State::Home
    }

    /// Advances time, redraws, and returns (position along the lane, height above it).
    pub fn tick(&self, dt: f32) -> (f32, f32) {
        let mut pet = self.pet.borrow_mut();
        pet.tick(dt);
        let picture = match pet.pose() {
            sprite::Pose::Sit => &self.art.sit,
            sprite::Pose::Stand => &self.art.stand,
            sprite::Pose::Step => &self.art.step,
        };
        if pet.facing_left {
            let mut mirrored = Canvas::new(picture.width, picture.height);
            mirrored.blit(picture, 0, 0, true);
            self.view.show(&mirrored);
        } else {
            self.view.show(picture);
        }
        (pet.x, pet.lift(self.art.flies))
    }
}
