//! Frames for wallpapers built from the user's own PNG layers.

use super::{Canvas, image::load_png, particles, scenes};
use crate::{
    error::Result,
    theme::{Theme, WallpaperSpec},
};

const MAX_WIDTH: i32 = 960;

pub struct LoadedLayer {
    picture: Canvas,
    scroll: f32,
    sway: f32,
}

/// Something that can draw itself frame by frame. Videos are played by the
/// UI toolkit instead and have no frames here.
pub enum Animation {
    Scene(crate::theme::SceneKind),
    Layers(Vec<LoadedLayer>, Option<crate::theme::Particles>),
}

impl Animation {
    pub fn load(theme: &Theme) -> Result<Option<Self>> {
        Ok(match &theme.wallpaper {
            WallpaperSpec::Scene { scene } => Some(Self::Scene(*scene)),
            WallpaperSpec::Video { .. } => None,
            WallpaperSpec::Layers { layers, particles } => {
                let mut loaded: Vec<LoadedLayer> = Vec::new();
                for layer in layers {
                    let picture = load_png(&theme.asset(&layer.image))?;
                    // The bottom layer decides the size of every frame.
                    let (width, height) = loaded.first().map_or_else(
                        || {
                            let width = picture.width.min(MAX_WIDTH);
                            (width, picture.height * width / picture.width)
                        },
                        |first| (first.picture.width, first.picture.height),
                    );
                    loaded.push(LoadedLayer {
                        picture: resize(&picture, width, height),
                        scroll: layer.scroll,
                        sway: layer.sway,
                    });
                }
                Some(Self::Layers(loaded, *particles))
            }
        })
    }

    pub fn size(&self) -> (i32, i32) {
        match self {
            Self::Layers(layers, _) if !layers.is_empty() => {
                (layers[0].picture.width, layers[0].picture.height)
            }
            _ => (scenes::WIDTH, scenes::HEIGHT),
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, time: f32) {
        match self {
            Self::Scene(scene) => scenes::draw(canvas, *scene, time),
            Self::Layers(layers, kind) => {
                canvas.clear();
                for layer in layers {
                    let width = layer.picture.width;
                    let sway = (time * 1.2).sin() * layer.sway;
                    let offset = ((time * layer.scroll + sway).round() as i32).rem_euclid(width);
                    canvas.blit(&layer.picture, offset, 0, false);
                    if offset > 0 {
                        canvas.blit(&layer.picture, offset - width, 0, false);
                    }
                }
                if let Some(kind) = kind {
                    particles::draw(canvas, *kind, time);
                }
            }
        }
    }
}

fn resize(source: &Canvas, width: i32, height: i32) -> Canvas {
    let mut out = Canvas::new(width, height);
    for y in 0..out.height {
        for x in 0..out.width {
            out.put(x, y, source.get(x * source.width / out.width, y * source.height / out.height));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{color::Rgba, render::image::save_png, theme::{BUILTIN, Layer}};

    #[test]
    fn scrolls_layers() {
        let temp = tempfile::tempdir().unwrap();
        let mut picture = Canvas::new(8, 4);
        picture.rect(0, 0, 2, 4, Rgba::rgb(0xff0000));
        save_png(&picture, &temp.path().join("a.png")).unwrap();
        let mut theme = Theme::parse(BUILTIN[0].1, temp.path()).unwrap();
        theme.wallpaper = WallpaperSpec::Layers {
            layers: vec![Layer { image: "a.png".into(), scroll: 1.0, sway: 0.0 }],
            particles: None,
        };
        let animation = Animation::load(&theme).unwrap().unwrap();
        let mut frame = Canvas::new(8, 4);
        animation.draw(&mut frame, 7.0);
        // Scrolled by 7, so the stripe wraps around both edges.
        assert_eq!((frame.get(7, 0).0, frame.get(0, 0).0, frame.get(3, 0).3), (255, 255, 0));
    }
}
