use egui::Pos2;
use egui::Rect;
use egui::Shape;
use egui::Stroke;
use egui::Vec2;

use crate::material::styling::material_palette::MaterialPalette;

use super::geometry;
use super::state::FloorState;
use super::state::Point;
use super::tokens;

fn head_center(center: Pos2, radius: f32, degrees: f64) -> Pos2 {
    let shoulders = Vec2::angled(degrees.rem_euclid(360.0).to_radians() as f32);
    center + egui::vec2(-shoulders.y, shoulders.x) * (radius * 0.18)
}

pub(super) fn draw_position_circles(
    painter: &egui::Painter,
    canvas_rect: Rect,
    state: &FloorState,
    palette: MaterialPalette,
) {
    if state.rendered_positions.is_empty() {
        for point in &state.position_circles {
            painter.circle_filled(
                geometry::to_screen_point(canvas_rect, *point),
                tokens::FALLBACK_POSITION_RADIUS,
                palette.primary_container,
            );
        }

        return;
    }

    let radius = geometry::clamped_floor_position_radius(state);
    for position in &state.rendered_positions {
        let center = geometry::to_screen_point(canvas_rect, position.point);
        let fill = tokens::color32_from_rgba(position.fill_color);
        let border = Stroke::new(
            tokens::DANCER_BORDER_WIDTH,
            tokens::color32_from_rgba(position.border_color),
        );
        let selection = Stroke::new(tokens::DANCER_SELECTION_WIDTH, palette.secondary);
        if let Some(degrees) = position.orientation_degrees {
            // In screen coordinates the audience is below the floor and positive turns
            // are clockwise. The shoulder line is perpendicular to the chest.
            let shoulders = Vec2::angled(degrees.rem_euclid(360.0).to_radians() as f32);
            let front = egui::vec2(-shoulders.y, shoulders.x);
            let half_width = radius * 1.15;
            let half_depth = radius * 0.76;
            let outline = |padding: f32| {
                (0..32)
                    .map(|step| {
                        let angle = std::f32::consts::TAU * step as f32 / 32.0;
                        let (sin, cos) = angle.sin_cos();
                        center
                            + shoulders * (half_width + padding) * cos
                            + front * (half_depth + padding) * sin
                    })
                    .collect()
            };
            if position.is_selected {
                painter.add(Shape::closed_line(
                    outline(tokens::DANCER_SELECTION_RADIUS_OFFSET),
                    selection,
                ));
            }
            painter.add(Shape::convex_polygon(outline(0.0), fill, border));
            let head = head_center(center, radius, degrees);
            let ink = tokens::color32_from_rgba(position.text_color);
            if let Some(turn) = position.head_angle_degrees {
                let side = Vec2::angled((degrees + turn).rem_euclid(360.0).to_radians() as f32);
                let gaze = egui::vec2(-side.y, side.x);
                let base = head + gaze * (radius * 0.49);
                let wing = side * (radius * 0.22);
                painter.add(Shape::convex_polygon(
                    vec![base + wing, head + gaze * (radius * 0.99), base - wing],
                    ink,
                    Stroke::new(1.0, border.color),
                ));
            }
            painter.circle(
                head,
                radius * 0.57,
                fill,
                Stroke::new((radius * 0.07).clamp(1.0, 2.0), ink),
            );
        } else {
            if position.is_selected {
                painter.circle_stroke(
                    center,
                    radius + tokens::DANCER_SELECTION_RADIUS_OFFSET,
                    selection,
                );
            }
            painter.circle_filled(center, radius, fill);
            painter.circle_stroke(center, radius, border);
        }
    }
}

pub(super) fn draw_position_numbers(
    painter: &egui::Painter,
    canvas_rect: Rect,
    state: &FloorState,
    style: &egui::Style,
    palette: MaterialPalette,
) {
    if state.rendered_positions.is_empty() {
        for label in &state.position_labels {
            painter.text(
                geometry::to_screen_point(
                    canvas_rect,
                    Point::new(
                        label.point.x + tokens::POSITION_LABEL_OFFSET_X,
                        label.point.y + tokens::POSITION_LABEL_OFFSET_Y,
                    ),
                ),
                egui::Align2::LEFT_TOP,
                &label.text,
                egui::TextStyle::Body.resolve(style),
                palette.on_surface,
            );
        }

        return;
    }

    let radius = geometry::clamped_floor_position_radius(state);
    for position in &state.rendered_positions {
        if position.shortcut.trim().is_empty() {
            continue;
        }

        let center = geometry::to_screen_point(canvas_rect, position.point);
        let (label_center, size) = match position.orientation_degrees {
            Some(degrees) => (
                head_center(center, radius, degrees),
                (radius * 0.9).max(8.0),
            ),
            None => (center, (radius * 1.15).max(12.0)),
        };
        painter.text(
            label_center,
            egui::Align2::CENTER_CENTER,
            &position.shortcut,
            egui::FontId::proportional(size),
            tokens::color32_from_rgba(position.text_color),
        );
    }
}
