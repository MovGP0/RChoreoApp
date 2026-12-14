use egui::Color32;
use egui::CornerRadius;
use egui::Id;
use egui::Order;
use egui::Pos2;
use egui::Rect;
use egui::RichText;
use egui::Sense;
use egui::Shape;
use egui::Stroke;
use egui::TextStyle;
use egui::TextWrapMode;
use egui::Ui;
use egui::WidgetText;
use egui::pos2;
use egui::vec2;

use crate::components::MaterialScrollArea;

const FIELD_CORNER_RADIUS: u8 = 4;
const FIELD_TEXT_PADDING_PX: f32 = 16.0;
const FIELD_ARROW_INSET_PX: f32 = 16.0;
const FIELD_ARROW_SIZE_PX: f32 = 12.0;
const MENU_MAX_VISIBLE_ITEMS: usize = 6;

#[must_use]
pub fn mode_dropdown(
    ui: &mut Ui,
    id: Id,
    selected_index: Option<usize>,
    labels: &[&str],
    enabled: bool,
    width: f32,
    item_height: f32,
) -> Option<usize> {
    let popup_id = id.with("popup");
    let selected_text = selected_index
        .and_then(|index| labels.get(index))
        .copied()
        .unwrap_or_default();
    let (rect, response) = ui.allocate_exact_size(vec2(width, item_height), Sense::click());
    if enabled && response.clicked() {
        egui::Popup::toggle_id(ui.ctx(), popup_id);
    }

    let is_open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    paint_dropdown_field(ui, rect, selected_text, enabled, is_open, is_open);

    let mut selected = None;
    if is_open {
        egui::Popup::open_id(ui.ctx(), popup_id);
        let menu_height = dropdown_menu_height(labels.len(), item_height);
        let popup_pos = dropdown_menu_position(rect, menu_height, ui.ctx().content_rect());
        let popup_response = egui::Area::new(popup_id)
            .order(dropdown_menu_layer_order())
            .fixed_pos(popup_pos)
            .show(ui.ctx(), |ui| {
                ui.set_min_width(width);

                let menu_fill = ui.visuals().widgets.noninteractive.bg_fill;
                let menu_stroke = ui.visuals().widgets.noninteractive.bg_stroke;
                egui::Frame::new()
                    .fill(menu_fill)
                    .stroke(menu_stroke)
                    .corner_radius(CornerRadius::same(FIELD_CORNER_RADIUS))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);

                        MaterialScrollArea::vertical()
                            .bounce_on_overscroll()
                            .max_height(menu_height)
                            .show(ui, |ui| {
                                ui.set_min_width(width);
                                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                                for (index, label) in labels.iter().enumerate() {
                                    let is_selected = selected_index == Some(index);
                                    let response = ui.add_sized(
                                        vec2(width, item_height),
                                        egui::Button::selectable(
                                            is_selected,
                                            RichText::new(*label).text_style(TextStyle::Body),
                                        )
                                        .corner_radius(0.0),
                                    );
                                    if response.clicked() {
                                        selected = Some(index);
                                        egui::Popup::close_id(ui.ctx(), popup_id);
                                    }
                                }
                            });
                    });
            });

        if should_close_dropdown_popup(ui, &response, &popup_response.response) {
            egui::Popup::close_id(ui.ctx(), popup_id);
        }
    }

    selected
}

#[must_use]
pub const fn dropdown_menu_layer_order() -> Order {
    Order::Foreground
}

fn should_close_dropdown_popup(
    ui: &Ui,
    field_response: &egui::Response,
    popup_response: &egui::Response,
) -> bool {
    let pointer_clicked = ui.ctx().input(|input| input.pointer.any_click());
    let escape_pressed = ui.ctx().input(|input| input.key_pressed(egui::Key::Escape));

    should_close_dropdown_popup_for_input(
        pointer_clicked,
        field_response.hovered(),
        popup_response.hovered(),
        escape_pressed,
    )
}

fn should_close_dropdown_popup_for_input(
    pointer_clicked: bool,
    field_hovered: bool,
    popup_hovered: bool,
    escape_pressed: bool,
) -> bool {
    let clicked_outside = pointer_clicked && !field_hovered && !popup_hovered;

    clicked_outside || escape_pressed
}

fn dropdown_menu_height(label_count: usize, item_height: f32) -> f32 {
    item_height * label_count.min(MENU_MAX_VISIBLE_ITEMS) as f32
}

fn dropdown_menu_position(field_rect: Rect, menu_height: f32, screen_rect: Rect) -> Pos2 {
    if field_rect.bottom() + menu_height <= screen_rect.bottom() {
        return field_rect.left_bottom();
    }

    if field_rect.top() - menu_height >= screen_rect.top() {
        return pos2(field_rect.left(), field_rect.top() - menu_height);
    }

    field_rect.left_bottom()
}

fn paint_dropdown_field(
    ui: &Ui,
    rect: Rect,
    text: &str,
    enabled: bool,
    active: bool,
    arrow_up: bool,
) {
    let visuals = &ui.visuals().widgets;
    let fill = if enabled {
        visuals.inactive.weak_bg_fill
    } else {
        visuals.inactive.weak_bg_fill.gamma_multiply(0.38)
    };
    let text_color = if enabled {
        ui.visuals().text_color()
    } else {
        ui.visuals().text_color().gamma_multiply(0.38)
    };
    let indicator_color = if active {
        visuals.active.fg_stroke.color
    } else {
        visuals.inactive.fg_stroke.color
    };
    let indicator_height = if active { 3.0 } else { 1.0 };

    ui.painter()
        .rect_filled(rect, CornerRadius::same(FIELD_CORNER_RADIUS), fill);

    let arrow_center = pos2(rect.right() - FIELD_ARROW_INSET_PX, rect.center().y);
    paint_dropdown_arrow(ui, arrow_center, indicator_color, arrow_up);

    let text_max_width =
        (arrow_center.x - FIELD_ARROW_SIZE_PX - (rect.left() + FIELD_TEXT_PADDING_PX)).max(0.0);
    let galley = WidgetText::from(text.to_owned()).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        text_max_width,
        TextStyle::Body,
    );
    let text_pos = pos2(
        rect.left() + FIELD_TEXT_PADDING_PX,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(text_pos, galley, text_color);

    let indicator_rect = Rect::from_min_max(
        pos2(rect.left(), rect.bottom() - indicator_height),
        rect.right_bottom(),
    );
    ui.painter()
        .rect_filled(indicator_rect, 0.0, indicator_color);
}

fn paint_dropdown_arrow(ui: &Ui, center: egui::Pos2, color: Color32, arrow_up: bool) {
    let half_width = FIELD_ARROW_SIZE_PX * 0.5;
    let half_height = FIELD_ARROW_SIZE_PX * 0.35;
    let points = if arrow_up {
        vec![
            pos2(center.x - half_width, center.y + half_height),
            pos2(center.x, center.y - half_height),
            pos2(center.x + half_width, center.y + half_height),
        ]
    } else {
        vec![
            pos2(center.x - half_width, center.y - half_height),
            pos2(center.x + half_width, center.y - half_height),
            pos2(center.x, center.y + half_height),
        ]
    };
    ui.painter()
        .add(Shape::convex_polygon(points, color, Stroke::NONE));
}

#[cfg(test)]
mod tests {
    use egui::pos2;

    use super::dropdown_menu_layer_order;
    use super::dropdown_menu_position;
    use super::should_close_dropdown_popup_for_input;

    #[test]
    fn dropdown_overscroll_moves_menu_items_without_scaling_or_moving_the_clip() {
        let context = egui::Context::default();
        let id = egui::Id::unique("scrollable menu");
        let labels = ["First", "Two", "Three", "Four", "Five", "Six", "Last"];
        let frame = |scroll_y: f32| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(360.0, 520.0))),
                events: vec![egui::Event::PointerMoved(pos2(80.0, 100.0))],
                ..egui::RawInput::default()
            };
            let mut output = context.run_ui(input, |ui| {
                ui.input_mut(|input| input.smooth_scroll_delta.y = scroll_y);
                egui::Popup::open_id(ui.ctx(), id.with("popup"));
                let _ = super::mode_dropdown(ui, id, Some(1), &labels, true, 200.0, 40.0);
            });
            output.textures_delta.clear();
            output
                .shapes
                .into_iter()
                .find_map(|shape| match shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == "First" => {
                        Some((text.pos, shape.clip_rect))
                    }
                    _ => None,
                })
        };
        let _ = frame(0.0);
        let _ = frame(0.0);
        let (start, clip) = frame(0.0).expect("first menu entry");
        let _ = frame(60.0);
        let (bounced, bounce_clip) = frame(60.0).expect("first menu entry during overscroll");
        assert!(
            bounced.y > start.y && bounced.x == start.x && bounce_clip == clip,
            "expected only vertical movement, got {start:?} -> {bounced:?}, {clip:?} -> {bounce_clip:?}"
        );
    }

    #[test]
    fn dropdown_menu_uses_normal_app_overlay_layer_below_tooltips() {
        assert_eq!(dropdown_menu_layer_order(), egui::Order::Foreground);
        assert!(dropdown_menu_layer_order() < egui::Order::Tooltip);
    }

    #[test]
    fn dropdown_menu_position_opens_below_when_space_is_available() {
        let field_rect = egui::Rect::from_min_size(pos2(10.0, 20.0), egui::vec2(100.0, 40.0));
        let screen_rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(400.0, 400.0));

        assert_eq!(
            dropdown_menu_position(field_rect, 120.0, screen_rect),
            pos2(10.0, 60.0)
        );
    }

    #[test]
    fn dropdown_menu_position_opens_above_when_bottom_space_is_unavailable() {
        let field_rect = egui::Rect::from_min_size(pos2(10.0, 320.0), egui::vec2(100.0, 40.0));
        let screen_rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(400.0, 400.0));

        assert_eq!(
            dropdown_menu_position(field_rect, 120.0, screen_rect),
            pos2(10.0, 200.0)
        );
    }

    #[test]
    fn dropdown_menu_closes_when_pointer_clicks_another_control() {
        assert!(should_close_dropdown_popup_for_input(
            true, false, false, false
        ));
    }

    #[test]
    fn dropdown_menu_stays_open_when_pointer_clicks_the_field() {
        assert!(!should_close_dropdown_popup_for_input(
            true, true, false, false
        ));
    }

    #[test]
    fn dropdown_menu_stays_open_when_pointer_clicks_the_menu() {
        assert!(!should_close_dropdown_popup_for_input(
            true, false, true, false
        ));
    }

    #[test]
    fn dropdown_menu_closes_when_escape_is_pressed() {
        assert!(should_close_dropdown_popup_for_input(
            false, true, true, true
        ));
    }
}
