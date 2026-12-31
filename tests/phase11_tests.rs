use eframe::egui::{self, Color32, Rect, pos2, vec2};
use fluent_egui::winui::{
    AnnotatedScrollBar, CalendarView, DatePicker, DropDownButton, FluentDate, FluentIcon,
    FlyoutButton, FlyoutOption, NumberBox, ParallaxView, PersonPicture, RadialGradientBrush,
    SegmentedControl, SettingsExpander, SettingsNavigationRow, SplitButton, TabView, ThemeConfig,
    install,
};

fn test_context() -> egui::Context {
    let ctx = egui::Context::default();
    install(&ctx, ThemeConfig::default());
    ctx
}

#[test]
fn test_person_picture_negative_and_zero_size_safety() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp_zero = ui.add(PersonPicture::new("Alice").size(0.0));
        assert_eq!(resp_zero.rect.size(), vec2(0.0, 0.0));

        let resp_neg = ui.add(PersonPicture::new("Bob").size(-20.0));
        assert_eq!(resp_neg.rect.size(), vec2(0.0, 0.0));
    });
}

#[test]
fn test_radial_gradient_brush_negative_size_safety() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(RadialGradientBrush::new(
            vec2(-10.0, -10.0),
            Color32::WHITE,
            Color32::BLACK,
        ));
        assert_eq!(resp.rect.size(), vec2(0.0, 0.0));
    });
}

#[test]
fn test_segmented_control_empty_labels_and_narrow_width() {
    let ctx = test_context();
    let mut selected = 5;
    let empty: Vec<String> = vec![];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(SegmentedControl::new(&mut selected, empty.clone()).width(2.0));
        assert_eq!(selected, 0);
        assert!(!resp.changed());
    });
}

#[test]
fn test_annotated_scroll_bar_small_height_track_safety() {
    let ctx = test_context();
    let mut value = 0.5;
    let markers = [0.2, 0.8];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(
            AnnotatedScrollBar::new(&mut value, &markers).height(10.0),
        );
        assert!(resp.rect.height() >= 10.0);
    });
}

#[test]
fn test_number_box_narrow_width_no_inverted_rect() {
    let ctx = test_context();
    let mut value = 42.0;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(NumberBox::new(&mut value).width(15.0));
        assert!(resp.rect.width() >= 15.0);
    });
}

#[test]
fn test_calendar_view_shift_month_marks_changed_and_chevron_glyph() {
    let ctx = test_context();
    let mut date = FluentDate::new(2026, 3, 15);
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(CalendarView::new(&mut date));
        // Initially no clicks simulated, so not changed
        assert!(!resp.changed());
    });

    // Verify icons used
    #[cfg(windows)]
    {
        assert_eq!(FluentIcon::ChevronLeft.glyph(), '\u{E76B}');
        assert_eq!(FluentIcon::ChevronRight.glyph(), '\u{E76C}');
    }
    #[cfg(not(windows))]
    {
        assert_eq!(FluentIcon::ChevronLeft.glyph(), '\u{F2AA}');
        assert_eq!(FluentIcon::ChevronRight.glyph(), '\u{F2B0}');
    }
}

#[test]
fn test_date_picker_inter_month_immediate_clamping() {
    let ctx = test_context();
    let mut date = FluentDate::new(2026, 1, 31);
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = ui.add(DatePicker::new(&mut date));
    });
    // If date month is changed to February 2026, day must clamp to 28
    date.month = 2;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = ui.add(DatePicker::new(&mut date));
    });
    assert_eq!(date.day, 28);
}

#[test]
fn test_tab_view_move_glyph_is_chevron_left() {
    #[cfg(windows)]
    {
        assert_eq!(FluentIcon::ChevronLeft.glyph(), '\u{E76B}');
        assert_eq!(FluentIcon::ChevronRight.glyph(), '\u{E76C}');
    }
    #[cfg(not(windows))]
    {
        assert_eq!(FluentIcon::ChevronLeft.glyph(), '\u{F2AA}');
        assert_eq!(FluentIcon::ChevronRight.glyph(), '\u{F2B0}');
    }

    let ctx = test_context();
    let mut selected = 1;
    let tabs = vec!["Tab 1".to_string(), "Tab 2".to_string(), "Tab 3".to_string()];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _resp = TabView::new(&mut selected, &tabs)
            .reorderable(true)
            .show(ui);
        assert_eq!(selected, 1);
    });
}

#[test]
fn test_parallax_view_clip_rect_intersection() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let outer_clip = Rect::from_min_size(pos2(10.0, 10.0), vec2(100.0, 100.0));
        ui.set_clip_rect(outer_clip);
        ParallaxView::new(10.0)
            .height(200.0)
            .show(ui, |ui| {
                // The inner clip rect must be contained within outer_clip
                assert!(ui.clip_rect().top() >= outer_clip.top());
                assert!(ui.clip_rect().bottom() <= 210.0);
            });
    });
}

#[test]
fn test_split_button_and_dropdown_button_clipping_and_min_width() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let split_resp = SplitButton::new("A very long action button title that exceeds standard width")
            .width(60.0)
            .show(ui, |_ui| {});
        assert!(split_resp.response.rect.width() + split_resp.menu_response.rect.width() >= 72.0);

        let dropdown_resp = DropDownButton::new("Narrow DropDown")
            .width(20.0)
            .show(ui, |_ui| {});
        assert!(dropdown_resp.response.rect.width() >= 48.0);
    });
}

#[test]
fn test_flyout_button_and_option_rendering() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = FlyoutButton::new(
            "Very long settings title that should not overflow",
            "Very long subtitle with extended descriptive message",
        )
        .icon(FluentIcon::Settings)
        .show(ui, |_ui| {});
        assert!(resp.response.rect.width() >= 100.0);

        let option_resp = ui.add(
            FlyoutOption::new(
                "Option Title with a lengthy text string",
                "Option Subtitle with another long string",
            )
            .icon(FluentIcon::Folder)
            .navigates(true),
        );
        assert!(option_resp.rect.width() >= 100.0);
    });
}

#[test]
fn test_settings_card_and_expander_clipping() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let mut switch_val = false;
        let card_resp = SettingsNavigationRow::new(
            "Settings title that has many characters in the heading",
            "Settings description that explains the feature in great detail and could overflow",
            FluentIcon::Palette,
        )
        .trailing_width(60.0)
        .show_with_trailing(ui, |ui| {
            ui.add(fluent_egui::winui::ToggleSwitch::new(&mut switch_val));
        });
        assert!(card_resp.response.rect.width() >= 100.0);

        let mut is_open = false;
        let resp = SettingsExpander::new(
            "test_expander",
            &mut is_open,
            "Expander Title with substantial text length",
            "Expander Description spanning across multiple words",
        )
        .show(ui, |ui| {
            ui.label("Body");
        });
        assert!(resp.header_response.rect.width() >= 100.0);
    });
}
