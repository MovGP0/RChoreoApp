use crate::choreo_main::actions::ChoreoMainAction;
use crate::choreo_main::reducer::transformed_positions;
use crate::choreo_main::state::{ChoreoMainState, InteractionMode};
use crate::floor::actions::FloorAction;
use crate::floor::reducer::{map_floor_coordinate_to_canvas, pixels_per_meter};
use crate::floor::state::{FloorState, Point};
use crate::material::styling::material_palette::material_palette_for_visuals;
use egui::{Pos2, Response, Ui, Vec2};

pub(super) fn hit_test(state: &FloorState, point: Pos2) -> Option<usize> {
    let radius = (crate::floor::ui::dancer_radius(state) * 1.15).max(22.0);
    state
        .rendered_positions
        .iter()
        .enumerate()
        .filter(|(_, position)| position.has_dancer)
        .map(|(index, position)| {
            let center = egui::pos2(position.point.x as f32, position.point.y as f32);
            (index, center.distance_sq(point))
        })
        .filter(|(_, distance)| *distance <= radius * radius)
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(index, _)| index)
}

pub(super) fn edit(
    ui: &Ui,
    response: &Response,
    state: &ChoreoMainState,
    actions: &mut Vec<ChoreoMainAction>,
) {
    let navigating = navigate(ui, response, actions);
    if state.interaction_mode == InteractionMode::MovementSpline {
        super::spline::edit(ui, response, state, actions, navigating);
        return;
    }
    if navigating {
        return;
    }
    match state.interaction_mode {
        InteractionMode::HeadPosition | InteractionMode::BodyOrientation => {
            actions.extend(super::orientation::gesture(ui, response, state));
        }
        InteractionMode::Move
        | InteractionMode::RotateAroundCenter
        | InteractionMode::RotateAroundDancer
        | InteractionMode::Scale
        | InteractionMode::LineOfSight => {
            actions.extend(position_gesture(ui, response, state));
        }
        InteractionMode::View | InteractionMode::MovementSpline => {}
    }
}

fn position_gesture(
    ui: &Ui,
    response: &Response,
    state: &ChoreoMainState,
) -> Option<ChoreoMainAction> {
    let scene_index = state.selected_scene_index?;
    let mode = state.interaction_mode;
    let floor = &state.floor_state;
    let scale = pixels_per_meter(floor);
    if scale <= 0.0 {
        return None;
    }
    let rect = response.rect;
    let local = |p: Pos2| p - rect.min.to_vec2();
    let world = |p: Pos2| {
        Point::new(
            (f64::from(p.x) - floor.center_x) / scale,
            (floor.center_y - f64::from(p.y)) / scale,
        )
    };
    let screen = |x, y| {
        let p = map_floor_coordinate_to_canvas(floor, x, y);
        rect.min + egui::vec2(p.x as f32, p.y as f32)
    };
    let palette = material_palette_for_visuals(ui.visuals());
    let painter = ui.painter_at(rect);
    let radius = crate::floor::ui::dancer_radius(floor);
    let stroke = egui::Stroke::new(2., palette.primary);
    if mode == InteractionMode::RotateAroundDancer {
        if let Some(pivot) = floor.pivot {
            painter.circle_stroke(screen(pivot.x, pivot.y), radius + 4., stroke);
        }
        if response.clicked() {
            let index = hit_test(floor, local(response.interact_pointer_pos()?))?;
            let p = floor.positions.get(index)?;
            return Some(ChoreoMainAction::FloorAction(
                FloorAction::SetPivotFromPoint {
                    point: Point::new(p.x, p.y),
                },
            ));
        }
    }
    let id = response
        .id
        .with(("position_drag", scene_index, state.selected_mode_index));
    if response.drag_started_by(egui::PointerButton::Primary) {
        let start = local(ui.input(|i| i.pointer.press_origin())?);
        let target = hit_test(floor, start).map(|index| (index, world(start)));
        ui.data_mut(|d| d.insert_temp(id, target));
    }
    if !response.dragged() && !response.drag_stopped() {
        return None;
    }
    let (position_index, start) = ui.data_mut(|d| {
        if response.drag_stopped() {
            d.remove_temp::<Option<(usize, Point)>>(id)
        } else {
            d.get_temp::<Option<(usize, Point)>>(id)
        }
    })??;
    let cursor = response.interact_pointer_pos()?;
    if mode == InteractionMode::LineOfSight {
        let p = floor.rendered_positions.get(position_index)?.point;
        let origin = rect.min + egui::vec2(p.x as f32, p.y as f32);
        painter.arrow(origin, cursor - origin, stroke);
        return None;
    }
    let end = world(local(cursor));
    if response.drag_stopped() {
        return Some(ChoreoMainAction::TransformDancers {
            scene_index,
            mode,
            position_index,
            start,
            end,
        });
    }
    let preview = transformed_positions(floor, mode, position_index, start, end)?;
    for (before, after) in floor.positions.iter().zip(preview) {
        if *before != after {
            let target = screen(after.x, after.y);
            painter.line_segment([screen(before.x, before.y), target], stroke);
            painter.circle(target, radius, palette.primary.gamma_multiply(0.35), stroke);
        }
    }
    None
}

pub(super) fn viewport(anchor: Pos2, delta: Vec2, zoom: f32) -> ChoreoMainAction {
    ChoreoMainAction::FloorAction(FloorAction::TransformViewport {
        anchor: Point::new(f64::from(anchor.x), f64::from(anchor.y)),
        translation: Point::new(f64::from(delta.x), f64::from(delta.y)),
        zoom_factor: f64::from(zoom),
    })
}

fn navigate(ui: &Ui, response: &Response, actions: &mut Vec<ChoreoMainAction>) -> bool {
    let rect = response.rect;
    let mut active = false;
    ui.input(|input| {
        if let Some(touch) = input.multi_touch() {
            if rect.contains(touch.start_pos) {
                let anchor = touch.center_pos - touch.translation_delta - rect.min.to_vec2();
                actions.push(viewport(anchor, touch.translation_delta, touch.zoom_delta));
            }
            active = true;
        } else if response.hovered()
            && let Some(pos) = input.pointer.hover_pos()
        {
            let local = pos - rect.min;
            for event in &input.events {
                if let egui::Event::MouseWheel {
                    delta,
                    modifiers,
                    source,
                    unit,
                    ..
                } = event
                {
                    actions.push(ChoreoMainAction::FloorAction(
                        FloorAction::PointerWheelChanged {
                            delta_x: f64::from(delta.x),
                            delta_y: crate::floor::ui::wheel_delta_y(*unit, *source, *delta),
                            ctrl: modifiers.ctrl,
                            cursor: Some(Point::new(f64::from(local.x), f64::from(local.y))),
                        },
                    ));
                    active = true;
                }
            }
        }
    });
    let id = response.id.with("viewport_gesture");
    let was_navigating = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or_default();
    if response.dragged_by(egui::PointerButton::Middle) {
        actions.push(viewport(Pos2::ZERO, response.drag_delta(), 1.0));
        active = true;
    }
    let keep = (active || was_navigating) && ui.input(|i| i.pointer.any_down());
    ui.data_mut(|d| d.insert_temp(id, keep));
    active || was_navigating
}
