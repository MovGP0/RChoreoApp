use egui::Pos2;
use egui::Response;
use egui::Ui;

use super::floor_tools::hit_test;
use crate::choreo_main::actions::ChoreoMainAction;
use crate::choreo_main::reducer::limit_head_turn;
use crate::choreo_main::state::ChoreoMainState;
use crate::choreo_main::state::InteractionMode;
use crate::material::styling::material_palette::material_palette_for_visuals;

pub(super) fn gesture(
    ui: &Ui,
    response: &Response,
    state: &ChoreoMainState,
) -> Option<ChoreoMainAction> {
    let scene_index = state.selected_scene_index?;
    let floor = &state.floor_state;
    let head = state.interaction_mode == InteractionMode::HeadPosition;
    let id = response.id.with(("orientation", scene_index, head));
    let local = |point: Pos2| point - response.rect.min.to_vec2();
    if response.clicked() {
        let point = local(response.interact_pointer_pos()?);
        let target = hit_test(floor, point);
        let now = ui.input(|input| input.time);
        let last = ui.data_mut(|data| data.remove_temp::<(usize, f64)>(id));
        let position_index = target?;
        if last.is_some_and(|(previous, time)| previous == position_index && now - time <= 0.4) {
            return Some(ChoreoMainAction::SetDancerAngle {
                scene_index,
                position_index,
                degrees: None,
            });
        }
        ui.data_mut(|data| data.insert_temp(id, (position_index, now)));
        return None;
    }
    let drag_id = id.with("drag");
    if response.drag_started() {
        let origin = ui.input(|input| input.pointer.press_origin())?;
        let target = hit_test(floor, local(origin));
        ui.data_mut(|data| {
            data.remove::<(usize, f64)>(id);
            data.insert_temp(drag_id, target);
        });
    }
    if !response.dragged() && !response.drag_stopped() {
        return None;
    }
    let position_index = ui.data_mut(|data| {
        if response.drag_stopped() {
            data.remove_temp::<Option<usize>>(drag_id)
        } else {
            data.get_temp::<Option<usize>>(drag_id)
        }
    })??;
    let position = floor.rendered_positions.get(position_index)?;
    let center = response.rect.min + egui::vec2(position.point.x as f32, position.point.y as f32);
    let delta = response.interact_pointer_pos()? - center;
    if delta.length() < 5.0 {
        return None;
    }
    let aim = f64::from(-delta.x).atan2(f64::from(delta.y)).to_degrees();
    let angle = if head {
        let body = position.orientation_degrees?;
        limit_head_turn((aim - body + 180.0).rem_euclid(360.0) - 180.0)
    } else {
        aim.rem_euclid(360.0)
    };
    let degrees = (angle * 10.0).round() / 10.0;
    let palette = material_palette_for_visuals(ui.visuals());
    let painter = ui.painter_at(response.rect);
    let front = (if head {
        position.orientation_degrees? + degrees
    } else {
        degrees
    })
    .to_radians();
    let direction = egui::vec2(-front.sin() as f32, front.cos() as f32);
    let start = center + direction * (crate::floor::ui::dancer_radius(floor) * 1.25);
    painter.arrow(
        start,
        direction * 30.0,
        egui::Stroke::new(2.0, palette.primary),
    );
    painter.text(
        center - egui::vec2(0.0, crate::floor::ui::dancer_radius(floor) + 28.0),
        egui::Align2::CENTER_CENTER,
        format!("{degrees}°"),
        egui::FontId::proportional(16.0),
        palette.on_surface,
    );
    Some(ChoreoMainAction::SetDancerAngle {
        scene_index,
        position_index,
        degrees: Some(degrees),
    })
}
