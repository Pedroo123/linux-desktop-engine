//! A widget that plays a theme's moving wallpaper.

use std::{rc::Rc, time::Duration};

use gtk4::{gdk, gdk_pixbuf, prelude::*};

use super::pixel::{PixelView, animate};
use crate::{
    render::{Canvas, wallpaper::Animation},
    theme::{Theme, WallpaperSpec},
};

const FRAME: Duration = Duration::from_millis(80);

/// `paused` is asked before each frame, so hidden wallpapers cost nothing.
pub fn widget(theme: &Theme, paused: impl Fn() -> bool + 'static) -> gtk4::Widget {
    if let WallpaperSpec::Video { path } = &theme.wallpaper {
        return video(&theme.asset(path), Rc::new(paused));
    }
    match Animation::load(theme) {
        Ok(Some(animation)) => {
            let (width, height) = animation.size();
            let view = PixelView::new(width, height, true);
            view.set_hexpand(true);
            view.set_vexpand(true);
            let mut canvas = Canvas::new(width, height);
            animation.draw(&mut canvas, 0.0);
            view.show(&canvas);
            let start = std::time::Instant::now();
            animate(&view, FRAME, move |view| {
                if view.is_mapped() && !paused() {
                    animation.draw(&mut canvas, start.elapsed().as_secs_f32());
                    view.show(&canvas);
                }
            });
            view.upcast()
        }
        result => {
            if let Err(error) = result {
                eprintln!("wallpaper of theme {:?} cannot be loaded: {error}", theme.id);
            }
            gtk4::Box::new(gtk4::Orientation::Vertical, 0).upcast()
        }
    }
}

fn video(path: &std::path::Path, paused: Rc<dyn Fn() -> bool>) -> gtk4::Widget {
    let picture = gtk4::Picture::new();
    picture.set_content_fit(gtk4::ContentFit::Cover);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    let is_gif = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("gif"));
    if is_gif {
        match gdk_pixbuf::PixbufAnimation::from_file(path) {
            Ok(animation) => {
                let frames = animation.iter(None);
                picture.set_paintable(Some(&gdk::Texture::for_pixbuf(&frames.pixbuf())));
                animate(&picture, FRAME, move |picture| {
                    if picture.is_mapped()
                        && !paused()
                        && frames.advance(std::time::SystemTime::now())
                    {
                        picture.set_paintable(Some(&gdk::Texture::for_pixbuf(&frames.pixbuf())));
                    }
                });
            }
            Err(error) => eprintln!("cannot play {}: {error}", path.display()),
        }
    } else {
        let media = gtk4::MediaFile::for_filename(path);
        media.set_loop(true);
        media.set_muted(true);
        media.play();
        picture.set_paintable(Some(&media));
        media.connect_error_notify(|media| {
            if let Some(error) = media.error() {
                eprintln!("cannot play wallpaper video: {error}");
            }
        });
        animate(&picture, Duration::from_secs(1), move |_| {
            let pause = paused();
            if pause == media.is_playing() {
                if pause { media.pause() } else { media.play() }
            }
        });
    }
    picture.upcast()
}
