use eframe::egui::{self, Color32, Rect, vec2};
use fluent_egui::winui::{
    AutoSuggestBox, ColorSplitButton, ContentDialog, FluentIcon, FluentSlider, FluentTheme,
    FluentTime, MediaPlayerElement, MenuFlyout, MenuItem, NavigationGroup, NumberBox,
    RatingControl, SettingsChoiceRow, ShapeElement, ShapeKind, SwipeControl, TabView, TeachingTip,
    ThemeConfig, TimePicker, Toast, install,
};

fn test_context() -> egui::Context {
    let ctx = egui::Context::default();
    install(&ctx, ThemeConfig::default());
    ctx
}

#[test]
fn test_fluent_slider_inverted_range_safety_no_panic() {
    let ctx = test_context();
    let mut val_h = 50.0;
    let mut val_v = 75.0;
    let _ = ctx.run_ui(Default::default(), |ui| {
        // Inverted horizontal slider: 100.0..=0.0
        let resp_h = ui.add(FluentSlider::new(&mut val_h, 100.0..=0.0));
        assert!((0.0..=100.0).contains(&val_h));
        assert!(!resp_h.rect.is_negative());

        // Inverted vertical slider: 100.0..=10.0
        let resp_v = ui.add(FluentSlider::new(&mut val_v, 100.0..=10.0).vertical(100.0));
        assert!((10.0..=100.0).contains(&val_v));
        assert!(!resp_v.rect.is_negative());
    });
}

#[test]
fn test_time_picker_out_of_bound_entry_clamping() {
    let ctx = test_context();
    let mut time = FluentTime::new(45, 120); // Both hour & minute out of bounds
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = ui.add(TimePicker::new(&mut time));
    });
    assert_eq!(time.hour, 23);
    assert_eq!(time.minute, 59);
}

#[test]
fn test_number_box_inverted_range_and_negative_step() {
    let ctx = test_context();
    let mut val = 80.0;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = ui.add(
            NumberBox::new(&mut val)
                .range(50.0..=10.0) // Inverted range
                .step(-2.0) // Negative step
                .width(12.0), // Narrow width < 28.0
        );
    });
    // Value clamped to sorted min..=max (10.0..=50.0)
    assert!((10.0..=50.0).contains(&val));
    assert_eq!(val, 50.0);
}

#[test]
fn test_shape_element_negative_size_and_radius() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp_rect = ui.add(ShapeElement::new(
            ShapeKind::RoundedRectangle(-15.0),
            vec2(-20.0, -30.0),
            Color32::RED,
        ));
        assert_eq!(resp_rect.rect.size(), vec2(0.0, 0.0));

        let resp_ellipse = ui.add(ShapeElement::new(
            ShapeKind::Ellipse,
            vec2(-5.0, 10.0),
            Color32::BLUE,
        ));
        assert_eq!(resp_ellipse.rect.size(), vec2(0.0, 10.0));
    });
}

#[test]
fn test_menu_flyout_selected_marks_changed() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let items = vec![MenuItem::new("Open"), MenuItem::new("Save")];
        let flyout = MenuFlyout::new("File", items);
        let resp = flyout.show(ui);
        // Initially closed, no selection
        assert!(!resp.open);
        assert!(resp.selected.is_none());
        assert!(!resp.response.changed());
    });
}

#[test]
fn test_tab_view_clamping_and_change_notification() {
    let ctx = test_context();
    let mut selected = 10;
    let tabs = vec!["Tab 1".to_string(), "Tab 2".to_string()];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = TabView::new(&mut selected, &tabs).show(ui);
        // Out-of-bounds index clamped to tabs.len() - 1 = 1, which marks changed per BUG-04
        assert_eq!(selected, 1);
        assert!(resp.response.changed());
    });
}

#[test]
fn test_rating_control_out_of_bounds_clamping() {
    let ctx = test_context();
    let mut rating_high = 99;
    let mut rating_low = -10;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = ui.add(RatingControl::new(&mut rating_high).max(5));
        let _ = ui.add(RatingControl::new(&mut rating_low).max(5));
    });
    assert_eq!(rating_high, 5);
    assert_eq!(rating_low, 0);
}

#[test]
fn test_autosuggest_box_narrow_width_and_clipping() {
    let ctx = test_context();
    let mut query = "A".to_string();
    let suggestions = vec![
        "Apple".to_string(),
        "Apricot with extremely long name that exceeds bounds".to_string(),
    ];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = AutoSuggestBox::new(&mut query, suggestions.clone())
            .width(4.0) // < 8.0 width
            .show(ui);
        assert!(resp.response.rect.width() >= 4.0);
    });
}

#[test]
fn test_teaching_tip_invalid_target_rect_safety() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let tip = TeachingTip::new("tip_test", "Title", "Message").target_rect(Rect::NOTHING);
        let resp = tip.show(ui.ctx(), FluentTheme::Light, true);
        assert!(!resp.primary_clicked);
        assert!(!resp.close_clicked);
    });
}

#[test]
fn test_color_split_button_narrow_width_safety() {
    let ctx = test_context();
    let mut color = Color32::RED;
    let colors = [Color32::RED, Color32::GREEN, Color32::BLUE];
    let _ = ctx.run_ui(Default::default(), |ui| {
        // Swatch-only narrow
        let resp = ColorSplitButton::new(&mut color, &colors).show(ui);
        assert!(!resp.response.rect.is_negative());
    });
}

#[test]
fn test_media_player_element_position_clamping() {
    let ctx = test_context();
    let mut playing = false;
    let mut position = 3.5; // Out of bounds
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = MediaPlayerElement::new(&mut playing, &mut position).show(ui);
    });
    assert_eq!(position, 1.0);
}

#[test]
fn test_content_dialog_title_clipping_and_body_wrap() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let dialog = ContentDialog::new(
            "dialog_test",
            "Very long dialog title that definitely would overlap the close button without proper clip boundary protection",
            "Very long content message meant to wrap cleanly inside the dialog body frame instead of spilling out",
        );
        let resp = dialog.show(ui.ctx(), FluentTheme::Light);
        assert!(!resp.should_close);
    });
}

#[test]
fn test_swipe_control_text_clip_safety() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let control = SwipeControl::new(
            "Extremely long item text that could collide with revealed action button if unclipped",
            "Delete",
        )
        .reveal(true);
        let resp = control.show(ui);
        assert!(!resp.action_clicked);
        assert!(!resp.reveal_requested);
    });
}

#[test]
fn test_settings_choice_row_clipping_and_navigation() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let row = SettingsChoiceRow::new(
            "Extremely long settings choice row title that must be clipped before the navigation chevron",
            "Subtitle description also subject to clipping constraints",
        )
        .navigates(true)
        .status("Connected");
        let resp = row.show(ui);
        assert!(resp.navigation_response.is_some());
    });
}

#[test]
fn test_navigation_group_narrow_width_safety() {
    let ctx = test_context();
    let mut open = true;
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.set_width(16.0); // Narrow width < 32.0
        let group = NavigationGroup::new("test_group", &mut open, FluentIcon::Settings, "Settings");
        let resp = group.show(ui, |_ui| {});
        assert!(resp.body.is_some());
    });
}

#[test]
fn test_toast_long_text_wrapping() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let toast = Toast::new(
            "Important Notification With A Very Long Title",
            "Detailed toast notification body message text describing the operation progress and completion state.",
        );
        let resp = toast.show(ui.ctx(), FluentTheme::Dark, true);
        assert!(resp.is_some());
    });
}
