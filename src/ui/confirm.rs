//! Floating menus and confirmations, shared by the windows.

use egui::{Color32, RichText};

/// Shows a floating popup at `pos`. Returns `true` when a click landed outside
/// it, unless `just_opened` says that click is the one that opened the popup.
pub(super) fn show_context_area(
    ctx: &egui::Context,
    id: &str,
    pos: egui::Pos2,
    just_opened: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> bool {
    let response = egui::Area::new(egui::Id::unique(id))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, add_contents);
        })
        .response;

    response.clicked_elsewhere() && !just_opened
}

/// Blocking confirmation for an action that cannot be undone. Answers as `show_confirm`.
pub(super) fn show_destructive_confirm(
    ctx: &egui::Context,
    title: &str,
    message: &str,
    warning: &str,
    confirm_label: &str,
    cancel_label: &str,
) -> Option<bool> {
    show_confirm(
        ctx,
        title,
        message,
        Some(warning),
        confirm_label,
        cancel_label,
    )
}

/// Blocking confirmation. A `warning` marks the action as destructive, with the red
/// that is kept for what deletes data. Returns `Some(true)` if confirmed,
/// `Some(false)` if cancelled (button, Esc or a click outside) and `None` while
/// unanswered.
pub(super) fn show_confirm(
    ctx: &egui::Context,
    title: &str,
    message: &str,
    warning: Option<&str>,
    confirm_label: &str,
    cancel_label: &str,
) -> Option<bool> {
    let modal = egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
        ui.set_width(460.0);
        if warning.is_some() {
            ui.label(
                RichText::new(format!("⚠ {title}"))
                    .heading()
                    .strong()
                    .color(Color32::from_rgb(230, 160, 40)),
            );
        } else {
            ui.label(RichText::new(title).heading().strong());
        }
        ui.add_space(8.0);
        ui.label(message);
        if let Some(warning) = warning {
            ui.add_space(4.0);
            ui.label(RichText::new(warning).strong().color(Color32::RED));
        }
        ui.add_space(12.0);

        ui.horizontal(|ui| {
            let cancel = ui.button(cancel_label);
            let confirm = if warning.is_some() {
                ui.add(
                    egui::Button::new(RichText::new(confirm_label).color(Color32::WHITE))
                        .fill(Color32::from_rgb(180, 40, 40)),
                )
            } else {
                ui.button(confirm_label)
            };
            // Keep focus on the safe choice, so a stray Enter cannot confirm.
            if !cancel.has_focus() && !confirm.has_focus() {
                cancel.request_focus();
            }

            if confirm.clicked() {
                Some(true)
            } else if cancel.clicked() {
                Some(false)
            } else {
                None
            }
        })
        .inner
    });

    if modal.inner.is_none() && modal.should_close() {
        Some(false)
    } else {
        modal.inner
    }
}

#[cfg(test)]
mod tests {
    use super::{show_confirm, show_context_area, show_destructive_confirm};
    use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

    const MENU_POS: Pos2 = Pos2::new(200.0, 200.0);
    const INSIDE: Pos2 = Pos2::new(215.0, 215.0);
    const OUTSIDE: Pos2 = Pos2::new(600.0, 500.0);

    struct FrameResult {
        dismissed: bool,
        button_clicked: bool,
    }

    /// One frame of an app whose central panel covers the window, as in `App::ui`.
    fn run_frame(ctx: &egui::Context, events: Vec<Event>, mut content: impl FnMut(&egui::Context)) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |_| {});
            let ctx = ui.ctx().clone();
            content(&ctx);
        });
        output.textures_delta.clear(); // Nothing renders them in a test.
    }

    fn frame(ctx: &egui::Context, events: Vec<Event>, just_opened: bool) -> FrameResult {
        let mut result = FrameResult {
            dismissed: false,
            button_clicked: false,
        };
        run_frame(ctx, events, |ctx| {
            let mut clicked = false;
            let dismissed = show_context_area(ctx, "test_menu", MENU_POS, just_opened, |ui| {
                clicked = ui.button("item").clicked();
            });
            result.dismissed |= dismissed;
            result.button_clicked |= clicked;
        });
        result
    }

    fn button_event(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    /// Moves to `pos`, then presses and releases `button`; returns the release frame.
    fn click(
        ctx: &egui::Context,
        pos: Pos2,
        button: PointerButton,
        just_opened: bool,
    ) -> FrameResult {
        frame(ctx, vec![Event::PointerMoved(pos)], false);
        frame(ctx, vec![button_event(pos, button, true)], false);
        frame(ctx, vec![button_event(pos, button, false)], just_opened)
    }

    fn open_menu() -> egui::Context {
        let ctx = egui::Context::default();
        for _ in 0..3 {
            frame(&ctx, vec![], false);
        }
        ctx
    }

    #[test]
    fn click_outside_over_central_panel_dismisses() {
        let ctx = open_menu();
        assert!(click(&ctx, OUTSIDE, PointerButton::Primary, false).dismissed);
    }

    #[test]
    fn right_click_outside_dismisses() {
        let ctx = open_menu();
        assert!(click(&ctx, OUTSIDE, PointerButton::Secondary, false).dismissed);
    }

    #[test]
    fn opening_click_does_not_dismiss() {
        let ctx = open_menu();
        assert!(!click(&ctx, OUTSIDE, PointerButton::Secondary, true).dismissed);
    }

    #[test]
    fn click_on_menu_item_is_delivered_and_does_not_dismiss() {
        let ctx = open_menu();
        let result = click(&ctx, INSIDE, PointerButton::Primary, false);
        assert!(result.button_clicked);
        assert!(!result.dismissed);
    }

    #[test]
    fn no_click_does_not_dismiss() {
        let ctx = open_menu();
        assert!(!frame(&ctx, vec![Event::PointerMoved(OUTSIDE)], false).dismissed);
    }

    fn confirm_frame(ctx: &egui::Context, events: Vec<Event>) -> Option<bool> {
        let mut answer = None;
        run_frame(ctx, events, |ctx| {
            let shown = show_destructive_confirm(ctx, "Warning", "Drop?", "Final.", "Yes", "No");
            answer = answer.or(shown);
        });
        answer
    }

    fn open_confirm() -> egui::Context {
        let ctx = egui::Context::default();
        for _ in 0..3 {
            assert_eq!(confirm_frame(&ctx, vec![]), None);
        }
        ctx
    }

    fn press(ctx: &egui::Context, key: Key) -> Option<bool> {
        let event = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let down = confirm_frame(ctx, vec![event(true)]);
        down.or(confirm_frame(ctx, vec![event(false)]))
    }

    #[test]
    fn confirm_stays_open_without_input() {
        let ctx = open_confirm();
        assert_eq!(
            confirm_frame(&ctx, vec![Event::PointerMoved(OUTSIDE)]),
            None
        );
    }

    #[test]
    fn enter_without_moving_focus_cancels() {
        let ctx = open_confirm();
        assert_eq!(press(&ctx, Key::Enter), Some(false));
    }

    #[test]
    fn escape_cancels() {
        let ctx = open_confirm();
        assert_eq!(press(&ctx, Key::Escape), Some(false));
    }

    #[test]
    fn click_outside_cancels() {
        let ctx = open_confirm();
        let pos = Pos2::new(10.0, 10.0);
        confirm_frame(&ctx, vec![Event::PointerMoved(pos)]);
        let press_event = button_event(pos, PointerButton::Primary, true);
        let release_event = button_event(pos, PointerButton::Primary, false);
        let down = confirm_frame(&ctx, vec![press_event]);
        assert_eq!(
            down.or(confirm_frame(&ctx, vec![release_event])),
            Some(false)
        );
    }

    #[test]
    fn only_explicitly_reaching_the_confirm_button_confirms() {
        let ctx = open_confirm();
        assert_eq!(press(&ctx, Key::Tab), None);
        assert_eq!(press(&ctx, Key::Enter), Some(true));
    }

    #[test]
    fn a_confirmation_without_warning_also_cancels_by_default() {
        for key in [Key::Enter, Key::Escape] {
            let ctx = egui::Context::default();
            let mut answer = None;
            let mut frame = |events| {
                run_frame(&ctx, events, |ctx| {
                    let shown = show_confirm(ctx, "Compact", "Compact?", None, "Yes", "No");
                    answer = answer.or(shown);
                });
            };
            for _ in 0..3 {
                frame(vec![]);
            }
            for pressed in [true, false] {
                frame(vec![Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }]);
            }
            assert_eq!(answer, Some(false), "{key:?}");
        }
    }
}
