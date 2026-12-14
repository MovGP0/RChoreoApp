use super::actions::FloorAction;
use super::state::AxisLabel;
use super::state::ColoredLineSegment;
use super::state::FloorLayer;
use super::state::FloorLayoutMetrics;
use super::state::FloorPosition;
use super::state::FloorState;
use super::state::LabeledPoint;
use super::state::LegendEntry;
use super::state::LineSegment;
use super::state::Point;
use super::state::PointerButton;
use super::state::RectPrimitive;
use super::state::RenderedFloorPosition;
use super::state::SceneRenderPosition;
use super::state::TouchAction;
use super::state::TouchDeviceType;

const REFERENCE_LAYOUT_WIDTH_PX: f64 = 960.0;
const REFERENCE_LAYOUT_HEIGHT_PX: f64 = 720.0;

pub fn reduce(state: &mut FloorState, action: FloorAction) {
    match action {
        FloorAction::Initialize => {
            state.metrics = FloorLayoutMetrics::from_zoom(state.zoom);
            recompute_layout(state);
            recompute_geometry(state);
        }
        FloorAction::DrawFloor => {
            state.draw_count += 1;
            if !state.render_marked {
                state.render_marked = true;
                state.render_mark_count += 1;
            }
            recompute_layout(state);
            recompute_geometry(state);
        }
        FloorAction::RedrawFloor => {
            state.draw_count += 1;
            recompute_layout(state);
            recompute_geometry(state);
        }
        FloorAction::SetInteractionMode { mode } => {
            state.interaction_mode = mode;
        }
        FloorAction::SetPositions { positions } => {
            state.positions = positions;
            state.selected_positions.clear();
            recompute_geometry(state);
        }
        FloorAction::SelectRectangle { start, end } => {
            state.selection_rectangle = Some((start, end));
            state.selected_positions = state
                .positions
                .iter()
                .enumerate()
                .filter(|(_, position)| point_in_rectangle(position.x, position.y, start, end))
                .map(|(index, _)| index)
                .collect();
            recompute_geometry(state);
        }
        FloorAction::MoveSelectedByDelta { delta_x, delta_y } => {
            let selected = state.selected_positions.clone();
            for index in selected {
                if let Some(position) = state.positions.get_mut(index) {
                    position.x += delta_x;
                    position.y += delta_y;
                    if state.snap_to_grid {
                        position.x = snap_to_grid(position.x, state.grid_resolution);
                        position.y = snap_to_grid(position.y, state.grid_resolution);
                    }
                }
            }
            recompute_geometry(state);
        }
        FloorAction::RotateSelectedAroundCenter { start, end } => {
            let Some(center) = selection_center(&state.positions, &state.selected_positions) else {
                return;
            };
            rotate_selected(state, center, start, end);
            recompute_geometry(state);
        }
        FloorAction::SetPivotFromPoint { point } => {
            let nearest = state
                .positions
                .iter()
                .min_by(|left, right| {
                    distance_squared(point, Point::new(left.x, left.y))
                        .partial_cmp(&distance_squared(point, Point::new(right.x, right.y)))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .copied()
                .map(|position| Point::new(position.x, position.y));
            state.pivot = nearest;
        }
        FloorAction::RotateSelectedAroundPivot { start, end } => {
            let Some(pivot) = state.pivot else {
                return;
            };
            rotate_selected(state, pivot, start, end);
            recompute_geometry(state);
        }
        FloorAction::ScaleSelected { start, end } => {
            let Some(center) = selection_center(&state.positions, &state.selected_positions) else {
                return;
            };

            let from_distance = distance(center, start);
            if from_distance <= 0.0001 {
                return;
            }
            let to_distance = distance(center, end);
            let factor = to_distance / from_distance;

            let selected = state.selected_positions.clone();
            for index in selected {
                if let Some(position) = state.positions.get_mut(index) {
                    position.x = center.x + (position.x - center.x) * factor;
                    position.y = center.y + (position.y - center.y) * factor;
                }
            }
            recompute_geometry(state);
        }
        FloorAction::PlacePosition { point } => {
            state.positions.push(FloorPosition::new(point.x, point.y));
            recompute_geometry(state);
        }
        FloorAction::ClearSelection => {
            state.selected_positions.clear();
            state.selection_rectangle = None;
            recompute_geometry(state);
        }
        FloorAction::PointerPressed { point } => {
            state.pointer_anchor = Some(point);
        }
        FloorAction::PointerPressedWithContext {
            canvas_view,
            event_args,
        } => {
            state.last_canvas_view = Some(canvas_view);
            state.last_pointer_pressed = Some(event_args);
            if event_args.button != PointerButton::Primary {
                state.pointer_anchor = None;
                return;
            }
            reduce(
                state,
                FloorAction::PointerPressed {
                    point: event_args.position,
                },
            );
        }
        FloorAction::PointerMoved { point } => {
            if state.active_touches.len() >= 2 {
                return;
            }
            let Some(anchor) = state.pointer_anchor else {
                return;
            };
            let delta_x = point.x - anchor.x;
            let delta_y = point.y - anchor.y;
            state.transformation_matrix.translate(delta_x, delta_y);
            state.pointer_anchor = Some(point);
            recompute_layout(state);
            recompute_geometry(state);
        }
        FloorAction::PointerMovedWithContext {
            canvas_view,
            event_args,
        } => {
            state.last_canvas_view = Some(canvas_view);
            state.last_pointer_moved = Some(event_args);
            reduce(
                state,
                FloorAction::PointerMoved {
                    point: event_args.position,
                },
            );
        }
        FloorAction::PointerReleased { point } => {
            if let Some(last_tap) = state.last_tap_point
                && distance(last_tap, point) <= 3.0
            {
                state.transformation_matrix = super::state::Matrix::identity();
                recompute_layout(state);
                recompute_geometry(state);
            }
            state.last_tap_point = Some(point);
            state.pointer_anchor = None;
        }
        FloorAction::PointerReleasedWithContext {
            canvas_view,
            event_args,
        } => {
            state.last_canvas_view = Some(canvas_view);
            state.last_pointer_released = Some(event_args);
            reduce(
                state,
                FloorAction::PointerReleased {
                    point: event_args.position,
                },
            );
        }
        FloorAction::PointerWheelChanged {
            delta_x,
            delta_y,
            ctrl,
            cursor,
        } => {
            if should_pan_with_wheel(delta_x, delta_y, ctrl) {
                state.transformation_matrix.translate(delta_x, delta_y);
                recompute_layout(state);
                recompute_geometry(state);
                return;
            }

            let factor = if delta_y > 0.0 { 1.1 } else { 0.9 };
            let anchor = cursor.unwrap_or_else(|| {
                Point::new(
                    state.transformation_matrix.trans_x,
                    state.transformation_matrix.trans_y,
                )
            });
            transform_viewport(state, anchor, Point::new(0.0, 0.0), factor);
        }
        FloorAction::TransformViewport {
            anchor,
            translation,
            zoom_factor,
        } => {
            transform_viewport(state, anchor, translation, zoom_factor);
        }
        FloorAction::PointerWheelChangedWithContext {
            canvas_view,
            delta_x,
            delta_y,
            control_modifier,
            position,
        } => {
            state.last_canvas_view = Some(canvas_view);
            state.last_wheel_control_modifier = control_modifier;
            state.last_wheel_position = position;
            reduce(
                state,
                FloorAction::PointerWheelChanged {
                    delta_x,
                    delta_y,
                    ctrl: control_modifier,
                    cursor: position,
                },
            );
        }
        FloorAction::Touch {
            id,
            action,
            point,
            is_in_contact,
            device,
        } => {
            state.last_touch_device = Some(device);
            if device != TouchDeviceType::Touch {
                if action == TouchAction::Cancelled {
                    state.active_touches.clear();
                    state.pinch_distance = None;
                    state.pointer_anchor = None;
                }
                return;
            }
            match action {
                TouchAction::Pressed | TouchAction::Moved => {
                    if is_in_contact {
                        state.active_touches.insert(id, point);
                    }
                    if state.active_touches.len() == 2 {
                        let touch_points: Vec<Point> =
                            state.active_touches.values().copied().collect();
                        let pinch = distance(touch_points[0], touch_points[1]);
                        let previous = state.pinch_distance.replace(pinch);
                        if let Some(previous_distance) = previous
                            && previous_distance > 0.0001
                        {
                            let factor = pinch / previous_distance;
                            let current = state.transformation_matrix.scale_x;
                            state
                                .transformation_matrix
                                .set_uniform_scale(current * factor);
                            recompute_layout(state);
                            recompute_geometry(state);
                        }
                    }
                }
                TouchAction::Released => {
                    state.active_touches.remove(&id);
                    if state.active_touches.len() < 2 {
                        state.pinch_distance = None;
                    }
                }
                TouchAction::Cancelled => {
                    state.active_touches.clear();
                    state.pinch_distance = None;
                    state.pointer_anchor = None;
                }
            }
        }
        FloorAction::TouchWithContext {
            canvas_view,
            event_args,
        } => {
            state.last_canvas_view = Some(canvas_view);
            state.last_touch_event = Some(event_args);
            reduce(
                state,
                FloorAction::Touch {
                    id: event_args.id,
                    action: event_args.action,
                    point: event_args.location,
                    is_in_contact: event_args.in_contact,
                    device: event_args.device_type,
                },
            );
        }
        FloorAction::SetLayout {
            width_px,
            height_px,
        } => {
            state.layout_width_px = width_px.max(12.0);
            state.layout_height_px = height_px.max(12.0);
            recompute_layout(state);
            recompute_geometry(state);
        }
        FloorAction::SetAxisLabels { x_axis, y_axis } => {
            state.axis_labels = vec![
                AxisLabel {
                    text: x_axis,
                    position: Point::new(0.0, 0.0),
                },
                AxisLabel {
                    text: y_axis,
                    position: Point::new(0.0, 0.0),
                },
            ];
            recompute_geometry(state);
        }
        FloorAction::SetLegendEntries { entries } => {
            state.legend_entries = entries
                .into_iter()
                .map(|(label, color)| super::state::LegendEntry {
                    shortcut: String::new(),
                    name: label,
                    position_text: String::new(),
                    color,
                })
                .collect();
            recompute_geometry(state);
        }
        FloorAction::SetPlacementRemaining { count } => {
            state.placement_remaining = count;
        }
        FloorAction::SetSvgOverlay { svg_path } => {
            state.svg_path = svg_path;
            state.svg_source_path = None;
            recompute_geometry(state);
        }
        FloorAction::ResetViewport => {
            state.transformation_matrix = super::state::Matrix::identity();
            recompute_layout(state);
            recompute_geometry(state);
        }
        FloorAction::SetZoom { zoom } => {
            state.zoom = zoom.max(0.1);
            state.metrics = FloorLayoutMetrics::from_zoom(state.zoom);
            recompute_layout(state);
            recompute_geometry(state);
        }
        FloorAction::SetSnapToGrid {
            enabled,
            resolution,
        } => {
            state.snap_to_grid = enabled;
            state.grid_resolution = resolution.max(1);
        }
        FloorAction::InterpolateAudioPosition { from, to, progress } => {
            let clamped_progress = progress.clamp(0.0, 1.0);
            state.interpolated_positions = from
                .iter()
                .zip(to.iter())
                .map(|(from_position, to_position)| FloorPosition {
                    x: from_position.x + (to_position.x - from_position.x) * clamped_progress,
                    y: from_position.y + (to_position.y - from_position.y) * clamped_progress,
                })
                .collect();
            recompute_geometry(state);
        }
    }
}

pub fn refresh_render_geometry(state: &mut FloorState) {
    recompute_layout(state);
    recompute_geometry(state);
}

fn point_in_rectangle(x: f64, y: f64, start: Point, end: Point) -> bool {
    let min_x = start.x.min(end.x);
    let max_x = start.x.max(end.x);
    let min_y = start.y.min(end.y);
    let max_y = start.y.max(end.y);
    x >= min_x && x <= max_x && y >= min_y && y <= max_y
}

fn selection_center(positions: &[FloorPosition], selected: &[usize]) -> Option<Point> {
    if selected.is_empty() {
        return None;
    }

    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    let mut count = 0.0;
    for index in selected {
        let position = positions.get(*index)?;
        sum_x += position.x;
        sum_y += position.y;
        count += 1.0;
    }

    Some(Point::new(sum_x / count, sum_y / count))
}

fn rotate_selected(state: &mut FloorState, center: Point, start: Point, end: Point) {
    let start_angle = (start.y - center.y).atan2(start.x - center.x);
    let end_angle = (end.y - center.y).atan2(end.x - center.x);
    let rotation = end_angle - start_angle;

    let selected = state.selected_positions.clone();
    for index in selected {
        if let Some(position) = state.positions.get_mut(index) {
            let translated_x = position.x - center.x;
            let translated_y = position.y - center.y;
            let rotated_x = translated_x * rotation.cos() - translated_y * rotation.sin();
            let rotated_y = translated_x * rotation.sin() + translated_y * rotation.cos();
            position.x = center.x + rotated_x;
            position.y = center.y + rotated_y;
        }
    }
}

fn snap_to_grid(value: f64, resolution: i32) -> f64 {
    let step = 1.0 / f64::from(resolution.max(1));
    (value / step).round() * step
}

fn distance(left: Point, right: Point) -> f64 {
    ((right.x - left.x).powi(2) + (right.y - left.y).powi(2)).sqrt()
}

fn distance_squared(left: Point, right: Point) -> f64 {
    (right.x - left.x).powi(2) + (right.y - left.y).powi(2)
}

fn should_pan_with_wheel(delta_x: f64, delta_y: f64, control_modifier: bool) -> bool {
    if control_modifier {
        return false;
    }

    if delta_x.abs() > f64::EPSILON {
        return true;
    }

    !is_notched_wheel_delta(delta_y)
}

fn is_notched_wheel_delta(delta: f64) -> bool {
    const WHEEL_NOTCH_DELTA: f64 = 120.0;
    const WHEEL_NOTCH_EPSILON: f64 = 0.5;

    let magnitude = delta.abs();
    if magnitude <= f64::EPSILON {
        return false;
    }

    let notch_count = (magnitude / WHEEL_NOTCH_DELTA).round();
    if notch_count < 1.0 {
        return false;
    }

    let expected = notch_count * WHEEL_NOTCH_DELTA;
    (magnitude - expected).abs() <= WHEEL_NOTCH_EPSILON
}

fn transform_viewport(state: &mut FloorState, anchor: Point, translation: Point, zoom_factor: f64) {
    if !zoom_factor.is_finite() || zoom_factor <= 0.0 {
        return;
    }
    let matrix = &mut state.transformation_matrix;
    let scale = (matrix.scale_x * zoom_factor).clamp(0.1, 10.0);
    let ratio = scale / matrix.scale_x;
    matrix.trans_x = anchor.x + (matrix.trans_x - anchor.x) * ratio + translation.x;
    matrix.trans_y = anchor.y + (matrix.trans_y - anchor.y) * ratio + translation.y;
    matrix.set_uniform_scale(scale);
    recompute_layout(state);
    recompute_geometry(state);
}

fn recompute_layout(state: &mut FloorState) {
    let header_height = (60.0 * state.zoom).max(12.0);
    let content_height = (state.layout_height_px - header_height).max(12.0);
    let horizontal_meters = f64::from((state.floor_left + state.floor_right).max(1));
    let vertical_meters = f64::from((state.floor_front + state.floor_back).max(1));
    let padding = (46.0 * state.zoom).max(12.0);
    let scale_x =
        ((state.layout_width_px - (padding * 2.0)).max(12.0) / horizontal_meters).max(0.1);
    let scale_y = ((content_height - (padding * 2.0)).max(12.0) / vertical_meters).max(0.1);
    let meters_to_px = scale_x.min(scale_y);
    let base_floor_width = horizontal_meters * meters_to_px;
    let base_floor_height = vertical_meters * meters_to_px;
    let base_center_x = state.layout_width_px / 2.0;
    let base_center_y = header_height + (content_height / 2.0);
    let base_floor_x = base_center_x - f64::from(state.floor_left) * meters_to_px;
    let base_floor_y = base_center_y - f64::from(state.floor_front) * meters_to_px;
    let user_scale = state.transformation_matrix.scale_x.max(0.1);
    let user_translate_x = state.transformation_matrix.trans_x;
    let user_translate_y = state.transformation_matrix.trans_y;
    let reference_meters_to_px = reference_meters_to_px(state, horizontal_meters, vertical_meters);

    state.layout_scale = meters_to_px / reference_meters_to_px;
    state.header_height_px = header_height * state.layout_scale * user_scale;
    state.content_height_px = content_height;
    state.floor_x = base_floor_x * user_scale + user_translate_x;
    state.floor_y = base_floor_y * user_scale + user_translate_y;
    state.floor_width = base_floor_width * user_scale;
    state.floor_height = base_floor_height * user_scale;
    state.center_x = state.floor_x + (state.floor_width / 2.0);
    state.center_y = state.floor_y + (state.floor_height / 2.0);
}

fn reference_meters_to_px(state: &FloorState, horizontal_meters: f64, vertical_meters: f64) -> f64 {
    let header_height = (60.0 * state.zoom).max(12.0);
    let content_height = (REFERENCE_LAYOUT_HEIGHT_PX - header_height).max(12.0);
    let padding = (46.0 * state.zoom).max(12.0);
    let scale_x =
        ((REFERENCE_LAYOUT_WIDTH_PX - (padding * 2.0)).max(12.0) / horizontal_meters).max(0.1);
    let scale_y = ((content_height - (padding * 2.0)).max(12.0) / vertical_meters).max(0.1);

    scale_x.min(scale_y)
}

fn recompute_geometry(state: &mut FloorState) {
    let layout_transform_scale = floor_layout_transform_scale(state);
    let top_side_label_reserved_height =
        top_side_label_reserved_height(state, layout_transform_scale);
    refresh_svg_overlay_source(state);
    state.background_rect = Some(RectPrimitive::from_xywh(
        state.floor_x,
        state.floor_y,
        state.floor_width,
        state.floor_height,
    ));
    state.header_overlay_rect = Some(RectPrimitive::from_xywh(
        state.floor_x,
        state.floor_y - top_side_label_reserved_height - state.header_height_px,
        state.floor_width,
        state.header_height_px,
    ));
    state.legend_panel_rect = if !state.show_legend || !has_legend_entries(state) {
        None
    } else {
        let legend_margin = 48.0 * state.zoom * layout_transform_scale;
        let legend_width = state.metrics.legend_panel_width * layout_transform_scale;
        let legend_height = legend_panel_height(state, layout_transform_scale);
        let legend_x = state.floor_x + state.floor_width + legend_margin;
        let legend_y = state.floor_y;
        Some(RectPrimitive::from_xywh(
            legend_x,
            legend_y,
            legend_width,
            legend_height,
        ))
    };
    state.svg_overlay_bounds = state
        .svg_path
        .as_ref()
        .map(|_| svg_overlay_bounds(state, layout_transform_scale));

    state.grid_lines.clear();
    if state.show_grid_lines {
        let grid_step = 1.0 / f64::from(state.grid_resolution.max(1));
        let max_horizontal = state.floor_left.max(state.floor_right);
        let max_vertical = state.floor_front.max(state.floor_back);
        let mut meter = grid_step;
        while meter <= f64::from(max_horizontal) + 0.0001 {
            if meter <= f64::from(state.floor_left) {
                let x = map_floor_coordinate_to_canvas(state, -meter, 0.0).x;
                state.grid_lines.push(LineSegment {
                    from: Point::new(x, state.floor_y),
                    to: Point::new(x, state.floor_y + state.floor_height),
                });
            }
            if meter <= f64::from(state.floor_right) {
                let x = map_floor_coordinate_to_canvas(state, meter, 0.0).x;
                state.grid_lines.push(LineSegment {
                    from: Point::new(x, state.floor_y),
                    to: Point::new(x, state.floor_y + state.floor_height),
                });
            }
            meter += grid_step;
        }

        meter = grid_step;
        while meter <= f64::from(max_vertical) + 0.0001 {
            if meter <= f64::from(state.floor_front) {
                let y = map_floor_coordinate_to_canvas(state, 0.0, meter).y;
                state.grid_lines.push(LineSegment {
                    from: Point::new(state.floor_x, y),
                    to: Point::new(state.floor_x + state.floor_width, y),
                });
            }
            if meter <= f64::from(state.floor_back) {
                let y = map_floor_coordinate_to_canvas(state, 0.0, -meter).y;
                state.grid_lines.push(LineSegment {
                    from: Point::new(state.floor_x, y),
                    to: Point::new(state.floor_x + state.floor_width, y),
                });
            }
            meter += grid_step;
        }
    }
    state.center_mark_segments = vec![
        LineSegment {
            from: Point::new(state.floor_x, state.center_y),
            to: Point::new(state.floor_x + state.floor_width, state.center_y),
        },
        LineSegment {
            from: Point::new(state.center_x, state.floor_y),
            to: Point::new(state.center_x, state.floor_y + state.floor_height),
        },
    ];

    state.path_segments.clear();
    state.dashed_path_segments.clear();
    state.colored_path_segments.clear();
    state.colored_dashed_path_segments.clear();
    state.rendered_positions.clear();
    if state.source_positions.is_empty() {
        let active_positions = if state.interpolated_positions.is_empty() {
            state.positions.clone()
        } else {
            state.interpolated_positions.clone()
        };

        for window in active_positions.windows(2) {
            let first = window[0];
            let second = window[1];
            state.path_segments.push(LineSegment {
                from: transform_position(state, first),
                to: transform_position(state, second),
            });
        }

        state.dashed_path_segments = build_dashed_segments(&state.path_segments, 24.0 * state.zoom);
        state.position_circles = active_positions
            .iter()
            .map(|position| transform_position(state, *position))
            .collect();
        state.position_labels = active_positions
            .iter()
            .enumerate()
            .map(|(index, position)| LabeledPoint {
                text: (index + 1).to_string(),
                point: transform_position(state, *position),
            })
            .collect();
    } else {
        state.position_circles.clear();
        state.position_labels.clear();
        state.rendered_positions = build_rendered_positions(state);
        state.position_circles = state
            .rendered_positions
            .iter()
            .map(|position| position.point)
            .collect();
        state.position_labels = state
            .rendered_positions
            .iter()
            .enumerate()
            .map(|(index, position)| {
                let label = if position.shortcut.trim().is_empty() {
                    (index + 1).to_string()
                } else {
                    position.shortcut.clone()
                };
                LabeledPoint {
                    text: label,
                    point: position.point,
                }
            })
            .collect();
        if state.draw_path_to {
            state.colored_path_segments = build_scene_path_segments(
                &state.source_positions,
                &state.next_source_positions,
                false,
                state,
            );
            state.path_segments = plain_line_segments(&state.colored_path_segments);
        }
        if state.draw_path_from {
            state.colored_dashed_path_segments = build_scene_path_segments(
                &state.previous_source_positions,
                &state.source_positions,
                true,
                state,
            );
            state.dashed_path_segments = plain_line_segments(&state.colored_dashed_path_segments);
        }
        if state.positions_at_side {
            state.axis_labels = build_side_axis_labels(state);
        } else {
            state.axis_labels.clear();
        }
        state.legend_entries = build_legend_entries(state);
    }

    state.selection_segments.clear();
    if let Some((start, end)) = state.selection_rectangle {
        let top_left = transform_point(state, Point::new(start.x.min(end.x), start.y.min(end.y)));
        let top_right = transform_point(state, Point::new(start.x.max(end.x), start.y.min(end.y)));
        let bottom_left =
            transform_point(state, Point::new(start.x.min(end.x), start.y.max(end.y)));
        let bottom_right =
            transform_point(state, Point::new(start.x.max(end.x), start.y.max(end.y)));
        state.selection_segments = vec![
            LineSegment {
                from: top_left,
                to: top_right,
            },
            LineSegment {
                from: top_right,
                to: bottom_right,
            },
            LineSegment {
                from: bottom_right,
                to: bottom_left,
            },
            LineSegment {
                from: bottom_left,
                to: top_left,
            },
        ];
    }

    if state.source_positions.is_empty() {
        refresh_axis_label_positions(state);
    }

    state.layer_order = vec![
        FloorLayer::Background,
        FloorLayer::GridLines,
        FloorLayer::FloorSvg,
        FloorLayer::PathSegments,
        FloorLayer::PositionCircles,
        FloorLayer::PositionNumbers,
        FloorLayer::SelectionSegments,
        FloorLayer::HeaderOverlay,
    ];
}

fn transform_position(state: &FloorState, position: FloorPosition) -> Point {
    transform_point(state, Point::new(position.x, position.y))
}

fn transform_point(state: &FloorState, point: Point) -> Point {
    Point::new(
        point.x * state.transformation_matrix.scale_x + state.transformation_matrix.trans_x,
        point.y * state.transformation_matrix.scale_y + state.transformation_matrix.trans_y,
    )
}

pub(crate) fn pixels_per_meter(state: &FloorState) -> f64 {
    let width_meters = f64::from((state.floor_left + state.floor_right).max(1));
    let height_meters = f64::from((state.floor_front + state.floor_back).max(1));
    let scale_x = state.floor_width / width_meters;
    let scale_y = state.floor_height / height_meters;
    scale_x.min(scale_y)
}

pub(crate) fn map_floor_coordinate_to_canvas(state: &FloorState, x: f64, y: f64) -> Point {
    let scale = pixels_per_meter(state);
    Point::new(state.center_x + x * scale, state.center_y - y * scale)
}

fn build_rendered_positions(state: &FloorState) -> Vec<RenderedFloorPosition> {
    state
        .source_positions
        .iter()
        .enumerate()
        .map(|(index, position)| {
            let active =
                state
                    .interpolated_positions
                    .get(index)
                    .copied()
                    .unwrap_or(FloorPosition {
                        x: position.x,
                        y: position.y,
                    });
            let fill_color = visible_fill_color(
                position.fill_color,
                apply_transparency(position.fill_color, state.transparency),
            );
            let border_color = visible_border_color(
                position.border_color,
                apply_transparency(position.border_color, state.transparency),
            );
            RenderedFloorPosition {
                orientation_degrees: position.orientation_degrees,
                head_angle_degrees: position.head_angle_degrees,
                point: map_floor_coordinate_to_canvas(state, active.x, active.y),
                fill_color,
                border_color,
                text_color: pick_black_or_white(fill_color),
                shortcut: position.shortcut.clone(),
                is_selected: state.selected_positions.contains(&index),
                has_dancer: position.has_dancer,
            }
        })
        .collect()
}

fn build_side_axis_labels(state: &FloorState) -> Vec<AxisLabel> {
    let mut x_values: Vec<f64> = state
        .source_positions
        .iter()
        .map(|position| position.x)
        .collect();
    let mut y_values: Vec<f64> = state
        .source_positions
        .iter()
        .map(|position| position.y)
        .collect();
    x_values.sort_by(|left, right| left.total_cmp(right));
    y_values.sort_by(|left, right| left.total_cmp(right));
    x_values.dedup_by(|left, right| (*left - *right).abs() < 0.001);
    y_values.dedup_by(|left, right| (*left - *right).abs() < 0.001);

    let mut labels = Vec::with_capacity((x_values.len() + y_values.len()).saturating_mul(2));
    let transform_scale = floor_layout_transform_scale(state);
    let top_label_vertical_gap = state.metrics.top_label_vertical_gap * transform_scale;
    let bottom_label_vertical_gap = state.metrics.bottom_label_vertical_gap * transform_scale;
    let side_label_left_gap = state.metrics.side_label_left_gap * transform_scale;
    let side_label_right_gap = state.metrics.side_label_right_gap * transform_scale;

    for value in x_values {
        let top_point = map_floor_coordinate_to_canvas(state, value, f64::from(state.floor_front));
        let bottom_point =
            map_floor_coordinate_to_canvas(state, value, -f64::from(state.floor_back));
        labels.push(AxisLabel {
            text: format_position_value(value),
            position: Point::new(top_point.x, state.floor_y - top_label_vertical_gap),
        });
        labels.push(AxisLabel {
            text: format_position_value(value),
            position: Point::new(
                bottom_point.x,
                state.floor_y + state.floor_height + bottom_label_vertical_gap,
            ),
        });
    }
    for value in y_values {
        let left_point = map_floor_coordinate_to_canvas(state, -f64::from(state.floor_left), value);
        let right_point =
            map_floor_coordinate_to_canvas(state, f64::from(state.floor_right), value);
        labels.push(AxisLabel {
            text: format_position_value(value),
            position: Point::new(state.floor_x - side_label_left_gap, left_point.y),
        });
        labels.push(AxisLabel {
            text: format_position_value(value),
            position: Point::new(
                state.floor_x + state.floor_width + side_label_right_gap,
                right_point.y,
            ),
        });
    }
    labels
}

fn build_legend_entries(state: &FloorState) -> Vec<LegendEntry> {
    let mut entries: Vec<LegendEntry> = state
        .source_positions
        .iter()
        .enumerate()
        .filter(|(_, position)| position.has_dancer)
        .map(|(index, position)| {
            let active =
                state
                    .interpolated_positions
                    .get(index)
                    .copied()
                    .unwrap_or(FloorPosition {
                        x: position.x,
                        y: position.y,
                    });
            LegendEntry {
                shortcut: position.shortcut.clone(),
                name: position.dancer_name.clone(),
                position_text: format_position_text(active.x, active.y),
                color: apply_transparency(position.fill_color, state.transparency),
            }
        })
        .collect();
    entries.sort_by(|left, right| {
        left.shortcut
            .to_ascii_lowercase()
            .cmp(&right.shortcut.to_ascii_lowercase())
            .then(
                left.name
                    .to_ascii_lowercase()
                    .cmp(&right.name.to_ascii_lowercase()),
            )
    });
    entries
}

fn has_legend_entries(state: &FloorState) -> bool {
    if state.source_positions.is_empty() {
        !state.legend_entries.is_empty()
    } else {
        state
            .source_positions
            .iter()
            .any(|position| position.has_dancer)
    }
}

fn build_scene_path_segments(
    from_positions: &[SceneRenderPosition],
    to_positions: &[SceneRenderPosition],
    use_darker_color: bool,
    state: &FloorState,
) -> Vec<ColoredLineSegment> {
    let mut segments = Vec::with_capacity(to_positions.len().saturating_mul(32));
    for to_position in to_positions {
        let Some(dancer_key) = to_position.dancer_key.as_deref() else {
            continue;
        };
        let Some(from_position) = from_positions
            .iter()
            .find(|candidate| candidate.dancer_key.as_deref() == Some(dancer_key))
        else {
            continue;
        };

        let color = visible_fill_color(
            to_position.fill_color,
            apply_transparency(to_position.fill_color, state.transparency),
        );
        append_scene_curve_segments(
            from_position,
            to_position,
            color,
            use_darker_color,
            state,
            &mut segments,
        );
    }
    segments
}

fn plain_line_segments(segments: &[ColoredLineSegment]) -> Vec<LineSegment> {
    segments
        .iter()
        .map(|segment| LineSegment {
            from: segment.from,
            to: segment.to,
        })
        .collect()
}

fn append_scene_curve_segments(
    from_position: &SceneRenderPosition,
    to_position: &SceneRenderPosition,
    color: [u8; 4],
    dashed: bool,
    state: &FloorState,
    segments: &mut Vec<ColoredLineSegment>,
) {
    const CURVE_STEPS: usize = 32;

    let mut push_segment = |from: Point, to: Point| {
        append_colored_curve_segment(from, to, color, dashed, state, segments);
    };
    sample_curve_segments(from_position, to_position, CURVE_STEPS, &mut push_segment);
}

fn append_colored_curve_segment(
    from: Point,
    to: Point,
    color: [u8; 4],
    dashed: bool,
    state: &FloorState,
    segments: &mut Vec<ColoredLineSegment>,
) {
    let segment = LineSegment {
        from: map_floor_coordinate_to_canvas(state, from.x, from.y),
        to: map_floor_coordinate_to_canvas(state, to.x, to.y),
    };

    if dashed {
        append_dashed_colored_segment(segment, color, 12.0, segments);
    } else {
        segments.push(ColoredLineSegment {
            from: segment.from,
            to: segment.to,
            color,
        });
    }
}

fn sample_curve_segments(
    from_position: &SceneRenderPosition,
    to_position: &SceneRenderPosition,
    steps: usize,
    append_segment: &mut impl FnMut(Point, Point),
) {
    let start = Point::new(from_position.x, from_position.y);
    let end = Point::new(to_position.x, to_position.y);
    let Some(control1_x) = from_position.curve1_x else {
        append_segment(start, end);
        return;
    };
    let Some(control1_y) = from_position.curve1_y else {
        append_segment(start, end);
        return;
    };
    let control1 = Point::new(control1_x, control1_y);
    if let (Some(control2_x), Some(control2_y)) = (from_position.curve2_x, from_position.curve2_y) {
        sample_cubic_curve_segments(
            start,
            control1,
            Point::new(control2_x, control2_y),
            end,
            steps,
            append_segment,
        );
        return;
    }
    sample_quadratic_curve_segments(start, control1, end, steps, append_segment);
}

fn sample_quadratic_curve_segments(
    start: Point,
    control: Point,
    end: Point,
    steps: usize,
    append_segment: &mut impl FnMut(Point, Point),
) {
    let mut previous = start;
    for index in 1..=steps {
        let t = usize_to_f64(index) / usize_to_f64(steps.max(1));
        let u = 1.0 - t;
        let next = Point::new(
            u * u * start.x + 2.0 * u * t * control.x + t * t * end.x,
            u * u * start.y + 2.0 * u * t * control.y + t * t * end.y,
        );
        append_segment(previous, next);
        previous = next;
    }
}

fn sample_cubic_curve_segments(
    start: Point,
    control1: Point,
    control2: Point,
    end: Point,
    steps: usize,
    append_segment: &mut impl FnMut(Point, Point),
) {
    let mut previous = start;
    for index in 1..=steps {
        let t = usize_to_f64(index) / usize_to_f64(steps.max(1));
        let u = 1.0 - t;
        let uu = u * u;
        let tt = t * t;
        let next = Point::new(
            uu * u * start.x
                + 3.0 * uu * t * control1.x
                + 3.0 * u * tt * control2.x
                + tt * t * end.x,
            uu * u * start.y
                + 3.0 * uu * t * control1.y
                + 3.0 * u * tt * control2.y
                + tt * t * end.y,
        );
        append_segment(previous, next);
        previous = next;
    }
}

fn append_dashed_colored_segment(
    segment: LineSegment,
    color: [u8; 4],
    dash_length: f64,
    segments: &mut Vec<ColoredLineSegment>,
) {
    let dx = segment.to.x - segment.from.x;
    let dy = segment.to.y - segment.from.y;
    let length = (dx * dx + dy * dy).sqrt();
    if length <= 0.001 {
        return;
    }

    let ux = dx / length;
    let uy = dy / length;
    let mut progress = 0.0;
    let step = dash_length.max(1.0);
    while progress < length {
        let dash_end = (progress + step).min(length);
        segments.push(ColoredLineSegment {
            from: Point::new(
                segment.from.x + ux * progress,
                segment.from.y + uy * progress,
            ),
            to: Point::new(
                segment.from.x + ux * dash_end,
                segment.from.y + uy * dash_end,
            ),
            color,
        });
        progress += step * 2.0;
    }
}

fn apply_transparency(color: [u8; 4], transparency: f64) -> [u8; 4] {
    let opacity = (1.0 - transparency.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let alpha = (f64::from(color[3]) * opacity)
        .round()
        .clamp(0.0, f64::from(u8::MAX)) as u8;
    [color[0], color[1], color[2], alpha]
}

fn floor_transform_scale(state: &FloorState) -> f64 {
    state.transformation_matrix.scale_x.max(0.1)
}

fn floor_layout_transform_scale(state: &FloorState) -> f64 {
    state.layout_scale * floor_transform_scale(state)
}

fn refresh_svg_overlay_source(state: &mut FloorState) {
    let requested_path = state
        .svg_path
        .as_ref()
        .map(|path| path.trim().to_string())
        .filter(|path| !path.is_empty());
    if state.svg_source_path == requested_path {
        return;
    }

    state.svg_source_path = requested_path.clone();
    state.svg_source_bytes = requested_path.and_then(|path| read_svg_overlay_bytes(path.as_str()));
    state.svg_source_size = state
        .svg_source_bytes
        .as_deref()
        .and_then(svg_source_size_from_bytes);
}

#[cfg(not(target_arch = "wasm32"))]
fn read_svg_overlay_bytes(path: &str) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}

#[cfg(target_arch = "wasm32")]
fn read_svg_overlay_bytes(_path: &str) -> Option<Vec<u8>> {
    None
}

fn svg_overlay_bounds(state: &FloorState, transform_scale: f64) -> RectPrimitive {
    let max_width = REFERENCE_LAYOUT_WIDTH_PX * state.zoom * transform_scale;
    let max_height =
        (REFERENCE_LAYOUT_HEIGHT_PX - (60.0 * state.zoom).max(12.0)) * state.zoom * transform_scale;
    let (width, height) = fit_svg_size(state.svg_source_size, max_width, max_height);
    RectPrimitive::from_xywh(
        state.center_x - (width / 2.0),
        state.center_y - (height / 2.0),
        width,
        height,
    )
}

fn fit_svg_size(source_size: Option<(f64, f64)>, max_width: f64, max_height: f64) -> (f64, f64) {
    let Some((source_width, source_height)) = source_size else {
        return (max_width, max_height);
    };
    if source_width <= 0.0 || source_height <= 0.0 {
        return (max_width, max_height);
    }

    let scale = (max_width / source_width).min(max_height / source_height);
    (source_width * scale, source_height * scale)
}

pub(crate) fn svg_source_size_from_bytes(bytes: &[u8]) -> Option<(f64, f64)> {
    let text = std::str::from_utf8(bytes).ok()?;
    if let Some(view_box) = svg_attribute(text, "viewBox") {
        let values = parse_svg_number_list(view_box.as_str());
        if values.len() >= 4 && values[2] > 0.0 && values[3] > 0.0 {
            return Some((values[2], values[3]));
        }
    }

    let width = svg_attribute(text, "width").and_then(|value| parse_svg_number(value.as_str()))?;
    let height =
        svg_attribute(text, "height").and_then(|value| parse_svg_number(value.as_str()))?;
    if width > 0.0 && height > 0.0 {
        return Some((width, height));
    }

    None
}

fn svg_attribute(text: &str, name: &str) -> Option<String> {
    let svg_start = text.find("<svg")?;
    let tag_end = text[svg_start..].find('>')? + svg_start;
    let tag = &text[svg_start..tag_end];
    let pattern = format!("{name}=");
    let attribute_start = tag.find(pattern.as_str())? + pattern.len();
    let quote = tag.as_bytes().get(attribute_start).copied()?;
    if quote != b'"' && quote != b'\'' {
        return None;
    }
    let value_start = attribute_start + 1;
    let value_end = tag[value_start..].find(quote as char)? + value_start;
    Some(tag[value_start..value_end].to_string())
}

fn parse_svg_number_list(value: &str) -> Vec<f64> {
    let mut numbers = Vec::new();
    let mut current = String::new();
    for character in value.chars() {
        if character == '-'
            && !current.is_empty()
            && !current.ends_with('e')
            && !current.ends_with('E')
        {
            if let Ok(value) = current.parse::<f64>() {
                numbers.push(value);
            }
            current.clear();
        }
        if character.is_ascii_digit() || matches!(character, '.' | '-' | '+' | 'e' | 'E') {
            current.push(character);
        } else if !current.is_empty() {
            if let Ok(value) = current.parse::<f64>() {
                numbers.push(value);
            }
            current.clear();
        }
    }
    if !current.is_empty()
        && let Ok(value) = current.parse::<f64>()
    {
        numbers.push(value);
    }
    numbers
}

fn parse_svg_number(value: &str) -> Option<f64> {
    let numeric = value
        .trim()
        .chars()
        .take_while(|character| {
            character.is_ascii_digit() || matches!(character, '.' | '-' | '+' | 'e' | 'E')
        })
        .collect::<String>();
    numeric.parse::<f64>().ok()
}

fn top_side_label_reserved_height(state: &FloorState, transform_scale: f64) -> f64 {
    if state.positions_at_side && !state.source_positions.is_empty() {
        return state.metrics.top_label_vertical_gap * transform_scale * 2.0;
    }

    0.0
}

fn legend_panel_height(state: &FloorState, transform_scale: f64) -> f64 {
    let row_height = legend_row_height(state, transform_scale);
    let content_height = (state.metrics.legend_content_padding_top * transform_scale)
        + (usize_to_f64(state.legend_entries.len()) * row_height)
        + (state.metrics.legend_content_padding_bottom * transform_scale);
    (state.metrics.legend_panel_height * transform_scale).max(content_height)
}

fn usize_to_f64(value: usize) -> f64 {
    u32::try_from(value).map_or(f64::from(u32::MAX), f64::from)
}

fn legend_row_height(state: &FloorState, transform_scale: f64) -> f64 {
    24.0 * state.zoom * transform_scale
}

fn visible_fill_color(source_color: [u8; 4], rendered_color: [u8; 4]) -> [u8; 4] {
    if source_color[3] > 0 {
        return rendered_color;
    }

    [224, 224, 224, 255]
}

fn visible_border_color(source_color: [u8; 4], rendered_color: [u8; 4]) -> [u8; 4] {
    if source_color[3] > 0 {
        return rendered_color;
    }

    [120, 120, 120, 255]
}

fn pick_black_or_white(color: [u8; 4]) -> [u8; 4] {
    let luminance = relative_luminance(color[0], color[1], color[2]);
    let contrast_black = (luminance + 0.05) / 0.05;
    let contrast_white = 1.05 / (luminance + 0.05);
    if contrast_white > contrast_black {
        [255, 255, 255, 255]
    } else {
        [0, 0, 0, 255]
    }
}

fn relative_luminance(red: u8, green: u8, blue: u8) -> f64 {
    let red = linearize_channel(f64::from(red) / 255.0);
    let green = linearize_channel(f64::from(green) / 255.0);
    let blue = linearize_channel(f64::from(blue) / 255.0);
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

fn linearize_channel(channel: f64) -> f64 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn format_position_value(value: f64) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    let mut text = format!("{rounded:.2}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text.is_empty() {
        text.push('0');
    }
    text
}

fn format_position_text(x: f64, y: f64) -> String {
    format!("({x:.2}, {y:.2})")
}

fn refresh_axis_label_positions(state: &mut FloorState) {
    let axis_offset = 24.0 * state.zoom * floor_layout_transform_scale(state);
    let x_text = state
        .axis_labels
        .first()
        .map(|label| label.text.clone())
        .unwrap_or_else(|| "X".to_string());
    let y_text = state
        .axis_labels
        .get(1)
        .map(|label| label.text.clone())
        .unwrap_or_else(|| "Y".to_string());

    state.axis_labels = vec![
        AxisLabel {
            text: x_text,
            position: Point::new(
                state.floor_x + (state.floor_width / 2.0),
                state.floor_y - axis_offset,
            ),
        },
        AxisLabel {
            text: y_text,
            position: Point::new(
                state.floor_x - axis_offset,
                state.floor_y + (state.floor_height / 2.0),
            ),
        },
    ];
}

fn build_dashed_segments(source: &[LineSegment], dash_length: f64) -> Vec<LineSegment> {
    let mut dashed = Vec::new();
    for segment in source {
        let dx = segment.to.x - segment.from.x;
        let dy = segment.to.y - segment.from.y;
        let length = (dx * dx + dy * dy).sqrt();
        if length <= 0.001 {
            continue;
        }
        let ux = dx / length;
        let uy = dy / length;
        let mut progress = 0.0;
        let step = dash_length.max(1.0);
        while progress < length {
            let dash_end = (progress + step).min(length);
            dashed.push(LineSegment {
                from: Point::new(
                    segment.from.x + ux * progress,
                    segment.from.y + uy * progress,
                ),
                to: Point::new(
                    segment.from.x + ux * dash_end,
                    segment.from.y + uy * dash_end,
                ),
            });
            progress += step * 2.0;
        }
    }
    dashed
}
