//! A widget that shows a [`Canvas`] scaled with hard pixel edges.

use gtk4::{gdk, glib, graphene, gsk, prelude::*, subclass::prelude::*};

use crate::render::Canvas;

mod imp {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[derive(Default)]
    pub struct PixelView {
        pub texture: RefCell<Option<gdk::MemoryTexture>>,
        pub natural: Cell<(i32, i32)>,
        /// Fill the whole allocation, cropping, instead of keeping every pixel visible.
        pub cover: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PixelView {
        const NAME: &'static str = "LdePixelView";
        type Type = super::PixelView;
        type ParentType = gtk4::Widget;
    }

    impl ObjectImpl for PixelView {}

    impl WidgetImpl for PixelView {
        fn measure(&self, orientation: gtk4::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            let (width, height) = self.natural.get();
            let size = if orientation == gtk4::Orientation::Horizontal { width } else { height };
            (0, size, -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk4::Snapshot) {
            let Some(texture) = self.texture.borrow().clone() else {
                return;
            };
            let widget = self.obj();
            let (width, height) = (widget.width() as f32, widget.height() as f32);
            let (tw, th) = (texture.width() as f32, texture.height() as f32);
            let scale = if self.cover.get() {
                (width / tw).max(height / th)
            } else {
                (width / tw).min(height / th)
            };
            let bounds = graphene::Rect::new(
                (width - tw * scale) / 2.0,
                (height - th * scale) / 2.0,
                tw * scale,
                th * scale,
            );
            snapshot.push_clip(&graphene::Rect::new(0.0, 0.0, width, height));
            snapshot.append_scaled_texture(&texture, gsk::ScalingFilter::Nearest, &bounds);
            snapshot.pop();
        }
    }
}

glib::wrapper! {
    pub struct PixelView(ObjectSubclass<imp::PixelView>)
        @extends gtk4::Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget;
}

impl PixelView {
    pub fn new(width: i32, height: i32, cover: bool) -> Self {
        let view: Self = glib::Object::new();
        view.imp().natural.set((width, height));
        view.imp().cover.set(cover);
        view
    }

    pub fn show(&self, canvas: &Canvas) {
        let texture = gdk::MemoryTexture::new(
            canvas.width,
            canvas.height,
            gdk::MemoryFormat::R8g8b8a8,
            &glib::Bytes::from(&canvas.pixels),
            canvas.width as usize * 4,
        );
        self.imp().texture.replace(Some(texture));
        self.queue_draw();
    }
}

/// Runs `tick` repeatedly for as long as `widget` is alive.
pub fn animate<W: IsA<gtk4::Widget>>(
    widget: &W,
    every: std::time::Duration,
    mut tick: impl FnMut(&W) + 'static,
) {
    let weak = widget.downgrade();
    glib::timeout_add_local(every, move || match weak.upgrade() {
        Some(widget) => {
            tick(&widget);
            glib::ControlFlow::Continue
        }
        None => glib::ControlFlow::Break,
    });
}
