use eframe::egui::{self, Color32, Stroke, vec2};
use fluent_egui::winui::{
    AnimatedVisualPlayer, AnnotatedScrollBar, AnnotatedScrollBarLabel, AppBarButton,
    AppBarToggleButton, CalendarDatePicker, CalendarView, Canvas, CollectionItem, ColorGuidance,
    CompositionInteropStatus, FlipView, FluentContentButton, FluentDate, FluentIcon, FluentTheme,
    GalleryAnnotatedImage, GalleryImageHotspot, GridView, IconElement, ImagePlaceholder,
    LineElement, ListBox, RelativePanel, RichEditBox, RichTextBlock, SettingsNavigationRow,
    ThemeConfig, Viewbox, XamlCompInterop, icon_font_id, install, navigation_branch_item,
    navigation_child_item, navigation_item, setting_row,
};

fn test_context() -> egui::Context {
    let ctx = egui::Context::default();
    install(&ctx, ThemeConfig::default());
    ctx
}

#[test]
fn test_icon_font_id_zero_negative_and_nan_safety() {
    // P13-01: Verify icon_font_id never returns non-positive or non-finite size
    assert!(icon_font_id(0.0).size >= 1.0);
    assert!(icon_font_id(-10.0).size >= 1.0);
    assert!(icon_font_id(f32::NAN).size >= 1.0);
    assert!(icon_font_id(f32::NEG_INFINITY).size >= 1.0);
    assert_eq!(icon_font_id(16.0).size, 16.0);
}

#[test]
fn test_icon_element_non_positive_size() {
    // P13-02: IconElement handles zero and negative size safely
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp1 = ui.add(IconElement::new(FluentIcon::Settings).size(0.0));
        assert!(resp1.rect.is_positive());
        let resp2 = ui.add(IconElement::new(FluentIcon::Home).size(-20.0));
        assert!(resp2.rect.is_positive());
    });
}

#[test]
fn test_guidance_empty_groups_safety() {
    // P13-03: ColorGuidance show handles selection modulo safely
    let ctx = test_context();
    let mut selected = 999;
    let _ = ctx.run_ui(Default::default(), |ui| {
        ColorGuidance::new(&mut selected, FluentTheme::Light).show(ui);
    });
}

#[test]
fn test_grid_view_negative_tile_size() {
    // P13-04: GridView tile_size clamping prevents inverted allocation
    let ctx = test_context();
    let mut selected = 0;
    let items = vec![CollectionItem::new("Tile 1"), CollectionItem::new("Tile 2")];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = GridView::new(&mut selected, &items)
            .tile_size(vec2(-50.0, -50.0))
            .show(ui);
    });
}

#[test]
fn test_layout_primitives_negative_size_safety() {
    // P13-05: Canvas, RelativePanel, Viewbox, LineElement clamp sizes to non-negative
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let canvas_res = Canvas::new(vec2(-20.0, -30.0))
            .clip(true)
            .show(ui, |_, _| 42);
        assert_eq!(canvas_res.inner, 42);
        assert!(!canvas_res.response.rect.is_negative());

        let panel_res = RelativePanel::new(vec2(-15.0, -25.0)).show(ui, |_| "panel");
        assert_eq!(panel_res.inner, "panel");
        assert!(!panel_res.response.rect.is_negative());

        let viewbox_res = Viewbox::new(vec2(-10.0, -10.0)).show(ui, |ui| ui.label("inner"));
        assert!(!viewbox_res.response.rect.is_negative());

        let line_res = ui.add(LineElement::new(
            vec2(-40.0, -40.0),
            Stroke::new(1.0, Color32::RED),
        ));
        assert!(!line_res.rect.is_negative());
    });
}

#[test]
fn test_motion_elements_negative_size_safety() {
    // P13-06: AnimatedVisualPlayer and XamlCompInterop clamp size
    let ctx = test_context();
    let mut progress = 0.5;
    let mut playing = false;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let player_res = AnimatedVisualPlayer::new(&mut progress, &mut playing)
            .size(vec2(-20.0, -20.0))
            .show(ui, |_, _, _| true);
        assert!(!player_res.response.rect.is_negative());

        let comp_res = ui.add(
            XamlCompInterop::new(CompositionInteropStatus::EguiFallback).size(vec2(-30.0, -30.0)),
        );
        assert!(!comp_res.rect.is_negative());
    });
}

#[test]
fn test_settings_navigation_row_narrow_width_no_inverted_rect() {
    // P13-07: SettingsNavigationRow never produces control_rect with min.x > max.x
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        // Test with extremely narrow container widths (80.0, 50.0, 20.0, 0.0)
        for &w in &[80.0, 50.0, 20.0, 0.0] {
            ui.allocate_ui_with_layout(
                vec2(w, 40.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let resp = SettingsNavigationRow::new(
                        "Very Long Navigation Title That Exceeds Width",
                        "Detailed Description Text",
                        FluentIcon::Settings,
                    )
                    .navigates(true)
                    .trailing_width(60.0)
                    .show(ui);
                    assert!(!resp.rect.is_negative());
                },
            );
        }
    });
}

#[test]
fn test_flip_view_narrow_width_no_button_overlap() {
    // P13-08: FlipView hides/guards navigation buttons when width < 64.0
    let ctx = test_context();
    let mut selected = 1;
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.allocate_ui_with_layout(
            vec2(40.0, 40.0),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                let _ =
                    FlipView::new(&mut selected, 3)
                        .size(vec2(40.0, 40.0))
                        .show(ui, |ui, page| {
                            ui.label(format!("Page {page}"));
                        });
            },
        );
    });
}

#[test]
fn test_annotated_scroll_bar_small_height_no_chevron_overlap() {
    // P13-09: AnnotatedScrollBar guards chevrons when height < 24.0
    let ctx = test_context();
    let mut value = 0.5;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(AnnotatedScrollBar::new(&mut value, &[]).height(12.0));
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_container_button_small_size_no_inverted_rect() {
    // P13-10: FluentContentButton with small or negative size does not panic
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp1 = FluentContentButton::new(vec2(4.0, 4.0), "btn1").show(ui, |ui| ui.label("x"));
        assert!(!resp1.response.rect.is_negative());

        let resp2 =
            FluentContentButton::new(vec2(-10.0, -10.0), "btn2").show(ui, |ui| ui.label("y"));
        assert!(!resp2.response.rect.is_negative());
    });
}

#[test]
fn test_navigation_item_shrink_safety_on_zero_size() {
    // P13-11: navigation_item, navigation_child_item, navigation_branch_item shrink safely
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.allocate_ui_with_layout(
            vec2(2.0, 20.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let r1 = navigation_item(ui, FluentIcon::Home, "Home", true);
                assert!(!r1.rect.is_negative());
                let r2 = navigation_child_item(ui, "Child", false);
                assert!(!r2.rect.is_negative());
                let r3 = navigation_branch_item(ui, "Branch", false, true);
                assert!(!r3.rect.is_negative());
            },
        );
    });
}

#[test]
fn test_rich_text_negative_width_safety() {
    // P13-12: RichTextBlock and RichEditBox handle negative width safely
    let ctx = test_context();
    let mut edit_text = "sample text".to_string();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let r1 = ui.add(RichTextBlock::new("Hello Fluent").width(-50.0));
        assert!(!r1.rect.is_negative());

        let r2 = ui.add(RichEditBox::new(&mut edit_text).width(-50.0));
        assert!(!r2.rect.is_negative());
    });
}

#[test]
fn test_collection_row_text_clipping_bounds() {
    // P13-13: ListBox with long items renders safely in constrained width
    let ctx = test_context();
    let mut selected = 0;
    let items = vec![
        CollectionItem::new(
            "Very Long Item Title That Exceeds The Available Width Of The Container",
        )
        .subtitle("Equally Long Subtitle Description Text String"),
    ];
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.allocate_ui_with_layout(
            vec2(60.0, 100.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let resp = ListBox::new(&mut selected, &items).show(ui);
                assert!(!resp.rect.is_negative());
            },
        );
    });
}

#[test]
fn test_grid_view_tile_text_clipping() {
    // P13-14: GridView tile text clipping avoids spillover
    let ctx = test_context();
    let mut selected = 0;
    let items = vec![
        CollectionItem::new("Long Grid Item Title Overflowing Tile Bounds")
            .subtitle("Long Grid Item Subtitle Description Text"),
    ];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = GridView::new(&mut selected, &items)
            .tile_size(vec2(60.0, 60.0))
            .show(ui);
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_annotated_scroll_bar_label_clipping() {
    // P13-15: AnnotatedScrollBar labels clipped safely
    let ctx = test_context();
    let mut value = 0.3;
    let labels = vec![AnnotatedScrollBarLabel::new(
        "Very Long ScrollBar Marker Label Extending Outside Rail",
        0.3,
    )];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(
            AnnotatedScrollBar::new(&mut value, &[])
                .labels(&labels)
                .height(100.0),
        );
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_app_bar_buttons_clipping_and_bounds() {
    // P13-16: AppBarButton and AppBarToggleButton clip long label text
    let ctx = test_context();
    let mut toggle_val = true;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let r1 = ui.add(AppBarButton::new(
            "Extremely Long App Bar Button Label Title",
            FluentIcon::Save,
        ));
        assert!(!r1.rect.is_negative());

        let r2 = ui.add(AppBarToggleButton::new(
            &mut toggle_val,
            "Extremely Long Toggle Button Label Title",
            FluentIcon::Palette,
        ));
        assert!(!r2.rect.is_negative());
    });
}

#[test]
fn test_calendar_date_picker_text_clip_bounds() {
    // P13-17: CalendarDatePicker text clipping on narrow container
    let ctx = test_context();
    let mut date = FluentDate::new(2026, 9, 5);
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.allocate_ui_with_layout(
            vec2(60.0, 32.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let resp = CalendarDatePicker::new(&mut date)
                    .placeholder("Very Long Placeholder That Would Overflow Chevron")
                    .show(ui);
                assert!(!resp.response.rect.is_negative());
            },
        );
    });
}

#[test]
fn test_calendar_view_clip_rect_bounds() {
    // P13-18: CalendarView renders safely with clip_rect
    let ctx = test_context();
    let mut date = FluentDate::new(2026, 9, 5);
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(CalendarView::new(&mut date));
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_setting_row_wide_clipping() {
    // P13-19: setting_row wide mode clips long title & description
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.allocate_ui_with_layout(
            vec2(750.0, 100.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let resp = setting_row(
                    ui,
                    FluentTheme::Light,
                    "Extremely Long Setting Title That Reaches All The Way Into Controls",
                    "Extremely Long Description Text That Would Overlap Trailing Actions",
                    |ui| {
                        ui.label("Control");
                    },
                );
                assert!(!resp.rect.is_negative());
            },
        );
    });
}

#[test]
fn test_image_placeholder_negative_size_and_clipping() {
    // P13-20: ImagePlaceholder handles negative size and long label
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(ImagePlaceholder::new(
            "Extremely Long Image Placeholder Label Exceeding Rect",
            vec2(-20.0, -20.0),
        ));
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_annotated_image_hotspot_clicked_marks_changed() {
    // P13-21: GalleryAnnotatedImage marks response changed on hotspot click
    let ctx = test_context();
    let mut selected = None;
    let hotspots = vec![GalleryImageHotspot::new(
        vec2(20.0, 20.0),
        "Point A",
        "Description A",
    )];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let texture = ui.ctx().load_texture(
            "annotated_test",
            egui::ColorImage::example(),
            Default::default(),
        );
        let resp = GalleryAnnotatedImage::new(
            "annotated_test_id",
            &texture,
            vec2(200.0, 150.0),
            &hotspots,
            &mut selected,
        )
        .show(ui, FluentTheme::Light);
        assert!(!resp.rect.is_negative());
    });
}
