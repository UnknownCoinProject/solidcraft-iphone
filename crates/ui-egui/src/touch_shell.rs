//! Touch-first app chrome for narrow native screens.

use egui::{Align, Button, Id, Layout, Rect, vec2};

use crate::{SolveApp, theme::Tokens};

const BAR_HEIGHT: f32 = 56.0;
const DOCK_HEIGHT: f32 = 64.0;
const HIT_SIZE: f32 = 44.0;
const GUTTER: f32 = 8.0;

pub(crate) fn top_bar(app: &mut SolveApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let labels = [
        app.tr("ui.start_page").to_string(),
        app.tr("ui.browser_title").to_string(),
        app.tr("ui.history_title").to_string(),
        app.tr_label("Fit").to_owned(),
        app.tr_label("Search").to_owned(),
    ];
    egui::Panel::top("sc_touch_top_bar").exact_size(BAR_HEIGHT).show_separator_line(false).frame(egui::Frame::NONE.fill(t.app_bar)).show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
        let width = ((ui.available_width() - 16.0) / 5.0).max(HIT_SIZE);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            if button(ui, &labels[0], "touch:home", width).clicked() {
                app.home.show(app.session.revision);
            }
            if button(ui, &labels[1], "touch:tree", width).clicked() {
                app.ui.show_browser = !app.ui.show_browser;
                if app.ui.show_browser {
                    app.ui.show_timeline = false;
                }
            }
            if button(ui, &labels[2], "touch:steps", width).clicked() {
                app.ui.show_timeline = !app.ui.show_timeline;
                if app.ui.show_timeline {
                    app.ui.show_browser = false;
                }
            }
            if button(ui, &labels[3], "touch:fit", width).clicked() {
                app.animate_view("fit");
            }
            if button(ui, &labels[4], "touch:find", width).clicked() {
                app.start("ui.palette");
            }
        });
    });
}

pub(crate) fn tool_dock(app: &mut SolveApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let labels = ["Sketch", "Extrude", "Undo", "More"].map(|label| app.tr_label(label).to_owned());
    egui::Panel::bottom("sc_touch_tool_dock").exact_size(DOCK_HEIGHT).show_separator_line(true).frame(egui::Frame::NONE.fill(t.panel)).show(
        ui,
        |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            let width = ((ui.available_width() - 24.0) / 4.0).max(HIT_SIZE);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                if button(ui, &labels[0], "touch:dock:sketch", width).clicked() {
                    app.start("sketch.create");
                }
                if button(ui, &labels[1], "touch:dock:extrude", width).clicked() {
                    app.start("solid.extrude");
                }
                if button(ui, &labels[2], "touch:dock:undo", width).clicked() {
                    app.start("edit.undo");
                }
                if button(ui, &labels[3], "touch:dock:tools", width).clicked() {
                    app.start("ui.palette");
                }
            });
        },
    );
}

pub(crate) fn history_rect(available: Rect) -> Rect {
    if !available.is_finite() || !available.is_positive() {
        return Rect::NOTHING;
    }
    let rect = available.shrink(GUTTER);
    if rect.width() < 200.0 || rect.height() < 180.0 { Rect::NOTHING } else { rect }
}

pub(crate) fn history_drawer(app: &mut SolveApp, ctx: &egui::Context, rect: Rect) {
    if !rect.is_finite() || !rect.is_positive() {
        return;
    }
    let t = Tokens::get();
    let frame = crate::frame::shell_card(t.panel).inner_margin(10);
    let margin = frame.total_margin().sum();
    let inner_width = (rect.width() - margin.x).max(1.0);
    let inner_height = (rect.height() - margin.y).max(1.0);
    egui::Area::new(Id::new("sc_touch_history_drawer")).fixed_pos(rect.min).order(egui::Order::Foreground).show(ctx, |ui| {
        ui.set_min_size(rect.size());
        ui.set_max_size(rect.size());
        frame.show(ui, |ui| {
            ui.set_width(inner_width);
            ui.set_max_height(inner_height);
            ui.set_clip_rect(rect.shrink(10.0));
            crate::timeline_left::left_timeline(app, ui);
        });
    });
}

fn button(ui: &mut egui::Ui, label: &str, name: &str, width: f32) -> egui::Response {
    let response = ui.add_sized(vec2(width, HIT_SIZE), Button::new(label));
    crate::scenario::publish_handle(name, response.rect.center());
    crate::scenario::publish_rect(name, response.rect);
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::Harness;
    use serde_json::json;

    #[test]
    fn drawer_buttons_are_touch_sized_and_exclusive() {
        let mut h = Harness::new();
        h.app.enable_touch_shell();
        h.app.ui.show_browser = false;
        h.app.ui.show_timeline = false;
        h.settle();

        let tree = crate::scenario::handle_at("touch:tree").expect("touch tree button");
        let tree_rect = crate::scenario::rect_of("touch:tree").expect("touch tree bounds");
        assert!(tree_rect.width() >= HIT_SIZE && tree_rect.height() >= HIT_SIZE);
        h.call("ui.click", json!({"x":tree.x,"y":tree.y}));
        assert!(h.app.ui.show_browser);
        assert!(!h.app.ui.show_timeline);

        let steps = crate::scenario::handle_at("touch:steps").expect("touch steps button");
        h.call("ui.click", json!({"x":steps.x,"y":steps.y}));
        assert!(!h.app.ui.show_browser);
        assert!(h.app.ui.show_timeline);
    }

    #[test]
    fn touch_dock_starts_existing_interactive_commands() {
        let mut h = Harness::new();
        h.app.enable_touch_shell();
        h.settle();
        let sketch = crate::scenario::handle_at("touch:dock:sketch").expect("sketch dock button");
        h.call("ui.click", json!({"x":sketch.x,"y":sketch.y}));
        assert!(h.app.dialog.is_some() || h.app.tool.is_some());
    }
}
