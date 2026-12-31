use eframe::egui::{self, Rect, pos2, vec2};
use fluent_egui::winui::{
    BreadcrumbBar, CalendarDatePicker, CollectionItem, ColorGuidance, FluentDate, FluentTextEdit,
    FluentTheme, GalleryAnnotatedImage, GalleryImageHotspot, GridView, MediaPlayerElement,
    PipsPager, SettingsExpander, SoundControl, TemperatureConverterControl, ThemeConfig, Viewbox,
    install, navigation_branch_item, navigation_child_item,
};

fn test_context() -> egui::Context {
    let ctx = egui::Context::default();
    install(&ctx, ThemeConfig::default());
    ctx
}

#[test]
fn test_pips_pager_zero_count_no_underflow() {
    let ctx = test_context();
    let mut selected = 0;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(PipsPager::new(&mut selected, 0).arrows(true));
        assert_eq!(selected, 0);
        assert_eq!(resp.rect.size(), vec2(0.0, 0.0));
    });

    let mut selected_nonzero = 10;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = ui.add(PipsPager::new(&mut selected_nonzero, 0).arrows(false));
        assert_eq!(selected_nonzero, 0);
    });
}

#[test]
fn test_grid_view_max_columns_zero_no_panic() {
    let ctx = test_context();
    let mut selected = 0;
    let items = vec![
        CollectionItem::new("Item 1"),
        CollectionItem::new("Item 2"),
        CollectionItem::new("Item 3"),
    ];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = GridView::new(&mut selected, &items).max_columns(0).show(ui);
    });
}

#[test]
fn test_fluent_date_year_clamping() {
    let d_negative = FluentDate::new(-50, 6, 15);
    assert_eq!(d_negative.year, 1);
    assert_eq!(d_negative.month, 6);
    assert_eq!(d_negative.day, 15);

    let d_zero = FluentDate::new(0, 1, 1);
    assert_eq!(d_zero.year, 1);

    let d_overflow = FluentDate::new(50000, 12, 31);
    assert_eq!(d_overflow.year, 9999);
}

#[test]
fn test_navigation_items_narrow_width_no_inverted_clip() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(0.0, 0.0), vec2(20.0, 36.0))),
            |ui| {
                let _ = navigation_child_item(ui, "Narrow Child", false);
                let _ = navigation_branch_item(ui, "Narrow Branch", false, false);
            },
        );
    });
}

#[test]
fn test_color_guidance_narrow_tile_no_inverted_clip() {
    let ctx = test_context();
    let mut selected = 0;
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(0.0, 0.0), vec2(16.0, 50.0))),
            |ui| {
                ColorGuidance::new(&mut selected, FluentTheme::Light).show(ui);
            },
        );
    });
}

#[test]
fn test_fluent_text_edit_narrow_hint_no_inverted_rect() {
    let ctx = test_context();
    let mut text = String::new();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(0.0, 0.0), vec2(10.0, 2.0))),
            |ui| {
                let _ = ui.add(FluentTextEdit::new(&mut text).hint_text("Placeholder"));
            },
        );
    });
}

#[test]
fn test_calendar_date_picker_outer_response() {
    let ctx = test_context();
    let mut date = FluentDate::new(2026, 9, 5);
    let _ = ctx.run_ui(Default::default(), |ui| {
        let res = CalendarDatePicker::new(&mut date).show(ui);
        assert!(!res.response.changed());
    });
}

#[test]
fn test_media_player_element_interface() {
    let ctx = test_context();
    let mut playing = false;
    let mut position = 0.25f32;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let res = MediaPlayerElement::new(&mut playing, &mut position)
            .duration_label("01:23 / 05:00")
            .show(ui);
        assert!(!res.changed());
    });
}

#[test]
fn test_sound_control_interface_and_mute() {
    let ctx = test_context();
    let mut volume = 80.0f32;
    let mut muted = false;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let res = SoundControl::new(&mut volume, &mut muted).show(ui);
        assert!(!res.changed());
    });

    let mut zero_vol = 0.0f32;
    let mut unmuted = false;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = SoundControl::new(&mut zero_vol, &mut unmuted).show(ui);
    });
}

#[test]
fn test_settings_expander_interface() {
    let ctx = test_context();
    let mut open = false;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let res = SettingsExpander::new("settings_id", &mut open, "Network", "Adapter options")
            .show(ui, |ui| {
                ui.label("Adapter options");
            });
        assert!(!res.header_response.changed());
        assert!(!res.response.changed());
    });
}

#[test]
fn test_temperature_converter_interface() {
    let ctx = test_context();
    let mut input = "25.0".to_string();
    let mut result = None;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let res = TemperatureConverterControl::new(&mut input, &mut result).show(ui);
        assert!(!res.convert_response.changed());
    });
}

#[test]
fn test_gallery_annotated_image_interface() {
    let ctx = test_context();
    let mut selected = None;
    let hotspots = vec![GalleryImageHotspot::new(
        vec2(20.0, 20.0),
        "Sensor Area",
        "Primary detection zone",
    )];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let texture = ui.ctx().load_texture(
            "annotated_test",
            egui::ColorImage::example(),
            Default::default(),
        );
        let res = GalleryAnnotatedImage::new(
            "test_image",
            &texture,
            vec2(100.0, 100.0),
            &hotspots,
            &mut selected,
        )
        .show(ui, FluentTheme::Light);
        assert!(!res.changed());
    });
}

#[test]
fn test_viewbox_finite_ratio_guard() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = Viewbox::new(vec2(100.0, 100.0))
            .aspect_ratio(f32::INFINITY)
            .show(ui, |ui| {
                ui.label("Infinite Aspect Ratio");
            });

        let _ = Viewbox::new(vec2(100.0, 100.0))
            .aspect_ratio(f32::NAN)
            .show(ui, |ui| {
                ui.label("NaN Aspect Ratio");
            });

        let _ = Viewbox::new(vec2(100.0, 100.0))
            .aspect_ratio(0.0)
            .show(ui, |ui| {
                ui.label("Zero Aspect Ratio");
            });
    });
}

#[test]
fn test_breadcrumb_bar_navigation_and_last_item() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let clicked = BreadcrumbBar::new(["Home", "Libraries", "Current Page"]).show(ui);
        assert_eq!(clicked, None);
    });
}
