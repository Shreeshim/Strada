// SPDX-License-Identifier: MIT

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gtk::prelude::*;

use super::{PreviewDrawer, PreviewState};

/// An independent top-level window. Its placement and resizing are managed
/// by the desktop compositor, including on Wayland.
pub(super) struct Panel {
    window: gtk::Window,
}

impl Panel {
    fn new(state: &Rc<PreviewState>) -> Self {
        let window = gtk::Window::builder()
            .title("Strada Preview")
            .default_width(560)
            .default_height(440)
            .resizable(true)
            .build();
        Self::keep_browser_focus(&window, state);
        if let Some(keys) = state.window_keys.get() {
            window.add_controller(keys.clone());
        }
        let weak = Rc::downgrade(state);
        window.connect_close_request(move |_| {
            if let Some(state) = weak.upgrade() {
                state.close();
            }
            glib::Propagation::Stop
        });
        Self { window }
    }

    fn keep_browser_focus(window: &gtk::Window, state: &Rc<PreviewState>) {
        let opened = Rc::new(Cell::new(None));
        let pending = opened.clone();
        window.connect_map(move |_| pending.set(Some(Instant::now())));
        let weak = Rc::downgrade(state);
        window.connect_is_active_notify(move |preview| {
            if !preview.is_active() {
                preview.set_transient_for(None::<&gtk::Window>);
                return;
            }
            // Only return the initial activation. A later click may be for
            // typing in Find or in a password field inside the preview.
            if !preview.is_mapped()
                || !opened
                    .take()
                    .is_some_and(|time| time.elapsed() < Duration::from_secs(1))
            {
                return;
            }
            let Some(state) = weak.upgrade() else {
                return;
            };
            state.return_browser_focus(preview);
        });
        window.connect_unmap(move |preview| preview.set_transient_for(None::<&gtk::Window>));
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.window.destroy();
    }
}

impl PreviewDrawer {
    /// The full browser uses a separate window for every preview entry point.
    /// Embedded file choosers keep their own preview layout.
    pub(in crate::ui) fn use_preview_window(&self, keys: gtk::EventControllerKey) {
        if self.state.split.borrow().is_none() || self.state.window_keys.set(keys).is_err() {
            return;
        }
        let action = self.state.enabled_action.clone();
        let preferences = crate::ui::preferences::PreferenceManager::shared();
        preferences.bind_preference(
            &self.state.pane,
            crate::ui::preferences::PreferenceManager::single_click_previews,
            move |_, enabled| action.set_enabled(enabled),
        );
        // Let dragging the file name move the window just like its title bar.
        let heading = &self.state.header_handle;
        if let Some(row) = heading.parent().and_downcast::<gtk::Box>() {
            let handle = gtk::WindowHandle::new();
            handle.set_hexpand(true);
            row.remove(heading);
            handle.set_child(Some(heading));
            row.prepend(&handle);
        }
    }
}

impl PreviewState {
    pub(super) fn return_browser_focus(&self, preview: &gtk::Window) {
        let browser = self
            .split
            .borrow()
            .as_ref()
            .and_then(|split| split.root())
            .and_downcast::<gtk::Window>();
        if let Some(browser) = browser.filter(|browser| browser.is_mapped()) {
            // GNOME raises a window when focusing it. Keep the preview above
            // the browser just for this handoff, then unlink it.
            preview.set_transient_for(Some(&browser));
            browser.present();
            // A compositor may decline activation. Never leave the windows
            // linked if no focus notification follows.
            let weak = preview.downgrade();
            gtk::glib::timeout_add_local_once(Duration::from_millis(400), move || {
                if let Some(preview) = weak.upgrade()
                    && preview.transient_for().is_some()
                {
                    preview.set_transient_for(None::<&gtk::Window>);
                }
            });
        }
    }

    pub(super) fn open_window_if_configured(self: &Rc<Self>) {
        if self.window_keys.get().is_some() && !self.floating.get() {
            self.attach_floating_panel();
        }
    }

    pub(super) fn attach_floating_panel(self: &Rc<Self>) -> bool {
        let Some(split) = self.split.borrow().clone() else {
            return false;
        };
        if self.floating.replace(true) {
            return true;
        }
        self.sizing.close();
        self.animation_generation
            .set(self.animation_generation.get().saturating_add(1));
        self.animating.set(false);
        split.set_end_child(None::<&gtk::Widget>);
        self.resize_grip.set_visible(false);
        self.slot.set_width_request(0);
        self.slot.set_vexpand(true);
        let window = self
            .floating_panel
            .borrow_mut()
            .get_or_insert_with(|| Panel::new(self))
            .window
            .clone();
        if let Some(browser) = split.root().and_downcast::<gtk::Window>()
            && browser.width() > 0
            && browser.height() > 0
        {
            window.set_default_size(browser.width() * 4 / 5, browser.height() * 4 / 5);
        }
        window.set_child(Some(&self.slot));
        window.set_visible(true);
        true
    }

    pub(super) fn detach_floating_panel(&self) {
        if let Some(panel) = self.floating_panel.borrow().as_ref() {
            panel.window.set_visible(false);
            panel.window.set_child(None::<&gtk::Widget>);
        }
        self.resize_grip.set_visible(true);
        self.slot.set_vexpand(false);
        if let Some(split) = self.split.borrow().as_ref() {
            split.set_end_child(Some(&self.slot));
        }
        self.floating.set(false);
    }

    #[cfg(test)]
    pub(super) fn floating_window_for_test(&self) -> Option<gtk::Window> {
        self.floating_panel
            .borrow()
            .as_ref()
            .map(|panel| panel.window.clone())
    }
}
