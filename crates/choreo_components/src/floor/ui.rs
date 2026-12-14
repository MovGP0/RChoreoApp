use egui::Event;
use egui::Rect;
use egui::TouchPhase;
use egui::Ui;

use crate::material::styling::material_palette::MaterialPalette;
use crate::material::styling::material_palette::material_palette_for_visuals;

use super::actions::FloorAction;
use super::axis_label_item;
use super::canvas_item;
use super::dancer_item;
use super::floor_svg_item;
use super::header_item;
use super::legend_item;
use super::path_item;
use super::placement_hint_item;
use super::selection_item;
use super::state::CanvasViewHandle;
use super::state::FloorLayer;
use super::state::FloorState;
use super::state::Point;
use super::state::PointerButton;
use super::state::PointerEventArgs;
use super::state::TouchAction;
use super::state::TouchDeviceType;
use super::state::TouchEventArgs;
pub use super::tokens::FloorCanvasColorRoles;
pub use super::tokens::floor_canvas_color_roles;

pub fn draw(ui: &mut Ui, state: &FloorState) -> Vec<FloorAction> {
    draw_canvas(ui, state, false).0
}

pub fn dancer_radius(state: &FloorState) -> f32 {
    super::geometry::clamped_floor_position_radius(state)
}

pub fn draw_canvas(
    ui: &mut Ui,
    state: &FloorState,
    editing: bool,
) -> (Vec<FloorAction>, egui::Response) {
    let mut actions: Vec<FloorAction> = Vec::new();
    let available = ui.available_size();
    actions.push(FloorAction::SetLayout {
        width_px: f64::from(available.x),
        height_px: f64::from(available.y),
    });
    actions.push(FloorAction::DrawFloor);

    let sense = if editing {
        egui::Sense::click_and_drag()
    } else {
        egui::Sense::drag()
    };
    let (rect, response) = ui.allocate_exact_size(available, sense);
    let painter = ui.painter_at(rect);
    if !editing {
        collect_interactions(ui, rect, state, &mut actions);
    }

    let palette = material_palette_for_visuals(ui.visuals());
    let color_roles = floor_canvas_color_roles(palette);
    let style = ui.style();
    let draw_context = LayerDrawContext {
        ui,
        painter: &painter,
        rect,
        style,
        palette,
        color_roles,
    };

    for layer in &state.layer_order {
        draw_layer(*layer, state, &draw_context);
    }

    legend_item::draw_legend(&painter, rect, state, style, palette);
    placement_hint_item::draw_placement_hint(&painter, rect, state, style, palette);

    (actions, response)
}

fn draw_layer(layer: FloorLayer, state: &FloorState, context: &LayerDrawContext<'_>) {
    match layer {
        FloorLayer::Background => {
            canvas_item::draw_background(context.painter, context.rect, state, context.color_roles);
        }
        FloorLayer::GridLines => {
            canvas_item::draw_grid(
                context.painter,
                context.rect,
                state,
                context.palette,
                context.color_roles,
            );
        }
        FloorLayer::FloorSvg => {
            floor_svg_item::draw_svg_overlay(context.ui, context.rect, state);
        }
        FloorLayer::PathSegments => {
            path_item::draw_paths(
                context.painter,
                context.rect,
                state,
                context.palette,
                context.color_roles,
            );
        }
        FloorLayer::PositionCircles => {
            dancer_item::draw_position_circles(
                context.painter,
                context.rect,
                state,
                context.palette,
            );
        }
        FloorLayer::PositionNumbers => {
            dancer_item::draw_position_numbers(
                context.painter,
                context.rect,
                state,
                context.style,
                context.palette,
            );
        }
        FloorLayer::SelectionSegments => {
            selection_item::draw_selection(context.painter, context.rect, state, context.palette);
        }
        FloorLayer::HeaderOverlay => {
            axis_label_item::draw_axis_labels(
                context.painter,
                context.rect,
                state,
                context.style,
                context.palette,
            );
            header_item::draw_header(
                context.painter,
                context.rect,
                state,
                context.style,
                context.palette,
            );
        }
    }
}

struct LayerDrawContext<'a> {
    ui: &'a Ui,
    painter: &'a egui::Painter,
    rect: Rect,
    style: &'a egui::Style,
    palette: MaterialPalette,
    color_roles: FloorCanvasColorRoles,
}

// Do not consume a dropdown or drawer gesture just because it overlaps the canvas.
fn collect_interactions(ui: &Ui, rect: Rect, state: &FloorState, actions: &mut Vec<FloorAction>) {
    let over_floor = ui.rect_contains_pointer(rect) && !egui::Popup::is_any_open(ui.ctx());
    let canvas_view = CanvasViewHandle::default();
    ui.input(|input| {
        let mut last_canvas_point: Option<Point> = None;
        for event in &input.events {
            match event {
                Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    ..
                } if (over_floor && rect.contains(*pos))
                    || (!*pressed && state.pointer_anchor.is_some()) =>
                {
                    let point = to_canvas_point(rect, *pos);
                    last_canvas_point = Some(point);
                    let event_args = PointerEventArgs {
                        position: point,
                        button: map_pointer_button(*button),
                        is_in_contact: *pressed,
                    };
                    if *pressed {
                        actions.push(FloorAction::PointerPressedWithContext {
                            canvas_view,
                            event_args,
                        });
                    } else {
                        actions.push(FloorAction::PointerReleasedWithContext {
                            canvas_view,
                            event_args,
                        });
                    }
                }
                Event::PointerMoved(pos) if over_floor && rect.contains(*pos) => {
                    let point = to_canvas_point(rect, *pos);
                    last_canvas_point = Some(point);
                    actions.push(FloorAction::PointerMovedWithContext {
                        canvas_view,
                        event_args: PointerEventArgs {
                            position: point,
                            button: PointerButton::Primary,
                            is_in_contact: input.pointer.primary_down(),
                        },
                    });
                }
                Event::MouseWheel {
                    delta,
                    modifiers,
                    source,
                    unit,
                    ..
                } if over_floor => {
                    let cursor = input
                        .pointer
                        .hover_pos()
                        .filter(|hover_pos| rect.contains(*hover_pos))
                        .map(|hover_pos| to_canvas_point(rect, hover_pos))
                        .or(last_canvas_point);
                    actions.push(FloorAction::PointerWheelChangedWithContext {
                        canvas_view,
                        delta_x: f64::from(delta.x),
                        delta_y: wheel_delta_y(*unit, *source, *delta),
                        control_modifier: modifiers.ctrl,
                        position: cursor,
                    });
                }
                Event::Touch { id, phase, pos, .. }
                    if (over_floor && rect.contains(*pos))
                        || state.active_touches.contains_key(&(id.0 as i64)) =>
                {
                    let point = to_canvas_point(rect, *pos);
                    last_canvas_point = Some(point);
                    actions.push(FloorAction::TouchWithContext {
                        canvas_view,
                        event_args: TouchEventArgs {
                            id: id.0 as i64,
                            action: map_touch_phase(*phase),
                            device_type: TouchDeviceType::Touch,
                            location: point,
                            in_contact: !matches!(phase, TouchPhase::End | TouchPhase::Cancel),
                        },
                    });
                }
                _ => {}
            }
        }
    });
}

// Winit reports physical mouse wheels in lines on Windows. The floor reducer
// expects 120 units per wheel detent and pixel deltas for trackpad panning.
pub(crate) fn wheel_delta_y(
    unit: egui::MouseWheelUnit,
    source: egui::MouseWheelSource,
    delta: egui::Vec2,
) -> f64 {
    if delta.x == 0.0
        && delta.y != 0.0
        && (source == egui::MouseWheelSource::Wheel || unit == egui::MouseWheelUnit::Line)
    {
        f64::from(delta.y.signum()) * 120.0
    } else {
        f64::from(delta.y)
    }
}

fn to_canvas_point(rect: Rect, position: egui::Pos2) -> Point {
    Point::new(
        f64::from(position.x - rect.min.x),
        f64::from(position.y - rect.min.y),
    )
}

fn map_touch_phase(phase: TouchPhase) -> TouchAction {
    match phase {
        TouchPhase::Start => TouchAction::Pressed,
        TouchPhase::Move => TouchAction::Moved,
        TouchPhase::End => TouchAction::Released,
        TouchPhase::Cancel => TouchAction::Cancelled,
    }
}

fn map_pointer_button(button: egui::PointerButton) -> PointerButton {
    match button {
        egui::PointerButton::Primary => PointerButton::Primary,
        egui::PointerButton::Secondary
        | egui::PointerButton::Middle
        | egui::PointerButton::Extra1
        | egui::PointerButton::Extra2 => PointerButton::Secondary,
    }
}
