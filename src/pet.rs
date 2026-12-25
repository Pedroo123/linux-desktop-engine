//! What the pet is doing: home in its tray icon, out for a stroll along the
//! dock, on the way back, or reacting to the user.

use crate::render::sprite::Pose;

const HOME_SECONDS: f32 = 20.0;
const PAUSE_SECONDS: f32 = 3.0;
const BARK_SECONDS: f32 = 0.9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Home,
    Out,
    Pausing,
    Returning,
}

#[derive(Debug, Clone)]
pub struct Pet {
    pub state: State,
    /// Distance from the start of the dock, in pixels.
    pub x: f32,
    pub facing_left: bool,
    /// Pixels per second.
    pub speed: f32,
    home: f32,
    far: f32,
    timer: f32,
    clock: f32,
    bark: f32,
    hovered: bool,
}

impl Pet {
    pub fn new(speed: f32) -> Self {
        Self {
            state: State::Home,
            x: 0.0,
            facing_left: true,
            speed,
            home: 0.0,
            far: 0.0,
            timer: HOME_SECONDS / 4.0,
            clock: 0.0,
            bark: 0.0,
            hovered: false,
        }
    }

    /// Where the tray icon is and how far the pet may wander from it.
    pub fn set_track(&mut self, home: f32, far: f32) {
        self.home = home;
        self.far = far;
        let (low, high) = (home.min(far), home.max(far));
        self.x = if self.state == State::Home { home } else { self.x.clamp(low, high) };
    }

    pub fn set_hovered(&mut self, hovered: bool) {
        self.hovered = hovered;
    }

    /// An app was opened.
    pub fn bark(&mut self) {
        self.bark = BARK_SECONDS;
    }

    /// The tray icon was clicked: come out, or head back.
    pub fn call(&mut self) {
        match self.state {
            State::Home => self.leave(),
            State::Out | State::Pausing => self.state = State::Returning,
            State::Returning => self.state = State::Out,
        }
    }

    fn leave(&mut self) {
        self.state = State::Out;
        self.x = self.home;
    }

    pub fn tick(&mut self, dt: f32) {
        self.clock += dt;
        self.bark = (self.bark - dt).max(0.0);
        // Stays put while being petted or barking.
        if self.hovered || self.bark > 0.0 {
            return;
        }
        match self.state {
            State::Home => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.leave();
                }
            }
            State::Out => {
                if self.walk(self.far, dt) {
                    self.state = State::Pausing;
                    self.timer = PAUSE_SECONDS;
                }
            }
            State::Pausing => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.state = State::Returning;
                }
            }
            State::Returning => {
                if self.walk(self.home, dt) {
                    self.state = State::Home;
                    self.timer = HOME_SECONDS;
                }
            }
        }
    }

    /// Moves toward `target`; true on arrival.
    fn walk(&mut self, target: f32, dt: f32) -> bool {
        let remaining = target - self.x;
        if remaining != 0.0 {
            self.facing_left = remaining < 0.0;
        }
        let step = self.speed * dt;
        if remaining.abs() <= step {
            self.x = target;
            true
        } else {
            self.x += step * remaining.signum();
            false
        }
    }

    pub fn pose(&self) -> Pose {
        let moving = matches!(self.state, State::Out | State::Returning) && !self.hovered;
        let beat = |rate: f32| (self.clock * rate) as u32 % 2 == 0;
        if self.bark > 0.0 {
            if beat(8.0) { Pose::Step } else { Pose::Stand }
        } else if moving {
            if beat(6.0) { Pose::Step } else { Pose::Stand }
        } else if self.state == State::Home {
            Pose::Sit
        } else {
            Pose::Stand
        }
    }

    /// Vertical offset for flyers, or a happy hop.
    pub fn lift(&self, flying: bool) -> f32 {
        if flying && self.state != State::Home {
            6.0 + (self.clock * 5.0).sin() * 4.0
        } else if self.hovered || self.bark > 0.0 {
            (self.clock * 12.0).sin().abs() * 4.0
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(pet: &mut Pet, seconds: f32) {
        for _ in 0..(seconds * 20.0) as u32 {
            pet.tick(0.05);
        }
    }

    #[test]
    fn leaves_the_tray_and_comes_back() {
        let mut pet = Pet::new(100.0);
        pet.set_track(500.0, 100.0);
        run(&mut pet, 5.5);
        assert_eq!(pet.state, State::Out);
        assert!(pet.facing_left && pet.x < 500.0);
        run(&mut pet, 4.0);
        assert_eq!((pet.state, pet.x), (State::Pausing, 100.0));
        run(&mut pet, 8.0);
        assert_eq!((pet.state, pet.x), (State::Home, 500.0));
        assert!(!pet.facing_left);
    }

    #[test]
    fn hovering_holds_still_and_clicking_calls_it_out() {
        let mut pet = Pet::new(100.0);
        pet.set_track(300.0, 0.0);
        pet.call();
        run(&mut pet, 1.0);
        let x = pet.x;
        pet.set_hovered(true);
        run(&mut pet, 1.0);
        assert_eq!(pet.x, x);
        pet.set_hovered(false);
        pet.call();
        assert_eq!(pet.state, State::Returning);
    }
}
