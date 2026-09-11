use fluent_egui::winui::{
    CalendarView, FluentCheckBox, FluentDate, FluentIconCatalog, FluentRadioButton, FluentSlider,
    FluentTheme, InfoBar, InfoBarKind, NumberBox, NumberBoxSpinButtonPlacement, PersonPicture,
    PipsPager, RatingControl, SplitButton, TeachingTip, ThemeConfig, ToggleSplitButton,
    TriStateCheckBox, install, fluent_icon_catalog,
};
use eframe::egui::{self, Rect, pos2, vec2};

fn test_context() -> egui::Context {
    let ctx = egui::Context::default();
    install(&ctx, ThemeConfig::default());
    ctx
}

#[test]
fn test_font_installation() {
    let ctx = test_context();
    assert!(!ctx.style_of(egui::Theme::Light).text_styles.is_empty());
}

#[test]
fn test_number_box_spin_button_hidden() {
    let mut val = 42.0;
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.add(NumberBox::new(&mut val).spin_button_placement(NumberBoxSpinButtonPlacement::Hidden));
    });
    assert_eq!(val, 42.0);
}

#[test]
fn test_info_bar_is_open_binding() {
    let mut is_open = true;
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let res = InfoBar::new("Test InfoBar", "Detailed information message")
            .kind(InfoBarKind::Informational)
            .is_open(&mut is_open)
            .show(ui);
        assert!(!res.close_clicked);
    });
    assert!(is_open);
}

#[test]
fn test_person_picture_empty_fallback() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.add(PersonPicture::new(""));
    });
}

#[test]
fn test_pips_pager_boundaries() {
    let mut current = 0;
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.add(PipsPager::new(&mut current, 5));
    });
    assert_eq!(current, 0);

    let mut current_last = 4;
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.add(PipsPager::new(&mut current_last, 5));
    });
    assert_eq!(current_last, 4);
}

#[test]
fn test_calendar_view_year_clamp() {
    let mut date_min = FluentDate::new(0, 1, 1);
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.add(CalendarView::new(&mut date_min));
    });
    assert!(date_min.year >= 1);

    let mut date_max = FluentDate::new(10000, 12, 31);
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.add(CalendarView::new(&mut date_max));
    });
    assert!(date_max.year <= 9999);
}

#[test]
fn test_split_button_and_toggle_split_button() {
    let mut selected = true;
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = SplitButton::new("Action")
            .is_checked(true)
            .show(ui, |ui| {
                ui.label("Menu Item");
            });

        let _ = ToggleSplitButton::new(&mut selected, "Toggle Action")
            .show(ui, |ui| {
                ui.label("Sub-item");
            });
    });
}

#[test]
fn test_teaching_tip_target_rect() {
    let is_open = true;
    let target = Rect::from_min_size(pos2(100.0, 100.0), vec2(80.0, 32.0));
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let tip = TeachingTip::new("Guide", "Subtitle", "Click here to begin")
            .target_rect(target)
            .primary_text("Got it")
            .close_text("Dismiss");
        let res = tip.show(ui.ctx(), FluentTheme::Light, is_open);
        assert!(!res.primary_clicked);
        assert!(!res.close_clicked);
    });
}

#[test]
fn test_dynamic_width_checkboxes_and_slider() {
    let mut checked = Some(true);
    let mut radio_val = 1;
    let mut slider_val = 50.0;
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.add(TriStateCheckBox::new(&mut checked, "Short"));
        ui.add(FluentCheckBox::new(&mut true, "Short Check"));
        ui.add(FluentRadioButton::new(&mut radio_val, 1, "Short Radio"));
        ui.add(FluentSlider::new(&mut slider_val, 0.0..=100.0).width(80.0));
    });
}

#[test]
fn test_rating_control() {
    let mut rating = 3;
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.add(RatingControl::new(&mut rating).max(5));
    });
    assert_eq!(rating, 3);
}

#[test]
fn test_icon_catalog_safe_bounds() {
    let catalog = fluent_icon_catalog();
    assert!(!catalog.is_empty());
    let mut selected_out_of_bounds = 99999;
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        FluentIconCatalog::new("", &mut selected_out_of_bounds).show(ui, FluentTheme::Light);
    });
    assert!(selected_out_of_bounds < catalog.len());
}
