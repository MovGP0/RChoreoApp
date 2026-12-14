use super::state::CanvasViewHandle;
use super::state::FloorPosition;
use super::state::InteractionMode;
use super::state::Point;
use super::state::PointerEventArgs;
use super::state::TouchAction;
use super::state::TouchDeviceType;
use super::state::TouchEventArgs;

#[derive(Debug, Clone, PartialEq)]
pub enum FloorAction {
    Initialize,
    DrawFloor,
    RedrawFloor,
    SetInteractionMode {
        mode: InteractionMode,
    },
    SetPositions {
        positions: Vec<FloorPosition>,
    },
    SelectRectangle {
        start: Point,
        end: Point,
    },
    MoveSelectedByDelta {
        delta_x: f64,
        delta_y: f64,
    },
    RotateSelectedAroundCenter {
        start: Point,
        end: Point,
    },
    SetPivotFromPoint {
        point: Point,
    },
    RotateSelectedAroundPivot {
        start: Point,
        end: Point,
    },
    ScaleSelected {
        start: Point,
        end: Point,
    },
    PlacePosition {
        point: Point,
    },
    ClearSelection,
    PointerPressed {
        point: Point,
    },
    PointerPressedWithContext {
        canvas_view: CanvasViewHandle,
        event_args: PointerEventArgs,
    },
    PointerMoved {
        point: Point,
    },
    PointerMovedWithContext {
        canvas_view: CanvasViewHandle,
        event_args: PointerEventArgs,
    },
    PointerReleased {
        point: Point,
    },
    PointerReleasedWithContext {
        canvas_view: CanvasViewHandle,
        event_args: PointerEventArgs,
    },
    PointerWheelChanged {
        delta_x: f64,
        delta_y: f64,
        ctrl: bool,
        cursor: Option<Point>,
    },
    PointerWheelChangedWithContext {
        canvas_view: CanvasViewHandle,
        delta_x: f64,
        delta_y: f64,
        control_modifier: bool,
        position: Option<Point>,
    },
    Touch {
        id: i64,
        action: TouchAction,
        point: Point,
        is_in_contact: bool,
        device: TouchDeviceType,
    },
    TouchWithContext {
        canvas_view: CanvasViewHandle,
        event_args: TouchEventArgs,
    },
    SetLayout {
        width_px: f64,
        height_px: f64,
    },
    SetAxisLabels {
        x_axis: String,
        y_axis: String,
    },
    SetLegendEntries {
        entries: Vec<(String, [u8; 4])>,
    },
    SetPlacementRemaining {
        count: Option<u32>,
    },
    SetSvgOverlay {
        svg_path: Option<String>,
    },
    ResetViewport,
    TransformViewport {
        anchor: Point,
        translation: Point,
        zoom_factor: f64,
    },
    SetZoom {
        zoom: f64,
    },
    SetSnapToGrid {
        enabled: bool,
        resolution: i32,
    },
    InterpolateAudioPosition {
        from: Vec<FloorPosition>,
        to: Vec<FloorPosition>,
        progress: f64,
    },
}

impl FloorAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::SelectRectangle { .. }
            | Self::MoveSelectedByDelta { .. }
            | Self::RotateSelectedAroundCenter { .. }
            | Self::SetPivotFromPoint { .. }
            | Self::RotateSelectedAroundPivot { .. }
            | Self::ScaleSelected { .. }
            | Self::PlacePosition { .. }
            | Self::ClearSelection
            | Self::PointerPressed { .. }
            | Self::PointerPressedWithContext { .. }
            | Self::PointerReleased { .. }
            | Self::PointerReleasedWithContext { .. }
            | Self::PointerWheelChanged { .. }
            | Self::PointerWheelChangedWithContext { .. }
            | Self::Touch { .. }
            | Self::TouchWithContext { .. } => true,
            Self::Initialize
            | Self::DrawFloor
            | Self::RedrawFloor
            | Self::SetInteractionMode { .. }
            | Self::SetPositions { .. }
            | Self::PointerMoved { .. }
            | Self::PointerMovedWithContext { .. }
            | Self::SetLayout { .. }
            | Self::SetAxisLabels { .. }
            | Self::SetLegendEntries { .. }
            | Self::SetPlacementRemaining { .. }
            | Self::SetSvgOverlay { .. }
            | Self::ResetViewport
            | Self::TransformViewport { .. }
            | Self::SetZoom { .. }
            | Self::SetSnapToGrid { .. }
            | Self::InterpolateAudioPosition { .. } => false,
        }
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::PointerPressed { .. }
            | Self::PointerPressedWithContext { .. }
            | Self::PointerReleased { .. }
            | Self::PointerReleasedWithContext { .. }
            | Self::PointerMoved { .. }
            | Self::PointerMovedWithContext { .. } => "floor.pointer",
            Self::PointerWheelChanged { .. } | Self::PointerWheelChangedWithContext { .. } => {
                "floor.wheel"
            }
            Self::Touch { .. } | Self::TouchWithContext { .. } => "floor.touch",
            Self::SelectRectangle { .. }
            | Self::MoveSelectedByDelta { .. }
            | Self::RotateSelectedAroundCenter { .. }
            | Self::SetPivotFromPoint { .. }
            | Self::RotateSelectedAroundPivot { .. }
            | Self::ScaleSelected { .. }
            | Self::PlacePosition { .. }
            | Self::ClearSelection => "floor.gesture",
            Self::DrawFloor | Self::RedrawFloor => "floor.draw",
            Self::ResetViewport | Self::TransformViewport { .. } | Self::SetZoom { .. } => {
                "floor.viewport"
            }
            Self::Initialize
            | Self::SetInteractionMode { .. }
            | Self::SetPositions { .. }
            | Self::SetLayout { .. }
            | Self::SetAxisLabels { .. }
            | Self::SetLegendEntries { .. }
            | Self::SetPlacementRemaining { .. }
            | Self::SetSvgOverlay { .. }
            | Self::SetSnapToGrid { .. }
            | Self::InterpolateAudioPosition { .. } => "floor",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FloorAction;
    use super::Point;

    #[test]
    fn pointer_moved_does_not_start_user_trace_span() {
        let action = FloorAction::PointerMoved {
            point: Point::new(12.0, 24.0),
        };

        assert!(!action.starts_user_trace_span());
    }

    #[test]
    fn pointer_pressed_reports_pointer_trace_source() {
        let action = FloorAction::PointerPressed {
            point: Point::new(12.0, 24.0),
        };

        assert_eq!(action.trace_source_component(), "floor.pointer");
    }
}
