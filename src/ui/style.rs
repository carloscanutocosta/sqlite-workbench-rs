//! Sizes of the interface: text styles and what depends on them.

use egui::{Context, FontFamily, FontId, TextStyle};

pub const SIDEBAR_WIDTH: f32 = 250.0;
/// Height of a data row, tall enough for a 24 px target (WCAG 2.5.8).
pub const ROW_HEIGHT: f32 = 26.0;
pub const HEADER_HEIGHT: f32 = 28.0;
/// Smallest clickable target (WCAG 2.5.8).
pub const MIN_TARGET: f32 = 24.0;

/// Sets the text sizes of both themes. Every text takes its size from these styles.
pub fn apply(ctx: &Context) {
    use FontFamily::{Monospace, Proportional};

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::new(12.0, Proportional)),
            (TextStyle::Body, FontId::new(16.0, Proportional)),
            (TextStyle::Button, FontId::new(16.0, Proportional)),
            (TextStyle::Heading, FontId::new(20.0, Proportional)),
            (TextStyle::Monospace, FontId::new(15.0, Monospace)),
        ]
        .into();
        style.spacing.interact_size.y = MIN_TARGET;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_themes_have_a_readable_body_and_no_text_below_12() {
        let ctx = Context::default();
        apply(&ctx);

        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            let style = ctx.style_of(theme);
            assert_eq!(style.text_styles[&TextStyle::Body].size, 16.0);
            assert!(style.text_styles.values().all(|font| font.size >= 12.0));
        }
    }
}
