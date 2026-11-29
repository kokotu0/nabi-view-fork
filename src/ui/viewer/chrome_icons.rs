use super::{
    ACCENT, HOVER, INK, MUTED, NARROW_WIDTH, SELECTION_FILL, TOUCH_TARGET, egui, focus_ring, tr,
};

/// Add the icon and title in the current reading direction.
pub(super) fn heading(ui: &mut egui::Ui, icon: &str, text: egui::RichText) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(28., 24.), egui::Sense::hover());
    paint(ui.painter(), rect.center(), icon, INK, false);
    ui.heading(text.color(MUTED));
}

pub(super) fn button(ui: &mut egui::Ui, name: &str, label: &str, active: bool) -> egui::Response {
    button_with_shortcut(ui, name, label, active, "")
}

pub(super) fn button_with_shortcut(
    ui: &mut egui::Ui,
    name: &str,
    label: &str,
    active: bool,
    keys: &str,
) -> egui::Response {
    let size = size(ui);
    sized_button(ui, name, label, active, keys, size)
}

/// Toolbar button edge: phone touch targets, otherwise compact desktop icons.
pub(super) fn size(ui: &egui::Ui) -> f32 {
    if crate::app::is_mobile() {
        TOUCH_TARGET
    } else if ui.ctx().viewport_rect().width() < NARROW_WIDTH {
        28.
    } else {
        32.
    }
}

pub(super) fn sized_button(
    ui: &mut egui::Ui,
    name: &str,
    label: &str,
    active: bool,
    keys: &str,
    size: f32,
) -> egui::Response {
    let (_, rect) = ui.allocate_space(egui::Vec2::splat(size));
    let response = ui.interact(
        rect,
        egui::Id::unique((
            "titlebar",
            if name.starts_with("spread") {
                "spread"
            } else if name.starts_with("orientation") {
                "orientation"
            } else {
                name
            },
        )),
        egui::Sense::click(),
    );
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, tr(label)));
    let painter = ui.painter();
    let color = match (active, name) {
        (true, "pin") => INK,
        (true, _) => ACCENT,
        (false, _) => MUTED,
    };
    if active || response.hovered() || response.has_focus() {
        painter.rect_filled(
            rect,
            6.,
            if active && name != "pin" {
                SELECTION_FILL
            } else {
                HOVER
            },
        );
    }
    if response.has_focus() {
        focus_ring(painter, rect);
    }
    paint(painter, rect.center(), name, color, active);
    tooltip(response, label, keys)
}

pub(super) fn tooltip(response: egui::Response, label: &str, keys: &str) -> egui::Response {
    response.on_hover_ui(|ui| {
        widen_tooltip(ui);
        ui.label(tr(label));
        if !keys.is_empty() {
            ui.label(egui::RichText::new(keys).size(11.).weak());
        }
    })
}

/// Plain-text tooltip that stays on one line while the screen has room.
pub(super) trait HoverText {
    fn hover_text(self, text: impl AsRef<str>) -> Self;
}

impl HoverText for egui::Response {
    fn hover_text(self, text: impl AsRef<str>) -> Self {
        self.on_hover_ui(|ui| {
            widen_tooltip(ui);
            ui.label(text.as_ref());
        })
    }
}

/// egui wraps tooltip text at the size the tooltip had last time, so a
/// tooltip that was once laid out narrow keeps wrapping even short labels.
/// Let it grow up to the screen width instead; longer text still wraps.
fn widen_tooltip(ui: &mut egui::Ui) {
    let margin = ui.style().spacing.menu_margin.sum().x + 16.;
    ui.set_max_width((ui.ctx().viewport_rect().width() - margin).clamp(80., 720.));
}

pub(super) fn paint(
    painter: &egui::Painter,
    c: egui::Pos2,
    name: &str,
    color: egui::Color32,
    active: bool,
) {
    let stroke = egui::Stroke::new(1.6_f32, color);
    let point = |x: f32, y: f32| c + egui::vec2(x, y);
    let line = |a, b| {
        painter.line_segment([a, b], stroke);
    };
    match name {
        "open" => {
            painter.add(egui::Shape::line(
                vec![
                    point(-10., 8.),
                    point(-10., -8.),
                    point(-4., -8.),
                    point(-1., -5.),
                    point(7., -5.),
                    point(7., -1.),
                ],
                stroke,
            ));
            painter.add(egui::Shape::closed_line(
                vec![
                    point(-10., 8.),
                    point(-6., -1.),
                    point(11., -1.),
                    point(7., 8.),
                ],
                stroke,
            ));
        }
        "library-open" => {
            painter.rect_stroke(
                egui::Rect::from_min_max(point(-10., -9.), point(10., 9.)),
                2.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.circle_stroke(point(4., -3.), 2., stroke);
            painter.add(egui::Shape::line(
                vec![
                    point(-9., 6.),
                    point(-3., -1.),
                    point(2., 4.),
                    point(6., 1.),
                    point(9., 5.),
                ],
                stroke,
            ));
        }
        "folder" | "workflow-browse" | "move-browse" | "library-folder" => {
            painter.add(egui::Shape::closed_line(
                vec![
                    point(-10., -7.),
                    point(-3., -7.),
                    point(0., -4.),
                    point(10., -4.),
                    point(10., 8.),
                    point(-10., 8.),
                ],
                stroke,
            ));
            line(point(-10., -1.), point(10., -1.));
        }
        "workflow-save" => {
            line(point(0., -9.), point(0., 4.));
            line(point(-5., -1.), point(0., 4.));
            line(point(0., 4.), point(5., -1.));
            line(point(-9., 4.), point(-9., 9.));
            line(point(-9., 9.), point(9., 9.));
            line(point(9., 9.), point(9., 4.));
        }
        "bookmark" => {
            painter.add(egui::Shape::closed_line(
                vec![
                    point(-6., -9.),
                    point(6., -9.),
                    point(6., 9.),
                    point(0., 4.),
                    point(-6., 9.),
                ],
                stroke,
            ));
        }
        "convert-images" => {
            painter.rect_stroke(
                egui::Rect::from_min_max(point(-10., -8.), point(4., 6.)),
                2.,
                stroke,
                egui::StrokeKind::Inside,
            );
            line(point(-8., 3.), point(-4., -2.));
            line(point(-4., -2.), point(0., 2.));
            line(point(0., 8.), point(10., 8.));
            line(point(6., 4.), point(10., 8.));
            line(point(6., 12.), point(10., 8.));
        }
        "rename" | "normalize-names" => {
            painter.add(egui::Shape::closed_line(
                vec![
                    point(-8., 8.),
                    point(-8., 4.),
                    point(4., -8.),
                    point(8., -4.),
                    point(-4., 8.),
                ],
                stroke,
            ));
            line(point(1., -5.), point(5., -1.));
        }
        "new-window" | "maximize" => {
            painter.rect_stroke(
                egui::Rect::from_min_max(point(-10., -8.), point(10., 8.)),
                2.,
                stroke,
                egui::StrokeKind::Inside,
            );
            line(point(-10., -3.), point(10., -3.));
            if name == "new-window" {
                line(point(-3., 2.), point(3., 2.));
                line(point(0., -1.), point(0., 5.));
            }
        }
        "ai-workflow" => {
            painter.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(22., 18.)),
                4.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.text(
                c,
                egui::Align2::CENTER_CENTER,
                "AI",
                egui::FontId::proportional(13.),
                color,
            );
        }
        "metadata" => {
            painter.circle_stroke(c, 9., stroke);
            painter.circle_filled(point(0., -4.), 1., color);
            line(point(0., 0.), point(0., 5.));
        }
        "fit" | "fill" | "width" | "height" | "actual" | "fullscreen" => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    line(point(5. * x, 10. * y), point(10. * x, 10. * y));
                    line(point(10. * x, 10. * y), point(10. * x, 5. * y));
                }
            }
            match name {
                "fit" | "fill" => {
                    let (w, h) = if name == "fit" { (5., 7.) } else { (8., 8.) };
                    painter.rect_stroke(
                        egui::Rect::from_min_max(point(-w, -h), point(w, h)),
                        1.,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                }
                "width" | "height" => {
                    let p = |x, y| {
                        if name == "width" {
                            point(x, y)
                        } else {
                            point(y, x)
                        }
                    };
                    line(p(-7., 0.), p(7., 0.));
                    for direction in [-1., 1.] {
                        line(p(4. * direction, -3.), p(7. * direction, 0.));
                        line(p(4. * direction, 3.), p(7. * direction, 0.));
                    }
                }
                "actual" => {
                    painter.text(
                        c,
                        egui::Align2::CENTER_CENTER,
                        "1:1",
                        egui::FontId::proportional(10.),
                        color,
                    );
                }
                _ => {}
            }
        }
        "rotate-right" | "rotate-left" => {
            let direction = if name == "rotate-right" { 1. } else { -1. };
            let p = |x, y| point(x * direction, y);
            painter.add(egui::Shape::line(
                (0..=24)
                    .map(|step| {
                        let angle = std::f32::consts::FRAC_PI_2
                            + step as f32 / 24. * std::f32::consts::PI * 1.5;
                        p(8. * angle.cos(), 8. * angle.sin())
                    })
                    .collect(),
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![p(3., -2.), p(8., 0.), p(10., -5.)],
                stroke,
            ));
        }
        "flip-horizontal" | "flip-vertical" => {
            let p = |x, y| {
                if name == "flip-horizontal" {
                    point(x, y)
                } else {
                    point(y, x)
                }
            };
            for y in [-9., -3., 3.] {
                line(p(0., y), p(0., y + 3.));
            }
            for direction in [-1., 1.] {
                painter.add(egui::Shape::closed_line(
                    vec![
                        p(3. * direction, -6.),
                        p(9. * direction, 6.),
                        p(3. * direction, 6.),
                    ],
                    stroke,
                ));
            }
        }
        "check" | "select-all" | "clear-selection" => {
            if name == "select-all" {
                painter.line_segment([point(-12., 6.), point(-12., -12.)], stroke);
                painter.line_segment([point(-12., -12.), point(6., -12.)], stroke);
            }
            painter.rect_stroke(
                egui::Rect::from_min_max(point(-9., -9.), point(9., 9.)),
                3.,
                stroke,
                egui::StrokeKind::Inside,
            );
            if name == "clear-selection" {
                line(point(-4., -4.), point(4., 4.));
                line(point(-4., 4.), point(4., -4.));
            } else {
                painter.add(egui::Shape::line(
                    vec![point(-5., 0.), point(-1., 4.), point(6., -4.)],
                    stroke,
                ));
            }
        }
        "move" => {
            painter.add(egui::Shape::line(
                vec![
                    point(0., -7.),
                    point(-3., -10.),
                    point(-10., -10.),
                    point(-10., 9.),
                    point(0., 9.),
                ],
                stroke,
            ));
            line(point(-5., 0.), point(10., 0.));
            line(point(5., -5.), point(10., 0.));
            line(point(5., 5.), point(10., 0.));
        }
        "trash" | "move-history-clear" | "move-history-remove" => {
            line(point(-10., -6.), point(10., -6.));
            painter.add(egui::Shape::line(
                vec![
                    point(-7., -6.),
                    point(-6., 9.),
                    point(6., 9.),
                    point(7., -6.),
                ],
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![
                    point(-4., -6.),
                    point(-4., -9.),
                    point(4., -9.),
                    point(4., -6.),
                ],
                stroke,
            ));
            for x in [-2., 2.] {
                line(point(x, -2.), point(x, 5.));
            }
        }
        "undo-trash" => {
            painter.add(egui::Shape::line(
                vec![point(-4., -9.), point(-10., -3.), point(-4., 3.)],
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![
                    point(-10., -3.),
                    point(3., -3.),
                    point(8., 1.),
                    point(8., 6.),
                    point(4., 9.),
                    point(-2., 9.),
                ],
                stroke,
            ));
        }
        "minimize" => line(point(-8., 5.), point(8., 5.)),
        "close-all" => {
            painter.rect_stroke(
                egui::Rect::from_min_max(point(-6., -6.), point(10., 10.)),
                2.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.add(egui::Shape::line(
                vec![point(-10., 5.), point(-10., -10.), point(5., -10.)],
                stroke,
            ));
            line(point(-2., -2.), point(6., 6.));
            line(point(-2., 6.), point(6., -2.));
        }
        "reveal" => {
            painter.circle_stroke(c, 8., stroke);
            for direction in [-1., 1.] {
                line(point(3. * direction, 0.), point(11. * direction, 0.));
                line(point(0., 3. * direction), point(0., 11. * direction));
            }
            painter.circle_filled(c, 1.2, color);
        }
        "slideshow" => {
            if active {
                for x in [-4., 4.] {
                    line(point(x, -7.), point(x, 7.));
                }
            } else {
                painter.add(egui::Shape::closed_line(
                    vec![point(-5., -8.), point(8., 0.), point(-5., 8.)],
                    stroke,
                ));
            }
        }
        "random" => {
            line(point(-10., -6.), point(-5., -6.));
            line(point(-5., -6.), point(5., 6.));
            line(point(5., 6.), point(10., 6.));
            line(point(-10., 6.), point(-5., 6.));
            line(point(-5., 6.), point(5., -6.));
            line(point(5., -6.), point(10., -6.));
            for y in [-6., 6.] {
                line(point(7., y - 3.), point(10., y));
                line(point(7., y + 3.), point(10., y));
            }
        }
        "spread" | "single" => {
            painter.add(egui::Shape::closed_line(
                vec![
                    point(-8., -8.),
                    point(8., -8.),
                    point(8., 8.),
                    point(-8., 8.),
                ],
                stroke,
            ));
            line(point(-4., -2.), point(4., -2.));
            line(point(-4., 3.), point(2., 3.));
        }
        "spread-ltr" | "spread-rtl" | "spread-left" | "spread-right" => {
            // Match the 24×24 split-arrow references, centered in the button.
            let stroke = egui::Stroke::new(1.5_f32, color);
            let line = |a, b| {
                painter.line_segment([a, b], stroke);
            };
            painter.rect_stroke(
                egui::Rect::from_min_max(point(-10.5, -7.), point(10.5, 7.)),
                2.,
                stroke,
                egui::StrokeKind::Middle,
            );
            line(point(0., -7.), point(0., 7.));
            let direction = if matches!(name, "spread-rtl" | "spread-left") {
                -1.
            } else {
                1.
            };
            for y in [-1.75, 1.75] {
                line(point(-8. * direction, y), point(-2.5 * direction, y));
            }
            let tip = point(8. * direction, 0.);
            line(point(2.5 * direction, 0.), tip);
            painter.add(egui::Shape::line(
                vec![
                    point(5.75 * direction, -2.25),
                    tip,
                    point(5.75 * direction, 2.25),
                ],
                stroke,
            ));
        }

        "pin" => {
            let head = vec![
                point(-4., -8.),
                point(4., -8.),
                point(3., -2.),
                point(6., 2.),
                point(-6., 2.),
                point(-3., -2.),
            ];
            if active {
                painter.add(egui::Shape::convex_polygon(
                    vec![head[0], head[1], head[2], head[5]],
                    color,
                    egui::Stroke::NONE,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![head[5], head[2], head[3], head[4]],
                    color,
                    egui::Stroke::NONE,
                ));
            }
            painter.add(egui::Shape::closed_line(head, stroke));
            line(point(0., 2.), point(0., 10.));
        }
        "menu" => {
            for y in [-6., 0., 6.] {
                line(point(-8., y), point(8., y));
            }
        }
        "settings" => {
            let teeth = (0..32)
                .map(|i| {
                    let angle = i as f32 * std::f32::consts::TAU / 32.;
                    let radius = if matches!(i % 4, 0 | 3) { 9. } else { 7. };
                    point(angle.cos() * radius, angle.sin() * radius)
                })
                .collect();
            painter.add(egui::Shape::closed_line(teeth, stroke));
            painter.circle_stroke(c, 3., stroke);
        }
        "close"
        | "workflow-close"
        | "convert-close"
        | "settings-close"
        | "menu-close"
        | "library-close"
        | "move-close"
        | "normalize-names-close"
        | "close-window" => {
            line(point(-6., -6.), point(6., 6.));
            line(point(-6., 6.), point(6., -6.));
        }
        "share" => {
            painter.add(egui::Shape::line(
                vec![
                    point(-4., -2.),
                    point(-8., -2.),
                    point(-8., 9.),
                    point(8., 9.),
                    point(8., -2.),
                    point(4., -2.),
                ],
                stroke,
            ));
            line(point(0., 4.), point(0., -10.));
            painter.add(egui::Shape::line(
                vec![point(-4., -6.), point(0., -10.), point(4., -6.)],
                stroke,
            ));
        }
        "orientation-portrait" | "orientation-landscape" => {
            let half = if name == "orientation-portrait" {
                egui::vec2(5.5, 9.5)
            } else {
                egui::vec2(9.5, 5.5)
            };
            painter.rect_stroke(
                egui::Rect::from_center_size(c, half * 2.),
                2.,
                stroke,
                egui::StrokeKind::Middle,
            );
            let home = if name == "orientation-portrait" {
                point(0., 6.5)
            } else {
                point(6.5, 0.)
            };
            painter.circle_filled(home, 1.2, color);
        }
        "orientation-auto" => {
            painter.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(8., 12.)),
                1.5,
                stroke,
                egui::StrokeKind::Middle,
            );
            // Two rotation arrows around the device.
            for start in [200_f32, 20.] {
                let arc: Vec<_> = (0..=8)
                    .map(|i| {
                        let angle = (start + i as f32 * 12.5).to_radians();
                        point(angle.cos() * 10., angle.sin() * 10.)
                    })
                    .collect();
                let tip = *arc.last().unwrap();
                let end = (start + 100.).to_radians();
                let tangent = egui::vec2(-end.sin(), end.cos());
                let normal = egui::vec2(end.cos(), end.sin());
                painter.add(egui::Shape::line(arc, stroke));
                line(tip, tip - tangent * 3. + normal * 2.5);
                line(tip, tip - tangent * 3. - normal * 2.5);
            }
        }
        _ => {}
    }
}
