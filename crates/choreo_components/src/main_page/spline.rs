use crate::choreo_main::actions::ChoreoMainAction;
use crate::choreo_main::state::ChoreoMainState;
use crate::floor::color32_from_rgba;
use crate::floor::reducer::{map_floor_coordinate_to_canvas, pixels_per_meter};
use crate::floor::state::{FloorPosition, FloorState};
use crate::floor::state::{RenderedFloorPosition, SceneRenderPosition};
use egui::{Pos2, Rect, Response, Stroke, Ui, Vec2, vec2};

const HIT_RADIUS: f32 = 24.0;

#[derive(Clone, Default)]
struct Editor {
    scene: Option<egui::Id>,
    selected: Option<String>,
    last_tap: Option<f64>,
    drag: Option<Drag>,
    pan: bool,
}

#[derive(Clone, Copy)]
struct Drag {
    index: usize,
    origin: Pos2,
    initial: FloorPosition,
    grip_offset: Vec2,
}

struct Segment {
    start: FloorPosition,
    end: FloorPosition,
    controls: [FloorPosition; 2],
}

impl Segment {
    fn outgoing(floor: &FloorState, from: &SceneRenderPosition) -> Option<Self> {
        let key = from.dancer_key.as_deref()?;
        let to = floor
            .next_source_positions
            .iter()
            .find(|p| p.dancer_key.as_deref() == Some(key))?;
        let start = FloorPosition::new(from.x, from.y);
        let end = FloorPosition::new(to.x, to.y);
        let third = |a: FloorPosition, b: FloorPosition| {
            FloorPosition::new((2.0 * a.x + b.x) / 3.0, (2.0 * a.y + b.y) / 3.0)
        };
        let controls = match (
            from.curve1_x.zip(from.curve1_y),
            from.curve2_x.zip(from.curve2_y),
        ) {
            (Some((bx, by)), Some((cx, cy))) => {
                [FloorPosition::new(bx, by), FloorPosition::new(cx, cy)]
            }
            // Degree elevation preserves the quadratic at every playback time.
            (Some((x, y)), None) => {
                let q = FloorPosition::new(x, y);
                [third(q, start), third(q, end)]
            }
            (None, _) => [third(start, end), third(end, start)],
        };
        Some(Self {
            start,
            end,
            controls,
        })
    }

    fn project(&self, floor: &FloorState, rect: Rect) -> Overlay {
        let screen = |p: FloorPosition| {
            let point = map_floor_coordinate_to_canvas(floor, p.x, p.y);
            rect.min + vec2(point.x as f32, point.y as f32)
        };
        let start = screen(self.start);
        let end = screen(self.end);
        let controls = self.controls.map(screen);
        let radius = crate::floor::ui::dancer_radius(floor);
        Overlay {
            start,
            end,
            controls,
            radius,
        }
    }
}

// Offset only crowded grips. The actual controls always stay in floor space.
fn touch_targets(rect: Rect, start: Pos2, radius: f32, controls: [Pos2; 2]) -> [Pos2; 2] {
    let bounds = rect.shrink(HIT_RADIUS);
    let mut grips = controls;
    if !bounds.is_positive() {
        return grips;
    }
    let near = controls.map(|p| p.distance(start) < radius + HIT_RADIUS);
    let together = controls[0].distance(controls[1]) < HIT_RADIUS * 2.0;
    for i in 0..2 {
        if !rect.contains(controls[i]) || !(near[i] || together) {
            continue;
        }
        let other = grips[1 - i];
        let pivot = if near[i] { start } else { controls[i] };
        let direction = (controls[i] - other).normalized();
        let outward = if direction == Vec2::ZERO {
            -Vec2::X
        } else {
            direction
        };
        let distance = if near[i] {
            radius + 36.0
        } else {
            HIT_RADIUS * 2.0
        };
        // Prefer the extension of the control line, then turn away from a canvas edge.
        for axis in [outward, outward.rot90(), -outward.rot90(), -outward] {
            let candidate = bounds.clamp(pivot + axis * distance);
            if candidate.distance(start) >= radius + HIT_RADIUS
                && candidate.distance(other) >= HIT_RADIUS * 2.0
            {
                grips[i] = candidate;
                break;
            }
        }
    }
    grips
}

struct Overlay {
    start: Pos2,
    end: Pos2,
    controls: [Pos2; 2],
    radius: f32,
}

impl Overlay {
    fn grips(&self, rect: Rect) -> [Pos2; 2] {
        touch_targets(rect, self.start, self.radius, self.controls)
    }

    fn draw(
        &self,
        ui: &Ui,
        rect: Rect,
        dancer: &RenderedFloorPosition,
        selected: bool,
        drag: Option<Drag>,
    ) {
        let painter = ui.painter_at(rect);
        let color = color32_from_rgba(dancer.fill_color);
        let edge = color32_from_rgba(dancer.border_color);
        let [b, c] = self.controls;
        for (ink, width) in [(edge, 4.0), (color, 2.0)] {
            painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                [self.start, b, c, self.end],
                false,
                egui::Color32::TRANSPARENT,
                Stroke::new(width, ink),
            ));
        }
        if !selected {
            return;
        }
        painter.circle_stroke(self.start, self.radius + 2.0, Stroke::new(2.0, color));
        if self.end.distance(self.start) > self.radius {
            painter.circle(self.end, 4.0, color, Stroke::new(1.0, edge));
        }
        let mut grips = self.grips(rect);
        if let Some(drag) = drag {
            grips[drag.index] = self.controls[drag.index] + drag.grip_offset;
        }
        for ((anchor, point), grip) in [self.start, self.end]
            .into_iter()
            .zip(self.controls)
            .zip(grips)
        {
            let guide = Stroke::new(1.0, edge);
            let from = if point != grip {
                painter.line_segment([anchor, point], guide);
                painter.circle_filled(point, 4.0, color);
                point
            } else {
                anchor
            };
            let delta = grip - from;
            if delta.length() > 14.0 {
                painter.line_segment([from, grip - delta.normalized() * 14.0], guide);
            }
            painter.circle_stroke(grip, 14.0, Stroke::new(2.0, edge));
            painter.circle_stroke(grip, 12.0, Stroke::new(2.0, color));
        }
    }
}

pub(super) fn reset(ui: &Ui, response: &Response) {
    ui.data_mut(|d| d.remove::<Editor>(response.id.with("spline")));
}

pub(super) fn edit(
    ui: &Ui,
    response: &Response,
    state: &ChoreoMainState,
    actions: &mut Vec<ChoreoMainAction>,
    navigating: bool,
) {
    let Some(scene_index) = state.selected_scene_index else {
        return;
    };
    let floor = &state.floor_state;
    let id = response.id.with("spline");
    let scene = id.with((scene_index, state.last_opened_choreo_file.as_deref()));
    let mut editor = ui
        .data_mut(|d| d.remove_temp::<Editor>(id))
        .filter(|editor| editor.scene == Some(scene))
        .unwrap_or_default();
    editor.scene = Some(scene);
    let local = |p: Pos2| p - response.rect.min.to_vec2();
    if navigating {
        editor.pan = false;
        editor.drag = None;
        editor.last_tap = None;
    }
    if !navigating
        && response.clicked()
        && let Some(pos) = response.interact_pointer_pos()
    {
        let target = super::floor_tools::hit_test(floor, local(pos))
            .and_then(|index| floor.source_positions.get(index))
            .and_then(|p| p.dancer_key.clone());
        let now = ui.input(|i| i.time);
        if let Some(key) = &target
            && editor.selected == target
            && editor.last_tap.is_some_and(|then| now - then <= 0.4)
        {
            actions.push(ChoreoMainAction::SetMovementSpline {
                scene_index,
                dancer_key: key.clone(),
                controls: None,
            });
            editor.last_tap = None;
        } else {
            editor.last_tap = Some(now);
        }
        editor.selected = target;
    }
    // Only the selected track owns edit targets. Other paths remain visible.
    let mut selected_track = None;
    for (from, dancer) in floor.source_positions.iter().zip(&floor.rendered_positions) {
        let Some(segment) = Segment::outgoing(floor, from) else {
            continue;
        };
        let overlay = segment.project(floor, response.rect);
        if from.dancer_key == editor.selected {
            selected_track = Some((segment, overlay, dancer));
        } else {
            overlay.draw(ui, response.rect, dancer, false, None);
        }
    }
    if !navigating && response.drag_started_by(egui::PointerButton::Primary) {
        editor.last_tap = None;
        editor.drag = None;
        editor.pan = false;
        if let Some(origin) = ui.input(|i| i.pointer.press_origin()) {
            if let Some((segment, overlay, _)) = &selected_track
                && let Some((index, grip)) = overlay
                    .grips(response.rect)
                    .into_iter()
                    .enumerate()
                    .filter(|(_, grip)| grip.distance(origin) <= HIT_RADIUS)
                    .min_by(|(_, a), (_, b)| {
                        a.distance_sq(origin).total_cmp(&b.distance_sq(origin))
                    })
            {
                editor.drag = Some(Drag {
                    index,
                    origin,
                    initial: segment.controls[index],
                    grip_offset: grip - overlay.controls[index],
                });
            } else if super::floor_tools::hit_test(floor, local(origin)).is_none() {
                editor.pan = ui.input(|i| i.any_touches());
            }
        }
    }
    if !navigating && editor.pan && response.dragged() {
        actions.push(super::floor_tools::viewport(
            Pos2::ZERO,
            response.drag_delta(),
            1.0,
        ));
    }
    if let Some((mut segment, mut overlay, dancer)) = selected_track {
        if let Some(drag) = editor.drag
            && (response.dragged() || response.drag_stopped())
            && let Some(pos) = response.interact_pointer_pos()
        {
            let delta = pos - drag.origin;
            let scale = pixels_per_meter(floor);
            segment.controls[drag.index] = FloorPosition::new(
                drag.initial.x + f64::from(delta.x) / scale,
                drag.initial.y - f64::from(delta.y) / scale,
            );
            overlay = segment.project(floor, response.rect);
            if response.drag_stopped()
                && delta != Vec2::ZERO
                && let Some(key) = &editor.selected
            {
                actions.push(ChoreoMainAction::SetMovementSpline {
                    scene_index,
                    dancer_key: key.to_owned(),
                    controls: Some(segment.controls),
                });
            }
        }
        overlay.draw(
            ui,
            response.rect,
            dancer,
            true,
            editor.drag.filter(|_| response.dragged()),
        );
    }
    if !response.dragged() {
        editor.drag = None;
        editor.pan = false;
    }
    ui.data_mut(|d| d.insert_temp(id, editor));
}
