// SPDX-License-Identifier: MIT

//! Zoom the existing texture within a clipped viewport. The player controls
//! and window requisition stay fixed, even during a pinch or a drag.
use std::{cell::Cell, rc::Rc, time::Duration};

use gtk::{gdk, glib, graphene, gsk, prelude::*, subclass::prelude::*};

use crate::{services::MediaPreviewSize, ui::media::DecodedMedia};

#[derive(Clone, Copy, Debug)]
struct View {
    scale: f64,
    x: f64,
    y: f64,
}

impl Default for View {
    fn default() -> Self {
        Self {
            scale: 1.0,
            x: 0.0,
            y: 0.0,
        }
    }
}

impl View {
    fn zoom(self, scale: f64, x: f64, y: f64) -> Self {
        let scale = scale.clamp(0.25, 16.0);
        let ratio = scale / self.scale;
        Self {
            scale,
            x: x - (x - self.x) * ratio,
            y: y - (y - self.y) * ratio,
        }
    }

    fn clamp(&mut self, width: f64, height: f64, aspect: f64) {
        let bounds = |span: f64, image: f64| ((image * self.scale - span) / 2.0).max(0.0);
        let dx = bounds(width, width.min(height * aspect));
        let dy = bounds(height, height.min(width / aspect));
        self.x = self.x.clamp(-dx, dx);
        self.y = self.y.clamp(-dy, dy);
    }
}

pub(super) fn video_size(
    widget: &gtk::Widget,
    width: i32,
    height: i32,
    zoom: f64,
) -> MediaPreviewSize {
    let software = widget
        .native()
        .and_then(|native| native.renderer())
        .is_some_and(|renderer| renderer.is::<gsk::CairoRenderer>());
    // Allow a little oversampling. The decoder also clamps to the source
    // dimensions and a 4K total pixel budget, including portrait footage.
    let limit = if software {
        1920
    } else {
        MediaPreviewSize::MAX_VIDEO_EDGE
    };
    let factor = f64::from(widget.scale_factor()) * zoom.max(1.0) * 1.25;
    let pixels = |n: i32| ((f64::from(n) * factor).ceil() as i32).min(limit);
    MediaPreviewSize::video(pixels(width), pixels(height))
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct ZoomLayout {
        pub(super) view: Cell<View>,
        pub(super) pointer: Cell<Option<(f64, f64)>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ZoomLayout {
        const NAME: &'static str = "StrataPreviewZoomLayout";
        type Type = super::ZoomLayout;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for ZoomLayout {}

    impl LayoutManagerImpl for ZoomLayout {
        fn measure(&self, _: &gtk::Widget, _: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            (0, 0, -1, -1)
        }

        fn allocate(&self, widget: &gtk::Widget, width: i32, height: i32, _: i32) {
            let Some(picture) = widget.first_child().and_downcast::<gtk::Picture>() else {
                return;
            };
            let mut view = self.view.get();
            if let Some(source) = picture.paintable() {
                let aspect = source.intrinsic_aspect_ratio();
                if aspect > 0.0 {
                    view.clamp(width.into(), height.into(), aspect);
                    self.view.set(view);
                }
                if width > 0
                    && height > 0
                    && let Some(media) = source.downcast_ref::<DecodedMedia>()
                {
                    media.resize(video_size(widget, width, height, view.scale));
                }
            }
            let shift = |n: i32, pan: f64| (f64::from(n) * (1.0 - view.scale) / 2.0 + pan) as f32;
            let scale = view.scale as f32;
            let transform = gsk::Transform::new()
                .translate(&graphene::Point::new(
                    shift(width, view.x),
                    shift(height, view.y),
                ))
                .scale(scale, scale);
            picture.allocate(width, height, -1, Some(transform));
        }
    }
}

glib::wrapper! {
    pub struct ZoomLayout(ObjectSubclass<imp::ZoomLayout>) @extends gtk::LayoutManager;
}

impl ZoomLayout {
    fn update(&self, view: View) {
        self.imp().view.set(view);
        if let Some(widget) = self.widget() {
            widget.set_cursor_from_name((view.scale > 1.0).then_some("grab"));
            widget.queue_allocate();
        }
    }

    fn zoom_at(&self, scale: f64, point: Option<(f64, f64)>) {
        let Some(widget) = self.widget() else { return };
        let (x, y) = point.map_or((0.0, 0.0), |(x, y)| {
            (
                x - f64::from(widget.width()) / 2.0,
                y - f64::from(widget.height()) / 2.0,
            )
        });
        self.update(self.imp().view.get().zoom(scale, x, y));
    }

    fn install_zoom(&self, area: &gtk::Box, state: &Rc<super::PreviewState>) {
        let motion = gtk::EventControllerMotion::new();
        let layout = self.clone();
        motion.connect_motion(move |_, x, y| layout.imp().pointer.set(Some((x, y))));
        let layout = self.clone();
        motion.connect_leave(move |_| layout.imp().pointer.set(None));
        area.add_controller(motion);

        let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
        let layout = self.clone();
        wheel.connect_scroll(move |controller, _, dy| {
            let rate = if controller.unit() == gdk::ScrollUnit::Surface {
                0.006
            } else {
                0.18
            };
            let scale = layout.imp().view.get().scale * (-dy * rate).exp();
            layout.zoom_at(scale, layout.imp().pointer.get());
            glib::Propagation::Stop
        });
        area.add_controller(wheel);

        let pinch = gtk::GestureZoom::new();
        pinch.set_propagation_phase(gtk::PropagationPhase::Capture);
        let layout = self.clone();
        let start = Rc::new(Cell::new(1.0));
        let initial = start.clone();
        pinch.connect_begin(move |gesture, _| {
            initial.set(layout.imp().view.get().scale);
            gesture.set_state(gtk::EventSequenceState::Claimed);
        });
        let layout = self.clone();
        pinch.connect_scale_changed(move |gesture, delta| {
            layout.zoom_at(start.get() * delta, gesture.bounding_box_center());
        });
        keep_browser_focus(&pinch, state);
        area.add_controller(pinch);
    }

    fn install_pan(&self, area: &gtk::Box, state: &Rc<super::PreviewState>) {
        let drag = gtk::GestureDrag::new();
        drag.set_propagation_phase(gtk::PropagationPhase::Capture);
        let origin = Rc::new(Cell::new(View::default()));
        let initial = origin.clone();
        let layout = self.clone();
        drag.connect_drag_begin(move |_, _, _| initial.set(layout.imp().view.get()));
        let layout = self.clone();
        drag.connect_drag_update(move |gesture, dx, dy| {
            let mut view = origin.get();
            if view.scale <= 1.0 || dx.hypot(dy) < 4.0 {
                return;
            }
            gesture.set_state(gtk::EventSequenceState::Claimed);
            view.x += dx;
            view.y += dy;
            layout.update(view);
            if let Some(widget) = gesture.widget() {
                widget.set_cursor_from_name(Some("grabbing"));
            }
        });
        let layout = self.clone();
        drag.connect_drag_end(move |_, _, _| layout.update(layout.imp().view.get()));
        keep_browser_focus(&drag, state);
        area.add_controller(drag);
    }
}

fn keep_browser_focus(gesture: &impl IsA<gtk::Gesture>, state: &Rc<super::PreviewState>) {
    let weak = Rc::downgrade(state);
    // Wayland requires a live input serial. Request the handoff while the
    // fingers are still down, once GNOME has activated the preview.
    gesture.as_ref().connect_update(move |gesture, _| {
        if let Some(state) = weak.upgrade() {
            return_browser_focus(&state, &gesture.widget());
        }
    });
}

fn return_browser_focus(state: &super::PreviewState, widget: &Option<gtk::Widget>) {
    if state.floating.get()
        && let Some(preview) = widget
            .as_ref()
            .and_then(|widget| widget.root())
            .and_downcast::<gtk::Window>()
        && preview.transient_for().is_none()
        && preview.is_active()
        && preview.is_mapped()
    {
        state.return_browser_focus(&preview);
    }
}

pub(super) fn install_media_click(
    picture: &gtk::Picture,
    state: &Rc<super::PreviewState>,
    play: Option<Rc<dyn Fn()>>,
) {
    let click = gtk::GestureClick::new();
    click.set_button(gdk::BUTTON_PRIMARY);
    let layout = picture
        .parent()
        .and_then(|parent| parent.layout_manager())
        .and_downcast::<ZoomLayout>();
    let Some(layout) = layout else {
        if let Some(play) = play {
            click.connect_released(move |_, _, _, _| play());
            picture.add_controller(click);
        }
        return;
    };

    let pending = Rc::new(Cell::new(None::<glib::SourceId>));
    let cancel = {
        let pending = pending.clone();
        move || {
            if let Some(timer) = pending.take() {
                timer.remove();
            }
        }
    };
    let weak = Rc::downgrade(state);
    let cancel_play = cancel.clone();
    click.connect_pressed(move |gesture, count, _, _| {
        if count >= 2 {
            cancel_play();
            if let Some(state) = weak.upgrade() {
                return_browser_focus(&state, &gesture.widget());
            }
        }
    });
    let layout = layout.downgrade();
    click.connect_released(move |gesture, count, _, _| {
        if count == 2 {
            if let Some(layout) = layout.upgrade() {
                layout.update(View::default());
            }
        } else if count == 1
            && let Some(play) = play.clone()
        {
            let Some(picture) = gesture.widget() else {
                return;
            };
            // Let GTK resolve a double click before changing playback.
            let delay =
                Duration::from_millis(picture.settings().gtk_double_click_time().max(0) as u64);
            let pending_play = pending.clone();
            let picture = picture.downgrade();
            let timer = glib::timeout_add_local_once(delay, move || {
                pending_play.take();
                if picture.upgrade().is_some_and(|picture| picture.is_mapped()) {
                    play();
                }
            });
            if let Some(previous) = pending.replace(Some(timer)) {
                previous.remove();
            }
        }
    });
    picture.connect_paintable_notify(move |_| cancel());
    picture.add_controller(click);
}

pub(super) fn viewport(picture: &gtk::Picture, state: &Rc<super::PreviewState>) -> gtk::Box {
    let area = gtk::Box::new(gtk::Orientation::Vertical, 0);
    area.set_overflow(gtk::Overflow::Hidden);
    area.set_hexpand(true);
    area.set_vexpand(true);
    picture.set_cursor_from_name(None);
    let layout: ZoomLayout = glib::Object::new();
    area.set_layout_manager(Some(layout.clone()));
    area.append(picture);
    layout.install_zoom(&area, state);
    layout.install_pan(&area, state);
    picture.connect_paintable_notify(move |_| layout.update(View::default()));
    area
}

#[test]
fn media_zoom_preserves_anchor_and_clamps_pan_to_visible_content() {
    let mut view = View::default().zoom(2.0, 120.0, -20.0);
    assert_eq!((view.x, view.y), (-120.0, 20.0));
    view.x = 999.0;
    view.y = -999.0;
    view.clamp(800.0, 600.0, 2.0);
    assert_eq!((view.x, view.y), (400.0, -100.0));
    view = view.zoom(1.0, 0.0, 0.0);
    view.clamp(800.0, 600.0, 2.0);
    assert_eq!((view.x, view.y), (0.0, 0.0));
}
