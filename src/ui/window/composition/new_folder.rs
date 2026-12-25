// SPDX-License-Identifier: MIT

use std::rc::Rc;

use gtk::prelude::*;

use crate::{
    assets::icons,
    i18n::tr,
    model::Location,
    ui::{
        accessibility,
        browser::BrowserView,
        controls::{form_entry, form_error_label, form_label, modal_layout, set_form_field_error},
        modal::{
            ModalHost, close_on_escape, dismiss_modal_layer, modal_layer,
            remember_modal_focus_for_listing, show_error_dialog, submit_on_enter,
        },
    },
};

pub(super) fn button(window: &gtk::ApplicationWindow, browser: &BrowserView) -> gtk::Button {
    let label = tr("New Folder");
    let button = super::layout::header_action(icons::FOLDER_PLUS, &label);
    button.add_css_class("toolbar-new-folder");
    accessibility::set_label(&button, &label);
    let window = window.downgrade();
    let browser = browser.downgrade();
    button.connect_clicked(move |_| {
        let (Some(window), Some(browser)) = (window.upgrade(), browser.upgrade()) else {
            return;
        };
        if super::super::foreign_modal_visible(&window, None) || browser.inline_edit_is_open() {
            return;
        }
        if let Some(destination) = browser.new_folder_destination() {
            show(&browser, destination);
        } else {
            let title = tr("New Folder");
            show_error_dialog(&browser.overlay(), &title, &tr("Can’t create items here"));
        }
    });
    button
}

fn show(browser: &BrowserView, destination: Location) {
    let Some(ModalHost {
        overlay,
        blurred_root,
    }) = ModalHost::blurred_for(&browser.widget())
    else {
        return;
    };
    let layout = modal_layout(
        icons::FOLDER_PLUS,
        &tr("New Folder"),
        &destination.display_path(),
        &tr("OK"),
    );
    let name = form_entry();
    name.add_css_class("new-folder-name");
    name.set_text(&tr("new folder"));
    let label = form_label(&tr("Name"));
    accessibility::set_labelled_by(&name, &[label.upcast_ref()]);
    layout.body.append(&label);
    layout.body.append(&name);
    let error = form_error_label();
    layout.body.append(&error);

    let layer = modal_layer(&layout.content, &overlay, blurred_root.clone(), None);
    remember_modal_focus_for_listing(&layer, &overlay);
    overlay.add_overlay(&layer);
    let dismiss = {
        let layer = layer.downgrade();
        let overlay = overlay.downgrade();
        let root = blurred_root.as_ref().map(|root| root.downgrade());
        Rc::new(move || {
            if let (Some(layer), Some(overlay)) = (layer.upgrade(), overlay.upgrade()) {
                layer.grab_focus();
                let root = root.as_ref().and_then(|root| root.upgrade());
                dismiss_modal_layer(&layer, &overlay, root.as_ref());
            }
        })
    };
    for button in [&layout.close, &layout.cancel] {
        let dismiss = dismiss.clone();
        button.connect_clicked(move |_| dismiss());
    }
    let cancel = dismiss.clone();
    close_on_escape(&layer, move || cancel());
    submit_on_enter(&layout.body, &layout.confirm);

    let weak_browser = Rc::downgrade(&browser.browser());
    let name_field = name.downgrade();
    layout.confirm.connect_clicked(move |_| {
        let (Some(browser), Some(field)) = (weak_browser.upgrade(), name_field.upgrade()) else {
            return;
        };
        let name = field.text();
        if let Err(message) = crate::services::validate_basename(&name) {
            set_form_field_error(&field, &error, Some(message));
            field.grab_focus();
            return;
        }
        dismiss();
        browser.create_exact_entry(destination.clone(), name.to_string(), true);
    });
    name.grab_focus();
    name.select_region(0, -1);
}
