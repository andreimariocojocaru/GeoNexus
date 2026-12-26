use super::*;

pub(crate) fn rail_button(
    ui: &mut egui::Ui,
    tab: UiTab,
    active: bool,
    warning: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(82.0, 62.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered() || response.has_focus();
        let pressed = response.is_pointer_button_down_on();
        let (fill, stroke, color) = if active {
            (
                theme::RAIL_ACTIVE_BG,
                egui::Stroke::new(1.5, theme::RAIL_ACTIVE_BORDER),
                theme::SELECTED_TEXT,
            )
        } else if pressed {
            (
                theme::BUTTON_BG_PRESSED,
                egui::Stroke::new(1.0, theme::BORDER_MEDIUM),
                theme::TEXT_PRIMARY,
            )
        } else if hovered {
            (
                theme::RAIL_HOVER_BG,
                egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
                theme::TEXT_PRIMARY,
            )
        } else {
            (
                egui::Color32::TRANSPARENT,
                egui::Stroke::NONE,
                theme::TEXT_SECONDARY,
            )
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            egui::CornerRadius::same(theme::RADIUS_MD),
            fill,
            stroke,
            egui::StrokeKind::Inside,
        );
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.center().x, rect.center().y - 10.0),
            egui::vec2(22.0, 22.0),
        );
        crate::icons::paint(painter, rail_icon(tab), icon_rect, color);
        painter.text(
            egui::pos2(rect.center().x, rect.center().y + 16.0),
            egui::Align2::CENTER_CENTER,
            tab.title(),
            theme::font_ui_bold(ui.ctx(), 12.0),
            color,
        );
        if warning {
            // Crimson notification badge at top-right.
            painter.circle(
                egui::pos2(rect.right() - 12.0, rect.top() + 12.0),
                7.5,
                theme::ACCENT_CRIMSON,
                egui::Stroke::new(1.2, theme::BG_CHROME),
            );
        }
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip.to_string())
}

pub(crate) fn draw_tab_rail(
    ui: &mut egui::Ui,
    tab: &mut UiTab,
    alerts: RailAlerts,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for candidate in UiTab::ALL {
            let active = *tab == candidate && overlay.drawer_open;
            let warning = alerts.alert_for(candidate);
            let tooltip = alerts.tooltip_for(candidate);
            if rail_button(ui, candidate, active, warning, &tooltip).clicked() {
                sfx.play(SfxKind::UiClick);
                if overlay.drawer_open && *tab == candidate {
                    overlay.drawer_open = false;
                } else {
                    *tab = candidate;
                    overlay.drawer_open = true;
                }
            }
        }
    });
}
