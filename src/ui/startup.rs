//! Start of the application: preferences, theme and icon.

use std::path::Path;

use crate::app::{App, AppTheme};
use crate::i18n;

use super::{style, Gui};

impl Gui {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        // The preferences live in the current folder.
        let mut app = App::load(Path::new(""));

        let mut visuals = if app.settings.theme == AppTheme::Dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.override_text_color = None;
        cc.egui_ctx.set_visuals(visuals);
        style::apply(&cc.egui_ctx);
        cc.egui_ctx.set_fonts(egui::FontDefinitions::default());

        let about_icon = {
            let bytes = include_bytes!("../../Assets/Icons/icon.png");
            image::load_from_memory(bytes).ok().map(|img| {
                let rgba = img.into_rgba8();
                let (w, h) = rgba.dimensions();
                let color_image =
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                cc.egui_ctx
                    .load_texture("about_icon", color_image, egui::TextureOptions::LINEAR)
            })
        };

        app.sql_input = format!(
            "-- {}\nSELECT * FROM sqlite_master;",
            i18n::get(&app.settings.language).sql_hint
        );
        Self {
            app,
            erd_window: None,
            tree_ctx_row: None,
            sidebar_ctx_table: None,
            ctx_menu_just_opened: false,
            toast: None,
            show_about: false,
            about_icon,
        }
    }
}
