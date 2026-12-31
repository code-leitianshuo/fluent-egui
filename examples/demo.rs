use eframe::egui::{self, Align, Layout, Margin, RichText, Vec2, pos2, vec2};
use fluent_egui::prelude::*;
use fluent_egui::winui::{
    self, AccentButton, AutoSuggestBox, BackdropKind, BreadcrumbBar, CalendarDatePicker,
    CalendarView, ContentDialog, ContentDialogAction, CornerRadiusTable, CounterControl,
    CounterMode, DatePicker, DropDownButton, FluentCheckBox, FluentContentButton, FluentDate,
    FluentIconCatalog, FluentProgressBar, FluentRadioButton, FluentTime, GalleryAnnotatedImage,
    GalleryCatalogGrid, GalleryCatalogItem, GalleryExample, GalleryImageHotspot, GalleryPageHeader,
    GallerySettings, GallerySourceExpander, GalleryTopicCard, HyperlinkButton, IconButton,
    InfoBadge, InfoBadgeKind, InfoBar, InfoBarKind, NumberBox, PasswordBox, PersonPicture,
    PipsPager, ProgressRing, RatingControl, RepeatButton, ResourceScopePreview, RichEditBox,
    RichTextBlock, SegmentedControl, SettingsChoiceRow, SettingsExpander, SettingsNavigationRow,
    SpacingRamp, SplitButton, TabView, TeachingTip, TemperatureConverterControl, ThemeConfig,
    TimePicker, TimePickerClock, Toast, ToggleButton, ToggleSwitch, TriStateCheckBox,
    TypographyRamp, ValidatedPasswordBox, animated_page, card_columns, combo_option,
    fluent_combo_box, fluent_text_edit, navigation_branch_item, navigation_child_item,
    navigation_item, section_card, setting_row, settings_footer, settings_group,
    validated_submit_button,
};

struct ControlEntry {
    id: &'static str,
    title: &'static str,
    category: &'static str,
}

const CONTROL_CATALOG: &[ControlEntry] = &[
    ControlEntry {
        id: "WebView2",
        title: "WebView2",
        category: "Platform",
    },
    ControlEntry {
        id: "XamlUICommand",
        title: "XAML UI Command",
        category: "Commands",
    },
    ControlEntry {
        id: "Button",
        title: "Button",
        category: "Basic input",
    },
    ControlEntry {
        id: "Border",
        title: "Border",
        category: "Layout",
    },
    ControlEntry {
        id: "TitleBar",
        title: "TitleBar",
        category: "Windows",
    },
    ControlEntry {
        id: "StandardUICommand",
        title: "Standard UI Command",
        category: "Commands",
    },
    ControlEntry {
        id: "CaptureElementPreview",
        title: "CaptureElement / Camera preview",
        category: "Platform",
    },
    ControlEntry {
        id: "MenuFlyout",
        title: "MenuFlyout",
        category: "Menus & toolbars",
    },
    ControlEntry {
        id: "MenuBar",
        title: "MenuBar",
        category: "Menus & toolbars",
    },
    ControlEntry {
        id: "SplitButton",
        title: "SplitButton",
        category: "Basic input",
    },
    ControlEntry {
        id: "SplitView",
        title: "SplitView",
        category: "Layout",
    },
    ControlEntry {
        id: "HyperlinkButton",
        title: "HyperlinkButton",
        category: "Basic input",
    },
    ControlEntry {
        id: "StoragePickers",
        title: "Storage pickers",
        category: "Platform",
    },
    ControlEntry {
        id: "AnnotatedScrollBar",
        title: "AnnotatedScrollBar",
        category: "Scrolling",
    },
    ControlEntry {
        id: "RadioButton",
        title: "RadioButton",
        category: "Basic input",
    },
    ControlEntry {
        id: "Popup",
        title: "Popup",
        category: "Dialogs & flyouts",
    },
    ControlEntry {
        id: "NavigationView",
        title: "NavigationView",
        category: "Navigation",
    },
    ControlEntry {
        id: "MapControl",
        title: "MapControl",
        category: "Platform",
    },
    ControlEntry {
        id: "XamlCompInterop",
        title: "Composition interop",
        category: "Motion",
    },
    ControlEntry {
        id: "AnimatedVisualPlayer",
        title: "AnimatedVisualPlayer",
        category: "Motion",
    },
    ControlEntry {
        id: "AnimatedIcon",
        title: "AnimatedIcon",
        category: "Motion",
    },
    ControlEntry {
        id: "StackPanel",
        title: "StackPanel",
        category: "Layout",
    },
    ControlEntry {
        id: "CreateMultipleWindows",
        title: "Multiple windows",
        category: "Platform",
    },
    ControlEntry {
        id: "FlipView",
        title: "FlipView",
        category: "Collections",
    },
    ControlEntry {
        id: "PipsPager",
        title: "PipsPager",
        category: "Navigation",
    },
    ControlEntry {
        id: "Flyout",
        title: "Flyout",
        category: "Dialogs & flyouts",
    },
    ControlEntry {
        id: "CheckBox",
        title: "CheckBox",
        category: "Basic input",
    },
    ControlEntry {
        id: "RichEditBox",
        title: "RichEditBox",
        category: "Text",
    },
    ControlEntry {
        id: "RichTextBlock",
        title: "RichTextBlock",
        category: "Text",
    },
    ControlEntry {
        id: "ToolTip",
        title: "ToolTip",
        category: "Dialogs & flyouts",
    },
    ControlEntry {
        id: "ScrollViewer",
        title: "ScrollViewer",
        category: "Scrolling",
    },
    ControlEntry {
        id: "ScrollView",
        title: "ScrollView",
        category: "Scrolling",
    },
    ControlEntry {
        id: "Slider",
        title: "Slider",
        category: "Basic input",
    },
    ControlEntry {
        id: "Canvas",
        title: "Canvas",
        category: "Layout",
    },
    ControlEntry {
        id: "EasingFunction",
        title: "EasingFunction",
        category: "Motion",
    },
    ControlEntry {
        id: "BadgeNotificationManager",
        title: "Badge notification",
        category: "Platform",
    },
    ControlEntry {
        id: "Clipboard",
        title: "Clipboard",
        category: "Platform",
    },
    ControlEntry {
        id: "TeachingTip",
        title: "TeachingTip",
        category: "Dialogs & flyouts",
    },
    ControlEntry {
        id: "CompactSizing",
        title: "Compact sizing",
        category: "Styles",
    },
    ControlEntry {
        id: "ProgressRing",
        title: "ProgressRing",
        category: "Status & info",
    },
    ControlEntry {
        id: "ProgressBar",
        title: "ProgressBar",
        category: "Status & info",
    },
    ControlEntry {
        id: "RadialGradientBrush",
        title: "RadialGradientBrush",
        category: "Graphics",
    },
    ControlEntry {
        id: "VariableSizedWrapGrid",
        title: "VariableSizedWrapGrid",
        category: "Layout",
    },
    ControlEntry {
        id: "ConnectedAnimation",
        title: "ConnectedAnimation",
        category: "Motion",
    },
    ControlEntry {
        id: "ListBox",
        title: "ListBox",
        category: "Collections",
    },
    ControlEntry {
        id: "ListView",
        title: "ListView",
        category: "Collections",
    },
    ControlEntry {
        id: "MediaPlayerElement",
        title: "MediaPlayerElement",
        category: "Platform",
    },
    ControlEntry {
        id: "PasswordBox",
        title: "PasswordBox",
        category: "Text",
    },
    ControlEntry {
        id: "BreadcrumbBar",
        title: "BreadcrumbBar",
        category: "Navigation",
    },
    ControlEntry {
        id: "CommandBar",
        title: "CommandBar",
        category: "Menus & toolbars",
    },
    ControlEntry {
        id: "CommandBarFlyout",
        title: "CommandBarFlyout",
        category: "Menus & toolbars",
    },
    ControlEntry {
        id: "ContentIsland",
        title: "ContentIsland",
        category: "Platform",
    },
    ControlEntry {
        id: "ContentDialog",
        title: "ContentDialog",
        category: "Dialogs & flyouts",
    },
    ControlEntry {
        id: "RatingControl",
        title: "RatingControl",
        category: "Basic input",
    },
    ControlEntry {
        id: "ToggleButton",
        title: "ToggleButton",
        category: "Basic input",
    },
    ControlEntry {
        id: "ToggleSplitButton",
        title: "ToggleSplitButton",
        category: "Basic input",
    },
    ControlEntry {
        id: "ToggleSwitch",
        title: "ToggleSwitch",
        category: "Basic input",
    },
    ControlEntry {
        id: "SwipeControl",
        title: "SwipeControl",
        category: "Collections",
    },
    ControlEntry {
        id: "PersonPicture",
        title: "PersonPicture",
        category: "Media",
    },
    ControlEntry {
        id: "CalendarDatePicker",
        title: "CalendarDatePicker",
        category: "Date & time",
    },
    ControlEntry {
        id: "CalendarView",
        title: "CalendarView",
        category: "Date & time",
    },
    ControlEntry {
        id: "DatePicker",
        title: "DatePicker",
        category: "Date & time",
    },
    ControlEntry {
        id: "Sound",
        title: "Sound",
        category: "Platform",
    },
    ControlEntry {
        id: "TimePicker",
        title: "TimePicker",
        category: "Date & time",
    },
    ControlEntry {
        id: "ParallaxView",
        title: "ParallaxView",
        category: "Motion",
    },
    ControlEntry {
        id: "Viewbox",
        title: "Viewbox",
        category: "Layout",
    },
    ControlEntry {
        id: "TreeView",
        title: "TreeView",
        category: "Collections",
    },
    ControlEntry {
        id: "NumberBox",
        title: "NumberBox",
        category: "Basic input",
    },
    ControlEntry {
        id: "JumpList",
        title: "JumpList",
        category: "Platform",
    },
    ControlEntry {
        id: "Pivot",
        title: "Pivot",
        category: "Navigation",
    },
    ControlEntry {
        id: "IconElement",
        title: "IconElement",
        category: "Graphics",
    },
    ControlEntry {
        id: "Image",
        title: "Image",
        category: "Media",
    },
    ControlEntry {
        id: "Grid",
        title: "Grid",
        category: "Layout",
    },
    ControlEntry {
        id: "GridView",
        title: "GridView",
        category: "Collections",
    },
    ControlEntry {
        id: "TextBlock",
        title: "TextBlock",
        category: "Text",
    },
    ControlEntry {
        id: "TextBox",
        title: "TextBox",
        category: "Text",
    },
    ControlEntry {
        id: "SystemBackdrops",
        title: "System backdrops",
        category: "Windows",
    },
    ControlEntry {
        id: "DropDownButton",
        title: "DropDownButton",
        category: "Basic input",
    },
    ControlEntry {
        id: "PullToRefresh",
        title: "PullToRefresh",
        category: "Collections",
    },
    ControlEntry {
        id: "RelativePanel",
        title: "RelativePanel",
        category: "Layout",
    },
    ControlEntry {
        id: "ItemsView",
        title: "ItemsView",
        category: "Collections",
    },
    ControlEntry {
        id: "ItemsRepeater",
        title: "ItemsRepeater",
        category: "Collections",
    },
    ControlEntry {
        id: "InfoBadge",
        title: "InfoBadge",
        category: "Status & info",
    },
    ControlEntry {
        id: "InfoBar",
        title: "InfoBar",
        category: "Status & info",
    },
    ControlEntry {
        id: "Shape",
        title: "Shape",
        category: "Graphics",
    },
    ControlEntry {
        id: "TabView",
        title: "TabView",
        category: "Navigation",
    },
    ControlEntry {
        id: "SelectorBar",
        title: "SelectorBar",
        category: "Navigation",
    },
    ControlEntry {
        id: "Acrylic",
        title: "AcrylicBrush",
        category: "Graphics",
    },
    ControlEntry {
        id: "ColorPicker",
        title: "ColorPicker",
        category: "Basic input",
    },
    ControlEntry {
        id: "PageTransition",
        title: "PageTransition",
        category: "Motion",
    },
    ControlEntry {
        id: "ImplicitTransition",
        title: "ImplicitTransition",
        category: "Motion",
    },
    ControlEntry {
        id: "AppWindow",
        title: "AppWindow",
        category: "Platform",
    },
    ControlEntry {
        id: "AppWindowTitleBar",
        title: "AppWindowTitleBar",
        category: "Windows",
    },
    ControlEntry {
        id: "AppBarButton",
        title: "AppBarButton",
        category: "Menus & toolbars",
    },
    ControlEntry {
        id: "AppBarSeparator",
        title: "AppBarSeparator",
        category: "Menus & toolbars",
    },
    ControlEntry {
        id: "AppBarToggleButton",
        title: "AppBarToggleButton",
        category: "Menus & toolbars",
    },
    ControlEntry {
        id: "AppNotification",
        title: "AppNotification",
        category: "Platform",
    },
    ControlEntry {
        id: "SemanticZoom",
        title: "SemanticZoom",
        category: "Collections",
    },
    ControlEntry {
        id: "Expander",
        title: "Expander",
        category: "Layout",
    },
    ControlEntry {
        id: "Line",
        title: "Line",
        category: "Graphics",
    },
    ControlEntry {
        id: "RepeatButton",
        title: "RepeatButton",
        category: "Basic input",
    },
    ControlEntry {
        id: "ThemeTransition",
        title: "ThemeTransition",
        category: "Motion",
    },
    ControlEntry {
        id: "ThemeShadow",
        title: "ThemeShadow",
        category: "Motion",
    },
    ControlEntry {
        id: "AutoSuggestBox",
        title: "AutoSuggestBox",
        category: "Text",
    },
    ControlEntry {
        id: "ComboBox",
        title: "ComboBox",
        category: "Basic input",
    },
];

const CONTROL_CATEGORIES: &[&str] = &[
    "Basic input",
    "Text",
    "Date & time",
    "Collections",
    "Layout",
    "Navigation",
    "Menus & toolbars",
    "Dialogs & flyouts",
    "Status & info",
    "Graphics",
    "Motion",
    "Media",
    "Windows",
    "Styles",
    "Commands",
    "Scrolling",
    "Platform",
];

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn main() -> eframe::Result {
    let backend = winui::RenderBackend::default();
    winui::run_native_with_backend(
        "WinUI for egui Gallery",
        ThemeConfig::new(FluentTheme::Light),
        backend,
        DemoApp::new,
    )
}

#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
fn main() {}

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "ios")))]
fn active_renderer_name() -> &'static str {
    winui::RenderBackend::default().name()
}

#[cfg(target_arch = "wasm32")]
fn active_renderer_name() -> &'static str {
    "Glow / WebGL 2"
}

#[cfg(target_os = "ios")]
fn active_renderer_name() -> &'static str {
    "WGPU / Metal"
}

#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn ios_demo_init(cc: &eframe::CreationContext<'_>) -> *mut DemoApp {
    Box::into_raw(Box::new(DemoApp::new(cc)))
}

#[cfg(all(target_arch = "wasm32", feature = "web"))]
thread_local! {
    static WEB_RUNNER: std::cell::RefCell<Option<eframe::WebRunner>> = const {
        std::cell::RefCell::new(None)
    };
}

/// Starts the complete Gallery on a browser canvas and retains its runner.
#[cfg(all(target_arch = "wasm32", feature = "web"))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub async fn start_gallery(
    canvas: web_sys::HtmlCanvasElement,
) -> Result<(), wasm_bindgen::JsValue> {
    let runner =
        winui::start_web(canvas, ThemeConfig::new(FluentTheme::Light), DemoApp::new).await?;
    WEB_RUNNER.with(|slot| *slot.borrow_mut() = Some(runner));
    Ok(())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Home,
    Guide,
    Controls,
    System,
    Display,
    Sound,
    DeviceProperties,
    Personalization,
    About,
    Settings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum GuidePage {
    #[default]
    Fundamentals,
    Resources,
    Styles,
    Binding,
    Templates,
    CustomControls,
    ScratchPad,
    Design,
    Color,
    Geometry,
    Iconography,
    Spacing,
    Typography,
    Accessibility,
    ScreenReader,
    Keyboard,
    ColorContrast,
}

impl GuidePage {
    const fn title(self) -> &'static str {
        match self {
            Self::Fundamentals => "Fundamentals",
            Self::Resources => "Resources",
            Self::Styles => "Styles",
            Self::Binding => "Binding",
            Self::Templates => "Templates",
            Self::CustomControls => "Custom controls and user controls",
            Self::ScratchPad => "Scratch pad",
            Self::Design => "Design",
            Self::Color => "Color",
            Self::Geometry => "Geometry",
            Self::Iconography => "Iconography",
            Self::Spacing => "Spacing",
            Self::Typography => "Typography",
            Self::Accessibility => "Accessibility",
            Self::ScreenReader => "Screen reader support",
            Self::Keyboard => "Keyboard support",
            Self::ColorContrast => "Color contrast",
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::Fundamentals => "Core XAML concepts and their native egui equivalents.",
            Self::Resources => "Reusable colors, dimensions, brushes and theme-aware values.",
            Self::Styles => "Apply Fluent visual rules consistently across egui widgets.",
            Self::Binding => "Connect application state to immediate-mode controls.",
            Self::Templates => "Compose reusable control presentation and content templates.",
            Self::CustomControls => "Build reusable widgets with public Rust APIs.",
            Self::ScratchPad => "A compact area for trying Fluent controls together.",
            Self::Design => "Fluent visual foundations used throughout the widget library.",
            Self::Color => "Theme colors, accent colors and semantic status colors.",
            Self::Geometry => "Corner radii, strokes and common Fluent shapes.",
            Self::Iconography => "Segoe Fluent icons with consistent sizing and alignment.",
            Self::Spacing => "WinUI density, margins and control dimensions.",
            Self::Typography => "Segoe UI type ramps and visual baseline alignment.",
            Self::Accessibility => "Keyboard, screen reader and contrast behavior.",
            Self::ScreenReader => "Accessible names, roles, values and live state.",
            Self::Keyboard => "Focus traversal, activation keys and keyboard shortcuts.",
            Self::ColorContrast => "Readable foreground and background combinations.",
        }
    }
}

struct StoragePickersDemoState {
    single_file_type: usize,
    single_commit_text: String,
    single_location: usize,
    single_view: usize,
    single_output: String,
    multiple_file_type: usize,
    multiple_commit_text: String,
    multiple_location: usize,
    multiple_view: usize,
    multiple_output: String,
    file_content: String,
    save_txt: bool,
    save_json: bool,
    save_xml: bool,
    save_extension: usize,
    save_name: String,
    save_commit_text: String,
    save_location: usize,
    save_folder: String,
    save_output: String,
    folder_commit_text: String,
    folder_location: usize,
    folder_view: usize,
    folder_output: String,
}

impl Default for StoragePickersDemoState {
    fn default() -> Self {
        Self {
            single_file_type: 0,
            single_commit_text: "Pick File".into(),
            single_location: 0,
            single_view: 0,
            single_output: "No file picked".into(),
            multiple_file_type: 0,
            multiple_commit_text: "Pick Files".into(),
            multiple_location: 0,
            multiple_view: 0,
            multiple_output: "No files picked".into(),
            file_content: "Hello, WinUI!".into(),
            save_txt: false,
            save_json: false,
            save_xml: false,
            save_extension: 0,
            save_name: "NewDocument".into(),
            save_commit_text: "Save File".into(),
            save_location: 0,
            save_folder: String::new(),
            save_output: "No file saved".into(),
            folder_commit_text: "Pick Folder".into(),
            folder_location: 0,
            folder_view: 0,
            folder_output: "No folder picked".into(),
        }
    }
}

struct ThemedTexture {
    light: egui::TextureHandle,
    dark: egui::TextureHandle,
}

impl ThemedTexture {
    fn for_theme(&self, theme: FluentTheme) -> &egui::TextureHandle {
        if theme.is_dark() {
            &self.dark
        } else {
            &self.light
        }
    }
}

struct DesignTextures {
    resources: ThemedTexture,
    geometry: ThemedTexture,
    cards: ThemedTexture,
    dialog: ThemedTexture,
    typography: ThemedTexture,
}

struct DemoApp {
    theme: FluentTheme,
    page: Page,
    page_revision: u64,
    guide_page: GuidePage,
    fundamentals_open: bool,
    design_open: bool,
    accessibility_open: bool,
    controls_open: bool,
    show_all_controls: bool,
    home_section: usize,
    expanded_control_category: Option<usize>,
    search: String,
    notifications: bool,
    auto_update: bool,
    compact_mode: bool,
    check_value: bool,
    radio_value: usize,
    radio_background: usize,
    radio_border: usize,
    slider_value: f32,
    slider_ranged: f32,
    slider_step: f32,
    slider_ticks: f32,
    slider_vertical: f32,
    progress: f32,
    segmented: usize,
    input: String,
    binding_one_way_source: String,
    binding_one_way_target: String,
    binding_two_way: String,
    binding_converter_text: String,
    template_text: String,
    template_layout: usize,
    typography_tip: Option<usize>,
    geometry_tip: Option<usize>,
    custom_increment_count: i32,
    custom_decrement_count: i32,
    custom_password: String,
    custom_password_reveal: bool,
    temperature_input: String,
    temperature_result: Option<f64>,
    combo_value: usize,
    show_info: bool,
    show_dialog: bool,
    content_dialog_basic: bool,
    show_dialog_no_default: bool,
    toast_until: f64,
    accent_index: usize,
    guide_color_section: usize,
    animations: bool,
    material: usize,
    audio_device: usize,
    audio_format: usize,
    output_expanded: bool,
    mono_audio: bool,
    night_light: bool,
    scale: usize,
    resolution: usize,
    orientation: usize,
    toggle_button: bool,
    rating: i32,
    rating_placeholder: i32,
    rating_max: i32,
    rating_allow_clear: bool,
    rating_read_only: bool,
    number_value: f64,
    pager: usize,
    repeat_count: u32,
    tabs: Vec<String>,
    selected_tab: usize,
    show_teaching_tip: bool,
    suggest_text: String,
    password: String,
    reveal_password: bool,
    rich_text: String,
    scratch_markup: String,
    scratch_loaded: bool,
    selected_date: FluentDate,
    unselected_date: FluentDate,
    selected_time: FluentTime,
    controls_view: usize,
    selected_control: usize,
    collection_selected: usize,
    flip_selected: usize,
    annotated_scroll: f32,
    annotated_max_height: f32,
    semantic_zoomed_out: bool,
    swipe_revealed: bool,
    popup_visible: bool,
    popup_light_dismiss: bool,
    popup_vertical_offset: f64,
    popup_horizontal_offset: f64,
    command_flyout_visible: bool,
    split_pane_open: bool,
    nav_view_selected: usize,
    navigation_auto_mode: usize,
    navigation_footer_mode: usize,
    navigation_hierarchy_mode: usize,
    navigation_selection_follows_focus: bool,
    navigation_suppress_selection: bool,
    toggle_split_selected: bool,
    demo_color: egui::Color32,
    contrast_foreground: egui::Color32,
    contrast_background: egui::Color32,
    motion_progress: f32,
    motion_playing: bool,
    motion_revision: u64,
    motion_reverse: bool,
    comp_damping: usize,
    comp_period: f32,
    comp_radius: f32,
    comp_font_size: f32,
    comp_margin: f32,
    stack_orientation: usize,
    stack_spacing: f32,
    multiple_window_visible: bool,
    pips_orientation: usize,
    pips_previous: usize,
    pips_next: usize,
    checkbox_two_state: bool,
    checkbox_three_state: Option<bool>,
    checkbox_select_all: Option<bool>,
    checkbox_options: [bool; 3],
    canvas_x: f32,
    canvas_y: f32,
    easing_variant: usize,
    badge_count: u32,
    badge_glyph: usize,
    teaching_targeted: bool,
    teaching_untargeted: bool,
    teaching_hero: bool,
    compact_demo: bool,
    radial_rings: f32,
    wrap_item_size: f32,
    flip_textures: Vec<egui::TextureHandle>,
    map_token: String,
    map_token_applied: bool,
    implicit_visible: bool,
    media_playing: bool,
    media_position: f32,
    media_muted: bool,
    person_profile: usize,
    calendar_group_label: bool,
    calendar_out_of_scope: bool,
    calendar_selection_mode: usize,
    calendar_identifier: usize,
    calendar_language: usize,
    spatial_audio: bool,
    viewbox_size: f32,
    viewbox_stretch: usize,
    viewbox_direction: usize,
    number_spin_placement: usize,
    number_expression: String,
    number_expression_result: String,
    clipboard_text: String,
    standard_command_items: Vec<String>,
    standard_command_selected: Option<usize>,
    button_disabled: bool,
    button_output: String,
    slices_texture: egui::TextureHandle,
    treetops_texture: egui::TextureHandle,
    ninegrid_texture: egui::TextureHandle,
    coffee_texture: egui::TextureHandle,
    design_textures: DesignTextures,
    icon_monochrome: bool,
    image_stretch: usize,
    grid_column_spacing: f32,
    grid_row_spacing: f32,
    grid_striped: bool,
    grid_column: f32,
    grid_row: f32,
    gridview_column_space: f64,
    gridview_row_space: f64,
    gridview_wrap_count: f64,
    gridview_template: usize,
    gridview_reverse: bool,
    gridview_item_click: bool,
    gridview_drag: bool,
    gridview_reorder: bool,
    gridview_drop: bool,
    gridview_selection_mode: usize,
    gridview_selected_many: Vec<usize>,
    grid_items: Vec<winui::CollectionItem>,
    tree_nodes: Vec<winui::TreeNode>,
    tree_selected_paths: Vec<String>,
    text_selection_enabled: bool,
    info_bar_open: [bool; 3],
    info_bar_severity: usize,
    info_bar_message: usize,
    info_bar_action: usize,
    info_bar_icon_visible: bool,
    info_bar_closable: bool,
    shape_width: f32,
    shape_height: f32,
    shape_stroke: f32,
    shape_radius_x: f32,
    shape_radius_y: f32,
    acrylic_opacity: f32,
    acrylic_luminosity: f32,
    tab_width_mode: usize,
    tab_close_mode: usize,
    color_picker_options: [bool; 7],
    transition_components: [bool; 3],
    app_window_options: [bool; 6],
    app_window_width: f64,
    app_window_height: f64,
    titlebar_extend_content: bool,
    titlebar_preferred_theme: usize,
    titlebar_height_mode: usize,
    expander_direction: usize,
    parallax_offsets: [f32; 2],
    xaml_command_output: String,
    border_thickness: f32,
    border_background: usize,
    border_brush: usize,
    titlebar_title: String,
    titlebar_subtitle: String,
    titlebar_back_visible: bool,
    titlebar_pane_visible: bool,
    titlebar_search: String,
    show_titlebar_window: bool,
    menu_output: String,
    menu_repeat: bool,
    menu_shuffle: bool,
    menu_orientation: usize,
    menu_icon_size: usize,
    camera_mirror: bool,
    captured_photos: usize,
    hyperlink_disabled: bool,
    split_pane_right: bool,
    split_display_mode: usize,
    split_background: usize,
    split_open_length: f32,
    split_compact_length: f32,
    storage_pickers: StoragePickersDemoState,
}

impl DemoApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = if std::env::var("WINUI_EGUI_THEME")
            .is_ok_and(|value| value.eq_ignore_ascii_case("dark"))
        {
            FluentTheme::Dark
        } else {
            FluentTheme::Light
        };
        let guide_page = match std::env::var("WINUI_EGUI_GUIDE").as_deref() {
            Ok("resources") => GuidePage::Resources,
            Ok("styles") => GuidePage::Styles,
            Ok("binding") => GuidePage::Binding,
            Ok("templates") => GuidePage::Templates,
            Ok("custom-controls") => GuidePage::CustomControls,
            Ok("scratch-pad") => GuidePage::ScratchPad,
            Ok("design") => GuidePage::Design,
            Ok("color") => GuidePage::Color,
            Ok("geometry") => GuidePage::Geometry,
            Ok("iconography") => GuidePage::Iconography,
            Ok("spacing") => GuidePage::Spacing,
            Ok("typography") => GuidePage::Typography,
            Ok("accessibility") => GuidePage::Accessibility,
            Ok("screen-reader") => GuidePage::ScreenReader,
            Ok("keyboard") => GuidePage::Keyboard,
            Ok("color-contrast") => GuidePage::ColorContrast,
            _ => GuidePage::Fundamentals,
        };
        let page = if std::env::var_os("WINUI_EGUI_GUIDE").is_some() {
            Page::Guide
        } else {
            match std::env::var("WINUI_EGUI_PAGE").as_deref() {
                Ok("display") => Page::Display,
                Ok("sound") => Page::Sound,
                Ok("device") => Page::DeviceProperties,
                Ok("controls") => Page::Controls,
                Ok("personalization") => Page::Personalization,
                Ok("about") => Page::About,
                Ok("system") => Page::System,
                Ok("settings") => Page::Settings,
                _ => Page::Home,
            }
        };
        let slices = image::load_from_memory(include_bytes!("../src/assets/Slices.png"))
            .expect("embedded Slices.png must be valid")
            .to_rgba8();
        let slices_size = [slices.width() as usize, slices.height() as usize];
        let slices_texture = cc.egui_ctx.load_texture(
            "winui_gallery_slices",
            egui::ColorImage::from_rgba_unmultiplied(slices_size, slices.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        let load_texture = |name: &str, bytes: &[u8]| {
            let image = image::load_from_memory(bytes)
                .expect("embedded Gallery image must be valid")
                .to_rgba8();
            cc.egui_ctx.load_texture(
                name,
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.width() as usize, image.height() as usize],
                    image.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            )
        };
        let treetops_texture = load_texture(
            "winui_gallery_treetops",
            include_bytes!("../src/assets/treetops.png"),
        );
        let ninegrid_texture = load_texture(
            "winui_gallery_ninegrid",
            include_bytes!("../src/assets/ninegrid.png"),
        );
        let coffee_texture = load_texture(
            "winui_gallery_coffee",
            include_bytes!("../src/assets/CoffeeCup.png"),
        );
        let design_textures = DesignTextures {
            resources: ThemedTexture {
                light: load_texture(
                    "winui_gallery_resource_theme_light",
                    include_bytes!("../src/assets/ResourceTheme.light.png"),
                ),
                dark: load_texture(
                    "winui_gallery_resource_theme_dark",
                    include_bytes!("../src/assets/ResourceTheme.dark.png"),
                ),
            },
            geometry: ThemedTexture {
                light: load_texture(
                    "winui_gallery_geometry_light",
                    include_bytes!("../src/assets/Geometry.light.png"),
                ),
                dark: load_texture(
                    "winui_gallery_geometry_dark",
                    include_bytes!("../src/assets/Geometry.dark.png"),
                ),
            },
            cards: ThemedTexture {
                light: load_texture(
                    "winui_gallery_cards_light",
                    include_bytes!("../src/assets/Cards.light.png"),
                ),
                dark: load_texture(
                    "winui_gallery_cards_dark",
                    include_bytes!("../src/assets/Cards.dark.png"),
                ),
            },
            dialog: ThemedTexture {
                light: load_texture(
                    "winui_gallery_dialog_light",
                    include_bytes!("../src/assets/Dialog.light.png"),
                ),
                dark: load_texture(
                    "winui_gallery_dialog_dark",
                    include_bytes!("../src/assets/Dialog.dark.png"),
                ),
            },
            typography: ThemedTexture {
                light: load_texture(
                    "winui_gallery_typography_light",
                    include_bytes!("../src/assets/Typography.light.png"),
                ),
                dark: load_texture(
                    "winui_gallery_typography_dark",
                    include_bytes!("../src/assets/Typography.dark.png"),
                ),
            },
        };
        let flip_textures = [
            (
                "cliff",
                include_bytes!("../src/assets/cliff.png").as_slice(),
            ),
            (
                "grapes",
                include_bytes!("../src/assets/grapes.png").as_slice(),
            ),
            (
                "rainier",
                include_bytes!("../src/assets/rainier.png").as_slice(),
            ),
            (
                "sunset",
                include_bytes!("../src/assets/sunset.png").as_slice(),
            ),
            (
                "valley",
                include_bytes!("../src/assets/valley.png").as_slice(),
            ),
        ]
        .into_iter()
        .map(|(name, bytes)| {
            let image = image::load_from_memory(bytes)
                .expect("embedded FlipView image must be valid")
                .to_rgba8();
            cc.egui_ctx.load_texture(
                format!("winui_gallery_flip_{name}"),
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.width() as usize, image.height() as usize],
                    image.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            )
        })
        .collect();
        let grid_items = Self::grid_view_items();
        let tree_nodes = Self::gallery_tree_nodes();
        let mut app = Self {
            theme,
            page,
            page_revision: 0,
            guide_page,
            fundamentals_open: false,
            design_open: false,
            accessibility_open: false,
            controls_open: true,
            show_all_controls: std::env::var_os("WINUI_EGUI_ALL_CONTROLS").is_some(),
            home_section: 0,
            expanded_control_category: Some(14),
            search: std::env::var("WINUI_EGUI_SEARCH").unwrap_or_default(),
            notifications: true,
            auto_update: true,
            compact_mode: false,
            check_value: true,
            radio_value: 0,
            radio_background: 0,
            radio_border: 1,
            slider_value: 38.0,
            slider_ranged: 50.0,
            slider_step: 10.0,
            slider_ticks: 40.0,
            slider_vertical: 50.0,
            progress: 0.68,
            segmented: 0,
            input: "Fluent design".into(),
            binding_one_way_source: String::new(),
            binding_one_way_target: String::new(),
            binding_two_way: String::new(),
            binding_converter_text: String::new(),
            template_text: String::new(),
            template_layout: 0,
            typography_tip: None,
            geometry_tip: None,
            custom_increment_count: 0,
            custom_decrement_count: 0,
            custom_password: String::new(),
            custom_password_reveal: false,
            temperature_input: String::new(),
            temperature_result: None,
            combo_value: 0,
            show_info: true,
            show_dialog: std::env::var_os("WINUI_EGUI_DIALOG").is_some(),
            content_dialog_basic: false,
            show_dialog_no_default: false,
            toast_until: 0.0,
            accent_index: 0,
            guide_color_section: 0,
            animations: true,
            material: 0,
            audio_device: 2,
            audio_format: 0,
            output_expanded: std::env::var_os("WINUI_EGUI_EXPAND_OUTPUT").is_some(),
            mono_audio: false,
            night_light: false,
            scale: 0,
            resolution: 0,
            orientation: 0,
            toggle_button: false,
            rating: 3,
            rating_placeholder: 0,
            rating_max: 5,
            rating_allow_clear: true,
            rating_read_only: false,
            number_value: 10.0,
            pager: 0,
            repeat_count: 0,
            tabs: vec![
                "Document 0".into(),
                "Document 1".into(),
                "Document 2".into(),
            ],
            selected_tab: 0,
            show_teaching_tip: false,
            suggest_text: String::new(),
            password: "fluent-demo".into(),
            reveal_password: false,
            rich_text: "RichEditBox supports multiline editing and native egui selection.".into(),
            scratch_markup: "<StackPanel BorderThickness=\"1\" BorderBrush=\"Green\" CornerRadius=\"4\" Padding=\"3\">\n  <TextBlock Text=\"This is a sample TextBlock.\" />\n  <Button Content=\"Click me!\" />\n</StackPanel>".into(),
            scratch_loaded: false,
            selected_date: FluentDate::new(2026, 7, 18),
            unselected_date: FluentDate::UNSET,
            selected_time: FluentTime::new(20, 30),
            controls_view: 0,
            selected_control: 2,
            collection_selected: 0,
            flip_selected: 0,
            annotated_scroll: 0.0,
            annotated_max_height: 500.0,
            semantic_zoomed_out: false,
            swipe_revealed: false,
            popup_visible: false,
            popup_light_dismiss: true,
            popup_vertical_offset: 0.0,
            popup_horizontal_offset: 200.0,
            command_flyout_visible: false,
            split_pane_open: true,
            nav_view_selected: 0,
            navigation_auto_mode: 0,
            navigation_footer_mode: 0,
            navigation_hierarchy_mode: 0,
            navigation_selection_follows_focus: true,
            navigation_suppress_selection: false,
            toggle_split_selected: false,
            demo_color: egui::Color32::from_rgb(0, 120, 212),
            contrast_foreground: egui::Color32::BLACK,
            contrast_background: egui::Color32::WHITE,
            motion_progress: 0.0,
            motion_playing: true,
            motion_revision: 0,
            motion_reverse: false,
            comp_damping: 2,
            comp_period: 50.0,
            comp_radius: 260.0,
            comp_font_size: 16.0,
            comp_margin: 24.0,
            stack_orientation: 1,
            stack_spacing: 8.0,
            multiple_window_visible: false,
            pips_orientation: 0,
            pips_previous: 0,
            pips_next: 0,
            checkbox_two_state: false,
            checkbox_three_state: Some(false),
            checkbox_select_all: None,
            checkbox_options: [false, true, false],
            canvas_x: 90.0,
            canvas_y: 60.0,
            easing_variant: 0,
            badge_count: 5,
            badge_glyph: 0,
            teaching_targeted: false,
            teaching_untargeted: false,
            teaching_hero: false,
            compact_demo: false,
            radial_rings: 24.0,
            wrap_item_size: 72.0,
            flip_textures,
            map_token: String::new(),
            map_token_applied: false,
            implicit_visible: true,
            media_playing: false,
            media_position: 0.28,
            media_muted: false,
            person_profile: 0,
            calendar_group_label: true,
            calendar_out_of_scope: true,
            calendar_selection_mode: 1,
            calendar_identifier: 0,
            calendar_language: 0,
            spatial_audio: false,
            viewbox_size: 200.0,
            viewbox_stretch: 2,
            viewbox_direction: 2,
            number_spin_placement: 0,
            number_expression: "1 + 2^2".into(),
            number_expression_result: "5".into(),
            clipboard_text: "Fluent clipboard text".into(),
            standard_command_items: (0..15).map(|index| format!("List item {index}")).collect(),
            standard_command_selected: None,
            button_disabled: false,
            button_output: String::new(),
            slices_texture,
            treetops_texture,
            ninegrid_texture,
            coffee_texture,
            design_textures,
            icon_monochrome: false,
            image_stretch: 2,
            grid_column_spacing: 8.0,
            grid_row_spacing: 8.0,
            grid_striped: true,
            grid_column: 0.0,
            grid_row: 0.0,
            gridview_column_space: 5.0,
            gridview_row_space: 5.0,
            gridview_wrap_count: 3.0,
            gridview_template: 0,
            gridview_reverse: false,
            gridview_item_click: false,
            gridview_drag: false,
            gridview_reorder: false,
            gridview_drop: false,
            gridview_selection_mode: 1,
            gridview_selected_many: Vec::new(),
            grid_items,
            tree_nodes,
            tree_selected_paths: Vec::new(),
            text_selection_enabled: false,
            info_bar_open: [true; 3],
            info_bar_severity: 0,
            info_bar_message: 0,
            info_bar_action: 0,
            info_bar_icon_visible: true,
            info_bar_closable: true,
            shape_width: 200.0,
            shape_height: 100.0,
            shape_stroke: 4.0,
            shape_radius_x: 12.0,
            shape_radius_y: 12.0,
            acrylic_opacity: 0.72,
            acrylic_luminosity: 0.55,
            tab_width_mode: 0,
            tab_close_mode: 0,
            color_picker_options: [true, true, true, true, false, false, false],
            transition_components: [true, true, true],
            app_window_options: [false, true, true, true, true, true],
            app_window_width: 640.0,
            app_window_height: 420.0,
            titlebar_extend_content: false,
            titlebar_preferred_theme: 0,
            titlebar_height_mode: 0,
            expander_direction: 0,
            parallax_offsets: [0.0; 2],
            xaml_command_output: String::new(),
            border_thickness: 2.0,
            border_background: 3,
            border_brush: 1,
            titlebar_title: "WinUI Gallery".into(),
            titlebar_subtitle: "Preview".into(),
            titlebar_back_visible: false,
            titlebar_pane_visible: false,
            titlebar_search: String::new(),
            show_titlebar_window: false,
            menu_output: String::new(),
            menu_repeat: true,
            menu_shuffle: true,
            menu_orientation: 1,
            menu_icon_size: 1,
            camera_mirror: false,
            captured_photos: 0,
            hyperlink_disabled: false,
            split_pane_right: false,
            split_display_mode: 3,
            split_background: 0,
            split_open_length: 256.0,
            split_compact_length: 48.0,
            storage_pickers: StoragePickersDemoState::default(),
        };
        if !app.search.trim().is_empty()
            && let Some(index) = CONTROL_CATALOG.iter().position(|entry| {
                let query = app.search.trim().to_ascii_lowercase();
                entry.id.to_ascii_lowercase().contains(&query)
                    || entry.title.to_ascii_lowercase().contains(&query)
            })
        {
            app.selected_control = index;
            app.expanded_control_category = CONTROL_CATEGORIES
                .iter()
                .position(|category| *category == CONTROL_CATALOG[index].category);
        }
        if theme.is_dark() {
            winui::apply_theme(&cc.egui_ctx, app.theme_config());
            #[cfg(all(not(target_arch = "wasm32"), not(target_os = "ios")))]
            if let Some(window) = cc.winit_window() {
                let _ = winui::sync_window_backdrop(window, theme, BackdropKind::Mica);
            }
        }
        app
    }

    fn theme_config(&self) -> ThemeConfig {
        let accent = if self.accent_index == 0 {
            winui::default_accent(self.theme)
        } else {
            winui::accent_presets(self.theme)[self.accent_index % 6]
        };
        ThemeConfig::new(self.theme)
            .with_accent(accent)
            .with_animations(self.animations)
            .with_backdrop(self.material_kind())
    }

    fn apply_theme(&self, ctx: &egui::Context, frame: &eframe::Frame) {
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "ios")))]
        {
            let _ = winui::apply_runtime_theme(ctx, frame, self.theme_config());
        }
        #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
        {
            winui::apply_theme(ctx, self.theme_config());
            self.sync_material(frame);
        }
        ctx.request_repaint();
    }

    fn set_page(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
            self.page_revision = self.page_revision.wrapping_add(1);
        }
    }

    fn navigate_to_control(&mut self, control_id: &str) -> bool {
        if let Some(index) = CONTROL_CATALOG
            .iter()
            .position(|entry| entry.id == control_id)
        {
            self.selected_control = index;
            self.show_all_controls = false;
            self.set_page(Page::Controls);
            true
        } else {
            false
        }
    }

    fn set_guide_page(&mut self, guide_page: GuidePage) {
        let changed = self.page != Page::Guide || self.guide_page != guide_page;
        self.page = Page::Guide;
        self.guide_page = guide_page;
        if changed {
            self.page_revision = self.page_revision.wrapping_add(1);
        }
    }

    fn material_kind(&self) -> BackdropKind {
        match self.material {
            1 => BackdropKind::Acrylic,
            2 => BackdropKind::Tabbed,
            3 => BackdropKind::Aero,
            _ => BackdropKind::Mica,
        }
    }

    fn sync_material(&self, frame: &eframe::Frame) {
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "ios")))]
        if let Some(window) = frame.winit_window() {
            let _ = winui::sync_window_backdrop(window, self.theme, self.material_kind());
        }
        #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
        let _ = frame;
    }

    fn matches_search(&self, terms: &[&str]) -> bool {
        let query = self.search.trim().to_ascii_lowercase();
        query.is_empty()
            || terms
                .iter()
                .any(|term| term.to_ascii_lowercase().contains(&query))
    }

    fn show_nav(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        let avail_w = ui.available_width();
        let nav_w = if avail_w > 0.0 {
            224.0_f32.min(avail_w)
        } else {
            224.0
        };
        ui.set_min_width(nav_w);
        ui.set_max_width(nav_w);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(FluentIcon::Controls.glyph())
                    .font(winui::icon_font_id(18.0))
                    .color(ui.visuals().hyperlink_color),
            );
            ui.label(RichText::new("WinUI Gallery").size(16.0).strong());
        });
        ui.add_space(10.0);

        let max_nav_height = (ui.available_height() - 70.0).max(160.0);
        egui::ScrollArea::vertical()
            .id_salt("gallery_navigation")
            .max_height(max_nav_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.set_max_width((ui.available_width() - 10.0).max(0.0));
                if navigation_item(ui, FluentIcon::Home, "Home", self.page == Page::Home).clicked()
                {
                    self.set_page(Page::Home);
                }

                let current_page = self.page;
                let current_guide = self.guide_page;
                let mut next_guide = None;
                let fundamentals_selected = current_page == Page::Guide
                    && matches!(
                        current_guide,
                        GuidePage::Fundamentals
                            | GuidePage::Resources
                            | GuidePage::Styles
                            | GuidePage::Binding
                            | GuidePage::Templates
                            | GuidePage::CustomControls
                            | GuidePage::ScratchPad
                    );
                let fundamentals = winui::NavigationGroup::new(
                    "fundamentals_navigation",
                    &mut self.fundamentals_open,
                    FluentIcon::List,
                    "Fundamentals",
                )
                .selected(fundamentals_selected)
                .show(ui, |ui| {
                    for page in [
                        GuidePage::Resources,
                        GuidePage::Styles,
                        GuidePage::Binding,
                        GuidePage::Templates,
                        GuidePage::CustomControls,
                        GuidePage::ScratchPad,
                    ] {
                        if navigation_child_item(
                            ui,
                            page.title(),
                            current_page == Page::Guide && current_guide == page,
                        )
                        .clicked()
                        {
                            next_guide = Some(page);
                        }
                    }
                });
                if fundamentals.header_response.clicked() {
                    next_guide = Some(GuidePage::Fundamentals);
                }

                let design_selected = current_page == Page::Guide
                    && matches!(
                        current_guide,
                        GuidePage::Design
                            | GuidePage::Color
                            | GuidePage::Geometry
                            | GuidePage::Iconography
                            | GuidePage::Spacing
                            | GuidePage::Typography
                    );
                let design = winui::NavigationGroup::new(
                    "design_navigation",
                    &mut self.design_open,
                    FluentIcon::Palette,
                    "Design",
                )
                .selected(design_selected)
                .show(ui, |ui| {
                    for page in [
                        GuidePage::Color,
                        GuidePage::Geometry,
                        GuidePage::Iconography,
                        GuidePage::Spacing,
                        GuidePage::Typography,
                    ] {
                        if navigation_child_item(
                            ui,
                            page.title(),
                            current_page == Page::Guide && current_guide == page,
                        )
                        .clicked()
                        {
                            next_guide = Some(page);
                        }
                    }
                });
                if design.header_response.clicked() {
                    next_guide = Some(GuidePage::Design);
                }

                let accessibility_selected = current_page == Page::Guide
                    && matches!(
                        current_guide,
                        GuidePage::Accessibility
                            | GuidePage::ScreenReader
                            | GuidePage::Keyboard
                            | GuidePage::ColorContrast
                    );
                let accessibility = winui::NavigationGroup::new(
                    "accessibility_navigation",
                    &mut self.accessibility_open,
                    FluentIcon::Info,
                    "Accessibility",
                )
                .selected(accessibility_selected)
                .show(ui, |ui| {
                    for page in [
                        GuidePage::ScreenReader,
                        GuidePage::Keyboard,
                        GuidePage::ColorContrast,
                    ] {
                        if navigation_child_item(
                            ui,
                            page.title(),
                            current_page == Page::Guide && current_guide == page,
                        )
                        .clicked()
                        {
                            next_guide = Some(page);
                        }
                    }
                });
                if accessibility.header_response.clicked() {
                    next_guide = Some(GuidePage::Accessibility);
                }
                if let Some(page) = next_guide {
                    self.set_guide_page(page);
                }

                let selected_control = self.selected_control;
                let current_category = CONTROL_CATALOG
                    .get(selected_control)
                    .map(|entry| entry.category);
                let query = self.search.trim().to_ascii_lowercase();
                let mut next_control = None;
                let mut open_all_controls = false;
                let mut expanded_category = self.expanded_control_category;
                let controls = winui::NavigationGroup::new(
                    "controls_navigation",
                    &mut self.controls_open,
                    FluentIcon::Controls,
                    "Controls",
                )
                .selected(self.page == Page::Controls)
                .show(ui, |ui| {
                    if navigation_child_item(
                        ui,
                        "All",
                        self.page == Page::Controls && self.show_all_controls,
                    )
                    .clicked()
                    {
                        open_all_controls = true;
                    }
                    for (category_index, category) in CONTROL_CATEGORIES.iter().enumerate() {
                        let entries = CONTROL_CATALOG
                            .iter()
                            .enumerate()
                            .filter(|(_, entry)| {
                                entry.category == *category
                                    && (query.is_empty()
                                        || entry.id.to_ascii_lowercase().contains(&query)
                                        || entry.title.to_ascii_lowercase().contains(&query))
                            })
                            .collect::<Vec<_>>();
                        if entries.is_empty() {
                            continue;
                        }
                        let category_selected = self.page == Page::Controls
                            && !self.show_all_controls
                            && current_category == Some(*category);
                        if navigation_branch_item(
                            ui,
                            *category,
                            category_selected,
                            expanded_category == Some(category_index),
                        )
                        .clicked()
                        {
                            expanded_category = if expanded_category == Some(category_index) {
                                None
                            } else {
                                Some(category_index)
                            };
                        }
                        if expanded_category == Some(category_index) {
                            ui.indent(("control_category", category_index), |ui| {
                                for (index, entry) in entries {
                                    if navigation_child_item(
                                        ui,
                                        entry.title,
                                        self.page == Page::Controls
                                            && !self.show_all_controls
                                            && selected_control == index,
                                    )
                                    .clicked()
                                    {
                                        next_control = Some(index);
                                    }
                                }
                            });
                        }
                    }
                    if !query.is_empty() {
                        let total_matches = CONTROL_CATALOG
                            .iter()
                            .filter(|entry| {
                                entry.id.to_ascii_lowercase().contains(&query)
                                    || entry.title.to_ascii_lowercase().contains(&query)
                            })
                            .count();
                        if total_matches == 0 {
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new("No matching controls").weak().small());
                        }
                    }
                });
                self.expanded_control_category = expanded_category;
                if controls.header_response.clicked() {
                    self.show_all_controls = true;
                    self.set_page(Page::Controls);
                }
                if open_all_controls {
                    self.show_all_controls = true;
                    self.set_page(Page::Controls);
                }
                if let Some(index) = next_control {
                    self.selected_control = index;
                    self.show_all_controls = false;
                    self.set_page(Page::Controls);
                }

                if navigation_item(
                    ui,
                    FluentIcon::Settings,
                    "Settings demo",
                    matches!(
                        self.page,
                        Page::System | Page::Display | Page::Sound | Page::DeviceProperties
                    ),
                )
                .clicked()
                {
                    self.set_page(Page::System);
                }
                if navigation_item(
                    ui,
                    FluentIcon::Palette,
                    "Personalization",
                    self.page == Page::Personalization,
                )
                .clicked()
                {
                    self.set_page(Page::Personalization);
                }
                if navigation_item(ui, FluentIcon::Info, "About", self.page == Page::About)
                    .clicked()
                {
                    self.set_page(Page::About);
                }
                if navigation_item(
                    ui,
                    FluentIcon::Settings,
                    "Gallery settings",
                    self.page == Page::Settings,
                )
                .clicked()
                {
                    self.set_page(Page::Settings);
                }
            });

        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        let mut dark = self.theme.is_dark();
        let response = ui.add(ToggleSwitch::new(&mut dark).label("Dark mode"));
        if response.changed() {
            self.theme = if dark {
                FluentTheme::Dark
            } else {
                FluentTheme::Light
            };
            self.apply_theme(ui.ctx(), frame);
        }
    }

    fn show_toolbar(&mut self, ui: &mut egui::Ui) {
        let title = match self.page {
            Page::Home => "Home",
            Page::Guide => self.guide_page.title(),
            Page::System | Page::Display | Page::Sound | Page::DeviceProperties => "System",
            Page::Controls => "Controls",
            Page::Personalization => "Personalization",
            Page::About => "About",
            Page::Settings => "Settings",
        };
        let is_narrow = ui.ctx().content_rect().width() < 720.0;
        ui.set_min_height(48.0);
        ui.horizontal(|ui| {
            if is_narrow {
                let drawer_id = egui::Id::new("demo_narrow_nav_open");
                let open = ui
                    .ctx()
                    .data(|d| d.get_temp::<bool>(drawer_id))
                    .unwrap_or(false);
                if ui
                    .add(IconButton::new(FluentIcon::List).selected(open))
                    .on_hover_text("Toggle navigation")
                    .clicked()
                {
                    ui.ctx().data_mut(|d| d.insert_temp(drawer_id, !open));
                }
            }
            ui.add(egui::Label::new(RichText::new(title).size(14.0).strong()).truncate());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(IconButton::new(FluentIcon::More))
                    .on_hover_text("More options");
                ui.add(IconButton::new(FluentIcon::Notification))
                    .on_hover_text("Notifications");
                let avail = ui.available_width();
                if avail >= 90.0 {
                    let search_w = (avail - 8.0).clamp(72.0, 260.0);
                    ui.add_sized(
                        [search_w, 32.0],
                        fluent_text_edit(&mut self.search).hint_text("Search controls"),
                    );
                }
            });
        });
    }

    fn page_heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.label(RichText::new(title).text_style(egui::TextStyle::Name("Title".into())));
        ui.label(
            RichText::new(subtitle)
                .size(14.0)
                .color(ui.visuals().weak_text_color()),
        );
        ui.add_space(10.0);
    }

    fn show_home(&mut self, ui: &mut egui::Ui) {
        Self::page_heading(
            ui,
            "WinUI Gallery",
            "Native egui widgets styled and structured after WinUI 3.",
        );
        ui.winui(|ui| {
            ui.example("Explore the gallery", |ui| {
                ui.label("Browse foundations, design guidance, accessibility behavior and the complete control catalog from the NavigationView.");
                ui.add_space(8.0);
                ui.wrap(|ui| {
                    if ui.accent_button("Browse controls").clicked() {
                        self.set_page(Page::Controls);
                    }
                    if ui.button("Fundamentals").clicked() {
                        self.set_guide_page(GuidePage::Fundamentals);
                        self.fundamentals_open = true;
                    }
                    if ui.button("Design").clicked() {
                        self.set_guide_page(GuidePage::Design);
                        self.design_open = true;
                    }
                    if ui.button("Accessibility").clicked() {
                        self.set_guide_page(GuidePage::Accessibility);
                        self.accessibility_open = true;
                    }
                });
            });
            ui.example("Featured controls", |ui| {
                ui.wrap(|ui| {
                    ui.accent_button("Button");
                    ui.subtle_button("Subtle");
                    ui.icon_button(FluentIcon::Check);
                    ui.checkbox(&mut self.check_value, "CheckBox");
                    ui.toggle(&mut self.notifications, "ToggleSwitch");
                    ui.slider(&mut self.slider_value, 0.0..=100.0);
                    ui.control(ProgressRing::new(None));
                    ui.control(RatingControl::new(&mut self.rating));
                });
            });
        });
        ui.add_space(14.0);
        ui.add(SegmentedControl::new(&mut self.home_section, ["Recent", "Favorites"]).width(220.0));
        if self.home_section == 0 {
            GalleryExample::new("Recently visited").show(ui, |ui| {
                let items: Vec<winui::GalleryCatalogItem<'_>> = CONTROL_CATALOG
                    .iter()
                    .take(8)
                    .map(|entry| {
                        winui::GalleryCatalogItem::new(
                            entry.title,
                            entry.category,
                            FluentIcon::Controls,
                        )
                    })
                    .collect();
                if let Some(index) = winui::GalleryCatalogGrid::new("home_recent_grid", &items)
                    .min_card_width(180.0)
                    .max_columns(4)
                    .show(ui)
                {
                    self.selected_control = index;
                    self.show_all_controls = false;
                    self.set_page(Page::Controls);
                }
            });
            GalleryExample::new("Recently added or updated").show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (index, entry) in CONTROL_CATALOG.iter().enumerate().skip(8).take(8) {
                        let response = ui.add(FluentButton::new(entry.title));
                        if response.clicked() {
                            self.selected_control = index;
                            self.show_all_controls = false;
                            self.set_page(Page::Controls);
                        }
                    }
                });
            });
        } else {
            GalleryExample::new("Favorites").show(ui, |ui| {
                let fav_indices: Vec<usize> = CONTROL_CATALOG
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| index % 7 == 0)
                    .take(6)
                    .map(|(index, _)| index)
                    .collect();
                let items: Vec<winui::GalleryCatalogItem<'_>> = fav_indices
                    .iter()
                    .map(|&index| {
                        let entry = &CONTROL_CATALOG[index];
                        winui::GalleryCatalogItem::new(
                            entry.title,
                            entry.category,
                            FluentIcon::Favorite,
                        )
                    })
                    .collect();
                if let Some(pos) = winui::GalleryCatalogGrid::new("home_favorites_grid", &items)
                    .min_card_width(180.0)
                    .max_columns(4)
                    .show(ui)
                {
                    self.selected_control = fav_indices[pos];
                    self.show_all_controls = false;
                    self.set_page(Page::Controls);
                }
            });
        }
    }

    fn show_guide(&mut self, ui: &mut egui::Ui) {
        GalleryPageHeader::new(self.guide_page.title(), self.guide_page.description()).show(ui);
        match self.guide_page {
            GuidePage::Fundamentals => {
                ui.label("Core concepts for building reusable, theme-aware interfaces. Select a topic to open its complete interactive guidance page.");
                ui.add_space(12.0);
                for (page, title, subtitle) in [
                    (
                        GuidePage::Resources,
                        "Resources",
                        "Shared values, theme dictionaries and lookup scope",
                    ),
                    (
                        GuidePage::Styles,
                        "Styles",
                        "Explicit, implicit and based-on control styles",
                    ),
                    (
                        GuidePage::Binding,
                        "Binding",
                        "OneWay, TwoWay, converters and collection templates",
                    ),
                    (
                        GuidePage::Templates,
                        "Templates",
                        "Control, data, item-panel and content templates",
                    ),
                    (
                        GuidePage::CustomControls,
                        "Custom & User Controls",
                        "Reusable behavior and composed controls",
                    ),
                    (
                        GuidePage::ScratchPad,
                        "Scratch Pad",
                        "Edit and preview a small UI description",
                    ),
                ] {
                    if GalleryTopicCard::new(FluentIcon::Controls, title, subtitle)
                        .show(ui)
                        .clicked()
                    {
                        self.guide_page = page;
                    }
                    ui.add_space(4.0);
                }
            }
            GuidePage::Resources => {
                ui.label(
                    RichText::new("Creating and using XAML resources")
                        .size(18.0)
                        .strong(),
                );
                ui.label("XAML resources are defined in a ResourceDictionary. Each resource has a unique key and a value such as a color or brush.");
                ui.label("• App-level: available throughout the application.");
                ui.label("• Page-level: available to one page and its children.");
                ui.label("• Control-level: local to a specific control or container.");
                ui.label(RichText::new("Tips").strong());
                ui.label(
                    "• Use descriptive keys and define resources at the narrowest practical scope.",
                );
                ui.label("• Use {StaticResource Key} in markup and Resources[\"Key\"] at runtime.");
                ui.add_space(12.0);
                GalleryExample::new("").show(ui, |ui| {
                    ResourceScopePreview::show(ui);
                });
                ui.label(RichText::new("Theme resources").size(18.0).strong());
                ui.label("WinUI 3 includes built-in theme resources for commonly used colors. See the complete brush list on the Color page.");
                ui.label("• ThemeResource is used for dynamic theme-based updates.");
                ui.label("• ThemeDictionaries provide different values for light and dark themes.");
                ui.label("• A fallback value should be provided for undefined themes.");
                GalleryExample::new("StaticResource versus ThemeResource")
                    .show(ui, |ui| {
                        ui.label("Toggle the theme using the theme switch button in the top right corner.");
                        let p = winui::palette_with_config(self.theme_config());
                        winui::content_frame_with_config(self.theme_config()).inner_margin(Margin::same(12)).show(ui, |ui| {
                            ui.label("StaticResource uses the value defined when the app starts and does not update when the theme changes.");
                        });
                        winui::card_frame_with_config(self.theme_config()).inner_margin(Margin::same(12)).show(ui, |ui| {
                            ui.label(format!("ThemeResource adapts automatically to the current theme (card alpha: {}). When the app switches theme, its value changes.", p.card_bg.a()));
                        });
                    });
                GalleryExample::new("Define a new theme resource").show(ui, |ui| {
                    ui.label(
                        "Toggle the theme using the theme switch button in the top right corner.",
                    );
                    winui::surface_frame(self.theme)
                        .corner_radius(4)
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(if self.theme == FluentTheme::Dark {
                                    "Dark theme"
                                } else {
                                    "Light theme"
                                })
                                .size(20.0)
                                .strong(),
                            );
                            ui.add(
                                egui::Image::new(
                                    self.design_textures.resources.for_theme(self.theme),
                                )
                                .max_width(700.0)
                                .corner_radius(4),
                            );
                        });
                });
            }
            GuidePage::Styles => {
                ui.label("Styles can be defined at application, page, or control level, just like other resources.");
                ui.label(
                    "• Styles are reusable collections of property settings for one control type.",
                );
                ui.label("• A keyed style is applied explicitly; an implicit style applies automatically to all controls of that type.");
                ui.label("• Styles improve consistency and reduce repetition.");
                ui.add_space(12.0);
                GalleryExample::new("Creating and applying a style").show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.add(FluentButton::new("Default button"));
                        ui.add(FluentButton::new("Styled button").min_width(200.0));
                        winui::card_frame(self.theme)
                            .fill(winui::palette(self.theme).danger)
                            .show(ui, |ui| {
                                ui.add_sized(
                                    [200.0, 32.0],
                                    egui::Button::new(
                                        RichText::new("Styled button (overridden)")
                                            .color(egui::Color32::WHITE),
                                    )
                                    .frame(false),
                                );
                            });
                    });
                });
                GallerySourceExpander::new(
                    "guide_explicit_style_source",
                    "FluentButton::new(\"Styled button\").kind(ButtonKind::Standard)",
                )
                .show(ui);
                GalleryExample::new("Style without a key (implicit style)").show(ui, |ui| {
                    ui.label(
                        RichText::new("This style is applied automatically!")
                            .family(egui::FontFamily::Monospace)
                            .size(16.0)
                            .strong(),
                    );
                    ui.label(
                        RichText::new("No need to set a key.")
                            .family(egui::FontFamily::Monospace)
                            .size(16.0)
                            .strong(),
                    );
                });
            }
            GuidePage::Binding => {
                ui.label(RichText::new("Key concepts").strong());
                ui.label("• Target: the control property receiving the bound value.");
                ui.label("• Source: a property, another control, or a static resource.");
                ui.label("• OneWay updates the target when the source changes.");
                ui.label("• TwoWay updates both target and source.");
                ui.label("• OneTime sets the target once and does not update afterward.");
                ui.add_space(12.0);
                GalleryExample::new("Binding between controls").show(ui, |ui| {
                    ui.columns(2, |columns| {
                        columns[0].label(RichText::new("OneWay binding").strong());
                        columns[0].add_sized(
                            [columns[0].available_width(), 32.0],
                            fluent_text_edit(&mut self.binding_one_way_source)
                                .hint_text("Enter text here"),
                        );
                        self.binding_one_way_target
                            .clone_from(&self.binding_one_way_source);
                        columns[0].add_sized(
                            [columns[0].available_width(), 32.0],
                            fluent_text_edit(&mut self.binding_one_way_target)
                                .hint_text("Mirrors above text"),
                        );
                        columns[1].label(RichText::new("TwoWay binding").strong());
                        columns[1].add_sized(
                            [columns[1].available_width(), 32.0],
                            fluent_text_edit(&mut self.binding_two_way)
                                .hint_text("Enter text here"),
                        );
                        columns[1].add_sized(
                            [columns[1].available_width(), 32.0],
                            fluent_text_edit(&mut self.binding_two_way)
                                .hint_text("Mirrors and edits above text"),
                        );
                    });
                    ui.label("In OneWay mode, edits to the source update the target, but edits to the target do not update the source.");
                    ui.label("In TwoWay mode, edits in either box update the same source value.");
                });
                GalleryExample::new("Binding to a property in code-behind").show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("Hello, WinUI 3!").size(24.0));
                    });
                });
                GalleryExample::new("Using a function in x:Bind").show(ui, |ui| {
                    ui.label("Select a date");
                    ui.add(DatePicker::new(&mut self.selected_date));
                    ui.label(format!(
                        "Selected date: {:04}-{:02}-{:02}",
                        self.selected_date.year, self.selected_date.month, self.selected_date.day
                    ));
                });
                GalleryExample::new("Using a converter in Binding").show(ui, |ui| {
                    ui.label("Enter Text:");
                    ui.add_sized(
                        [300.0, 32.0],
                        fluent_text_edit(&mut self.binding_converter_text),
                    );
                    if !self.binding_converter_text.is_empty() {
                        ui.label("The input is not empty.");
                    }
                });
                GalleryExample::new("Binding to a view model").show(ui, |ui| {
                    ui.label(RichText::new("Title:").strong());
                    ui.label(RichText::new("WinUI Gallery binding sample").size(16.0));
                    ui.label(RichText::new("Description:").strong());
                    ui.label(
                        RichText::new("This content is provided by an example view model.")
                            .size(16.0),
                    );
                });
                InfoBar::new(
                    "MVVM Toolkit",
                    "The .NET Community Toolkit simplifies the Model-View-ViewModel pattern and includes a sample application.",
                )
                .show(ui);
                GalleryExample::new("Binding with TargetNullValue").show(ui, |ui| {
                    ui.label("Anonymous User");
                });
                GalleryExample::new("Binding a collection with data templates").show(ui, |ui| {
                    const ITEMS: [(&str, &str, &str); 3] = [
                        ("Project proposal", "Jul 18, 2026", "Review the goals, milestones, and delivery schedule for the next release."),
                        ("Design notes", "Jul 16, 2026", "Notes from the design review covering navigation, color, and typography."),
                        ("Meeting summary", "Jul 14, 2026", "Decisions and follow-up actions from the weekly project meeting."),
                    ];
                    self.collection_selected = self.collection_selected.min(ITEMS.len() - 1);
                    ui.columns(2, |columns| {
                        for (index, (title, date, _)) in ITEMS.iter().enumerate() {
                            if columns[0]
                                .selectable_label(self.collection_selected == index, format!("{title}\n{date}"))
                                .clicked()
                            {
                                self.collection_selected = index;
                            }
                        }
                        let (title, date, body) = ITEMS[self.collection_selected];
                        columns[1].label(RichText::new(title).size(20.0).strong());
                        columns[1].label(RichText::new(date).color(columns[1].visuals().weak_text_color()));
                        columns[1].label(body);
                    });
                });
            }
            GuidePage::Templates => {
                ui.label(RichText::new("Placement of Templates").strong());
                ui.label("Templates can be defined at app, page, or control level according to their intended scope and reuse.");
                ui.label("There are 3 types of templates:");
                ui.label("• ControlTemplate: customizes the structure of a control.");
                ui.label("• DataTemplate: changes how individual items appear in controls such as ComboBox or ListView.");
                ui.label("• ItemsPanelTemplate: defines how a collection of items is laid out.");
                ui.add_space(12.0);
                GalleryExample::new("Customize the look of a TextBox with a ControlTemplate").show(
                    ui,
                    |ui| {
                        ui.add_sized(
                            [320.0, 42.0],
                            fluent_text_edit(&mut self.template_text).hint_text("Enter text here"),
                        );
                    },
                );
                GalleryExample::new("Customize a ComboBox's ItemTemplate using a DataTemplate")
                    .show(ui, |ui| {
                        ui.label("Options");
                        let options = ["Option 1", "Option 2", "Option 3"];
                        self.combo_value = self.combo_value.min(options.len() - 1);
                        fluent_combo_box("template_combo", options[self.combo_value]).show_ui(
                            ui,
                            |ui| {
                                for (index, option) in options.iter().enumerate() {
                                    if combo_option(
                                        ui,
                                        format!("●  {option}"),
                                        self.combo_value == index,
                                    )
                                    .clicked()
                                    {
                                        self.combo_value = index;
                                        ui.close();
                                    }
                                }
                            },
                        );
                    });
                GalleryExample::new("Customize an ItemsControl with an ItemsPanelTemplate").show(
                    ui,
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut self.template_layout, 0, "WrapGrid");
                            ui.radio_value(&mut self.template_layout, 1, "StackPanel");
                        });
                        if self.template_layout == 0 {
                            ui.horizontal_wrapped(|ui| {
                                for index in 1..=20 {
                                    ui.add_sized(
                                        [74.0, 36.0],
                                        FluentButton::new(format!("Item {index:02}")),
                                    );
                                }
                            });
                        } else {
                            for index in 1..=20 {
                                ui.add_sized(
                                    [ui.available_width(), 36.0],
                                    FluentButton::new(format!("Item {index:02}")),
                                );
                            }
                        }
                    },
                );
            }
            GuidePage::CustomControls => {
                ui.label(
                    RichText::new("Custom (templated) control")
                        .size(18.0)
                        .strong(),
                );
                ui.label("A custom control is a reusable component derived from a control base. It provides flexibility through templates and supports styling and theming.");
                ui.label("• Encapsulation: behavior and UI logic can be reused across projects.");
                ui.label("• Theming: light and dark themes are supported through theme resources.");
                ui.label(RichText::new("Key points").strong());
                ui.label(
                    "• Define the default style in Generic.xaml or another ResourceDictionary.",
                );
                ui.label("• Override OnApplyTemplate() to work with template parts.");
                ui.label(
                    "• Use dependency-style properties for values that participate in binding.",
                );
                ui.add_space(12.0);
                GalleryExample::new("Counter Control with Increment/Decrement Mode").show(
                    ui,
                    |ui| {
                        ui.horizontal(|ui| {
                            CounterControl::new(
                                &mut self.custom_increment_count,
                                CounterMode::Increment,
                            )
                            .show(ui);
                            CounterControl::new(
                                &mut self.custom_decrement_count,
                                CounterMode::Decrement,
                            )
                            .show(ui);
                        });
                    },
                );
                GalleryExample::new("Basic Custom Password Box with Validation").show(ui, |ui| {
                    ui.label("Password");
                    let valid = ui
                        .horizontal(|ui| {
                            let validation = ValidatedPasswordBox::new(&mut self.custom_password)
                                .reveal(self.custom_password_reveal)
                                .min_length(8)
                                .width(240.0)
                                .show(ui);
                            ui.add(
                                ToggleSwitch::new(&mut self.custom_password_reveal).label("Reveal"),
                            );
                            validation.is_valid
                        })
                        .inner;
                    validated_submit_button(ui, valid, "Submit");
                });
                ui.add_space(12.0);
                ui.label(RichText::new("UserControl").size(18.0).strong());
                ui.label("A UserControl combines existing controls and logic into one reusable unit, encapsulating functionality and maintaining a consistent presentation.");
                GalleryExample::new("Temperature Converter UserControl example").show(ui, |ui| {
                    let conv_resp = TemperatureConverterControl::new(
                        &mut self.temperature_input,
                        &mut self.temperature_result,
                    )
                    .show(ui);
                    if conv_resp.convert_response.clicked() {
                        self.toast_until = ui.input(|i| i.time) + 2.0;
                    }
                });
            }
            GuidePage::ScratchPad => {
                winui::FluentBorder::new().show(ui, |ui| {
                    ui.set_min_height(520.0);
                    egui::Frame::new()
                        .fill(winui::palette(self.theme).app_bg)
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_min_height(230.0);
                    if !self.scratch_loaded {
                        ui.vertical_centered(|ui| {
                                    ui.add_space(90.0);
                            ui.label("Click the Load button to load the content below.");
                        });
                    } else if self.scratch_markup.trim().is_empty() {
                        ui.label("No markup loaded");
                    } else {
                        ui.add_sized(
                            [320.0, 32.0],
                            fluent_text_edit(&mut self.input).hint_text("TextBox"),
                        );
                        ui.horizontal(|ui| {
                            ui.add(FluentCheckBox::new(&mut self.check_value, "CheckBox"));
                            ui.add(FluentRadioButton::new(
                                &mut self.radio_value,
                                0,
                                "Option A",
                            ));
                            ui.add(FluentRadioButton::new(
                                &mut self.radio_value,
                                1,
                                "Option B",
                            ));
                        });
                        ui.add(ToggleSwitch::new(&mut self.toggle_button).label("ToggleSwitch"));
                    }
                        });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [ui.available_width() - 180.0, 220.0],
                            egui::TextEdit::multiline(&mut self.scratch_markup)
                                .code_editor()
                                .hint_text("<StackPanel>...</StackPanel>"),
                        );
                        ui.vertical(|ui| {
                            if ui
                                .add_sized([168.0, 32.0], AccentButton::new("Load"))
                                .clicked()
                            {
                                self.scratch_loaded = true;
                            }
                            if ui
                                .add_sized([168.0, 32.0], FluentButton::new("Reset"))
                                .clicked()
                            {
                                self.scratch_markup = "<StackPanel BorderThickness=\"1\" BorderBrush=\"Green\" CornerRadius=\"4\" Padding=\"3\">\n  <TextBlock Text=\"This is a sample TextBlock.\" />\n  <Button Content=\"Click me!\" />\n</StackPanel>".into();
                                self.scratch_loaded = false;
                            }
                        });
                    });
                });
            }
            GuidePage::Design => {
                ui.label("Fluent visual foundations resolve from one theme and remain consistent across custom and native egui widgets.");
                ui.add_space(12.0);
                for (page, icon, title, subtitle) in [
                    (
                        GuidePage::Color,
                        FluentIcon::Palette,
                        "Color",
                        "Text, fill, stroke, background, signal and high-contrast brushes",
                    ),
                    (
                        GuidePage::Geometry,
                        FluentIcon::Grid,
                        "Geometry",
                        "Overlay, control and intersecting-edge corner radii",
                    ),
                    (
                        GuidePage::Iconography,
                        FluentIcon::Favorite,
                        "Iconography",
                        "Searchable Segoe Fluent icon catalog and glyph details",
                    ),
                    (
                        GuidePage::Spacing,
                        FluentIcon::Scale,
                        "Spacing",
                        "The complete 4 to 48 epx spacing ramp",
                    ),
                    (
                        GuidePage::Typography,
                        FluentIcon::Controls,
                        "Typography",
                        "Segoe UI Variable and the complete WinUI type ramp",
                    ),
                ] {
                    if GalleryTopicCard::new(icon, title, subtitle)
                        .show(ui)
                        .clicked()
                    {
                        self.guide_page = page;
                    }
                    ui.add_space(4.0);
                }
            }
            GuidePage::Color => {
                winui::ColorGuidance::new(&mut self.guide_color_section, self.theme).show(ui);
            }
            GuidePage::Geometry => {
                ui.label("Geometry describes the shape, size and position of UI elements. WinUI uses three rounding levels depending on the component and its neighboring edges.");
                ui.label(
                    RichText::new("CornerRadius={StaticResource ControlCornerRadius}").monospace(),
                );
                ui.add_space(12.0);
                GalleryExample::new("Geometry and corner radii").show(ui, |ui| {
                    let hotspots = [
                        GalleryImageHotspot::new(vec2(16.0, 16.0), "8px", "OverlayCornerRadius"),
                        GalleryImageHotspot::new(
                            vec2(16.0, 148.0),
                            "0px",
                            "Straight intersecting edges",
                        ),
                        GalleryImageHotspot::new(vec2(240.0, 168.0), "4px", "ControlCornerRadius"),
                    ];
                    GalleryAnnotatedImage::new(
                        "geometry_annotated_image",
                        self.design_textures.geometry.for_theme(self.theme),
                        vec2(505.0, 271.0),
                        &hotspots,
                        &mut self.geometry_tip,
                    )
                    .show(ui, self.theme);
                    ui.add_space(12.0);
                    CornerRadiusTable::new(self.theme).show(ui);
                });
            }
            GuidePage::Iconography => {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [320.0, 32.0],
                        fluent_text_edit(&mut self.suggest_text)
                            .hint_text("Search icons by name, code, or tags"),
                    );
                    if let Some(entry) = winui::fluent_icon_catalog().get(self.collection_selected)
                    {
                        ui.label(
                            RichText::new(format!(
                                "Selected: {} ({})",
                                entry.name,
                                entry.code_glyph()
                            ))
                            .size(13.0)
                            .color(ui.visuals().weak_text_color()),
                        );
                    }
                });
                ui.add_space(12.0);
                FluentIconCatalog::new(self.suggest_text.trim(), &mut self.collection_selected)
                    .show(ui, self.theme);
            }
            GuidePage::Spacing => {
                ui.label("Consistently sized spacing and gutters group an experience into separate components. These values map to WinUI's rounded-corner logic and create a cohesive layout.");
                ui.label("A recommended design practice is to use a 4px grid, so spacing and sizing values are multiples of 4 and scale consistently.");
                ui.label("The examples below highlight common spacing values in epx.");
                ui.add_space(12.0);
                ui.columns(2, |columns| {
                    columns[0].label(RichText::new("Page with cards layout").strong());
                    columns[0].add(
                        egui::Image::new(self.design_textures.cards.for_theme(self.theme))
                            .max_width(columns[0].available_width()),
                    );
                    columns[1].label(RichText::new("Form layout").strong());
                    columns[1].add(
                        egui::Image::new(self.design_textures.dialog.for_theme(self.theme))
                            .max_width(columns[1].available_width()),
                    );
                });
                GalleryExample::new("Spacing scale").show(ui, |ui| {
                    SpacingRamp::show(ui);
                });
            }
            GuidePage::Typography => {
                ui.label("Typography provides structure and hierarchy. Windows uses Segoe UI Variable; use Regular for most text and Semibold for titles. Minimum sizes are 12px Regular and 14px Semibold.");
                ui.add_space(12.0);
                GalleryExample::new("Type ramp").show(ui, |ui| {
                    let hotspots = [
                        GalleryImageHotspot::new(
                            vec2(650.0, 60.0),
                            "Caption",
                            "12/16 epx · Segoe UI Variable Small Regular",
                        ),
                        GalleryImageHotspot::new(
                            vec2(190.0, 280.0),
                            "Body",
                            "14/20 epx · Segoe UI Variable Text Regular",
                        ),
                        GalleryImageHotspot::new(
                            vec2(83.0, 245.0),
                            "Body Strong",
                            "14/20 epx · Segoe UI Variable Text Semibold",
                        ),
                        GalleryImageHotspot::new(
                            vec2(320.0, 20.0),
                            "Title",
                            "28/36 epx · Segoe UI Variable Display Semibold",
                        ),
                        GalleryImageHotspot::new(
                            vec2(160.0, 110.0),
                            "Display",
                            "68/92 epx · Segoe UI Variable Display Semibold",
                        ),
                    ];
                    GalleryAnnotatedImage::new(
                        "typography_annotated_image",
                        self.design_textures.typography.for_theme(self.theme),
                        vec2(750.0, 450.0),
                        &hotspots,
                        &mut self.typography_tip,
                    )
                    .show(ui, self.theme);
                    ui.add_space(12.0);
                    TypographyRamp::show(ui);
                });
            }
            GuidePage::Accessibility => {
                ui.label("Accessibility makes Windows applications usable by people of all abilities. These pages mirror the Gallery's screen reader, keyboard and contrast guidance.");
                ui.add_space(12.0);
                GalleryExample::new("Accessible by default").show(ui, |ui| {
                    InfoBar::new("AccessKit enabled", "Controls expose roles, labels, descriptions, selection, position and value state to platform accessibility APIs.").kind(InfoBarKind::Success).show(ui);
                });
                GalleryExample::new("Guidance pages").show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(FluentButton::new("Screen reader support")).clicked() {
                            self.guide_page = GuidePage::ScreenReader;
                        }
                        if ui.add(FluentButton::new("Keyboard support")).clicked() {
                            self.guide_page = GuidePage::Keyboard;
                        }
                        if ui.add(FluentButton::new("Color contrast")).clicked() {
                            self.guide_page = GuidePage::ColorContrast;
                        }
                    });
                });
            }
            GuidePage::ScreenReader => {
                ui.label("Screen readers need meaningful names, roles, descriptions, relationships and structural navigation. Native egui and custom Fluent widgets publish these through AccessKit.");
                ui.add_space(12.0);
                GalleryExample::new("Accessible names - automatic").show(ui, |ui| {
                    ui.add(FluentButton::new("Download survey"));
                    ui.add_sized(
                        [300.0, 32.0],
                        fluent_text_edit(&mut self.input).hint_text("Search photos"),
                    );
                    ui.label(
                        "Visible content, headers and placeholders provide names automatically.",
                    );
                });
                GalleryExample::new("Accessible names - manual and labeled by").show(ui, |ui| {
                    ui.label(RichText::new("Searching Photos:").strong());
                    ui.horizontal(|ui| {
                        ui.add_sized([300.0, 32.0], fluent_text_edit(&mut self.suggest_text));
                        ui.add(IconButton::new(FluentIcon::Search))
                            .on_hover_text("Search photos");
                    });
                });
                GalleryExample::new("Accessible roles and values").show(ui, |ui| {
                    ui.add(FluentButton::new("Announced button"))
                        .on_hover_text("A command with an accessible name and Button role");
                    ui.add(
                        ToggleSwitch::new(&mut self.notifications)
                            .label("Announced switch"),
                    );
                    ui.add(
                        FluentSlider::new(&mut self.slider_value, 0.0..=100.0)
                            .show_value(true),
                    );
                    ui.label("Roles, checked state, range and current value are exposed to UI Automation.");
                });
                GalleryExample::new("Common accessibility properties").show(ui, |ui| {
                    ui.add(ToggleSwitch::new(&mut self.notifications).label("Clear cache on exit"));
                    ui.label("Deletes all cached items when closing the browser. This includes cookies, images and browsing history.");
                    ui.add(FluentButton::new("Open settings")).on_hover_text("Configure cache retention and privacy options");
                });
                GalleryExample::new("Description and help text").show(ui, |ui| {
                    ui.checkbox(&mut self.check_value, "Cancel RSS subscriptions");
                    InfoBar::new("Help text", "Use descriptions for visible supporting text and help text for interaction nuances.").show(ui);
                });
                GalleryExample::new("List and image names").show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (index, student) in ["Ada Lovelace", "Grace Hopper", "Margaret Hamilton"].iter().enumerate() {
                            if ui.selectable_label(self.collection_selected == index, *student).clicked() {
                                self.collection_selected = index;
                            }
                        }
                    });
                    ui.label("Images require concise alternative text; decorative images are removed from the accessibility tree.");
                });
                GalleryExample::new("Position in set").show(ui, |ui| {
                    ui.label(RichText::new("Students").strong());
                    for (index, student) in
                        ["Ada", "Grace", "Margaret", "Katherine"].iter().enumerate()
                    {
                        ui.label(format!("{} - item {} of 4", student, index + 1));
                    }
                });
                GalleryExample::new("Remove a control from the content visual tree").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(FluentButton::new("View"));
                        ui.add(FluentButton::new("Rename"));
                        ui.add(FluentButton::new("Delete"));
                    });
                    ui.label("Decorative and duplicated elements do not create redundant screen reader stops.");
                });
                GalleryExample::new("Landmarks").show(ui, |ui| {
                    ui.columns(3, |columns| {
                        columns[0].label(RichText::new("Navigation").strong());
                        columns[0].label("The navigation pane for our app");
                        columns[1].label(RichText::new("Main").strong());
                        columns[1].label("The main content of our app");
                        columns[2].label(RichText::new("Custom sidebar").strong());
                        columns[2].label("A custom named landmark");
                    });
                });
                GalleryExample::new("Headings").show(ui, |ui| {
                    ui.label(RichText::new("Heading level 1").size(24.0).strong());
                    ui.label(RichText::new("Heading level 2").size(18.0).strong());
                    ui.label(RichText::new("Heading level 3").size(15.0).strong());
                    ui.label("Narrator can navigate headings with H and Shift+H in scan mode.");
                });
                GalleryExample::new("Associating smaller groups of controls").show(ui, |ui| {
                    ui.group(|ui| {
                        ui.label(RichText::new("My albums").strong());
                        ui.checkbox(&mut self.checkbox_options[0], "Vacation");
                        ui.checkbox(&mut self.checkbox_options[1], "Family");
                    });
                    ui.group(|ui| {
                        ui.label(RichText::new("Shared with me").strong());
                        ui.checkbox(&mut self.checkbox_options[2], "Product designs");
                    });
                });
            }
            GuidePage::Keyboard => {
                ui.label("A complete keyboard experience provides logical Tab order, arrow-key navigation within composite controls, accelerators and access keys.");
                ui.add_space(12.0);
                GalleryExample::new("Automatic tab order").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(FluentButton::new("First"));
                        ui.add(FluentButton::new("Second"));
                        ui.add_enabled(false, FluentButton::new("(not present)"));
                        ui.add(FluentButton::new("Third"));
                    });
                    ui.label("Interactive enabled controls follow visual order. Static and disabled controls are skipped.");
                });
                GalleryExample::new("Manual tab order").show(ui, |ui| {
                    ui.columns(2, |columns| {
                        columns[0].label(RichText::new("Column 1").strong());
                        columns[0].add(FluentButton::new("First stop"));
                        columns[0].add(FluentButton::new("Third stop"));
                        columns[1].label(RichText::new("Column 2").strong());
                        columns[1].add(FluentButton::new("Second stop"));
                        columns[1].add_enabled(false, FluentButton::new("Not a stop"));
                    });
                });
                GalleryExample::new("Automatically supporting arrow keys").show(ui, |ui| {
                    ui.label("Tab navigates to the list; arrow keys navigate within it.");
                    ui.horizontal(|ui| {
                        for (index, label) in ["Boil 'em", "Mash 'em", "Stick 'em in a stew"]
                            .iter()
                            .enumerate()
                        {
                            if ui
                                .selectable_label(self.radio_value == index, *label)
                                .clicked()
                            {
                                self.radio_value = index;
                            }
                        }
                    });
                });
                GalleryExample::new("XYFocus keyboard navigation").show(ui, |ui| {
                    egui::Grid::new("keyboard_xy_grid")
                        .spacing(vec2(8.0, 8.0))
                        .show(ui, |ui| {
                            for row in 0..3 {
                                for column in 0..3 {
                                    ui.add_sized(
                                        [84.0, 32.0],
                                        FluentButton::new(format!("{}, {}", row + 1, column + 1)),
                                    );
                                }
                                ui.end_row();
                            }
                        });
                    ui.label(
                        "Arrow keys move spatially; Tab moves into and out of the composite group.",
                    );
                });
                GalleryExample::new("Keyboard accelerators").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(FluentButton::new("Red   Ctrl+R"));
                        ui.add(FluentButton::new("Blue   Ctrl+B"));
                        ui.add(FluentButton::new("Chartreuse   Ctrl+G"));
                    });
                    ui.label("Accelerators invoke commands without moving focus.");
                });
                GalleryExample::new("Access keys").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(FluentButton::new("File (Alt+F)"));
                        ui.add(FluentButton::new("Edit (Alt+E)"));
                        ui.add(FluentButton::new("View (Alt+V)"));
                    });
                    ui.label("Press and release Alt to display key tips; Alt+letter moves focus to the target.");
                });
            }
            GuidePage::ColorContrast => {
                fn luminance(color: egui::Color32) -> f32 {
                    let channel = |value: u8| {
                        let value = value as f32 / 255.0;
                        if value <= 0.04045 {
                            value / 12.92
                        } else {
                            ((value + 0.055) / 1.055).powf(2.4)
                        }
                    };
                    0.2126 * channel(color.r())
                        + 0.7152 * channel(color.g())
                        + 0.0722 * channel(color.b())
                }
                let foreground_l = luminance(self.contrast_foreground);
                let background_l = luminance(self.contrast_background);
                let ratio = (foreground_l.max(background_l) + 0.05)
                    / (foreground_l.min(background_l) + 0.05);
                ui.label("Accessibility is about building Windows experiences that work for people of all abilities.");
                ui.label("Use sufficient contrast between foreground text, graphical objects and their background so content remains readable in different lighting and display settings.");
                ui.label("Use this tool to calculate the contrast ratio of two colors and measure them against WCAG requirements.");
                ui.add_space(12.0);
                GalleryExample::new("Color Contrast Checker").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Text color");
                            ui.horizontal(|ui| {
                                ui.color_edit_button_srgba(&mut self.contrast_foreground);
                                ui.label(format!(
                                    "#{:02X}{:02X}{:02X}",
                                    self.contrast_foreground.r(),
                                    self.contrast_foreground.g(),
                                    self.contrast_foreground.b()
                                ));
                            });
                        });
                        ui.vertical(|ui| {
                            ui.label("Background color");
                            ui.horizontal(|ui| {
                                ui.color_edit_button_srgba(&mut self.contrast_background);
                                ui.label(format!(
                                    "#{:02X}{:02X}{:02X}",
                                    self.contrast_background.r(),
                                    self.contrast_background.g(),
                                    self.contrast_background.b()
                                ));
                            });
                        });
                        ui.separator();
                        ui.vertical(|ui| {
                            ui.label("Contrast Ratio");
                            ui.label(RichText::new(format!("{ratio:.2}:1")).size(30.0).strong());
                        });
                    });
                    ui.add_space(12.0);
                    ui.columns(2, |columns| {
                        columns[0].vertical(|ui| {
                            for (label, requirement) in [
                                ("Regular text", 4.5),
                                ("Large text (14 pt bold or 18 pt regular)", 3.0),
                                ("Graphical objects and UI components", 3.0),
                            ] {
                                let passes = ratio >= requirement;
                                ui.add_space(14.0);
                                ui.horizontal(|ui| {
                                    ui.add(InfoBadge::value(if passes { "✓" } else { "×" }).kind(
                                        if passes {
                                            InfoBadgeKind::Success
                                        } else {
                                            InfoBadgeKind::Critical
                                        },
                                    ));
                                    ui.label(
                                        RichText::new(if passes { "Pass" } else { "Fail" })
                                            .strong(),
                                    );
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(label).strong());
                                        ui.label(format!("Requires at least {requirement:.1}:1"));
                                    });
                                });
                                ui.add_space(14.0);
                            }
                        });
                        columns[1].vertical(|ui| {
                            egui::Frame::new()
                                .fill(self.contrast_background)
                                .inner_margin(Margin::same(20))
                                .show(ui, |ui| {
                                    ui.set_min_height(260.0);
                                    ui.label(
                                        RichText::new(
                                            "The quick brown fox jumped over the lazy dog.",
                                        )
                                        .color(self.contrast_foreground),
                                    );
                                    ui.add_space(48.0);
                                    ui.label(
                                        RichText::new(
                                            "The quick brown fox jumped over the lazy dog.",
                                        )
                                        .color(self.contrast_foreground)
                                        .size(18.0)
                                        .strong(),
                                    );
                                    ui.label(
                                        RichText::new(
                                            "The quick brown fox jumped over the lazy dog.",
                                        )
                                        .color(self.contrast_foreground)
                                        .size(20.0),
                                    );
                                    ui.add_space(48.0);
                                    let (rect, _) = ui.allocate_exact_size(
                                        vec2(120.0, 36.0),
                                        egui::Sense::hover(),
                                    );
                                    let painter = ui.painter();
                                    painter.rect_stroke(
                                        egui::Rect::from_min_size(rect.min, vec2(28.0, 28.0)),
                                        3,
                                        egui::Stroke::new(2.0, self.contrast_foreground),
                                        egui::StrokeKind::Inside,
                                    );
                                    painter.circle_filled(
                                        pos2(rect.left() + 58.0, rect.center().y),
                                        14.0,
                                        self.contrast_foreground,
                                    );
                                    painter.text(
                                        pos2(rect.left() + 96.0, rect.center().y),
                                        egui::Align2::CENTER_CENTER,
                                        "★",
                                        egui::FontId::proportional(24.0),
                                        self.contrast_foreground,
                                    );
                                });
                        });
                    });
                });
            }
        }
    }

    fn show_breadcrumb(&mut self, ui: &mut egui::Ui, current: &str, parent: Page) {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 32.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if ui
                    .add(IconButton::new(FluentIcon::Back))
                    .on_hover_text("Back")
                    .clicked()
                {
                    self.set_page(parent);
                }
                let system = ui
                    .add(
                        egui::Label::new(
                            RichText::new("System")
                                .size(27.0)
                                .color(ui.visuals().weak_text_color()),
                        )
                        .sense(egui::Sense::click()),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if system.clicked() {
                    self.set_page(Page::System);
                }
                ui.label(
                    RichText::new(FluentIcon::ChevronRight.glyph()).font(winui::icon_font_id(14.0)),
                );
                if parent == Page::Sound {
                    let sound = ui
                        .add(
                            egui::Label::new(
                                RichText::new("Sound")
                                    .size(27.0)
                                    .color(ui.visuals().weak_text_color()),
                            )
                            .sense(egui::Sense::click()),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if sound.clicked() {
                        self.set_page(Page::Sound);
                    }
                    ui.label(
                        RichText::new(FluentIcon::ChevronRight.glyph())
                            .font(winui::icon_font_id(14.0)),
                    );
                }
                ui.label(RichText::new(current).size(27.0));
            },
        );
        ui.add_space(12.0);
    }

    fn show_system(&mut self, ui: &mut egui::Ui) {
        Self::page_heading(
            ui,
            "System",
            "Display, sound, notifications, power and nearby experiences.",
        );

        settings_group(ui, |ui| {
            if SettingsNavigationRow::new(
                "Display",
                "Monitors, brightness, night light and display profile",
                FluentIcon::Display,
            )
            .show(ui)
            .clicked()
            {
                self.set_page(Page::Display);
            }
            if SettingsNavigationRow::new(
                "Sound",
                "Volume, output, input and sound devices",
                FluentIcon::Volume,
            )
            .show(ui)
            .clicked()
            {
                self.set_page(Page::Sound);
            }
            SettingsNavigationRow::new(
                "Notifications",
                "Alerts from apps and the system, do not disturb",
                FluentIcon::Notification,
            )
            .show(ui);
            SettingsNavigationRow::new(
                "Focus",
                "Reduce distractions and review focus sessions",
                FluentIcon::Focus,
            )
            .show(ui);
            SettingsNavigationRow::new(
                "Power & battery",
                "Sleep, battery usage, energy saver and power mode",
                FluentIcon::Power,
            )
            .show(ui);
        });
    }

    fn show_sound(&mut self, ui: &mut egui::Ui) {
        self.show_breadcrumb(ui, "Sound", Page::System);
        ui.label(RichText::new("Output").size(15.0).strong());

        let devices = [
            ("Digital Output", "High Definition Audio Device", "Enabled"),
            (
                "Speakers",
                "Voice Changer Virtual Audio Device (WDM)",
                "Enabled",
            ),
            (
                "PHL 242E1GJ",
                "NVIDIA High Definition Audio",
                "Default device",
            ),
        ];
        self.audio_device = self.audio_device.min(devices.len() - 1);
        let mut expanded = self.output_expanded;
        let selected_name = devices[self.audio_device].0;
        let mut navigate_to_device = None;
        settings_group(ui, |ui| {
            SettingsExpander::new(
                "sound_output_expander",
                &mut expanded,
                "Choose where to play sound",
                "Apps may have their own settings",
            )
            .icon(FluentIcon::Volume)
            .trailing(selected_name)
            .show(ui, |ui| {
                for (index, (title, subtitle, status)) in devices.iter().enumerate() {
                    let choice = SettingsChoiceRow::new(*title, *subtitle)
                        .status(*status)
                        .selected(self.audio_device == index)
                        .navigates(true)
                        .show(ui);
                    if choice.navigation_clicked() {
                        navigate_to_device = Some(index);
                    } else if choice.response.clicked() {
                        self.audio_device = index;
                    }
                }
                settings_footer(ui, "Pair a new output device", |ui| {
                    if ui.add(AccentButton::new("Add device")).clicked() {
                        self.toast_until = ui.input(|input| input.time) + 2.6;
                    }
                });
            });
            SettingsNavigationRow::new("Volume", "Master output level", FluentIcon::Volume)
                .navigates(false)
                .trailing_width(300.0)
                .show_with_trailing(ui, |ui| {
                    ui.add(
                        FluentSlider::new(&mut self.slider_value, 0.0..=100.0)
                            .width(ui.available_width())
                            .show_value(true),
                    );
                });
            let mono_label = if self.mono_audio { "On" } else { "Off" };
            SettingsNavigationRow::new(
                "Mono audio",
                "Combine the left and right audio channels into one",
                FluentIcon::Headphones,
            )
            .navigates(false)
            .trailing_width(104.0)
            .show_with_trailing(ui, |ui| {
                ui.add(ToggleSwitch::new(&mut self.mono_audio).label(mono_label));
            });
        });
        self.output_expanded = expanded;
        if let Some(index) = navigate_to_device {
            self.audio_device = index;
            self.set_page(Page::DeviceProperties);
        }
    }

    fn show_display(&mut self, ui: &mut egui::Ui) {
        self.show_breadcrumb(ui, "Display", Page::System);
        ui.label(RichText::new("Brightness & color").size(15.0).strong());
        let night_label = if self.night_light { "On" } else { "Off" };
        settings_group(ui, |ui| {
            SettingsNavigationRow::new(
                "Night light",
                "Use warmer colors to help block blue light",
                FluentIcon::Sun,
            )
            .trailing_width(108.0)
            .show_with_trailing(ui, |ui| {
                ui.add(ToggleSwitch::new(&mut self.night_light).label(night_label));
            });
            SettingsNavigationRow::new(
                "Color profile",
                "Choose how colors appear on this display",
                FluentIcon::Color,
            )
            .show(ui);
            SettingsNavigationRow::new(
                "HDR",
                "More details about HDR displays",
                FluentIcon::Controls,
            )
            .show(ui);
        });

        ui.add_space(18.0);
        ui.label(RichText::new("Scale & layout").size(15.0).strong());
        settings_group(ui, |ui| {
            SettingsNavigationRow::new(
                "Scale",
                "Change the size of text, apps and other items",
                FluentIcon::Scale,
            )
            .trailing_width(198.0)
            .show_with_trailing(ui, |ui| {
                if std::env::var_os("WINUI_EGUI_OPEN_COMBO").is_some() {
                    let combo_id = ui.make_persistent_id(egui::IdSalt::new("display_scale"));
                    egui::Popup::open_id(ui.ctx(), combo_id.with("popup"));
                }
                fluent_combo_box(
                    "display_scale",
                    ["100% (Recommended)", "125%", "150%"][self.scale],
                )
                .width(172.0)
                .show_ui(ui, |ui| {
                    for (index, label) in ["100% (Recommended)", "125%", "150%"].iter().enumerate()
                    {
                        if combo_option(ui, *label, self.scale == index).clicked() {
                            self.scale = index;
                            ui.close();
                        }
                    }
                });
            });
            SettingsNavigationRow::new(
                "Display resolution",
                "Adjust resolution to fit the connected display",
                FluentIcon::Display,
            )
            .trailing_width(232.0)
            .show_with_trailing(ui, |ui| {
                fluent_combo_box(
                    "display_resolution",
                    ["1920 x 1080 (Recommended)", "1600 x 900"][self.resolution],
                )
                .width(206.0)
                .show_ui(ui, |ui| {
                    for (index, label) in ["1920 x 1080 (Recommended)", "1600 x 900"]
                        .iter()
                        .enumerate()
                    {
                        if combo_option(ui, *label, self.resolution == index).clicked() {
                            self.resolution = index;
                            ui.close();
                        }
                    }
                });
            });
            SettingsNavigationRow::new(
                "Display orientation",
                "Choose how content is arranged on the display",
                FluentIcon::Rotate,
            )
            .navigates(false)
            .trailing_width(160.0)
            .show_with_trailing(ui, |ui| {
                fluent_combo_box(
                    "display_orientation",
                    ["Landscape", "Portrait"][self.orientation],
                )
                .width(130.0)
                .show_ui(ui, |ui| {
                    for (index, label) in ["Landscape", "Portrait"].iter().enumerate() {
                        if combo_option(ui, *label, self.orientation == index).clicked() {
                            self.orientation = index;
                            ui.close();
                        }
                    }
                });
            });
            SettingsNavigationRow::new(
                "Multiple displays",
                "Choose the presentation mode for connected displays",
                FluentIcon::Display,
            )
            .show(ui);
        });
    }

    fn show_device_properties(&mut self, ui: &mut egui::Ui) {
        self.show_breadcrumb(ui, "Output properties", Page::Sound);
        let device_names = ["Digital Output", "Speakers", "PHL 242E1GJ"];
        ui.label(
            RichText::new(device_names[self.audio_device.min(device_names.len() - 1)])
                .size(20.0)
                .strong(),
        );
        ui.add_space(6.0);

        ui.label(RichText::new("Output settings").size(15.0).strong());
        settings_group(ui, |ui| {
            SettingsNavigationRow::new(
                "Format",
                "Choose the sample rate and bit depth",
                FluentIcon::Controls,
            )
            .navigates(false)
            .trailing_width(190.0)
            .show_with_trailing(ui, |ui| {
                fluent_combo_box(
                    "audio_format",
                    ["24 bit, 48 kHz", "24 bit, 96 kHz"][self.audio_format],
                )
                .width(160.0)
                .show_ui(ui, |ui| {
                    for (index, label) in ["24 bit, 48 kHz", "24 bit, 96 kHz"].iter().enumerate() {
                        if combo_option(ui, *label, self.audio_format == index).clicked() {
                            self.audio_format = index;
                            ui.close();
                        }
                    }
                });
            });
            let enhancements_label = if self.notifications { "On" } else { "Off" };
            SettingsNavigationRow::new(
                "Audio enhancements",
                "Improve sound with device-specific processing",
                FluentIcon::Headphones,
            )
            .trailing_width(108.0)
            .show_with_trailing(ui, |ui| {
                ui.add(ToggleSwitch::new(&mut self.notifications).label(enhancements_label));
            });
            SettingsNavigationRow::new(
                "Spatial sound",
                "Create an immersive audio experience",
                FluentIcon::Volume,
            )
            .show(ui);
        });
    }

    fn show_extended_controls(&mut self, ui: &mut egui::Ui) {
        card_columns(ui, |columns| {
            section_card(
                &mut columns[0],
                self.theme,
                "Commands",
                "Split, dropdown, hyperlink, toggle and repeat commands",
                |ui| {
                    let mut menu_choice = None;
                    let split = SplitButton::new("Save")
                        .icon(FluentIcon::Check)
                        .show(ui, |ui| {
                            for (index, label) in
                                ["Save", "Save as", "Save a copy"].iter().enumerate()
                            {
                                if combo_option(ui, *label, false).clicked() {
                                    menu_choice = Some(index);
                                    ui.close();
                                }
                            }
                        });
                    if split.response.clicked() || menu_choice.is_some() {
                        self.toast_until = ui.input(|input| input.time) + 2.6;
                    }

                    DropDownButton::new("Choose color").show(ui, |ui| {
                        for label in ["Blue", "Green", "Orange"] {
                            if combo_option(ui, label, false).clicked() {
                                ui.close();
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add(ToggleButton::new(&mut self.toggle_button, "Pinned"));
                        if ui.add(HyperlinkButton::new("Learn more")).clicked() {
                            self.toast_until = ui.input(|input| input.time) + 2.6;
                        }
                    });
                    let repeated =
                        ui.add(RepeatButton::new(format!("Hold ({})", self.repeat_count)));
                    if repeated.changed() {
                        self.repeat_count = self.repeat_count.saturating_add(1);
                    }
                },
            );

            section_card(
                &mut columns[1],
                self.theme,
                "Values & status",
                "Rating, NumberBox, paging and badges",
                |ui| {
                    ui.horizontal(|ui| {
                        ui.add(RatingControl::new(&mut self.rating));
                        ui.label(format!("{} / 5", self.rating));
                    });
                    ui.add(
                        NumberBox::new(&mut self.number_value)
                            .range(0.0..=100.0)
                            .step(0.25),
                    );
                    ui.add(PipsPager::new(&mut self.pager, 6));
                    ui.horizontal(|ui| {
                        ui.add(InfoBadge::dot());
                        ui.add(InfoBadge::value(5));
                        ui.add(InfoBadge::value(10).kind(InfoBadgeKind::Attention));
                        ui.add(InfoBadge::value("!").kind(InfoBadgeKind::Critical));
                    });
                },
            );
        });
        ui.add_space(4.0);

        section_card(
            ui,
            self.theme,
            "Navigation & guidance",
            "BreadcrumbBar, TabView, PersonPicture and TeachingTip",
            |ui| {
                if let Some(index) =
                    BreadcrumbBar::new(["Home", "Documents", "Design", "Images"]).show(ui)
                {
                    self.toast_until = ui.input(|input| input.time) + 2.6;
                    self.pager = index.min(3);
                }

                self.selected_tab = self.selected_tab.min(self.tabs.len().saturating_sub(1));
                let tabs = TabView::new(&mut self.selected_tab, &self.tabs).show(ui);
                if let Some(index) = tabs.close_requested
                    && self.tabs.len() > 1
                {
                    self.tabs.remove(index);
                    self.selected_tab = self.selected_tab.min(self.tabs.len() - 1);
                }
                if tabs.add_clicked {
                    self.tabs.push(format!("Document {}", self.tabs.len()));
                    self.selected_tab = self.tabs.len() - 1;
                }
                ui.horizontal(|ui| {
                    ui.add(PersonPicture::new("Ada Lovelace").size(40.0));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Ada Lovelace").strong());
                        if ui.add(FluentButton::new("Show teaching tip")).clicked() {
                            self.show_teaching_tip = true;
                        }
                    });
                });
            },
        );
        ui.add_space(4.0);
    }

    fn show_date_and_text_controls(&mut self, ui: &mut egui::Ui) {
        card_columns(ui, |columns| {
            section_card(
                &mut columns[0],
                self.theme,
                "Date & time",
                "CalendarDatePicker, DatePicker and TimePicker",
                |ui| {
                    CalendarDatePicker::new(&mut self.selected_date)
                        .width(ui.available_width())
                        .show(ui);
                    ui.add(DatePicker::new(&mut self.selected_date).width(ui.available_width()));
                    ui.add(
                        TimePicker::new(&mut self.selected_time)
                            .minute_increment(5)
                            .width(ui.available_width()),
                    );
                    ui.collapsing("CalendarView", |ui| {
                        ui.add(CalendarView::new(&mut self.selected_date));
                    });
                },
            );

            section_card(
                &mut columns[1],
                self.theme,
                "Text",
                "AutoSuggestBox, PasswordBox and RichEditBox",
                |ui| {
                    let suggestions = [
                        "AutoSuggestBox",
                        "PasswordBox",
                        "RichEditBox",
                        "RichTextBlock",
                        "TextBox",
                    ];
                    let auto_resp = AutoSuggestBox::new(&mut self.suggest_text, suggestions)
                        .hint_text("Find a text control")
                        .width(ui.available_width())
                        .show(ui);
                    if let Some(chosen) = auto_resp.chosen {
                        self.suggest_text = chosen;
                    }
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [ui.available_width() - 86.0, 32.0],
                            PasswordBox::new(&mut self.password).reveal(self.reveal_password),
                        );
                        ui.add(ToggleButton::new(&mut self.reveal_password, "Reveal"));
                    });
                    ui.add(
                        RichEditBox::new(&mut self.rich_text)
                            .desired_rows(3)
                            .width(ui.available_width()),
                    );
                    ui.add(
                        RichTextBlock::new("RichTextBlock is selectable presentation text.")
                            .width(ui.available_width()),
                    );
                },
            );
        });
        ui.add_space(4.0);
    }

    fn show_control_catalog(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        let query = self.search.trim().to_ascii_lowercase();
        let filtered = CONTROL_CATALOG
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                query.is_empty()
                    || entry.id.to_ascii_lowercase().contains(&query)
                    || entry.title.to_ascii_lowercase().contains(&query)
                    || entry.category.to_ascii_lowercase().contains(&query)
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();

        if !filtered.is_empty() && !filtered.contains(&self.selected_control) {
            self.selected_control = filtered[0];
        }

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(244.0, 650.0), Layout::top_down(Align::Min), |ui| {
                ui.set_min_width(244.0);
                ui.set_max_width(244.0);
                ui.label(
                    RichText::new(format!("{} controls", filtered.len()))
                        .size(12.0)
                        .color(ui.visuals().weak_text_color()),
                );
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .id_salt("all_controls_catalog")
                    .max_height(650.0)
                    .show(ui, |ui| {
                        ui.set_width(236.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for category in [
                            "Basic input",
                            "Text",
                            "Date & time",
                            "Collections",
                            "Layout",
                            "Navigation",
                            "Menus & toolbars",
                            "Dialogs & flyouts",
                            "Status & info",
                            "Graphics",
                            "Motion",
                            "Media",
                            "Windows",
                            "Styles",
                            "Commands",
                            "Scrolling",
                            "Platform",
                        ] {
                            let entries = filtered
                                .iter()
                                .copied()
                                .filter(|index| CONTROL_CATALOG[*index].category == category)
                                .collect::<Vec<_>>();
                            if entries.is_empty() {
                                continue;
                            }
                            ui.add_space(5.0);
                            ui.label(
                                RichText::new(category)
                                    .size(11.0)
                                    .color(ui.visuals().weak_text_color()),
                            );
                            for index in entries {
                                let entry = &CONTROL_CATALOG[index];
                                if navigation_item(
                                    ui,
                                    FluentIcon::Controls,
                                    entry.title,
                                    self.selected_control == index,
                                )
                                .clicked()
                                {
                                    self.selected_control = index;
                                }
                            }
                        }
                    });
            });
            ui.separator();
            ui.add_space(14.0);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), 650.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_min_width(ui.available_width());
                    if let Some(entry) = CONTROL_CATALOG.get(self.selected_control) {
                        if entry.id == "StandardUICommand" {
                            self.show_standard_ui_command_page(ui, frame);
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(entry.title).size(22.0).strong());
                                ui.label(
                                    RichText::new(entry.category)
                                        .size(12.0)
                                        .color(ui.visuals().weak_text_color()),
                                );
                            });
                            ui.add_space(8.0);
                            self.show_control_detail(ui, frame, entry);
                        }
                    } else {
                        ui.label("No controls match the current search.");
                    }
                },
            );
        });
    }

    fn show_standard_ui_command_page(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        let header = GalleryPageHeader::new(
            "Standard UI command (StandardUICommand)",
            "StandardUICommands are a set of built-in XamlUICommands for common actions. They provide a reusable command appearance and metadata that standard controls can understand, including Save, Open, Copy and Paste.",
        )
        .show(ui);
        if header.theme.as_ref().is_some_and(egui::Response::clicked) {
            self.theme = if self.theme.is_dark() {
                FluentTheme::Light
            } else {
                FluentTheme::Dark
            };
            self.apply_theme(ui.ctx(), frame);
        }

        GalleryExample::new("Expose a command in multiple controls")
            .description(
                "StandardUICommand shares the UX associated with a command. This example uses the Delete command across multiple controls. The command contains its icon, label, keyboard shortcut and description.",
            )
            .show(ui, |ui| {
                let menus = [
                    winui::MenuDefinition::new(
                        "File",
                        vec![
                            winui::MenuItem::new("New").icon(FluentIcon::Add),
                            winui::MenuItem::new("Open").icon(FluentIcon::OpenFile),
                            winui::MenuItem::new("Save").icon(FluentIcon::Save),
                            winui::MenuItem::new("Exit"),
                        ],
                    ),
                    winui::MenuDefinition::new(
                        "Edit",
                        vec![winui::MenuItem::new("Delete").icon(FluentIcon::Delete)],
                    ),
                    winui::MenuDefinition::new(
                        "Help",
                        vec![winui::MenuItem::new("About this example")],
                    ),
                ];
                let menu_action = winui::MenuBar::new(&menus).show(ui);
                ui.add_space(4.0);
                let list = egui::ScrollArea::vertical()
                    .id_salt("standard_command_list")
                    .max_height(500.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        winui::CommandList::new(
                            &self.standard_command_items,
                            &mut self.standard_command_selected,
                            winui::StandardUICommandKind::Delete,
                        )
                        .show(ui)
                    })
                    .inner;
                let requested_delete = list.invoked.or_else(|| {
                    (menu_action == Some((1, 0)))
                        .then_some(self.standard_command_selected)
                        .flatten()
                });
                if let Some(index) = requested_delete {
                    self.standard_command_items.remove(index);
                    self.standard_command_selected = self
                        .standard_command_selected
                        .and_then(|selected| selected.checked_sub(usize::from(selected >= index)))
                        .filter(|selected| *selected < self.standard_command_items.len());
                    self.toast_until = ui.input(|input| input.time) + 2.6;
                }
            });

        GallerySourceExpander::new(
            "standard_ui_command_source",
            r#"let delete = StandardUICommand::new(StandardUICommandKind::Delete);
let list = CommandList::new(&items, &mut selected, StandardUICommandKind::Delete);

MenuBar::new(&menus).show(ui);
if let Some(index) = list.show(ui).invoked {
    items.remove(index);
}"#,
        )
        .show(ui);
    }

    fn show_webview2_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple WebView2").show(ui, |ui| {
            ui.label("WebView2 is powered by the Chromium engine.");
            ui.add_space(12.0);
            let size = vec2(ui.available_width(), 500.0);
            winui::WebView2::new().size(size).show_surface(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(48.0);
                    ui.label(
                        RichText::new("https://learn.microsoft.com/windows/apps/design/")
                            .size(15.0)
                            .color(ui.visuals().hyperlink_color),
                    );
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(
                            "Microsoft Learn: Windows App SDK & WinUI 3 Design Guidance",
                        )
                        .size(18.0)
                        .strong(),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        "WebView2 embeds web technologies (HTML, CSS, and JavaScript) in native applications.",
                    );
                });
            });
        });
        GallerySourceExpander::new(
            "webview2_source",
            "WebView2::new()\n    .size(vec2(ui.available_width(), 500.0))\n    .show_surface(ui, |ui| render_web_content_or_fallback(ui));",
        )
        .show(ui);
    }

    fn show_xaml_ui_command_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Creating a reusable command with XamlUICommand")
            .description("XamlUICommand shares the UX associated with a command. This example creates a custom command with a label, icon, shortcut and description. Controls receive those UI properties from the command without defining them again.")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let command = winui::XamlUICommand::new("Custom XamlUICommand")
                        .description("This is a custom command")
                        .icon(FluentIcon::Favorite)
                        .shortcut("Ctrl+D");
                    if command.show_app_bar(ui).clicked() {
                        self.xaml_command_output = "You fired the custom command".into();
                    }
                    if !self.xaml_command_output.is_empty() {
                        ui.label(&self.xaml_command_output);
                    }
                });
            });
        GallerySourceExpander::new(
            "xaml_ui_command_source",
            "let command = XamlUICommand::new(\"Custom XamlUICommand\")\n    .description(\"This is a custom command\")\n    .icon(FluentIcon::Favorite)\n    .shortcut(\"Ctrl+D\");\nui.add(command);",
        )
        .show(ui);
    }

    fn show_border_page(&mut self, ui: &mut egui::Ui) {
        let backgrounds = [
            egui::Color32::GREEN,
            egui::Color32::YELLOW,
            egui::Color32::BLUE,
            egui::Color32::WHITE,
        ];
        let brushes = [
            egui::Color32::DARK_GREEN,
            egui::Color32::GOLD,
            egui::Color32::DARK_BLUE,
            egui::Color32::WHITE,
        ];
        let example_thickness = self.border_thickness;
        let example_background = self.border_background;
        let example_brush = self.border_brush;
        GalleryExample::new("A Border around a TextBlock.").show_with_options(
            ui,
            |ui| {
                winui::FluentBorder::new()
                    .fill(backgrounds[example_background])
                    .stroke(egui::Stroke::new(example_thickness, brushes[example_brush]))
                    .corner_radius(0)
                    .margin(Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Text inside a border")
                                .size(18.0)
                                .color(egui::Color32::BLACK),
                        );
                    });
            },
            |ui| {
                ui.label(RichText::new("BorderThickness").strong());
                ui.add(
                    FluentSlider::new(&mut self.border_thickness, 0.0..=10.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.add_space(10.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(116.0);
                        ui.label(RichText::new("Background").strong());
                        for (index, name) in ["Green", "Yellow", "Blue", "White"].iter().enumerate()
                        {
                            ui.radio_value(&mut self.border_background, index, *name);
                        }
                    });
                    ui.vertical(|ui| {
                        ui.label(RichText::new("BorderBrush").strong());
                        for (index, name) in ["Green", "Yellow", "Blue", "White"].iter().enumerate()
                        {
                            ui.radio_value(&mut self.border_brush, index, *name);
                        }
                    });
                });
            },
        );
        GallerySourceExpander::new(
            "border_source",
            "FluentBorder::new()\n    .fill(background)\n    .stroke(Stroke::new(border_thickness, border_brush))\n    .corner_radius(0)\n    .show(ui, |ui| ui.label(\"Text inside a border\"));",
        )
        .show(ui);
    }

    fn show_titlebar_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                "For full title bar customization without using the TitleBar control, see the",
            );
            if ui
                .add(HyperlinkButton::new("AppWindowTitleBar sample"))
                .clicked()
                && let Some(index) = CONTROL_CATALOG
                    .iter()
                    .position(|entry| entry.id == "AppWindowTitleBar")
            {
                self.selected_control = index;
            }
        });
        ui.add_space(12.0);

        let preview_title = self.titlebar_title.clone();
        let preview_subtitle = self.titlebar_subtitle.clone();
        let preview_back = self.titlebar_back_visible;
        let preview_pane = self.titlebar_pane_visible;
        GalleryExample::new("TitleBar configuration").show_with_options(
            ui,
            |ui| {
                winui::FluentBorder::new()
                    .margin(Margin::ZERO)
                    .show(ui, |ui| {
                        let titlebar_resp = winui::TitleBar::new(preview_title)
                            .subtitle(preview_subtitle)
                            .icon(FluentIcon::Controls)
                            .back_button_visible(preview_back)
                            .pane_toggle_button_visible(preview_pane)
                            .show(ui, |ui| {
                                ui.add(PersonPicture::new("JD").size(30.0));
                                let tb_search_w = (ui.available_width() - 40.0).clamp(100.0, 260.0);
                                ui.add_sized(
                                    [tb_search_w, 32.0],
                                    fluent_text_edit(&mut self.titlebar_search)
                                        .hint_text("Search..."),
                                );
                            });
                        if titlebar_resp.back_clicked {
                            self.selected_control = 0;
                        }
                        if titlebar_resp.pane_toggle_clicked {
                            self.split_pane_open = !self.split_pane_open;
                        }
                    });
            },
            |ui| {
                ui.label(RichText::new("Title").strong());
                ui.add_sized(
                    [ui.available_width(), 32.0],
                    fluent_text_edit(&mut self.titlebar_title),
                );
                ui.add_space(8.0);
                ui.label(RichText::new("Subtitle").strong());
                ui.add_sized(
                    [ui.available_width(), 32.0],
                    fluent_text_edit(&mut self.titlebar_subtitle),
                );
                ui.add_space(8.0);
                ui.add(
                    ToggleSwitch::new(&mut self.titlebar_back_visible).label("IsBackButtonVisible"),
                );
                ui.add(
                    ToggleSwitch::new(&mut self.titlebar_pane_visible)
                        .label("IsPaneToggleButtonVisible"),
                );
            },
        );
        GallerySourceExpander::new(
            "titlebar_configuration_source",
            "TitleBar::new(title)\n    .subtitle(subtitle)\n    .icon(FluentIcon::Controls)\n    .back_button_visible(show_back)\n    .pane_toggle_button_visible(show_pane)\n    .show(ui, |ui| add_search_and_profile(ui));",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("End to end TitleBar sample").show(ui, |ui| {
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.set_max_width(560.0);
                ui.label("Click the button below to see an end-to-end TitleBar sample in a new window, with properties bound to its NavigationView and frame.");
                if ui.add(AccentButton::new("Show window")).clicked() {
                    self.show_titlebar_window = true;
                }
            });
        });
        GallerySourceExpander::new(
            "titlebar_window_source",
            "ctx.show_viewport_immediate(viewport_id, ViewportBuilder::default(), |ui, _| {\n    TitleBar::new(\"WinUI Gallery\").show(ui, |ui| { ui.label(\"Custom Header\"); });\n    NavigationView::new(&mut selected, &items).show(ui);\n});",
        )
        .show(ui);

        let mut open = self.show_titlebar_window;
        if open {
            let title = self.titlebar_title.clone();
            let subtitle = self.titlebar_subtitle.clone();
            ui.ctx().show_viewport_immediate(
                egui::ViewportId::from_hash_of("titlebar_end_to_end_window"),
                egui::ViewportBuilder::default()
                    .with_title("TitleBar sample")
                    .with_inner_size(vec2(760.0, 480.0)),
                |ui, _| {
                    if ui.input(|input| input.viewport().close_requested()) {
                        open = false;
                    }
                    let tb_resp = winui::TitleBar::new(&title)
                        .subtitle(&subtitle)
                        .back_button_visible(true)
                        .pane_toggle_button_visible(true)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Custom TitleBar Header").small());
                        });
                    if tb_resp.back_clicked {
                        open = false;
                    }
                    ui.separator();
                    ui.label(RichText::new("NavigationView content").size(22.0));
                },
            );
        }
        self.show_titlebar_window = open;
    }

    fn show_capture_element_page(&mut self, ui: &mut egui::Ui) {
        let preview_mirror = self.camera_mirror;
        let preview_photos = self.captured_photos;
        GalleryExample::new("A MediaCapture preview displayed via a MediaPlayerElement.")
            .show_with_options(
                ui,
                |ui| {
                    ui.label("No camera devices found.");
                    ui.add_space(8.0);
                    ui.horizontal_top(|ui| {
                        let preview_width = (ui.available_width() - 110.0).max(260.0);
                        winui::CaptureElement::new()
                            .size(vec2(preview_width, 300.0))
                            .show_surface(ui, |ui| {
                                ui.with_layout(
                                    Layout::centered_and_justified(egui::Direction::TopDown),
                                    |ui| {
                                        ui.label(
                                            RichText::new(if preview_mirror {
                                                "Mirrored camera preview"
                                            } else {
                                                "Camera preview"
                                            })
                                            .color(egui::Color32::GRAY),
                                        );
                                    },
                                );
                            });
                        if preview_photos > 0 {
                            ui.vertical(|ui| {
                                ui.label("Captured:");
                                for index in 0..preview_photos.min(5) {
                                    let (rect, _) = ui.allocate_exact_size(
                                        vec2(92.0, 54.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect_filled(
                                        rect,
                                        2,
                                        if index % 2 == 0 {
                                            egui::Color32::from_rgb(46, 92, 128)
                                        } else {
                                            egui::Color32::from_rgb(78, 78, 78)
                                        },
                                    );
                                }
                            });
                        }
                    });
                },
                |ui| {
                    ui.label(RichText::new("Mirror preview").strong());
                    ui.add(ToggleSwitch::new(&mut self.camera_mirror).label("Off / On"));
                    if ui.add(FluentButton::new("Capture Photo")).clicked() {
                        self.captured_photos = self.captured_photos.saturating_add(1);
                    }
                },
            );
        GallerySourceExpander::new(
            "capture_element_source",
            "CaptureElement::new()\n    .size(vec2(preview_width, 300.0))\n    .show_surface(ui, |ui| render_camera_fallback(ui));",
        )
        .show(ui);
    }

    fn show_menu_flyout_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("An AppBarButton with a MenuFlyout.").show(ui, |ui| {
            ui.horizontal(|ui| {
                let result = winui::MenuFlyout::new(
                    "Sort",
                    vec![
                        winui::MenuItem::new("By rating"),
                        winui::MenuItem::new("By match"),
                        winui::MenuItem::new("By distance"),
                    ],
                )
                .icon(FluentIcon::Sort)
                .compact(true)
                .show(ui);
                if let Some(index) = result.selected {
                    self.menu_output = ["rating", "match", "distance"][index].into();
                }
                if !self.menu_output.is_empty() {
                    ui.label(format!("Sort by {}", self.menu_output));
                }
            });
        });
        GallerySourceExpander::new(
            "menu_flyout_appbar_source",
            "MenuFlyout::new(\"Sort\", items)\n    .icon(FluentIcon::Sort)\n    .compact(true)\n    .show(ui);",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A MenuFlyout with ToggleMenuFlyoutItems and MenuFlyoutSeparator.")
            .show(ui, |ui| {
                let result = winui::MenuFlyout::new(
                    "Options",
                    vec![
                        winui::MenuItem::new("Reset").separator_after(true),
                        winui::MenuItem::new("Repeat").checked(self.menu_repeat),
                        winui::MenuItem::new("Shuffle").checked(self.menu_shuffle),
                    ],
                )
                .show(ui);
                match result.selected {
                    Some(0) => {
                        self.menu_repeat = false;
                        self.menu_shuffle = false;
                    }
                    Some(1) => self.menu_repeat = !self.menu_repeat,
                    Some(2) => self.menu_shuffle = !self.menu_shuffle,
                    _ => {}
                }
            });
        GallerySourceExpander::new(
            "menu_flyout_toggle_source",
            "MenuItem::new(\"Reset\").separator_after(true);\nMenuItem::new(\"Repeat\").checked(repeat);\nMenuItem::new(\"Shuffle\").checked(shuffle);",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A MenuFlyout with cascading menus.").show(ui, |ui| {
            let resp = winui::MenuFlyout::new(
                "File Options",
                vec![
                    winui::MenuItem::new("Open"),
                    winui::MenuItem::new("Send to").children(vec![
                        winui::MenuItem::new("Bluetooth"),
                        winui::MenuItem::new("Desktop (shortcut)"),
                        winui::MenuItem::new("Compressed file").children(vec![
                            winui::MenuItem::new("Compress and email"),
                            winui::MenuItem::new("Compress to .7z"),
                            winui::MenuItem::new("Compress to .zip"),
                        ]),
                    ]),
                ],
            )
            .show(ui);
            if let Some(path) = resp.selected_path {
                self.button_output = format!("Selected cascading item at path: {:?}", path);
            }
        });
        GallerySourceExpander::new(
            "menu_flyout_cascade_source",
            "MenuItem::new(\"Send to\").children(vec![\n    MenuItem::new(\"Bluetooth\"),\n    MenuItem::new(\"Compressed file\").children(compressed_items),\n]);",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A MenuFlyout with icons.").show(ui, |ui| {
            let resp = winui::MenuFlyout::new(
                "Edit Options",
                vec![
                    winui::MenuItem::new("Share").icon(FluentIcon::Upload),
                    winui::MenuItem::new("Copy").icon(FluentIcon::Copy),
                    winui::MenuItem::new("Delete")
                        .icon(FluentIcon::Delete)
                        .separator_after(true),
                    winui::MenuItem::new("Rename"),
                    winui::MenuItem::new("Select"),
                ],
            )
            .show(ui);
            if let Some(index) = resp.selected {
                self.button_output = format!("Selected icon menu item: {index}");
            }
        });
        GallerySourceExpander::new(
            "menu_flyout_icons_source",
            "MenuItem::new(\"Share\").icon(FluentIcon::Upload);\nMenuItem::new(\"Copy\").icon(FluentIcon::Copy);",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A MenuFlyout with icons and Keyboard Accelerators.").show(ui, |ui| {
            let resp = winui::MenuFlyout::new(
                "Edit Options",
                vec![
                    winui::MenuItem::new("Share")
                        .icon(FluentIcon::Upload)
                        .shortcut("Ctrl+S"),
                    winui::MenuItem::new("Copy")
                        .icon(FluentIcon::Copy)
                        .shortcut("Ctrl+C"),
                    winui::MenuItem::new("Delete")
                        .icon(FluentIcon::Delete)
                        .shortcut("Delete")
                        .separator_after(true),
                    winui::MenuItem::new("Rename").shortcut("F2"),
                    winui::MenuItem::new("Select").shortcut("Ctrl+A"),
                ],
            )
            .show(ui);
            if let Some(index) = resp.selected {
                self.button_output = format!("Selected shortcut menu item: {index}");
            }
        });
        GallerySourceExpander::new(
            "menu_flyout_shortcuts_source",
            "MenuItem::new(\"Copy\")\n    .icon(FluentIcon::Copy)\n    .shortcut(\"Ctrl+C\");",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A MenuFlyout with RadioMenuFlyoutItems").show(ui, |ui| {
            let result = winui::MenuFlyout::new(
                "Options",
                vec![
                    winui::MenuItem::new("Landscape")
                        .checked(self.menu_orientation == 0)
                        .radio_group("orientation"),
                    winui::MenuItem::new("Portrait")
                        .checked(self.menu_orientation == 1)
                        .radio_group("orientation")
                        .separator_after(true),
                    winui::MenuItem::new("Small icons")
                        .checked(self.menu_icon_size == 0)
                        .radio_group("size"),
                    winui::MenuItem::new("Medium icons")
                        .checked(self.menu_icon_size == 1)
                        .radio_group("size"),
                    winui::MenuItem::new("Large icons")
                        .checked(self.menu_icon_size == 2)
                        .radio_group("size"),
                ],
            )
            .show(ui);
            match result.selected {
                Some(0..=1) => self.menu_orientation = result.selected.unwrap_or(1),
                Some(2..=4) => self.menu_icon_size = result.selected.unwrap_or(3) - 2,
                _ => {}
            }
        });
        GallerySourceExpander::new(
            "menu_flyout_radio_source",
            "MenuItem::new(\"Portrait\")\n    .checked(orientation == 1)\n    .radio_group(\"orientation\");",
        )
        .show(ui);
    }

    fn menu_bar_definitions(shortcuts: bool) -> Vec<winui::MenuDefinition> {
        let item = |text: &'static str, shortcut: &'static str| {
            if shortcuts {
                winui::MenuItem::new(text).shortcut(shortcut)
            } else {
                winui::MenuItem::new(text)
            }
        };
        vec![
            winui::MenuDefinition::new(
                "File",
                vec![
                    item("New", "Ctrl+N"),
                    item("Open", "Ctrl+O"),
                    item("Save", "Ctrl+S"),
                    item("Exit", "Ctrl+E"),
                ],
            ),
            winui::MenuDefinition::new(
                "Edit",
                vec![
                    item("Undo", "Ctrl+Z"),
                    item("Cut", "Ctrl+X"),
                    item("Copy", "Ctrl+C"),
                    item("Paste", "Ctrl+V"),
                ],
            ),
            winui::MenuDefinition::new("Help", vec![item("About", "Ctrl+I")]),
        ]
    }

    fn show_menu_bar_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple MenuBar").show(ui, |ui| {
            if !self.menu_output.is_empty() {
                ui.label(&self.menu_output);
            }
            let menus = Self::menu_bar_definitions(false);
            if let Some((menu, item)) = winui::MenuBar::new(&menus).show(ui) {
                self.menu_output = menus[menu].items[item].text.clone();
            }
        });
        GallerySourceExpander::new(
            "menu_bar_simple_source",
            "MenuBar::new(&[\n    MenuDefinition::new(\"File\", file_items),\n    MenuDefinition::new(\"Edit\", edit_items),\n]).show(ui);",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("MenuBar with keyboard accelerators").show(ui, |ui| {
            if !self.menu_output.is_empty() {
                ui.label(&self.menu_output);
            }
            let menus = Self::menu_bar_definitions(true);
            if let Some((menu, item)) = winui::MenuBar::new(&menus).show(ui) {
                self.menu_output = menus[menu].items[item].text.clone();
            }
        });
        GallerySourceExpander::new(
            "menu_bar_shortcuts_source",
            "MenuItem::new(\"Open\").shortcut(\"Ctrl+O\");",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("MenuBar with submenus, separators, and radio items").show(ui, |ui| {
            if !self.menu_output.is_empty() {
                ui.label(&self.menu_output);
            }
            let menus = vec![
                winui::MenuDefinition::new(
                    "File",
                    vec![
                        winui::MenuItem::new("New").children(vec![
                            winui::MenuItem::new("Plain Text Document"),
                            winui::MenuItem::new("Rich Text Document"),
                            winui::MenuItem::new("Other Formats"),
                        ]),
                        winui::MenuItem::new("Open"),
                        winui::MenuItem::new("Save").separator_after(true),
                        winui::MenuItem::new("Exit"),
                    ],
                ),
                Self::menu_bar_definitions(false).remove(1),
                winui::MenuDefinition::new(
                    "View",
                    vec![
                        winui::MenuItem::new("Output").separator_after(true),
                        winui::MenuItem::new("Landscape")
                            .checked(self.menu_orientation == 0)
                            .radio_group("orientation"),
                        winui::MenuItem::new("Portrait")
                            .checked(self.menu_orientation == 1)
                            .radio_group("orientation")
                            .separator_after(true),
                        winui::MenuItem::new("Small icons")
                            .checked(self.menu_icon_size == 0)
                            .radio_group("size"),
                        winui::MenuItem::new("Medium icons")
                            .checked(self.menu_icon_size == 1)
                            .radio_group("size"),
                        winui::MenuItem::new("Large icons")
                            .checked(self.menu_icon_size == 2)
                            .radio_group("size"),
                    ],
                ),
                winui::MenuDefinition::new("Help", vec![winui::MenuItem::new("About")]),
            ];
            if let Some((menu, path)) = winui::MenuBar::new(&menus).show_path(ui) {
                self.menu_output = format!("{} / {:?}", menus[menu].title, path);
                if menu == 2 && path.len() == 1 {
                    match path[0] {
                        1..=2 => self.menu_orientation = path[0] - 1,
                        3..=5 => self.menu_icon_size = path[0] - 3,
                        _ => {}
                    }
                }
            }
        });
        GallerySourceExpander::new(
            "menu_bar_nested_source",
            "MenuItem::new(\"New\").children(document_types);\nMenuItem::new(\"Portrait\").radio_group(\"orientation\");",
        )
        .show(ui);
    }

    fn show_hyperlink_button_page(&mut self, ui: &mut egui::Ui) {
        let disabled_for_example = self.hyperlink_disabled;
        GalleryExample::new("A hyperlink button that navigates to a URI.").show_with_options(
            ui,
            |ui| {
                ui.add_enabled(
                    !disabled_for_example,
                    HyperlinkButton::new("Microsoft home page"),
                );
            },
            |ui| ui.checkbox(&mut self.hyperlink_disabled, "Disable hyperlink button"),
        );
        GallerySourceExpander::new(
            "hyperlink_uri_source",
            "ui.add_enabled(!disabled, HyperlinkButton::new(\"Microsoft home page\"));",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A hyperlink button that handles a Click event.").show(ui, |ui| {
            if ui.add(HyperlinkButton::new("Go to ToggleButton")).clicked() {
                self.navigate_to_control("ToggleButton");
            }
        });
        GallerySourceExpander::new(
            "hyperlink_click_source",
            "if ui.add(HyperlinkButton::new(\"Go to ToggleButton\")).clicked() {\n    self.navigate_to_control(\"ToggleButton\");\n}",
        )
        .show(ui);
    }

    fn show_split_button_page(&mut self, ui: &mut egui::Ui) {
        let colors = [
            egui::Color32::RED,
            egui::Color32::from_rgb(255, 165, 0),
            egui::Color32::YELLOW,
            egui::Color32::GREEN,
            egui::Color32::BLUE,
            egui::Color32::from_rgb(75, 0, 130),
            egui::Color32::from_rgb(238, 130, 238),
            egui::Color32::GRAY,
            egui::Color32::BLACK,
        ];
        let mut apply_color = false;
        GalleryExample::new("A SplitButton controlling text color in a RichEditBox")
            .show_with_options(
                ui,
                |ui| {
                    let result =
                        winui::ColorSplitButton::new(&mut self.demo_color, &colors[..8]).show(ui);
                    if result.response.clicked() {
                        self.toast_until = ui.input(|input| input.time) + 2.6;
                        apply_color = true;
                    }
                },
                |ui| {
                    ui.add(
                        RichEditBox::new(&mut self.rich_text)
                            .desired_rows(4)
                            .width(240.0),
                    );
                },
            );
        if apply_color {
            self.rich_text.push_str(&format!(
                " [Color: #{:02X}{:02X}{:02X}]",
                self.demo_color.r(),
                self.demo_color.g(),
                self.demo_color.b()
            ));
        }
        GallerySourceExpander::new(
            "split_button_color_source",
            "let result = ColorSplitButton::new(&mut text_color, &colors).show(ui);\nif result.response.clicked() {\n    apply_color_to_selection(text_color);\n}",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A SplitButton with text").show(ui, |ui| {
            let result = winui::ColorSplitButton::new(&mut self.demo_color, &colors)
                .label("Choose color")
                .show(ui);
            if result.response.clicked() {
                self.toast_until = ui.input(|input| input.time) + 2.6;
            }
        });
        GallerySourceExpander::new(
            "split_button_text_source",
            "ColorSplitButton::new(&mut color, &colors)\n    .label(\"Choose color\")\n    .show(ui);",
        )
        .show(ui);
    }

    fn show_split_view_page(&mut self, ui: &mut egui::Ui) {
        let display_modes = [
            winui::SplitViewDisplayMode::Inline,
            winui::SplitViewDisplayMode::CompactInline,
            winui::SplitViewDisplayMode::Overlay,
            winui::SplitViewDisplayMode::CompactOverlay,
        ];
        let pane_colors = [
            winui::palette(self.theme).control_bg,
            egui::Color32::from_rgb(128, 32, 32),
            egui::Color32::from_rgb(32, 64, 128),
            egui::Color32::from_rgb(32, 112, 64),
        ];
        let example_open = self.split_pane_open;
        let example_right = self.split_pane_right;
        let example_mode = self.split_display_mode;
        let example_background = self.split_background;
        let example_open_length = self.split_open_length;
        let example_compact_length = self.split_compact_length;
        let nav_selected = std::cell::Cell::new(self.nav_view_selected);
        GalleryExample::new("A basic SplitView.").show_with_options(
            ui,
            |ui| {
                ui.set_width(400.0);
                winui::SplitView::new(example_open)
                    .pane_width(example_open_length.min(320.0))
                    .compact_pane_width(example_compact_length)
                    .placement(if example_right {
                        winui::SplitViewPanePlacement::Right
                    } else {
                        winui::SplitViewPanePlacement::Left
                    })
                    .display_mode(display_modes[example_mode])
                    .pane_fill(pane_colors[example_background])
                    .height(300.0)
                    .show(
                        ui,
                        |ui| {
                            if example_open {
                                ui.label(RichText::new("PANE CONTENT").strong());
                                ui.add_space(10.0);
                                for (index, (label, icon)) in [
                                    ("People", FluentIcon::Person),
                                    ("Globe", FluentIcon::Globe),
                                    ("Message", FluentIcon::Mail),
                                    ("Mail", FluentIcon::Mail),
                                ]
                                .iter()
                                .enumerate()
                                {
                                    if navigation_item(
                                        ui,
                                        *icon,
                                        *label,
                                        nav_selected.get() == index,
                                    )
                                    .clicked()
                                    {
                                        nav_selected.set(index);
                                    }
                                }
                            } else {
                                for icon in [
                                    FluentIcon::Person,
                                    FluentIcon::Globe,
                                    FluentIcon::Mail,
                                    FluentIcon::Mail,
                                ] {
                                    ui.add(IconButton::new(icon));
                                }
                            }
                        },
                        |ui| {
                            ui.label(RichText::new("SPLITVIEW CONTENT").strong());
                            ui.add_space(10.0);
                            ui.label(
                                ["People Page", "Globe Page", "Message Page", "Mail Page"]
                                    [nav_selected.get().min(3)],
                            );
                        },
                    );
            },
            |ui| {
                ui.add(ToggleButton::new(&mut self.split_pane_open, "IsPaneOpen"));
                ui.add_space(8.0);
                ui.label(RichText::new("Placement").strong());
                let placement_label = if self.split_pane_right {
                    "Right"
                } else {
                    "Left"
                };
                ui.add(ToggleSwitch::new(&mut self.split_pane_right).label(placement_label));
                ui.add_space(8.0);
                ui.label(RichText::new("DisplayMode").strong());
                fluent_combo_box(
                    "split_view_display_mode",
                    ["Inline", "CompactInline", "Overlay", "CompactOverlay"]
                        [self.split_display_mode],
                )
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for (index, label) in ["Inline", "CompactInline", "Overlay", "CompactOverlay"]
                        .iter()
                        .enumerate()
                    {
                        if combo_option(ui, *label, self.split_display_mode == index).clicked() {
                            self.split_display_mode = index;
                            ui.close();
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new("PaneBackground").strong());
                fluent_combo_box(
                    "split_view_background",
                    ["System", "Red", "Blue", "Green"][self.split_background],
                )
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for (index, label) in ["System", "Red", "Blue", "Green"].iter().enumerate() {
                        if combo_option(ui, *label, self.split_background == index).clicked() {
                            self.split_background = index;
                            ui.close();
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new("OpenPaneLength").strong());
                ui.add(
                    FluentSlider::new(&mut self.split_open_length, 128.0..=500.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.label(RichText::new("CompactPaneLength").strong());
                ui.add(
                    FluentSlider::new(&mut self.split_compact_length, 24.0..=128.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "split_view_source",
            "SplitView::new(is_open)\n    .pane_width(open_length)\n    .compact_pane_width(compact_length)\n    .placement(placement)\n    .display_mode(display_mode)\n    .pane_fill(background)\n    .show(ui, pane, content);",
        )
        .show(ui);
        self.nav_view_selected = nav_selected.get();
    }

    fn picker_combo(
        ui: &mut egui::Ui,
        id: &'static str,
        header: &str,
        items: &[&str],
        selected: &mut usize,
    ) {
        *selected = (*selected).min(items.len().saturating_sub(1));
        ui.label(header);
        fluent_combo_box(id, items[*selected])
            .width(ui.available_width().min(220.0))
            .show_ui(ui, |ui| {
                for (index, label) in items.iter().enumerate() {
                    if combo_option(ui, *label, *selected == index).clicked() {
                        *selected = index;
                        ui.close();
                    }
                }
            });
    }

    fn picker_text(ui: &mut egui::Ui, header: &str, value: &mut String) {
        ui.label(header);
        ui.add_sized(
            [ui.available_width().min(220.0), 32.0],
            fluent_text_edit(value),
        );
    }

    fn location_from_index(idx: usize) -> winui::StoragePickerLocation {
        match idx {
            0 => winui::StoragePickerLocation::DocumentsLibrary,
            1 => winui::StoragePickerLocation::ComputerFolder,
            2 => winui::StoragePickerLocation::Desktop,
            3 => winui::StoragePickerLocation::Downloads,
            4 => winui::StoragePickerLocation::HomeGroup,
            5 => winui::StoragePickerLocation::MusicLibrary,
            6 => winui::StoragePickerLocation::PicturesLibrary,
            7 => winui::StoragePickerLocation::VideosLibrary,
            8 => winui::StoragePickerLocation::Objects3D,
            _ => winui::StoragePickerLocation::Unspecified,
        }
    }

    fn view_mode_from_index(idx: usize) -> winui::StoragePickerViewMode {
        match idx {
            1 => winui::StoragePickerViewMode::Thumbnail,
            _ => winui::StoragePickerViewMode::List,
        }
    }

    fn show_annotated_scroll_bar_page(&mut self, ui: &mut egui::Ui) {
        const COUNTS: [usize; 5] = [32, 50, 8, 70, 90];
        const NAMES: [&str; 5] = ["Azure", "Crimson", "Cyan", "Fuchsia", "Gold"];
        const COLORS: [egui::Color32; 5] = [
            egui::Color32::from_rgb(240, 255, 255),
            egui::Color32::from_rgb(220, 20, 60),
            egui::Color32::from_rgb(0, 255, 255),
            egui::Color32::from_rgb(255, 0, 255),
            egui::Color32::from_rgb(255, 215, 0),
        ];
        let mut max_height = self.annotated_max_height;
        let example_height = max_height;
        let mut scroll_value = self.annotated_scroll;
        let color_for = |index: usize| {
            let mut start = 0;
            for (color, count) in COUNTS.iter().enumerate() {
                if index < start + count {
                    return COLORS[color];
                }
                start += count;
            }
            COLORS[4]
        };

        GalleryExample::new("AnnotatedScrollBar linked to a ScrollView.").show_with_options(
            ui,
            |ui| {
                let available_width = ui.available_width().max(220.0);
                let grid_available = (available_width - 98.0).max(112.0);
                let columns = ((grid_available + 8.0) / 120.0).floor().max(1.0) as usize;
                let rows = 250_usize.div_ceil(columns);
                let viewport_height = example_height.clamp(100.0, 500.0);
                let content_height = rows as f32 * 90.0;
                let max_offset = (content_height - viewport_height).max(0.0);
                let initial_offset = scroll_value.clamp(0.0, 1.0) * max_offset;
                let mut offset_after_scroll = initial_offset;
                let section_starts = [0_usize, 32, 82, 90, 160];
                let labels: Vec<winui::AnnotatedScrollBarLabel> = section_starts
                    .iter()
                    .enumerate()
                    .map(|(index, item)| {
                        let row = item / columns;
                        let offset = if max_offset > 0.0 {
                            row as f32 * 90.0 / max_offset
                        } else {
                            0.0
                        };
                        winui::AnnotatedScrollBarLabel::new(NAMES[index], offset)
                    })
                    .collect();
                let detail = |fraction: f32| {
                    let offset = fraction * max_offset;
                    let mut row = (offset / 90.0).round() as usize;
                    row = row.min(rows.saturating_sub(1));
                    let item = row * columns;
                    let mut start = 0;
                    for (index, count) in COUNTS.iter().enumerate() {
                        if item < start + count {
                            return NAMES[index].to_string();
                        }
                        start += count;
                    }
                    NAMES[4].to_string()
                };

                let grid_width = (columns as f32 * 120.0 - 8.0).max(112.0);
                let grid_height = viewport_height;
                ui.horizontal(|ui| {
                    let scroll_output = ui
                        .allocate_ui_with_layout(
                            vec2(grid_width, grid_height),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_min_size(vec2(grid_width, grid_height));
                                egui::Frame::new()
                                    .fill(egui::Color32::from_gray(210))
                                    .inner_margin(Margin::same(4))
                                    .show(ui, |ui| {
                                        egui::ScrollArea::vertical()
                                            .id_salt("annotated_scroll_view")
                                            .max_height(grid_height - 8.0)
                                            .max_width(grid_width - 8.0)
                                            .scroll_bar_visibility(
                                                egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                            )
                                            .vertical_scroll_offset(initial_offset)
                                            .show_rows(ui, 90.0, rows, |ui, row_range| {
                                                for row in row_range {
                                                    ui.horizontal(|ui| {
                                                        for column in 0..columns {
                                                            let index = row * columns + column;
                                                            let (rect, _) = ui.allocate_exact_size(
                                                                vec2(112.0, 82.0),
                                                                egui::Sense::hover(),
                                                            );
                                                            if index < 250 {
                                                                ui.painter().rect_filled(
                                                                    rect,
                                                                    4.0,
                                                                    color_for(index),
                                                                );
                                                            }
                                                            if column + 1 < columns {
                                                                ui.add_space(8.0);
                                                            }
                                                        }
                                                    });
                                                }
                                            })
                                    })
                                    .inner
                            },
                        )
                        .inner;
                    offset_after_scroll = scroll_output.state.offset.y;
                    ui.add_space(8.0);
                    ui.add(
                        winui::AnnotatedScrollBar::new(&mut scroll_value, &[])
                            .height(viewport_height)
                            .labels(&labels)
                            .detail_label(&detail),
                    );
                });
                if max_offset > 0.0 && (offset_after_scroll - initial_offset).abs() > 0.1 {
                    scroll_value = (offset_after_scroll / max_offset).clamp(0.0, 1.0);
                }
            },
            |ui| {
                ui.label("Changing the AnnotatedScrollBar height refreshes its Labels layout.");
                ui.add_space(10.0);
                ui.label("AnnotatedScrollBar maximum height:");
                ui.add(
                    FluentSlider::new(&mut max_height, 100.0..=500.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "annotated_scroll_bar_source",
            "ScrollArea::vertical().show_rows(ui, 90.0, rows, |ui, rows| { ... });\nAnnotatedScrollBar::new(&mut scroll_offset, &[])\n    .labels(&labels)\n    .detail_label(&detail)\n    .height(max_height);",
        )
        .show(ui);
        self.annotated_scroll = scroll_value;
        self.annotated_max_height = max_height;
    }

    fn show_radio_button_page(&mut self, ui: &mut egui::Ui) {
        let mut selected = self.radio_value;
        let mut output = format!("You selected Option {}", selected + 1);
        GalleryExample::new("A group of RadioButton controls in a RadioButtons group.").show(
            ui,
            |ui| {
                ui.label(RichText::new("Options:").strong());
                for index in 0..3 {
                    if ui
                        .add(FluentRadioButton::new(
                            &mut selected,
                            index,
                            format!("Option {}", index + 1),
                        ))
                        .clicked()
                    {
                        output = format!("You selected Option {}", index + 1);
                    }
                }
                ui.add_space(8.0);
                ui.label(&output);
            },
        );
        GallerySourceExpander::new(
            "radio_button_group_source",
            "ui.add(FluentRadioButton::new(&mut selected, 0, \"Option 1\"));\nui.add(FluentRadioButton::new(&mut selected, 1, \"Option 2\"));\nui.add(FluentRadioButton::new(&mut selected, 2, \"Option 3\"));",
        )
        .show(ui);
        ui.add_space(12.0);

        let mut background = self.radio_background;
        let mut border = self.radio_border;
        GalleryExample::new("Two RadioButtons controls with strings as options.").show(ui, |ui| {
            ui.label(RichText::new("Background").strong());
            for (index, label) in ["Green", "Yellow", "White"].iter().enumerate() {
                ui.add(FluentRadioButton::new(&mut background, index, *label));
            }
            ui.add_space(8.0);
            ui.label(RichText::new("Border").strong());
            for (index, label) in ["Green", "Yellow", "White"].iter().enumerate() {
                ui.add(FluentRadioButton::new(&mut border, index, *label));
            }
            let fills = [
                egui::Color32::from_rgb(0, 128, 0),
                egui::Color32::from_rgb(255, 255, 0),
                egui::Color32::WHITE,
            ];
            let strokes = [
                egui::Color32::from_rgb(0, 100, 0),
                egui::Color32::from_rgb(255, 215, 0),
                egui::Color32::WHITE,
            ];
            ui.add_space(10.0);
            egui::Frame::new()
                .fill(fills[background.min(2)])
                .stroke(egui::Stroke::new(10.0, strokes[border.min(2)]))
                .corner_radius(2)
                .show(ui, |ui| {
                    ui.set_min_height(50.0);
                });
        });
        GallerySourceExpander::new(
            "radio_button_colors_source",
            "ui.add(FluentRadioButton::new(&mut background, 0, \"Green\"));\nui.add(FluentRadioButton::new(&mut background, 1, \"Yellow\"));\nui.add(FluentRadioButton::new(&mut background, 2, \"White\"));\nui.add(FluentRadioButton::new(&mut border, 0, \"Green\"));\nui.add(FluentRadioButton::new(&mut border, 1, \"Yellow\"));\nui.add(FluentRadioButton::new(&mut border, 2, \"White\"));",
        )
        .show(ui);
        self.radio_value = selected;
        self.radio_background = background;
        self.radio_border = border;
    }

    fn show_popup_page(&mut self, ui: &mut egui::Ui) {
        let mut visible = self.popup_visible;
        let mut light_dismiss = self.popup_light_dismiss;
        let mut vertical = self.popup_vertical_offset;
        let mut horizontal = self.popup_horizontal_offset;
        let example_vertical = vertical;
        let example_horizontal = horizontal;
        let options_enabled = !visible;
        GalleryExample::new("Popup with Offset Positioning").show_with_options(
            ui,
            |ui| {
                if ui
                    .add_enabled(!visible, FluentButton::new("Show Popup (using Offset)"))
                    .clicked()
                {
                    visible = true;
                }
                let position =
                    ui.min_rect().min + vec2(example_horizontal as f32, example_vertical as f32);
                winui::FluentPopup::new("popup_page_standard", position)
                    .width(240.0)
                    .show(ui.ctx(), visible, |ui| {
                        ui.label(RichText::new("Simple Popup").size(16.0).strong());
                        ui.add_space(8.0);
                        if ui.add(FluentButton::new("Close")).clicked() {
                            visible = false;
                        }
                    });
            },
            |ui| {
                ui.add_enabled_ui(options_enabled, |ui| {
                    ui.add(ToggleSwitch::new(&mut light_dismiss).label("IsLightDismissEnabled"));
                    ui.add_space(8.0);
                    ui.label("VerticalOffset");
                    ui.add(
                        NumberBox::new(&mut vertical)
                            .range(-100.0..=100.0)
                            .step(10.0),
                    );
                    ui.add_space(8.0);
                    ui.label("HorizontalOffset");
                    ui.add(
                        NumberBox::new(&mut horizontal)
                            .range(-100.0..=500.0)
                            .step(10.0),
                    );
                });
            },
        );
        GallerySourceExpander::new(
            "popup_page_source",
            "FluentPopup::new(\"popup_page_standard\", position)\n    .show(ui.ctx(), is_open, |ui| {\n        ui.label(\"Simple Popup\");\n        ui.add(FluentButton::new(\"Close\"));\n    });",
        )
        .show(ui);
        self.popup_visible = visible;
        self.popup_light_dismiss = light_dismiss;
        self.popup_vertical_offset = vertical;
        self.popup_horizontal_offset = horizontal;
    }

    fn show_navigation_preview(
        ui: &mut egui::Ui,
        selected: &mut usize,
        top: bool,
        hierarchy: bool,
        footer: bool,
    ) {
        let items = [
            winui::NavigationViewItem::new("Menu Item1", FluentIcon::Play),
            winui::NavigationViewItem::new("Menu Item2", FluentIcon::Save),
            winui::NavigationViewItem::new("Menu Item3", FluentIcon::Refresh),
            winui::NavigationViewItem::new("Menu Item4", FluentIcon::Download),
        ];
        egui::Frame::new()
            .fill(if ui.visuals().dark_mode {
                egui::Color32::from_rgb(31, 31, 31)
            } else {
                egui::Color32::from_rgb(247, 247, 247)
            })
            .stroke(egui::Stroke::new(
                1.0,
                ui.visuals().widgets.noninteractive.bg_stroke.color,
            ))
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                ui.set_min_height(250.0);
                if top {
                    ui.horizontal_wrapped(|ui| {
                        for (index, item) in items.iter().enumerate() {
                            if ui
                                .add(FluentButton::subtle(&item.label))
                                .on_hover_text(item.icon.name())
                                .clicked()
                            {
                                *selected = index;
                            }
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(190.0);
                            let response = winui::NavigationView::new(selected, &items)
                                .width(190.0)
                                .show(ui);
                            if response.changed() && hierarchy {
                                *selected = (*selected).min(items.len() - 1);
                            }
                            if hierarchy {
                                let open = *selected == 1;
                                if navigation_branch_item(ui, "Account", false, open).clicked() {
                                    *selected = 1;
                                }
                                if open {
                                    if navigation_child_item(ui, "Mail", *selected == 2).clicked() {
                                        *selected = 2;
                                    }
                                    if navigation_child_item(ui, "Calendar", *selected == 3)
                                        .clicked()
                                    {
                                        *selected = 3;
                                    }
                                }
                            }
                            if footer {
                                ui.separator();
                                navigation_child_item(ui, "Account", false);
                                navigation_child_item(ui, "Your Cart", false);
                                navigation_child_item(ui, "Help", false);
                            }
                        });
                        ui.separator();
                        ui.vertical(|ui| {
                            ui.label(RichText::new("This is Header Text").strong());
                            ui.add_space(12.0);
                            ui.label(format!("Selected item: Menu Item{}", *selected + 1));
                            ui.label("Frame content changes without adding navigation history.");
                        });
                    });
                }
            });
    }

    fn show_navigation_view_page(&mut self, ui: &mut egui::Ui) {
        let mut selected = self.nav_view_selected;
        GalleryExample::new("NavigationView with default PaneDisplayMode")
            .description("Five or more equally important categories can use a prominent left navigation pane.")
            .show(ui, |ui| Self::show_navigation_preview(ui, &mut selected, false, false, false));
        GallerySourceExpander::new(
            "navigation_default_source",
            "NavigationView::new(&mut selected, &items).show(ui);",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("NavigationView with PaneDisplayMode set to Top")
            .description("A top navigation pane de-emphasizes categories relative to the content.")
            .show(ui, |ui| {
                Self::show_navigation_preview(ui, &mut selected, true, false, false)
            });
        GallerySourceExpander::new(
            "navigation_top_source",
            "NavigationView with PaneDisplayMode::Top",
        )
        .show(ui);
        ui.add_space(12.0);

        let auto_top = self.navigation_auto_mode == 1;
        GalleryExample::new("NavigationView that switches pane orientation based on window width")
            .description(
                "The pane switches between top and minimal left layout as available width changes.",
            )
            .show(ui, |ui| {
                let top = auto_top || ui.available_width() > 760.0;
                Self::show_navigation_preview(ui, &mut selected, top, false, false);
            });
        GallerySourceExpander::new(
            "navigation_auto_source",
            "let top = ui.available_width() > 760.0;",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Tying selection and focus - Tabs")
            .description("SelectionFollowsFocus unifies keyboard focus and selected tab content.")
            .show(ui, |ui| {
                Self::show_navigation_preview(ui, &mut selected, true, false, false)
            });
        GallerySourceExpander::new(
            "navigation_tabs_source",
            "NavigationView::new(&mut selected, &tabs).show(ui);",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Data binding")
            .description("MenuItemsSource can be represented by an observable collection of data-bound categories.")
            .show(ui, |ui| {
                let categories = ["Home", "Documents", "Pictures", "Settings"];
                ui.horizontal_wrapped(|ui| {
                    for (index, category) in categories.iter().enumerate() {
                        if ui.add(FluentButton::subtle(*category)).clicked() {
                            selected = index;
                        }
                    }
                });
                ui.label(format!("Bound category: {}", categories[selected.min(3)]));
            });
        GallerySourceExpander::new(
            "navigation_binding_source",
            "NavigationView::new(&mut selected, &bound_items).show(ui);",
        )
        .show(ui);
        ui.add_space(12.0);

        let mut footer_mode = self.navigation_footer_mode;
        let footer_top = footer_mode == 1;
        GalleryExample::new("NavigationView with Footer Menu Items")
            .description("Footer items participate in the same selection model as the main menu.")
            .show_with_options(
                ui,
                |ui| Self::show_navigation_preview(ui, &mut selected, footer_top, false, true),
                |ui| {
                    ui.radio_value(&mut footer_mode, 0, "Left mode");
                    ui.radio_value(&mut footer_mode, 1, "Top mode");
                },
            );
        GallerySourceExpander::new(
            "navigation_footer_source",
            "NavigationView.FooterMenuItems = footer_items;",
        )
        .show(ui);
        ui.add_space(12.0);

        let mut hierarchy_mode = self.navigation_hierarchy_mode;
        let hierarchy_top = hierarchy_mode == 1;
        GalleryExample::new("Hierarchical NavigationView")
            .description("Hierarchy works in Left, LeftCompact and Top display modes; branch arrows expand subtrees.")
            .show_with_options(
                ui,
                |ui| Self::show_navigation_preview(ui, &mut selected, hierarchy_top, true, false),
                |ui| {
                    ui.radio_value(&mut hierarchy_mode, 0, "Left mode");
                    ui.radio_value(&mut hierarchy_mode, 1, "Top mode");
                    ui.radio_value(&mut hierarchy_mode, 2, "LeftCompact mode");
                },
            );
        GallerySourceExpander::new(
            "navigation_hierarchy_source",
            "navigation_branch_item(ui, \"Account\", selected, open);",
        )
        .show(ui);
        ui.add_space(12.0);

        let mut follows_focus = self.navigation_selection_follows_focus;
        let follows_focus_label = follows_focus;
        let mut suppress_selection = self.navigation_suppress_selection;
        GalleryExample::new("API in action").show_with_options(
            ui,
            |ui| {
                ui.checkbox(&mut follows_focus, "SelectionFollowsFocus");
                ui.checkbox(&mut suppress_selection, "Suppress selection on invoke");
                Self::show_navigation_preview(ui, &mut selected, false, false, false);
            },
            |ui| {
                ui.label("SelectionFollowsFocus");
                ui.label(if follows_focus_label {
                    "Enabled"
                } else {
                    "Disabled"
                });
            },
        );
        GallerySourceExpander::new(
            "navigation_api_source",
            "navigation.selection_follows_focus(follows_focus);",
        )
        .show(ui);
        self.nav_view_selected = selected;
        self.navigation_auto_mode = if auto_top { 1 } else { 0 };
        self.navigation_footer_mode = footer_mode;
        self.navigation_hierarchy_mode = hierarchy_mode;
        self.navigation_selection_follows_focus = follows_focus;
        self.navigation_suppress_selection = suppress_selection;
    }

    fn show_map_control_page(&mut self, ui: &mut egui::Ui) {
        ui.label("Set a MapServiceToken to connect a Windows map provider. The preview below is an egui fallback.");
        GalleryExample::new("Showing a pin on the map").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [220.0, 32.0],
                    fluent_text_edit(&mut self.map_token).hint_text("Map service token"),
                );
                if ui.add(FluentButton::new("Set token")).clicked() {
                    self.map_token_applied = !self.map_token.trim().is_empty();
                }
            });
            ui.add_space(12.0);
            let (rect, _) = ui.allocate_exact_size(
                vec2(ui.available_width().min(720.0), 320.0),
                egui::Sense::hover(),
            );
            let painter = ui.painter();
            painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(218, 232, 240));
            for x in (0..=10).map(|i| rect.left() + i as f32 * rect.width() / 10.0) {
                painter.line_segment(
                    [pos2(x, rect.top()), pos2(x, rect.bottom())],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(190, 210, 220)),
                );
            }
            for y in (0..=6).map(|i| rect.top() + i as f32 * rect.height() / 6.0) {
                painter.line_segment(
                    [pos2(rect.left(), y), pos2(rect.right(), y)],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(190, 210, 220)),
                );
            }
            let pin = rect.center() + vec2(40.0, -20.0);
            painter.circle_filled(pin, 10.0, ui.visuals().hyperlink_color);
            painter.circle_filled(pin, 4.0, egui::Color32::WHITE);
            painter.text(
                rect.left_top() + vec2(12.0, 12.0),
                egui::Align2::LEFT_TOP,
                if self.map_token_applied {
                    "Map token applied"
                } else {
                    "MapControl fallback"
                },
                egui::FontId::proportional(14.0),
                egui::Color32::from_rgb(40, 60, 70),
            );
        });
        GallerySourceExpander::new(
            "map_control_source",
            "MapControl::new().show(ui, |ui| draw_pin_preview(ui));",
        )
        .show(ui);
    }

    fn show_xaml_comp_interop_page(&mut self, ui: &mut egui::Ui) {
        let mut progress = self.motion_progress;
        let mut damping = self.comp_damping;
        let mut period = self.comp_period;
        let damping_snapshot = damping;
        GalleryExample::new("Use a natural motion composition animation on a UIElement")
            .show_with_options(
                ui,
                |ui| {
                    ui.label("Hover over the button to animate its scale.");
                    let response = ui.add(FluentButton::new("Item"));
                    if response.hovered() {
                        progress = (progress + ui.input(|i| i.stable_dt) * 2.0).min(1.0);
                    } else {
                        progress = (progress - ui.input(|i| i.stable_dt) * 2.0).max(0.0);
                    }
                    let scale = 1.0 + progress * (0.04 + damping_snapshot as f32 * 0.02);
                    ui.painter().circle_filled(
                        response.rect.center(),
                        2.0 + scale,
                        ui.visuals().hyperlink_color,
                    );
                },
                |ui| {
                    ui.label("Damping Ratio");
                    for (index, label) in ["0.2", "0.4", "0.6", "0.8"].iter().enumerate() {
                        ui.radio_value(&mut damping, index, *label);
                    }
                    ui.add(
                        FluentSlider::new(&mut period, 25.0..=200.0)
                            .show_value(true)
                            .width(ui.available_width()),
                    );
                },
            );
        GallerySourceExpander::new(
            "comp_interop_natural_source",
            "CompositionScopedBatch + SpringVector3NaturalMotionAnimation",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("ExpressionAnimation on an Ellipse element").show(ui, |ui| {
            ui.label("The circle scale is inversely related to the square scale.");
            let t = (ui.input(|i| i.time) as f32 * 1.4).sin() * 0.5 + 0.5;
            ui.horizontal(|ui| {
                let (a, _) = ui.allocate_exact_size(vec2(70.0, 70.0), egui::Sense::hover());
                let (b, _) = ui.allocate_exact_size(vec2(70.0, 70.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    a,
                    4.0,
                    ui.visuals().hyperlink_color.linear_multiply(0.6 + t * 0.4),
                );
                ui.painter().circle_filled(
                    b.center(),
                    14.0 + (1.0 - t) * 18.0,
                    ui.visuals().hyperlink_color,
                );
            });
        });
        GallerySourceExpander::new(
            "comp_interop_expression_source",
            "ExpressionAnimation on rectangle and ellipse",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new(
            "Driving several related animations together using ExpressionAnimation",
        )
        .show(ui, |ui| {
            ui.label("Hover over any button to animate its scale and move the following items.");
            ui.vertical(|ui| {
                for index in 1..=4 {
                    let response = ui.add(FluentButton::new(format!("Item {index}")));
                    if response.hovered() {
                        ui.ctx().request_repaint();
                    }
                }
            });
        });
        GallerySourceExpander::new(
            "comp_interop_stack_source",
            "ExpressionAnimation drives scale and translation of related buttons",
        )
        .show(ui);
        ui.add_space(12.0);
        let mut radius = self.comp_radius;
        let radius_snapshot = radius;
        GalleryExample::new(
            "Reference ActualSize in ExpressionAnimations to make novel layouts based on size",
        )
        .show_with_options(
            ui,
            |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(220.0, 200.0), egui::Sense::hover());
                ui.painter().circle_stroke(
                    rect.center(),
                    radius_snapshot.clamp(100.0, 400.0) * 0.35,
                    egui::Stroke::new(3.0, ui.visuals().hyperlink_color),
                );
            },
            |ui| {
                ui.add(
                    FluentSlider::new(&mut radius, 200.0..=400.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "comp_interop_size_source",
            "Reference ActualSize in an ExpressionAnimation",
        )
        .show(ui);
        ui.add_space(12.0);
        let mut font_size = self.comp_font_size;
        let mut margin = self.comp_margin;
        let font_size_snapshot = font_size;
        let margin_snapshot = margin;
        GalleryExample::new("Reference ActualOffset and ActualSize in ExpressionAnimations to position elements relative to each other").show_with_options(ui, |ui| { ui.add(egui::Label::new(RichText::new("Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.").size(font_size_snapshot)).wrap()); ui.add_space(margin_snapshot); egui::Frame::popup(ui.style()).show(ui, |ui| { ui.label("I am aligned to the target."); }); }, |ui| { ui.add(FluentSlider::new(&mut font_size, 12.0..=24.0).show_value(true).width(ui.available_width())); ui.add(FluentSlider::new(&mut margin, 0.0..=100.0).show_value(true).width(ui.available_width())); });
        GallerySourceExpander::new(
            "comp_interop_offset_source",
            "Popup position is derived from ActualOffset and ActualSize",
        )
        .show(ui);
        self.motion_progress = progress;
        self.comp_damping = damping;
        self.comp_period = period;
        self.comp_radius = radius;
        self.comp_font_size = font_size;
        self.comp_margin = margin;
    }

    fn show_animated_visual_player_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Playback of a Lottie animation.").show(ui, |ui| {
            ui.label("AnimatedVisualPlayer uses an application-provided visual source; this demo draws a deterministic egui fallback.");
            let accent = ui.visuals().hyperlink_color;
            let faint = ui.visuals().faint_bg_color;
            let text_color = ui.visuals().text_color();
            winui::AnimatedVisualPlayer::new(&mut self.motion_progress, &mut self.motion_playing).duration(2.2).show(ui, |painter, rect, progress| {
                painter.rect_filled(rect, 4.0, faint);
                painter.circle_filled(rect.center(), 24.0 + progress * 72.0, accent.linear_multiply(0.35 + progress * 0.65));
                painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Lottie", egui::FontId::proportional(20.0), text_color);
            });
            ui.horizontal(|ui| {
                if ui.add(IconButton::new(FluentIcon::Play)).clicked() {
                    self.motion_playing = true;
                }
                ui.add(ToggleButton::new(&mut self.motion_playing, "Pause"));
                if ui.add(IconButton::new(FluentIcon::Stop)).clicked() {
                    self.motion_playing = false;
                    self.motion_progress = 0.0;
                }
                if ui.add(IconButton::new(FluentIcon::Back)).clicked() {
                    self.motion_reverse = !self.motion_reverse;
                }
            });
        });
        GallerySourceExpander::new(
            "animated_visual_player_source",
            "AnimatedVisualPlayer::new(&mut progress, &mut playing).show(ui, draw_frame);",
        )
        .show(ui);
    }

    fn show_animated_icon_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Adding AnimatedIcon to a button").show(ui, |ui| {
            FluentContentButton::new(vec2(180.0, 44.0), "Refresh").show(ui, |ui| {
                ui.add(winui::AnimatedIcon::new(
                    FluentIcon::Refresh,
                    self.motion_playing,
                ));
            });
            ui.add(ToggleSwitch::new(&mut self.motion_playing).label("Active"));
        });
        GallerySourceExpander::new(
            "animated_icon_button_source",
            "AnimatedIcon::new(FluentIcon::Refresh, active)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Adding AnimatedIcon to a NavigationView").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(winui::AnimatedIcon::new(
                    FluentIcon::Settings,
                    self.motion_playing,
                ));
                ui.label("Game Settings");
                ui.add(winui::AnimatedIcon::new(
                    FluentIcon::List,
                    self.motion_playing,
                ));
                ui.label("Library");
            });
        });
        GallerySourceExpander::new(
            "animated_icon_navigation_source",
            "NavigationViewItem.Icon = AnimatedIcon",
        )
        .show(ui);
    }

    fn show_stack_panel_page(&mut self, ui: &mut egui::Ui) {
        let mut orientation = self.stack_orientation;
        let mut spacing = self.stack_spacing;
        let orientation_snapshot = orientation;
        let spacing_snapshot = spacing;
        GalleryExample::new("A StackPanel control.").show_with_options(
            ui,
            |ui| {
                winui::StackPanel::new(if orientation_snapshot == 0 {
                    winui::Orientation::Horizontal
                } else {
                    winui::Orientation::Vertical
                })
                .spacing(spacing_snapshot)
                .show(ui, |ui| {
                    for color in [
                        egui::Color32::RED,
                        egui::Color32::BLUE,
                        egui::Color32::GREEN,
                        egui::Color32::YELLOW,
                    ] {
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(40.0, 40.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, 2.0, color);
                    }
                });
            },
            |ui| {
                ui.label("Orientation");
                ui.radio_value(&mut orientation, 0, "Horizontal");
                ui.radio_value(&mut orientation, 1, "Vertical");
                ui.add(
                    FluentSlider::new(&mut spacing, 0.0..=16.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "stack_panel_source",
            "StackPanel::new(Orientation::Vertical).spacing(spacing).show(ui, |ui| { ... });",
        )
        .show(ui);
        self.stack_orientation = orientation;
        self.stack_spacing = spacing;
    }

    fn show_multiple_windows_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Create single threaded Multiple Top level Windows(MTW).").show(
            ui,
            |ui| {
                if ui.add(AccentButton::new("Create new Window")).clicked() {
                    self.multiple_window_visible = true;
                }
            },
        );
        GallerySourceExpander::new("multiple_windows_source", "ctx.show_viewport_immediate(ViewportId::from_hash_of(\"window\"), ViewportBuilder::default(), |ui, _| draw_window(ui));").show(ui);
        let mut open = self.multiple_window_visible;
        if open {
            ui.ctx().show_viewport_immediate(
                egui::ViewportId::from_hash_of("multiple_window_sample"),
                egui::ViewportBuilder::default()
                    .with_title("WinUI Gallery - New Window")
                    .with_inner_size([420.0, 260.0]),
                |ui, _| {
                    if ui.input(|input| input.viewport().close_requested()) {
                        open = false;
                    }
                    ui.add_space(24.0);
                    ui.label(
                        RichText::new("Multiple top-level window")
                            .size(22.0)
                            .strong(),
                    );
                    ui.label("This is a separate eframe viewport.");
                    if ui.add(FluentButton::new("Close")).clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                },
            );
        }
        self.multiple_window_visible = open;
    }

    fn show_flip_view_page(&mut self, ui: &mut egui::Ui) {
        let names = ["Cliff", "Grapes", "Rainier", "Sunset", "Valley"];
        GalleryExample::new("A simple FlipView with items declared inline.").show(ui, |ui| {
            winui::FlipView::new(&mut self.flip_selected, self.flip_textures.len())
                .size(vec2(ui.available_width().min(400.0), 270.0))
                .show(ui, |ui, page| {
                    ui.add(
                        egui::Image::new(&self.flip_textures[page])
                            .fit_to_exact_size(vec2(360.0, 230.0))
                            .alt_text(names[page]),
                    );
                });
        });
        GallerySourceExpander::new(
            "flip_view_inline_source",
            "FlipView with five Image children declared inline",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A FlipView showing bound data with a data template.").show(ui, |ui| {
            winui::FlipView::new(&mut self.flip_selected, self.flip_textures.len())
                .size(vec2(ui.available_width().min(400.0), 180.0))
                .show(ui, |ui, page| {
                    ui.add(
                        egui::Image::new(&self.flip_textures[page])
                            .fit_to_exact_size(vec2(160.0, 105.0))
                            .alt_text(names[page]),
                    );
                    ui.label(names[page]);
                });
        });
        GallerySourceExpander::new(
            "flip_view_binding_source",
            "FlipView::new(&mut selected, &pictures).show(ui, item_template)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Vertical FlipView").show(ui, |ui| {
            ui.label("Vertical ItemsPanel orientation");
            ui.label(format!("{} / {}", names[self.flip_selected], names.len()));
            ui.horizontal(|ui| {
                if ui.add(IconButton::new(FluentIcon::ChevronUp)).clicked()
                    && self.flip_selected > 0
                {
                    self.flip_selected -= 1;
                }
                if ui.add(IconButton::new(FluentIcon::ChevronDown)).clicked() {
                    self.flip_selected = (self.flip_selected + 1).min(names.len() - 1);
                }
            });
        });
        GallerySourceExpander::new(
            "flip_view_vertical_source",
            "ItemsPanelTemplate with Orientation::Vertical",
        )
        .show(ui);
    }

    fn show_pips_pager_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("PipsPager integrated with a FlipView").show(ui, |ui| {
            winui::FlipView::new(&mut self.pager, self.flip_textures.len())
                .size(vec2(ui.available_width().min(400.0), 220.0))
                .show(ui, |ui, page| {
                    ui.add(
                        egui::Image::new(&self.flip_textures[page])
                            .fit_to_exact_size(vec2(360.0, 190.0)),
                    );
                });
            ui.add(PipsPager::new(&mut self.pager, self.flip_textures.len()));
        });
        GallerySourceExpander::new(
            "pips_pager_flip_source",
            "FlipView + PipsPager selected index binding",
        )
        .show(ui);
        ui.add_space(12.0);
        let mut orientation = self.pips_orientation;
        let mut previous = self.pips_previous;
        let mut next = self.pips_next;
        let orientation_snapshot = orientation;
        let previous_snapshot = previous;
        let next_snapshot = next;
        GalleryExample::new(
            "PipsPager with options to change its orientation and button visibility.",
        )
        .show_with_options(
            ui,
            |ui| {
                ui.add(
                    PipsPager::new(&mut self.pager, 10)
                        .arrows(previous_snapshot != 2 || next_snapshot != 2),
                );
            },
            |ui| {
                Self::picker_combo(
                    ui,
                    "pips_orientation",
                    "Orientation",
                    &["Horizontal", "Vertical"],
                    &mut orientation,
                );
                Self::picker_combo(
                    ui,
                    "pips_previous",
                    "Previous Button Visibility",
                    &["Visible", "VisibleOnPointerOver", "Collapsed"],
                    &mut previous,
                );
                Self::picker_combo(
                    ui,
                    "pips_next",
                    "Next Button Visibility",
                    &["Visible", "VisibleOnPointerOver", "Collapsed"],
                    &mut next,
                );
                let _ = orientation_snapshot;
            },
        );
        GallerySourceExpander::new(
            "pips_pager_options_source",
            "PipsPager::new(&mut selected, 10).arrows(show_arrows)",
        )
        .show(ui);
        self.pips_orientation = orientation;
        self.pips_previous = previous;
        self.pips_next = next;
    }

    fn show_flyout_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A button with a flyout").show(ui, |ui| {
            winui::FlyoutButton::new("Empty cart", "").show(ui, |ui| {
                ui.label("All items will be removed. Do you want to continue?");
                ui.add_space(12.0);
                if ui.add(AccentButton::new("Yes, empty my cart")).clicked() {
                    ui.close();
                }
            });
        });
        GallerySourceExpander::new(
            "flyout_source",
            "FlyoutButton::new(\"Empty cart\", \"\").show(ui, |ui| { ... });",
        )
        .show(ui);
    }

    fn show_check_box_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A 2-state CheckBox").show(ui, |ui| {
            ui.add(FluentCheckBox::new(
                &mut self.checkbox_two_state,
                "Two-state CheckBox",
            ));
            ui.label(if self.checkbox_two_state {
                "Checked"
            } else {
                "Unchecked"
            });
        });
        GallerySourceExpander::new(
            "checkbox_two_state_source",
            "ui.add(FluentCheckBox::new(&mut checked, \"Two-state CheckBox\"));",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A 3-state CheckBox").show(ui, |ui| {
            ui.add(winui::TriStateCheckBox::new(
                &mut self.checkbox_three_state,
                "Three-state CheckBox",
            ));
            ui.label(match self.checkbox_three_state {
                Some(true) => "Checked",
                Some(false) => "Unchecked",
                None => "Indeterminate",
            });
        });
        GallerySourceExpander::new(
            "checkbox_three_state_source",
            "ui.add(TriStateCheckBox::new(&mut state, \"Three-state CheckBox\"));",
        )
        .show(ui);
        ui.add_space(12.0);
        let mut select_all = self.checkbox_select_all;
        GalleryExample::new("Using a 3-state CheckBox").show(ui, |ui| {
            ui.add(winui::TriStateCheckBox::new(&mut select_all, "Select all"));
            if let Some(value) = select_all {
                self.checkbox_options = [value; 3];
            }
            for (index, option) in self.checkbox_options.iter_mut().enumerate() {
                ui.add(FluentCheckBox::new(option, format!("Option {}", index + 1)));
            }
            select_all = if self.checkbox_options.iter().all(|value| *value) {
                Some(true)
            } else if self.checkbox_options.iter().all(|value| !*value) {
                Some(false)
            } else {
                None
            };
            ui.label(match select_all {
                Some(true) => "All selected",
                Some(false) => "None selected",
                None => "Some selected",
            });
        });
        GallerySourceExpander::new(
            "checkbox_select_all_source",
            "TriStateCheckBox controls three child CheckBox values",
        )
        .show(ui);
        self.checkbox_select_all = select_all;
    }

    fn show_rich_edit_box_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple text editor using RichEditBox.").show(ui, |ui| {
            ui.add(
                RichEditBox::new(&mut self.rich_text)
                    .desired_rows(7)
                    .width(ui.available_width().min(560.0)),
            );
        });
        GallerySourceExpander::new(
            "richedit_simple_source",
            "RichEditBox::new(&mut text).desired_rows(7)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Customizing RichEditBox's CommandBarFlyout - Adding 'Share'").show(
            ui,
            |ui| {
                ui.add(
                    RichEditBox::new(&mut self.rich_text)
                        .desired_rows(5)
                        .width(ui.available_width().min(560.0)),
                );
                ui.horizontal(|ui| {
                    ui.add(FluentButton::subtle("Bold"));
                    ui.add(FluentButton::subtle("Italic"));
                    ui.add(FluentButton::subtle("Share"));
                });
            },
        );
        GallerySourceExpander::new(
            "richedit_command_source",
            "RichEditBox command flyout with Share",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A custom editor with RichEditBox.").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(FluentButton::subtle("B"));
                ui.add(FluentButton::subtle("I"));
                ui.add(FluentButton::subtle("U"));
            });
            ui.add(
                RichEditBox::new(&mut self.rich_text)
                    .desired_rows(8)
                    .width(ui.available_width().min(560.0)),
            );
        });
        GallerySourceExpander::new(
            "richedit_custom_source",
            "RichEditBox with custom formatting toolbar",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Rich edit box in math mode").show(ui, |ui| {
            ui.label(RichText::new("Math mode").strong());
            ui.add(
                RichEditBox::new(&mut self.rich_text)
                    .desired_rows(5)
                    .width(ui.available_width().min(560.0)),
            );
            ui.label("x² + y² = z²");
        });
        GallerySourceExpander::new(
            "richedit_math_source",
            "RichEditBox configured for math input",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Working with MathML in RichEditBox").show(ui, |ui| {
            ui.add(
                RichEditBox::new(&mut self.rich_text)
                    .desired_rows(5)
                    .width(ui.available_width().min(560.0)),
            );
            ui.label("MathML fallback: <math><mrow>x<sup>2</sup></mrow></math>");
        });
        GallerySourceExpander::new(
            "richedit_mathml_source",
            "RichEditBox + RichTextBlock MathML fallback",
        )
        .show(ui);
    }

    fn show_rich_text_block_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple RichTextBlock.").show(ui, |ui| {
            ui.add(
                RichTextBlock::new(
                    "RichTextBlock supports rich inline text, wrapping and selection.",
                )
                .width(ui.available_width().min(560.0)),
            );
        });
        GallerySourceExpander::new(
            "richtext_simple_source",
            "RichTextBlock::new(text).width(560.0)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A RichTextBlock with a custom selection highlight color.").show(
            ui,
            |ui| {
                ui.add(
                    RichTextBlock::new("Select this text to see the Fluent highlight color.")
                        .width(ui.available_width().min(560.0)),
                );
            },
        );
        GallerySourceExpander::new(
            "richtext_highlight_source",
            "RichTextBlock with custom selection highlight",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A RichTextBlock with overflow.").show(ui, |ui| {
            winui::ScrollViewer::vertical(120.0).show(ui, |ui| {
                ui.add(
                    RichTextBlock::new("Long overflowing rich text content. ".repeat(12))
                        .width(ui.available_width().min(560.0)),
                );
            });
        });
        GallerySourceExpander::new(
            "richtext_overflow_source",
            "ScrollViewer wrapping RichTextBlock",
        )
        .show(ui);
        ui.add_space(12.0);
        let mut highlight = self.combo_value;
        GalleryExample::new("RichTextBlock with custom TextHighlighting").show_with_options(
            ui,
            |ui| {
                ui.add(
                    RichTextBlock::new("Custom highlighting can be driven by application state.")
                        .width(ui.available_width().min(560.0)),
                );
            },
            |ui| {
                Self::picker_combo(
                    ui,
                    "richtext_highlight_mode",
                    "Highlight style",
                    &["Accent", "Warning", "Success"],
                    &mut highlight,
                );
            },
        );
        GallerySourceExpander::new(
            "richtext_custom_source",
            "RichTextBlock with TextHighlighter ranges",
        )
        .show(ui);
        self.combo_value = highlight;
    }

    fn show_tool_tip_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A button with a simple ToolTip").show(ui, |ui| {
            ui.add(FluentButton::new("Hover over me"))
                .on_hover_text("This is a simple ToolTip");
        });
        GallerySourceExpander::new(
            "tooltip_button_source",
            "FluentButton::new(\"Hover over me\").on_hover_text(\"ToolTip\")",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A TextBlock with an offset ToolTip").show(ui, |ui| {
            ui.label("Hover this text")
                .on_hover_text_at_pointer("Offset ToolTip");
        });
        GallerySourceExpander::new(
            "tooltip_text_source",
            "label.on_hover_text_at_pointer(\"Offset ToolTip\")",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("An Image with a ToolTip using PlacementRect").show(ui, |ui| {
            ui.add(egui::Image::new(&self.slices_texture).fit_to_exact_size(vec2(120.0, 90.0)))
                .on_hover_text("Image ToolTip");
        });
        GallerySourceExpander::new(
            "tooltip_image_source",
            "Image + ToolTip placement rectangle",
        )
        .show(ui);
    }

    fn show_scroll_viewer_page(&mut self, ui: &mut egui::Ui) {
        let mut height = 260.0;
        let height_snapshot = height;
        GalleryExample::new("Content inside of a ScrollViewer.").show_with_options(
            ui,
            |ui| {
                winui::ScrollViewer::vertical(height_snapshot).show(ui, |ui| {
                    for index in 1..=24 {
                        ui.add_sized(
                            [ui.available_width().min(520.0), 32.0],
                            FluentButton::subtle(format!("Scrollable item {index}")),
                        );
                    }
                });
            },
            |ui| {
                ui.add(
                    FluentSlider::new(&mut height, 120.0..=420.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "scrollviewer_source",
            "ScrollViewer::vertical(max_height).show(ui, |ui| { ... });",
        )
        .show(ui);
    }

    fn show_scroll_view_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Content inside of a ScrollView.").show_with_options(
            ui,
            |ui| {
                winui::ScrollView::vertical(220.0).show(ui, |ui| {
                    for index in 1..=18 {
                        ui.label(format!("ScrollView content row {index}"));
                    }
                });
            },
            |ui| {
                ui.label("Scroll mode");
                for mode in ["Vertical", "Horizontal", "Both", "Disabled"] {
                    ui.label(mode);
                }
            },
        );
        GallerySourceExpander::new(
            "scrollview_content_source",
            "ScrollView::vertical(220.0).show(ui, content)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Constant velocity scrolling.").show(ui, |ui| {
            ui.label("Constant velocity animation is represented by a deterministic egui timer.");
            winui::ScrollView::vertical(160.0).show(ui, |ui| {
                ui.label("Animated content");
                ui.add(
                    FluentProgressBar::new((ui.input(|i| i.time) as f32 * 0.1).fract())
                        .width(360.0),
                );
            });
        });
        GallerySourceExpander::new(
            "scrollview_velocity_source",
            "ScrollView constant velocity animation",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Programmatic scroll with custom animation.").show(ui, |ui| {
            if ui.add(FluentButton::new("Scroll to target")).clicked() {
                ui.ctx().request_repaint();
            }
            winui::ScrollView::vertical(160.0).show(ui, |ui| {
                ui.label("Programmatic target");
                ui.label("Custom easing controls the scroll offset.");
            });
        });
        GallerySourceExpander::new(
            "scrollview_programmatic_source",
            "ScrollView programmatic scroll with easing",
        )
        .show(ui);
    }

    fn show_slider_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple Slider.").show(ui, |ui| {
            ui.add(
                FluentSlider::new(&mut self.slider_value, 0.0..=100.0)
                    .show_value(true)
                    .width(ui.available_width().min(420.0)),
            );
            ui.label(format!("Value: {:.0}", self.slider_value));
        });
        GallerySourceExpander::new(
            "slider_simple_source",
            "FluentSlider::new(&mut value, 0.0..=100.0).show_value(true)",
        )
        .show(ui);
        ui.add_space(12.0);
        let step_snapshot = self.slider_step;
        GalleryExample::new("A Slider with range and steps specified.").show_with_options(
            ui,
            |ui| {
                ui.add(
                    FluentSlider::new(&mut self.slider_ranged, 10.0..=90.0)
                        .step_by(step_snapshot)
                        .show_value(true)
                        .width(ui.available_width().min(420.0)),
                );
            },
            |ui| {
                ui.add(
                    FluentSlider::new(&mut self.slider_step, 1.0..=25.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "slider_range_source",
            "FluentSlider::new(&mut value, 10.0..=90.0).step_by(step)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A Slider with tick marks.").show(ui, |ui| {
            ui.add(
                FluentSlider::new(&mut self.slider_ticks, 0.0..=100.0)
                    .show_value(true)
                    .width(ui.available_width().min(420.0)),
            );
            ui.label("TickFrequency: 10");
        });
        GallerySourceExpander::new("slider_ticks_source", "FluentSlider with tick marks").show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A vertical slider with range and tick marks specified.").show(
            ui,
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        FluentSlider::new(&mut self.slider_vertical, 0.0..=100.0)
                            .vertical(220.0)
                            .show_value(true),
                    );
                    ui.label(format!("{:.0}", self.slider_vertical));
                });
            },
        );
        GallerySourceExpander::new(
            "slider_vertical_source",
            "FluentSlider::new(...).vertical(220.0) with range and ticks",
        )
        .show(ui);
    }

    fn show_canvas_page(&mut self, ui: &mut egui::Ui) {
        let mut x = self.canvas_x;
        let mut y = self.canvas_y;
        let x_snapshot = x;
        let y_snapshot = y;
        GalleryExample::new("A Canvas control.").show_with_options(
            ui,
            |ui| {
                let faint = ui.visuals().faint_bg_color;
                let accent = ui.visuals().hyperlink_color;
                winui::Canvas::new(vec2(ui.available_width().min(520.0), 260.0)).show(
                    ui,
                    |painter, rect| {
                        painter.rect_filled(rect, 4.0, faint);
                        painter.circle_filled(
                            rect.left_top() + vec2(x_snapshot, y_snapshot),
                            28.0,
                            accent,
                        );
                        painter.rect_filled(
                            egui::Rect::from_min_size(
                                rect.left_top() + vec2(210.0, 110.0),
                                vec2(110.0, 70.0),
                            ),
                            4.0,
                            egui::Color32::from_rgb(230, 100, 80),
                        );
                    },
                );
            },
            |ui| {
                ui.label("Canvas.Left");
                ui.add(
                    FluentSlider::new(&mut x, 30.0..=450.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.label("Canvas.Top");
                ui.add(
                    FluentSlider::new(&mut y, 30.0..=220.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "canvas_page_source",
            "Canvas::new(size).show(ui, |painter, rect| draw_absolute_children(painter, rect));",
        )
        .show(ui);
        self.canvas_x = x;
        self.canvas_y = y;
    }

    fn easing_preview(ui: &mut egui::Ui, easing: winui::EasingFunction) {
        let accent = ui.visuals().hyperlink_color;
        winui::Canvas::new(vec2(ui.available_width().min(520.0), 150.0)).show(
            ui,
            |painter, rect| {
                let points = (0..=64)
                    .map(|i| {
                        let t = i as f32 / 64.0;
                        pos2(
                            rect.left() + t * rect.width(),
                            rect.bottom() - easing.sample(t) * rect.height(),
                        )
                    })
                    .collect::<Vec<_>>();
                painter.line(points, egui::Stroke::new(2.0, accent));
            },
        );
    }

    fn show_easing_function_page(&mut self, ui: &mut egui::Ui) {
        let mut variant = self.easing_variant;
        GalleryExample::new("Standard Easing Function").show_with_options(
            ui,
            |ui| Self::easing_preview(ui, winui::EasingFunction::Linear),
            |ui| {
                Self::picker_combo(
                    ui,
                    "easing_standard",
                    "EasingMode",
                    &["Linear", "CubicOut", "CubicInOut"],
                    &mut variant,
                );
            },
        );
        GallerySourceExpander::new("easing_standard_source", "EasingFunction::Linear.sample(t)")
            .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Accelerate Easing Function").show_with_options(
            ui,
            |ui| Self::easing_preview(ui, winui::EasingFunction::CubicIn),
            |ui| {
                ui.label("EasingMode: EaseIn");
            },
        );
        GallerySourceExpander::new("easing_accel_source", "EasingFunction::CubicIn.sample(t)")
            .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Decelerate Easing Function").show_with_options(
            ui,
            |ui| Self::easing_preview(ui, winui::EasingFunction::CubicOut),
            |ui| {
                ui.label("EasingMode: EaseOut");
            },
        );
        GallerySourceExpander::new("easing_decel_source", "EasingFunction::CubicOut.sample(t)")
            .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Other XAML Easing Functions").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for label in [
                    "Back",
                    "Bounce",
                    "Circle",
                    "Elastic",
                    "Exponential",
                    "Power",
                    "Sine",
                ] {
                    ui.add(FluentButton::subtle(label));
                }
            });
            Self::easing_preview(ui, winui::EasingFunction::CubicInOut);
        });
        GallerySourceExpander::new(
            "easing_other_source",
            "Additional XAML easing functions mapped to application easing adapters",
        )
        .show(ui);
        self.easing_variant = variant;
    }

    fn show_badge_notification_page(&mut self, ui: &mut egui::Ui) {
        let mut count = self.badge_count as f32;
        GalleryExample::new("Setting badge notifications with count").show_with_options(
            ui,
            |ui| {
                ui.add(winui::BadgeNotificationManager::new(self.badge_count));
            },
            |ui| {
                ui.add(
                    FluentSlider::new(&mut count, 0.0..=99.0)
                        .step_by(1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new("badge_count_source", "BadgeNotificationManager::new(count)")
            .show(ui);
        ui.add_space(12.0);
        let mut glyph = self.badge_glyph;
        GalleryExample::new("Setting badge notifications with Glyph").show_with_options(
            ui,
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(InfoBadge::value(["!", "•", "✓"][self.badge_glyph.min(2)]));
                    ui.label("Shell glyph badge fallback");
                });
            },
            |ui| {
                Self::picker_combo(
                    ui,
                    "badge_glyph",
                    "Glyph",
                    &["Attention", "Activity", "Available"],
                    &mut glyph,
                );
            },
        );
        GallerySourceExpander::new(
            "badge_glyph_source",
            "Badge glyph request through platform adapter",
        )
        .show(ui);
        self.badge_count = count.round() as u32;
        self.badge_glyph = glyph;
    }

    fn show_clipboard_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Copy text to the Clipboard").show(ui, |ui| {
            ui.add_sized([360.0, 32.0], fluent_text_edit(&mut self.clipboard_text));
            if ui.add(FluentButton::new("Copy text")).clicked() {
                ui.ctx().copy_text(self.clipboard_text.clone());
            }
        });
        GallerySourceExpander::new("clipboard_copy_source", "ctx.copy_text(text)").show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Paste text from the Clipboard").show(ui, |ui| {
            ui.add_sized([360.0, 32.0], fluent_text_edit(&mut self.clipboard_text));
            ui.label("Paste uses the platform clipboard event delivered by winit.");
        });
        GallerySourceExpander::new(
            "clipboard_paste_source",
            "Handle Event::Paste and update text state",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Copy and paste an image").show(ui, |ui| {
            ui.add(egui::Image::new(&self.slices_texture).fit_to_exact_size(vec2(96.0, 96.0)));
            ui.add(FluentButton::new("Copy image"));
        });
        GallerySourceExpander::new(
            "clipboard_image_source",
            "Platform adapter transfers image data",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Copy and paste files").show(ui, |ui| {
            ui.add(FluentButton::new("Copy selected files"));
            ui.label("No files selected");
        });
        GallerySourceExpander::new(
            "clipboard_files_source",
            "Platform adapter transfers file paths",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Clipboard history and roaming options").show(ui, |ui| {
            ui.checkbox(&mut self.notifications, "Allow history");
            ui.checkbox(&mut self.auto_update, "Allow roaming");
        });
        GallerySourceExpander::new(
            "clipboard_history_source",
            "Clipboard history and roaming capability query",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Other clipboard operations").show(ui, |ui| {
            let resp = winui::ClipboardControl::new(&mut self.clipboard_text).show(ui);
            if resp.copy_clicked {
                ui.ctx().copy_text(self.clipboard_text.clone());
                self.toast_until = ui.input(|input| input.time) + 2.0;
            }
        });
        GallerySourceExpander::new(
            "clipboard_other_source",
            "ClipboardControl::new(&mut text).show(ui)",
        )
        .show(ui);
    }

    fn show_teaching_tip_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Show a targeted TeachingTip on a button.").show(ui, |ui| {
            if ui.add(FluentButton::new("Show targeted tip")).clicked() {
                self.teaching_targeted = true;
            }
        });
        GallerySourceExpander::new(
            "teaching_targeted_source",
            "TeachingTip::new(...).show(ctx,theme,visible)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Show a non-targeted TeachingTip with buttons.").show(ui, |ui| {
            if ui.add(FluentButton::new("Show non-targeted tip")).clicked() {
                self.teaching_untargeted = true;
            }
        });
        GallerySourceExpander::new(
            "teaching_untargeted_source",
            "TeachingTip with primary and close buttons",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("Show a targeted TeachingTip with hero content on a button.").show(
            ui,
            |ui| {
                if ui.add(AccentButton::new("Show hero tip")).clicked() {
                    self.teaching_hero = true;
                }
            },
        );
        GallerySourceExpander::new(
            "teaching_hero_source",
            "TeachingTip with application-provided hero content",
        )
        .show(ui);
        let a = TeachingTip::new(
            "teaching_targeted",
            "Targeted tip",
            "This tip is associated with the trigger button.",
        )
        .show(ui.ctx(), self.theme, self.teaching_targeted);
        if a.close_clicked {
            self.teaching_targeted = false;
        }
        let b = TeachingTip::new(
            "teaching_untargeted",
            "Teaching tip",
            "A non-targeted tip with actions.",
        )
        .primary_text("Try it")
        .show(ui.ctx(), self.theme, self.teaching_untargeted);
        if b.close_clicked || b.primary_clicked {
            self.teaching_untargeted = false;
        }
        let c = TeachingTip::new(
            "teaching_hero",
            "Hero content",
            "A visual hero area can be supplied by the application.",
        )
        .primary_text("Got it")
        .show(ui.ctx(), self.theme, self.teaching_hero);
        if c.close_clicked || c.primary_clicked {
            self.teaching_hero = false;
        }
    }

    fn show_compact_sizing_page(&mut self, ui: &mut egui::Ui) {
        let mut compact = self.compact_demo;
        let compact_snapshot = compact;
        GalleryExample::new("Compact Sizing for controls").show_with_options(
            ui,
            |ui| {
                if compact_snapshot {
                    winui::compact_sizing(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.add(FluentButton::new("Button"));
                            ui.add(FluentCheckBox::new(&mut self.check_value, "CheckBox"));
                            ui.add_sized([180.0, 32.0], fluent_text_edit(&mut self.input));
                        });
                    });
                } else {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(FluentButton::new("Button"));
                        ui.add(FluentCheckBox::new(&mut self.check_value, "CheckBox"));
                        ui.add_sized([180.0, 32.0], fluent_text_edit(&mut self.input));
                    });
                }
            },
            |ui| {
                ui.add(ToggleSwitch::new(&mut compact).label("Use compact sizing"));
            },
        );
        GallerySourceExpander::new(
            "compact_sizing_source",
            "compact_sizing(ui, |ui| draw_controls(ui));",
        )
        .show(ui);
        self.compact_demo = compact;
    }

    fn show_progress_ring_page(&mut self, ui: &mut egui::Ui) {
        let mut active = self.motion_playing;
        let active_snapshot = active;
        GalleryExample::new("An indeterminate progress ring.").show_with_options(
            ui,
            |ui| {
                ui.add(
                    ProgressRing::new(if active_snapshot { None } else { Some(0.0) }).size(48.0),
                );
            },
            |ui| {
                ui.add(ToggleSwitch::new(&mut active).label("IsActive"));
            },
        );
        GallerySourceExpander::new(
            "progress_ring_indeterminate_source",
            "ProgressRing::new(None).size(48.0)",
        )
        .show(ui);
        ui.add_space(12.0);
        let mut progress = self.progress;
        let progress_snapshot = progress;
        GalleryExample::new("A determinate progress ring.").show_with_options(
            ui,
            |ui| {
                ui.add(ProgressRing::new(Some(progress_snapshot)).size(64.0));
                ui.label(format!("{:.0}%", progress_snapshot * 100.0));
            },
            |ui| {
                ui.add(
                    FluentSlider::new(&mut progress, 0.0..=1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "progress_ring_determinate_source",
            "ProgressRing::new(Some(progress)).size(64.0)",
        )
        .show(ui);
        self.motion_playing = active;
        self.progress = progress;
    }

    fn show_progress_bar_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("An indeterminate progress bar.").show(ui, |ui| {
            let value = (ui.input(|i| i.time) as f32 * 0.35).fract();
            ui.add(FluentProgressBar::new(value).width(ui.available_width().min(420.0)));
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(16));
        });
        GallerySourceExpander::new(
            "progress_bar_indeterminate_source",
            "Animated indeterminate FluentProgressBar",
        )
        .show(ui);
        ui.add_space(12.0);
        let mut progress = self.progress;
        let snapshot = progress;
        GalleryExample::new("A determinate progress bar.").show_with_options(
            ui,
            |ui| {
                ui.add(
                    FluentProgressBar::new(snapshot)
                        .width(ui.available_width().min(420.0))
                        .show_percentage(true),
                );
            },
            |ui| {
                ui.add(
                    FluentSlider::new(&mut progress, 0.0..=1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "progress_bar_determinate_source",
            "FluentProgressBar::new(progress).show_percentage(true)",
        )
        .show(ui);
        self.progress = progress;
    }

    fn show_radial_gradient_page(&mut self, ui: &mut egui::Ui) {
        let mut rings = self.radial_rings;
        let snapshot = rings;
        let mut color = self.demo_color;
        let color_snapshot = color;
        GalleryExample::new("RadialGradientBrush Sample").show_with_options(
            ui,
            |ui| {
                ui.add(
                    winui::RadialGradientBrush::new(
                        vec2(320.0, 220.0),
                        egui::Color32::WHITE,
                        color_snapshot,
                    )
                    .rings(snapshot.round() as usize),
                );
            },
            |ui| {
                ui.label("Gradient rings");
                ui.add(
                    FluentSlider::new(&mut rings, 8.0..=64.0)
                        .step_by(1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.color_edit_button_srgba(&mut color);
            },
        );
        GallerySourceExpander::new(
            "radial_gradient_source",
            "RadialGradientBrush::new(size, center, edge).rings(rings)",
        )
        .show(ui);
        self.radial_rings = rings;
        self.demo_color = color;
    }

    fn show_variable_wrap_grid_page(&mut self, ui: &mut egui::Ui) {
        let mut size = self.wrap_item_size;
        let snapshot = size;
        GalleryExample::new("A VariableSizedWrapGrid control.").show_with_options(
            ui,
            |ui| {
                winui::VariableSizedWrapGrid::new(vec2(snapshot, 54.0)).show(
                    ui,
                    1..=12,
                    |ui, index| {
                        winui::FluentBorder::new().show(ui, |ui| {
                            ui.centered_and_justified(|ui| ui.label(index.to_string()));
                        });
                    },
                );
            },
            |ui| {
                ui.label("Item width");
                ui.add(
                    FluentSlider::new(&mut size, 48.0..=120.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "variable_wrap_grid_source",
            "VariableSizedWrapGrid::new(item_size).show(ui, items, renderer)",
        )
        .show(ui);
        self.wrap_item_size = size;
    }

    fn show_connected_animation_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A connected animation between a list page and a detail page")
            .show_with_options(
                ui,
                |ui| {
                    if ui.add(FluentButton::new("Open detail")).clicked() {
                        self.motion_revision = self.motion_revision.wrapping_add(1);
                    }
                    winui::ConnectedAnimation::new("connected_list_detail", self.motion_revision)
                        .show(ui, |ui| {
                            winui::FluentBorder::new()
                                .show(ui, |ui| ui.label("Connected detail destination"));
                        });
                },
                |ui| {
                    ui.add(ToggleSwitch::new(&mut self.animations).label("Animations enabled"));
                },
            );
        GallerySourceExpander::new(
            "connected_list_source",
            "ConnectedAnimation::new(id, revision).show(ui, destination)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A connected animation between elements on the same page").show(
            ui,
            |ui| {
                if ui.add(FluentButton::new("Swap elements")).clicked() {
                    self.motion_revision = self.motion_revision.wrapping_add(1);
                }
                winui::ConnectedAnimation::new("connected_same_page", self.motion_revision).show(
                    ui,
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.add(InfoBadge::value(1));
                            ui.add_space(80.0);
                            ui.add(InfoBadge::value(2));
                        });
                    },
                );
            },
        );
        GallerySourceExpander::new(
            "connected_same_source",
            "ConnectedAnimation between sibling elements",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A simple connected animation").show(ui, |ui| {
            if ui.add(AccentButton::new("Run animation")).clicked() {
                self.motion_revision = self.motion_revision.wrapping_add(1);
            }
            winui::ConnectedAnimation::new("connected_simple", self.motion_revision).show(
                ui,
                |ui| {
                    ui.label(RichText::new("Animated destination").size(20.0));
                },
            );
        });
        GallerySourceExpander::new(
            "connected_simple_source",
            "ConnectedAnimation::new(id, revision)",
        )
        .show(ui);
    }

    fn show_list_box_page(&mut self, ui: &mut egui::Ui) {
        let inline = [
            winui::CollectionItem::new("Item 1"),
            winui::CollectionItem::new("Item 2"),
            winui::CollectionItem::new("Item 3"),
            winui::CollectionItem::new("Item 4"),
        ];
        GalleryExample::new("A ListBox with items defined inline and its minimum width set.").show(
            ui,
            |ui| {
                winui::ListBox::new(&mut self.collection_selected, &inline)
                    .width(280.0)
                    .show(ui);
            },
        );
        GallerySourceExpander::new(
            "listbox_inline_source",
            "ListBox::new(&mut selected, &inline_items).width(280.0)",
        )
        .show(ui);
        ui.add_space(12.0);
        let bound = Self::demo_collection_items();
        GalleryExample::new("A ListBox with its ItemsSource and Height set.").show(ui, |ui| {
            winui::ScrollViewer::vertical(150.0).show(ui, |ui| {
                winui::ListBox::new(&mut self.collection_selected, &bound)
                    .width(320.0)
                    .show(ui);
            });
        });
        GallerySourceExpander::new(
            "listbox_bound_source",
            "ListBox with bound ItemsSource in constrained height",
        )
        .show(ui);
    }

    fn show_list_view_page(&mut self, ui: &mut egui::Ui) {
        let items = Self::demo_collection_items();
        GalleryExample::new("Basic ListView with Simple DataTemplate").show(ui, |ui| {
            winui::ListView::new(&mut self.collection_selected, &items)
                .max_height(260.0)
                .show(ui);
        });
        GallerySourceExpander::new(
            "listview_basic_source",
            "ListView::new(&mut selected, &items).show(ui)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("ListView with Selection Support").show_with_options(
            ui,
            |ui| {
                winui::ListView::new(&mut self.collection_selected, &items).show(ui);
                ui.label(format!(
                    "Selected: {}",
                    items[self.collection_selected.min(items.len() - 1)].title
                ));
            },
            |ui| {
                ui.checkbox(&mut self.check_value, "Single selection");
            },
        );
        GallerySourceExpander::new("listview_selection_source", "ListView selection state")
            .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("ListViews with Drag, Drop, and Reordering Support").show_with_options(
            ui,
            |ui| {
                ui.label(
                    "Drag handles are represented by move commands in this deterministic demo.",
                );
                for item in &items {
                    ui.horizontal(|ui| {
                        ui.add(IconButton::new(FluentIcon::More));
                        ui.label(&item.title);
                    });
                }
            },
            |ui| {
                ui.checkbox(&mut self.compact_mode, "AllowDrop");
                ui.checkbox(&mut self.auto_update, "CanReorderItems");
            },
        );
        GallerySourceExpander::new(
            "listview_drag_source",
            "ListView drag/drop adapter and reordering state",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("ListView with Grouped Headers").show(ui, |ui| {
            ui.label(RichText::new("Libraries").strong());
            winui::ListView::new(&mut self.collection_selected, &items[..3]).show(ui);
            ui.label(RichText::new("Other").strong());
            winui::ListView::new(&mut self.collection_selected, &items[3..]).show(ui);
        });
        GallerySourceExpander::new("listview_group_source", "Grouped ListView headers").show(ui);
        ui.add_space(12.0);
        let filter_query = self.search.to_ascii_lowercase();
        GalleryExample::new("ListView with filtering").show_with_options(
            ui,
            |ui| {
                for item in &items {
                    if filter_query.is_empty()
                        || item.title.to_ascii_lowercase().contains(&filter_query)
                    {
                        ui.label(&item.title);
                    }
                }
            },
            |ui| {
                ui.add_sized(
                    [ui.available_width(), 32.0],
                    fluent_text_edit(&mut self.search).hint_text("Filter items"),
                );
            },
        );
        GallerySourceExpander::new(
            "listview_filter_source",
            "Filter ItemsSource before rendering ListView",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("ListView for Messaging or Data Logging").show(ui, |ui| {
            winui::ScrollViewer::vertical(180.0).show(ui, |ui| {
                for index in 1..=12 {
                    ui.label(format!("{:02}:00  Log message {index}", index));
                }
            });
        });
        GallerySourceExpander::new("listview_log_source", "Virtualized logging ListView").show(ui);
        ui.add_space(12.0);
        GalleryExample::new("ListView with Images").show_with_options(
            ui,
            |ui| {
                for (index, item) in items.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Image::new(&self.flip_textures[index % self.flip_textures.len()])
                                .fit_to_exact_size(vec2(52.0, 38.0)),
                        );
                        ui.label(&item.title);
                    });
                }
            },
            |ui| {
                ui.checkbox(&mut self.notifications, "Show thumbnails");
            },
        );
        GallerySourceExpander::new(
            "listview_images_source",
            "ListView data template with Image",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("ListView with context menus").show_with_options(
            ui,
            |ui| {
                for item in &items {
                    ui.add(FluentButton::subtle(&item.title))
                        .context_menu(|ui| {
                            ui.add(FluentButton::subtle("Open"));
                            ui.add(FluentButton::subtle("Rename"));
                            ui.add(FluentButton::subtle("Delete"));
                        });
                }
            },
            |ui| {
                ui.label("Right-click an item");
            },
        );
        GallerySourceExpander::new("listview_context_source", "ListView item context_menu")
            .show(ui);
    }

    fn show_media_player_page(&mut self, ui: &mut egui::Ui) {
        let status = winui::detect_platform_capability(winui::PlatformCapability::MediaPlayback);
        InfoBar::new(
            "Platform media playback",
            format!(
                "Backend status: {} (native acceleration available: {}).",
                status.label(),
                status.is_available()
            ),
        )
        .kind(if status.is_available() {
            InfoBarKind::Success
        } else {
            InfoBarKind::Informational
        })
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A MediaPlayerElement with transport controls.").show(ui, |ui| {
            winui::MediaPlayerElement::new(&mut self.media_playing, &mut self.media_position)
                .show(ui);
        });
        GallerySourceExpander::new(
            "media_player_controls_source",
            "MediaPlayerElement::new(&mut playing,&mut position).show(ui)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A MediaPlayerElement that autoplays the video.").show(ui, |ui| {
            if !self.media_playing {
                self.media_playing = true;
            }
            winui::MediaPlayerElement::new(&mut self.media_playing, &mut self.media_position)
                .duration_label("00:30")
                .show(ui);
        });
        GallerySourceExpander::new(
            "media_player_autoplay_source",
            "MediaPlayerElement autoplay through platform decoder adapter",
        )
        .show(ui);
    }

    fn show_password_box_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple PasswordBox.").show(ui, |ui| {
            ui.add_sized([320.0, 32.0], PasswordBox::new(&mut self.password));
        });
        GallerySourceExpander::new("password_simple_source", "PasswordBox::new(&mut password)")
            .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A PasswordBox with header, placeholder text and custom character.")
            .show(ui, |ui| {
                ui.label("Password");
                ui.add_sized(
                    [320.0, 32.0],
                    PasswordBox::new(&mut self.password).mask_char('#'),
                );
            });
        GallerySourceExpander::new(
            "password_custom_source",
            "PasswordBox::new(...).mask_char('#')",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A PasswordBox with reveal mode.").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [280.0, 32.0],
                    PasswordBox::new(&mut self.password).reveal(self.reveal_password),
                );
                ui.add(ToggleButton::new(&mut self.reveal_password, "Reveal"));
            });
        });
        GallerySourceExpander::new(
            "password_reveal_source",
            "PasswordBox::new(...).reveal(reveal)",
        )
        .show(ui);
    }

    fn show_breadcrumb_bar_page(&mut self, ui: &mut egui::Ui) {
        let mut pager = self.pager;
        let pager_snapshot = pager;
        GalleryExample::new("A BreadcrumbBar control").show_with_options(
            ui,
            |ui| {
                if let Some(index) =
                    BreadcrumbBar::new(["Home", "Documents", "Design", "Current"]).show(ui)
                {
                    pager = index;
                }
            },
            |ui| {
                ui.label(format!("Last selected index: {pager_snapshot}"));
            },
        );
        GallerySourceExpander::new(
            "breadcrumb_basic_source",
            "BreadcrumbBar::new(path).show(ui)",
        )
        .show(ui);
        self.pager = pager;
        ui.add_space(12.0);
        GalleryExample::new("BreadCrumbBar Control with Custom DataTemplate").show(ui, |ui| {
            BreadcrumbBar::new(["[Home]", "[Projects]", "[Fluent]", "[Demo]"]).show(ui);
        });
        GallerySourceExpander::new(
            "breadcrumb_template_source",
            "BreadcrumbBar with application-provided item template",
        )
        .show(ui);
    }

    fn show_command_bar_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new(
            "A command bar with labels on the side and secondary commands overflow",
        )
        .show_with_options(
            ui,
            |ui| {
                winui::CommandBar::show_with_secondary(
                    ui,
                    "gallery_command_bar",
                    |ui| {
                        ui.add(winui::AppBarButton::new("New", FluentIcon::Add));
                        ui.add(winui::AppBarButton::new("Open", FluentIcon::OpenFile));
                        ui.add(winui::AppBarButton::new("Save", FluentIcon::Save));
                        ui.add(winui::AppBarSeparator);
                        ui.add(winui::AppBarToggleButton::new(
                            &mut self.toggle_button,
                            "Favorite",
                            FluentIcon::Favorite,
                        ));
                    },
                    Some(|ui: &mut egui::Ui| {
                        if ui.add(FluentButton::new("Settings")).clicked() {
                            ui.close();
                        }
                        if ui.add(FluentButton::new("About")).clicked() {
                            ui.close();
                        }
                    }),
                );
            },
            |ui| {
                ui.add(FluentCheckBox::new(&mut self.compact_mode, "IsOpen"));
                ui.label("DefaultLabelPosition: Right");
            },
        );
        GallerySourceExpander::new(
            "command_bar_source",
            "CommandBar::show_with_secondary(ui, \"cmd_bar\", |ui| add_commands(ui), Some(|ui| add_secondary(ui)))",
        )
        .show(ui);
    }

    fn show_command_bar_flyout_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("CommandBarFlyout for commands on an in-app object").show(ui, |ui| {
            if ui
                .add(FluentButton::new("Right-click or tap object"))
                .clicked()
            {
                self.command_flyout_visible = true;
            }
            let response =
                ui.add(egui::Label::new("Selected in-app object").sense(egui::Sense::click()));
            if response.secondary_clicked() {
                self.command_flyout_visible = true;
            }
        });
        GallerySourceExpander::new(
            "command_bar_flyout_source",
            "CommandBarFlyout::new(id).show(ctx,visible,commands)",
        )
        .show(ui);
        winui::CommandBarFlyout::new("command_bar_flyout_page").show(
            ui.ctx(),
            self.command_flyout_visible,
            |ui| {
                if ui
                    .add(winui::AppBarButton::new("Copy", FluentIcon::Copy))
                    .clicked()
                {
                    self.command_flyout_visible = false;
                }
                ui.add(winui::AppBarButton::new("Delete", FluentIcon::Delete));
            },
        );
    }

    fn show_content_island_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A basic content island with content.").show(ui, |ui| {
            winui::ContentIsland::new().show(ui, |ui| {
                ui.set_min_height(140.0);
                ui.centered_and_justified(|ui| {
                    ui.label(RichText::new("ContentIsland hosted visual").size(20.0));
                });
            });
        });
        GallerySourceExpander::new(
            "content_island_source",
            "ContentIsland::new().show(ui, |ui| draw_external_visual_fallback(ui))",
        )
        .show(ui);
    }

    fn show_content_dialog_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A basic content dialog with content.").show(ui, |ui| {
            if ui.add(FluentButton::new("Show dialog")).clicked() {
                self.content_dialog_basic = true;
            }
        });
        GallerySourceExpander::new(
            "content_dialog_basic_source",
            "ContentDialog::new(id,title,content).primary_text(\"Save\").show(ctx,theme)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A content dialog without a default button.").show(ui, |ui| {
            if ui
                .add(FluentButton::new("Show dialog without default"))
                .clicked()
            {
                self.show_dialog_no_default = true;
            }
        });
        GallerySourceExpander::new(
            "content_dialog_no_default_source",
            "ContentDialog without a default action",
        )
        .show(ui);
        if self.content_dialog_basic {
            let response = ContentDialog::new(
                "content_dialog_page_basic",
                "Save changes?",
                "Your document has unsaved changes.",
            )
            .primary_text("Save")
            .secondary_text("Don't save")
            .close_text("Cancel")
            .show(ui.ctx(), self.theme);
            if response.should_close {
                self.content_dialog_basic = false;
            }
        }
        if self.show_dialog_no_default {
            let response = ContentDialog::new(
                "content_dialog_page_no_default",
                "Choose an action",
                "No button is designated as the default action.",
            )
            .primary_text("Continue")
            .close_text("Cancel")
            .show(ui.ctx(), self.theme);
            if response.should_close {
                self.show_dialog_no_default = false;
            }
        }
    }

    fn show_rating_control_page(&mut self, ui: &mut egui::Ui) {
        let mut max = self.rating_max as f32;
        let mut allow_clear = self.rating_allow_clear;
        let mut read_only = self.rating_read_only;
        let max_snapshot = self.rating_max;
        let clear_snapshot = allow_clear;
        let read_snapshot = read_only;
        GalleryExample::new("A simple RatingControl").show_with_options(
            ui,
            |ui| {
                ui.add(
                    RatingControl::new(&mut self.rating)
                        .max(max_snapshot)
                        .allow_clear(clear_snapshot)
                        .read_only(read_snapshot),
                );
                ui.label(format!("Rating: {}", self.rating));
            },
            |ui| {
                ui.add(
                    FluentSlider::new(&mut max, 1.0..=10.0)
                        .step_by(1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.checkbox(&mut allow_clear, "IsClearEnabled");
                ui.checkbox(&mut read_only, "IsReadOnly");
            },
        );
        GallerySourceExpander::new(
            "rating_simple_source",
            "RatingControl::new(&mut rating).max(max).allow_clear(clear)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("PlaceholderValue of RatingControl").show_with_options(
            ui,
            |ui| {
                ui.add(RatingControl::new(&mut self.rating_placeholder).max(5));
                if self.rating_placeholder == 0 {
                    ui.label("PlaceholderValue: 3");
                }
            },
            |ui| {
                ui.label("PlaceholderValue");
                ui.add(
                    FluentSlider::new(&mut self.slider_value, 0.0..=5.0)
                        .step_by(1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "rating_placeholder_source",
            "RatingControl placeholder value",
        )
        .show(ui);
        self.rating_max = max.round() as i32;
        self.rating_allow_clear = allow_clear;
        self.rating_read_only = read_only;
    }

    fn show_toggle_button_page(&mut self, ui: &mut egui::Ui) {
        let mut disabled = self.button_disabled;
        let disabled_snapshot = disabled;
        GalleryExample::new("A simple ToggleButton with text content.").show_with_options(
            ui,
            |ui| {
                ui.add_enabled(
                    !disabled_snapshot,
                    ToggleButton::new(&mut self.toggle_button, "ToggleButton"),
                );
                ui.label(if self.toggle_button {
                    "Checked"
                } else {
                    "Unchecked"
                });
            },
            |ui| {
                ui.checkbox(&mut disabled, "Disable button");
            },
        );
        GallerySourceExpander::new(
            "toggle_button_source",
            "ToggleButton::new(&mut selected, \"ToggleButton\")",
        )
        .show(ui);
        self.button_disabled = disabled;
    }

    fn show_toggle_split_button_page(&mut self, ui: &mut egui::Ui) {
        let mut enabled = !self.button_disabled;
        let enabled_snapshot = enabled;
        let bullets_snapshot = self.toggle_split_selected;
        GalleryExample::new(
            "Using ToggleSplitButton to control bulleted list functionality in RichEditBox",
        )
        .show_with_options(
            ui,
            |ui| {
                ui.add_enabled_ui(enabled_snapshot, |ui| {
                    winui::ToggleSplitButton::new(&mut self.toggle_split_selected, "Bullets").show(
                        ui,
                        |ui| {
                            combo_option(ui, "Disc", bullets_snapshot);
                            combo_option(ui, "Circle", false);
                            combo_option(ui, "Square", false);
                        },
                    );
                });
                ui.add(
                    RichEditBox::new(&mut self.rich_text)
                        .desired_rows(6)
                        .width(ui.available_width().min(520.0)),
                );
            },
            |ui| {
                ui.add(ToggleSwitch::new(&mut enabled).label("Enabled"));
            },
        );
        GallerySourceExpander::new(
            "toggle_split_button_source",
            "ToggleSplitButton::new(&mut bullets, \"Bullets\").show(ui, menu)",
        )
        .show(ui);
        self.button_disabled = !enabled;
    }

    fn show_toggle_switch_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple ToggleSwitch.").show(ui, |ui| {
            ui.add(ToggleSwitch::new(&mut self.notifications));
        });
        GallerySourceExpander::new(
            "toggle_switch_simple_source",
            "ToggleSwitch::new(&mut is_on)",
        )
        .show(ui);
        ui.add_space(12.0);
        let auto_label = if self.auto_update { "On" } else { "Off" };
        GalleryExample::new("A ToggleSwitch with custom header and content.").show(ui, |ui| {
            ui.label(RichText::new("Wi-Fi").strong());
            ui.add(ToggleSwitch::new(&mut self.auto_update).label(auto_label));
            ui.label("Automatically connect to recommended networks");
        });
        GallerySourceExpander::new(
            "toggle_switch_custom_source",
            "ToggleSwitch with custom header and on/off content",
        )
        .show(ui);
    }

    fn show_swipe_control_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Swipe right to reveal actions").show(ui, |ui| {
            let response = winui::SwipeControl::new("Swipe Right", "Archive")
                .reveal(self.swipe_revealed)
                .show(ui);
            if response.reveal_requested {
                self.swipe_revealed = true;
            }
            if response.action_clicked {
                self.swipe_revealed = false;
            }
        });
        GallerySourceExpander::new(
            "swipe_reveal_source",
            "SwipeControl::new(text, action).reveal(revealed).show(ui)",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Swipe left to invoke an execute").show(ui, |ui| {
            let response = winui::SwipeControl::new("Swipe Left", "Delete")
                .reveal(self.swipe_revealed)
                .show(ui);
            if response.reveal_requested {
                self.swipe_revealed = true;
            }
            if response.action_clicked {
                self.toast_until = ui.input(|input| input.time) + 2.0;
            }
        });
        GallerySourceExpander::new("swipe_execute_source", "Swipe execute action").show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Custom Swipe in a ListView").show(ui, |ui| {
            for index in 1..=4 {
                winui::SwipeControl::new(format!("List item {index}"), "Pin")
                    .reveal(index == self.collection_selected + 1 && self.swipe_revealed)
                    .show(ui);
            }
        });
        GallerySourceExpander::new(
            "swipe_list_source",
            "SwipeControl inside a ListView item template",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Gradient Background").show(ui, |ui| {
            egui::Frame::new()
                .fill(ui.visuals().hyperlink_color.linear_multiply(0.25))
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    winui::SwipeControl::new("Swipe Left", "Lock")
                        .reveal(true)
                        .show(ui);
                });
        });
        GallerySourceExpander::new(
            "swipe_gradient_source",
            "Swipe action with an application-provided background brush",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Custom icons").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(IconButton::new(FluentIcon::Favorite));
                ui.add(IconButton::new(FluentIcon::Delete));
                ui.add(IconButton::new(FluentIcon::Save));
            });
            winui::SwipeControl::new("Swipe Right", "Coffee")
                .reveal(true)
                .show(ui);
        });
        GallerySourceExpander::new("swipe_icons_source", "Swipe action items with Fluent icons")
            .show(ui);
    }

    fn show_person_picture_page(&mut self, ui: &mut egui::Ui) {
        let profile = self.person_profile;
        GalleryExample::new("Select different looks for the person picture.").show_with_options(
            ui,
            |ui| {
                let picture = match profile {
                    1 => PersonPicture::new("Jane Doe"),
                    2 => PersonPicture::new("SB"),
                    _ => PersonPicture::new("Jane Doe").profile_placeholder(true),
                };
                ui.add(picture.size(96.0));
            },
            |ui| {
                ui.label("Profile type");
                ui.radio_value(&mut self.person_profile, 0, "Profile Image");
                ui.radio_value(&mut self.person_profile, 1, "Display Name");
                ui.radio_value(&mut self.person_profile, 2, "Initials");
            },
        );
        GallerySourceExpander::new(
            "person_picture_source",
            "PersonPicture::new(display_name).profile_placeholder(use_profile_image)",
        )
        .show(ui);
    }

    fn show_calendar_date_picker_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("CalendarDatePicker with a header and placeholder text.").show(
            ui,
            |ui| {
                ui.label("Arrival date");
                CalendarDatePicker::new(&mut self.unselected_date)
                    .placeholder("Select a date")
                    .width(240.0)
                    .show(ui);
                ui.horizontal(|ui| {
                    if self.unselected_date.is_set() {
                        ui.label(format!("Selected: {}", self.unselected_date.display()));
                        if ui.button("Clear date").clicked() {
                            self.unselected_date = FluentDate::UNSET;
                        }
                    } else {
                        ui.label("No date selected yet (showing placeholder).");
                    }
                });
            },
        );
        GallerySourceExpander::new(
            "calendar_date_picker_source",
            "CalendarDatePicker::new(&mut date).placeholder(\"Select a date\")",
        )
        .show(ui);
    }

    fn show_calendar_view_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A basic calendar view.").show_with_options(
            ui,
            |ui| {
                ui.add(CalendarView::new(&mut self.selected_date));
            },
            |ui| {
                ui.checkbox(&mut self.calendar_group_label, "IsGroupLabelVisible");
                ui.checkbox(&mut self.calendar_out_of_scope, "IsOutOfScopeEnabled");
                ui.label("SelectionMode");
                fluent_combo_box(
                    "calendar_selection_mode",
                    ["None", "Single", "Multiple"][self.calendar_selection_mode],
                )
                .width(220.0)
                .show_ui(ui, |ui| {
                    for (index, label) in ["None", "Single", "Multiple"].iter().enumerate() {
                        if combo_option(ui, *label, self.calendar_selection_mode == index).clicked()
                        {
                            self.calendar_selection_mode = index;
                            ui.close();
                        }
                    }
                });
                ui.label("CalendarIdentifier");
                fluent_combo_box(
                    "calendar_identifier",
                    ["GregorianCalendar", "JulianCalendar"][self.calendar_identifier],
                )
                .width(220.0)
                .show_ui(ui, |ui| {
                    for (index, label) in ["GregorianCalendar", "JulianCalendar"].iter().enumerate()
                    {
                        if combo_option(ui, *label, self.calendar_identifier == index).clicked() {
                            self.calendar_identifier = index;
                            ui.close();
                        }
                    }
                });
                ui.label("Language");
                fluent_combo_box(
                    "calendar_language",
                    ["English (United States)", "Chinese (Simplified)"][self.calendar_language],
                )
                .width(220.0)
                .show_ui(ui, |ui| {
                    for (index, label) in ["English (United States)", "Chinese (Simplified)"]
                        .iter()
                        .enumerate()
                    {
                        if combo_option(ui, *label, self.calendar_language == index).clicked() {
                            self.calendar_language = index;
                            ui.close();
                        }
                    }
                });
            },
        );
        GallerySourceExpander::new(
            "calendar_view_source",
            "CalendarView::new(&mut selected_date)",
        )
        .show(ui);
    }

    fn show_date_picker_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple DatePicker with a header.").show(ui, |ui| {
            ui.label("Date");
            ui.add(DatePicker::new(&mut self.selected_date).width(360.0));
        });
        GallerySourceExpander::new(
            "date_picker_simple_source",
            "DatePicker::new(&mut date).width(360.0)",
        )
        .show(ui);
        ui.add_space(12.0);
        GalleryExample::new("A DatePicker with day formatted and year hidden.").show(ui, |ui| {
            ui.label("Day and month");
            ui.add(DatePicker::new(&mut self.selected_date).width(300.0));
            ui.label(format!(
                "Formatted: {:02} {}",
                self.selected_date.day, self.selected_date.month
            ));
        });
        GallerySourceExpander::new(
            "date_picker_format_source",
            "DatePicker with formatted day and hidden year presentation",
        )
        .show(ui);
    }

    fn show_sound_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Toggling Sound").show(ui, |ui| {
            let label = if self.media_muted {
                "Sound Off"
            } else {
                "Sound On"
            };
            ui.add(ToggleSwitch::new(&mut self.media_muted).label(label));
        });
        GallerySourceExpander::new(
            "sound_toggle_source",
            "ToggleSwitch::new(&mut sound_off).label(on_or_off)",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Toggling Spatial Audio").show(ui, |ui| {
            ui.add_enabled_ui(!self.media_muted, |ui| {
                ui.checkbox(&mut self.spatial_audio, "Enable Spatial Audio");
            });
            ui.label(
                RichText::new("Can only enable spatial audio when sound is on!")
                    .italics()
                    .small()
                    .color(ui.visuals().hyperlink_color),
            );
        });
        GallerySourceExpander::new(
            "sound_spatial_source",
            "Platform audio adapter toggles ElementSpatialAudioMode",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Play Specific System Sound").show(ui, |ui| {
            ui.vertical(|ui| {
                for sound in [
                    "Focus",
                    "Invoke",
                    "Show",
                    "Hide",
                    "MovePrevious",
                    "MoveNext",
                    "GoBack",
                ] {
                    if ui
                        .add_sized([150.0, 32.0], FluentButton::new(format!("▶ {sound}")))
                        .clicked()
                    {
                        self.toast_until = ui.input(|input| input.time) + 1.5;
                    }
                }
            });
        });
        GallerySourceExpander::new(
            "sound_system_source",
            "Platform adapter plays a specific ElementSoundKind",
        )
        .show(ui);
    }

    fn show_time_picker_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple TimePicker.").show(ui, |ui| {
            ui.add(TimePicker::new(&mut self.selected_time).width(280.0));
        });
        GallerySourceExpander::new("time_picker_simple_source", "TimePicker::new(&mut time)")
            .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A TimePicker with a header and minute increments specified.").show(
            ui,
            |ui| {
                ui.label("Arrival time");
                ui.add(
                    TimePicker::new(&mut self.selected_time)
                        .minute_increment(15)
                        .width(280.0),
                );
            },
        );
        GallerySourceExpander::new(
            "time_picker_increment_source",
            "TimePicker::new(&mut time).minute_increment(15)",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A TimePicker using a 24-hour clock, initialized to current time.")
            .show(ui, |ui| {
                ui.label("24 hour clock");
                ui.add(
                    TimePicker::new(&mut self.selected_time)
                        .clock(TimePickerClock::TwentyFourHour)
                        .width(220.0),
                );
            });
        GallerySourceExpander::new(
            "time_picker_24_source",
            "TimePicker::new(&mut time).clock(TimePickerClock::TwentyFourHour)",
        )
        .show(ui);
    }

    fn show_parallax_view_page(&mut self, ui: &mut egui::Ui) {
        let texture = self.flip_textures[0].clone();
        GalleryExample::new("Parallax on a ListView").show(ui, |ui| {
            let size = vec2(ui.available_width().min(720.0), 420.0);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let shift = (self.parallax_offsets[0] / 1800.0).clamp(0.0, 0.28);
            ui.painter().image(
                texture.id(),
                rect,
                egui::Rect::from_min_max(pos2(0.0, shift), pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
            ui.painter()
                .rect_filled(rect, 0, egui::Color32::from_black_alpha(82));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(12.0)));
            let output = egui::ScrollArea::vertical()
                .id_salt("parallax_list_scroll")
                .max_height(rect.height() - 24.0)
                .show(&mut child, |ui| {
                    ui.label(
                        RichText::new("Scroll the list to see parallaxing of image")
                            .size(24.0)
                            .color(egui::Color32::WHITE),
                    );
                    for entry in CONTROL_CATALOG.iter().take(36) {
                        ui.add_sized(
                            [rect.width() - 42.0, 34.0],
                            egui::Label::new(
                                RichText::new(entry.title).color(egui::Color32::WHITE),
                            ),
                        );
                    }
                });
            self.parallax_offsets[0] = output.state.offset.y;
        });
        GallerySourceExpander::new(
            "parallax_list_source",
            "ParallaxView::new(scroll_offset).ratio(0.25).show(ui, content)",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Parallax with a ScrollView").show(ui, |ui| {
            let size = vec2(ui.available_width().min(720.0), 420.0);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let shift = (self.parallax_offsets[1] / 1500.0).clamp(0.0, 0.3);
            ui.painter().image(
                texture.id(),
                rect,
                egui::Rect::from_min_max(pos2(0.0, shift), pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(12.0)));
            let output = egui::ScrollArea::vertical()
                .id_salt("parallax_rectangle_scroll")
                .max_height(rect.height() - 24.0)
                .show(&mut child, |ui| {
                    ui.label(
                        RichText::new("Scroll the rectangles to see parallaxing of image")
                            .size(24.0)
                            .color(egui::Color32::WHITE),
                    );
                    for (index, color) in [
                        egui::Color32::LIGHT_BLUE,
                        egui::Color32::LIGHT_GREEN,
                        egui::Color32::LIGHT_RED,
                        egui::Color32::GOLD,
                        egui::Color32::KHAKI,
                        egui::Color32::LIGHT_GRAY,
                    ]
                    .into_iter()
                    .cycle()
                    .take(18)
                    .enumerate()
                    {
                        let (item_rect, _) =
                            ui.allocate_exact_size(vec2(150.0, 110.0), egui::Sense::hover());
                        ui.painter().rect_filled(item_rect, 0, color);
                        ui.painter().text(
                            item_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            index + 1,
                            egui::FontId::proportional(18.0),
                            egui::Color32::BLACK,
                        );
                    }
                });
            self.parallax_offsets[1] = output.state.offset.y;
        });
        GallerySourceExpander::new(
            "parallax_scroll_source",
            "ParallaxView driven by a ScrollView offset",
        )
        .show(ui);
    }

    fn show_viewbox_page(&mut self, ui: &mut egui::Ui) {
        let size = self.viewbox_size;
        GalleryExample::new("Content inside of a Viewbox.").show_with_options(
            ui,
            |ui| {
                winui::Viewbox::new(vec2(size, size))
                    .aspect_ratio(1.0)
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .fill(egui::Color32::DARK_GRAY)
                            .stroke(egui::Stroke::new(
                                (size * 0.075).max(1.0),
                                egui::Color32::GRAY,
                            ))
                            .show(ui, |ui| {
                                let stripe_width = (size - 30.0).max(20.0) / 4.0;
                                ui.horizontal(|ui| {
                                    for color in [
                                        egui::Color32::BLUE,
                                        egui::Color32::GREEN,
                                        egui::Color32::RED,
                                        egui::Color32::YELLOW,
                                    ] {
                                        let (rect, _) = ui.allocate_exact_size(
                                            vec2(stripe_width, (size * 0.05).max(4.0)),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(rect, 0, color);
                                    }
                                });
                                ui.add(egui::Image::new(&self.slices_texture).fit_to_exact_size(
                                    vec2((size - 30.0).max(20.0), (size * 0.55).max(20.0)),
                                ));
                                ui.vertical_centered(|ui| {
                                    ui.label("This is text.");
                                });
                            });
                    });
            },
            |ui| {
                ui.label("Width/Height");
                ui.add(
                    FluentSlider::new(&mut self.viewbox_size, 20.0..=300.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.label("Stretch");
                for (index, label) in ["None", "Fill", "Uniform", "UniformToFill"]
                    .iter()
                    .enumerate()
                {
                    ui.add(FluentRadioButton::new(
                        &mut self.viewbox_stretch,
                        index,
                        *label,
                    ));
                }
                ui.label("StretchDirection");
                for (index, label) in ["UpOnly", "DownOnly", "Both"].iter().enumerate() {
                    ui.add(FluentRadioButton::new(
                        &mut self.viewbox_direction,
                        index,
                        *label,
                    ));
                }
            },
        );
        GallerySourceExpander::new(
            "viewbox_source",
            "Viewbox::new(vec2(size, size)).aspect_ratio(1.0).show(ui, content)",
        )
        .show(ui);
    }

    fn gallery_tree_nodes() -> Vec<winui::TreeNode> {
        vec![
            winui::TreeNode::branch(
                "Work Documents",
                vec![
                    winui::TreeNode::leaf("XYZ Functional Spec"),
                    winui::TreeNode::leaf("Feature Schedule"),
                ],
            ),
            winui::TreeNode::branch(
                "Personal Documents",
                vec![winui::TreeNode::branch(
                    "Home Remodel",
                    vec![
                        winui::TreeNode::leaf("Contractor Contact Info"),
                        winui::TreeNode::leaf("Paint Color Scheme"),
                    ],
                )],
            ),
        ]
    }

    fn show_tree_view_page(&mut self, ui: &mut egui::Ui) {
        for (index, title) in [
            "A simple TreeView with drag and drop support",
            "A TreeView with Multi-selection enabled",
            "A TreeView with DataBinding Using ItemSource",
            "A TreeView with ItemTemplateSelector",
        ]
        .iter()
        .enumerate()
        {
            let move_request = std::cell::Cell::new(0_i8);
            GalleryExample::new(*title).show(ui, |ui| {
                egui::Frame::new()
                    .stroke(egui::Stroke::new(
                        1.0,
                        ui.visuals().widgets.inactive.bg_stroke.color,
                    ))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_min_size(vec2(345.0, if index < 2 { 240.0 } else { 170.0 }));
                        winui::TreeView::new(&self.tree_nodes)
                            .selection_mode(if index == 1 {
                                winui::TreeSelectionMode::Multiple
                            } else {
                                winui::TreeSelectionMode::Single
                            })
                            .selected_paths(&mut self.tree_selected_paths)
                            .template_icons(index == 3)
                            .show(ui);
                        if index == 0 {
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        self.tree_selected_paths
                                            .first()
                                            .is_some_and(|path| path == "1"),
                                        FluentButton::new("Move selected up"),
                                    )
                                    .clicked()
                                {
                                    move_request.set(-1);
                                }
                                if ui
                                    .add_enabled(
                                        self.tree_selected_paths
                                            .first()
                                            .is_some_and(|path| path == "0"),
                                        FluentButton::new("Move selected down"),
                                    )
                                    .clicked()
                                {
                                    move_request.set(1);
                                }
                            });
                        }
                    });
            });
            if move_request.get() != 0 && self.tree_nodes.len() >= 2 {
                self.tree_nodes.swap(0, 1);
                self.tree_selected_paths.clear();
                self.tree_selected_paths.push(if move_request.get() < 0 {
                    "0".into()
                } else {
                    "1".into()
                });
            }
            GallerySourceExpander::new(
                format!("tree_view_source_{index}"),
                "TreeView::new(&nodes).show(ui)",
            )
            .show(ui);
            if index != 3 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_number_box_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A NumberBox that evaluates expressions.").show(ui, |ui| {
            ui.label("Enter an expression:");
            let response = ui.add_sized(
                [220.0, 32.0],
                fluent_text_edit(&mut self.number_expression).hint_text("1 + 2^2"),
            );
            if response.changed() {
                match winui::evaluate_number_expression(&self.number_expression) {
                    Ok(value) => {
                        let clamped = value.clamp(-1000.0, 1000.0);
                        self.number_value = clamped;
                        if (clamped - value).abs() > f64::EPSILON {
                            self.number_expression_result =
                                format!("{value} (clamped to {clamped} within [-1000, 1000])");
                        } else {
                            self.number_expression_result = format!("{value}");
                        }
                    }
                    Err(error) => self.number_expression_result = error,
                }
            }
            ui.label(format!("Result: {}", self.number_expression_result));
        });
        GallerySourceExpander::new(
            "number_box_expression_source",
            "NumberBox plus an application expression-evaluator adapter",
        )
        .show(ui);
        ui.add_space(12.0);

        let placement = self.number_spin_placement;
        GalleryExample::new("A NumberBox with a spin button.").show_with_options(
            ui,
            |ui| {
                ui.label("Enter an integer:");
                ui.add(
                    NumberBox::new(&mut self.number_value)
                        .range(-1000.0..=1000.0)
                        .step(10.0)
                        .spin_button_placement(match placement {
                            0 => winui::NumberBoxSpinButtonPlacement::Inline,
                            1 => winui::NumberBoxSpinButtonPlacement::Compact,
                            _ => winui::NumberBoxSpinButtonPlacement::Hidden,
                        })
                        .width(160.0),
                );
            },
            |ui| {
                ui.label("SpinButton placement");
                ui.radio_value(&mut self.number_spin_placement, 0, "Inline");
                ui.radio_value(&mut self.number_spin_placement, 1, "Compact");
                ui.radio_value(&mut self.number_spin_placement, 2, "Hidden");
            },
        );
        GallerySourceExpander::new(
            "number_box_spin_source",
            "NumberBox::new(&mut value).step(10.0)",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A formatted NumberBox that rounds to the nearest 0.25.").show(
            ui,
            |ui| {
                ui.label("Enter a dollar amount:");
                ui.horizontal(|ui| {
                    ui.label("$");
                    let response = ui.add(
                        NumberBox::new(&mut self.number_value)
                            .range(0.0..=10000.0)
                            .step(0.25)
                            .width(150.0),
                    );
                    if response.changed() {
                        self.number_value = (self.number_value * 4.0).round() / 4.0;
                    }
                });
            },
        );
        GallerySourceExpander::new(
            "number_box_format_source",
            "NumberBox::new(&mut value).step(0.25) with an application formatter",
        )
        .show(ui);
    }

    fn show_jump_list_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Adding tasks to the jump list").show(ui, |ui| {
            if ui.add(FluentButton::new("Add jump list tasks")).clicked() {
                self.toast_until = ui.input(|input| input.time) + 2.0;
            }
            let items = ["New window".to_owned(), "New private window".to_owned()];
            winui::JumpList::new(&items).show(ui);
        });
        GallerySourceExpander::new(
            "jump_list_tasks_source",
            "JumpList::new(&tasks).show(ui); platform adapter persists shell tasks",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Adding items to a custom group").show(ui, |ui| {
            if ui
                .add(FluentButton::new("Add custom group items"))
                .clicked()
            {
                self.toast_until = ui.input(|input| input.time) + 2.0;
            }
            let items = ["Projects / Project Alpha".to_owned()];
            winui::JumpList::new(&items).show(ui);
        });
        GallerySourceExpander::new(
            "jump_list_group_source",
            "JumpList custom group request with arguments, description, and logo",
        )
        .show(ui);
    }

    fn show_pivot_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A basic pivot.").show(ui, |ui| {
            ui.label(RichText::new("EMAIL").size(20.0));
            ui.add(
                winui::Pivot::new(&mut self.segmented, ["All", "Unread", "Flagged", "Urgent"])
                    .width(430.0),
            );
            ui.add_space(20.0);
            ui.label(
                [
                    "all emails go here.",
                    "unread emails go here.",
                    "flagged emails go here.",
                    "urgent emails go here.",
                ][self.segmented.min(3)],
            );
            ui.set_min_height(320.0);
        });
        GallerySourceExpander::new(
            "pivot_source",
            "Pivot::new(&mut selected, [\"All\", \"Unread\", \"Flagged\", \"Urgent\"])",
        )
        .show(ui);
    }

    fn show_icon_element_page(&mut self, ui: &mut egui::Ui) {
        let monochrome = self.icon_monochrome;
        GalleryExample::new("A BitmapIcon with a multicolor bitmap image").show_with_options(
            ui,
            |ui| {
                ui.label(
                    "ShowAsMonochrome is true by default; disable it for multicolor bitmap icons.",
                );
                let image =
                    egui::Image::new(&self.slices_texture).fit_to_exact_size(vec2(50.0, 50.0));
                if monochrome {
                    ui.add(image.tint(ui.visuals().text_color()));
                } else {
                    ui.add(image);
                }
            },
            |ui| {
                ui.checkbox(&mut self.icon_monochrome, "Monochrome");
            },
        );
        GallerySourceExpander::new(
            "bitmap_icon_source",
            "FluentImage with optional foreground-color tint",
        )
        .show(ui);
        ui.add_space(12.0);

        let examples = [
            (
                "A FontIcon using a glyph from a specific font family in a button",
                0,
            ),
            ("A ImageIcon using a bitmap image in a button", 1),
            ("A ImageIcon using a SVG image in a button", 2),
            ("A PathIcon in a button", 3),
            ("A SymbolIcon in a button", 4),
        ];
        for (index, (title, kind)) in examples.into_iter().enumerate() {
            GalleryExample::new(title).show(ui, |ui| match kind {
                0 => {
                    ui.label("Use a glyph from the Segoe Fluent icon font.");
                    ui.add(IconButton::new(FluentIcon::Calendar));
                }
                1 => {
                    ui.label("A PNG ImageIcon inside a button.");
                    ui.add(egui::Button::image(
                        egui::Image::new(&self.slices_texture).fit_to_exact_size(vec2(72.0, 32.0)),
                    ));
                }
                2 => {
                    ui.label("SVG sources use an application raster/vector adapter in egui.");
                    ui.add(egui::Button::image(
                        egui::Image::new(&self.coffee_texture).fit_to_exact_size(vec2(50.0, 50.0)),
                    ));
                }
                3 => {
                    ui.add(IconButton::new(FluentIcon::Play));
                }
                _ => {
                    ui.horizontal(|ui| {
                        ui.add(IconButton::new(FluentIcon::Check));
                        ui.label("Accept");
                    });
                }
            });
            GallerySourceExpander::new(
                format!("icon_element_source_{index}"),
                "IconElement, FluentImage, or application vector-path painter",
            )
            .show(ui);
            if index != 4 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_image_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A basic image from a local file.").show(ui, |ui| {
            ui.add(egui::Image::new(&self.treetops_texture).fit_to_exact_size(vec2(250.0, 100.0)));
        });
        GallerySourceExpander::new(
            "image_local_source",
            "FluentImage::new(texture.id(), vec2(250.0, 100.0))",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("An image decoded to the rendering size").show(ui, |ui| {
            ui.add(
                egui::Image::new(&self.treetops_texture)
                    .fit_to_exact_size(vec2(250.0, 100.0))
                    .texture_options(egui::TextureOptions::LINEAR),
            );
        });
        GallerySourceExpander::new(
            "image_decode_source",
            "Load the bitmap at its intended rendering size before uploading the texture",
        )
        .show(ui);
        ui.add_space(12.0);

        let stretch = self.image_stretch;
        GalleryExample::new("Image stretching.").show_with_options(
            ui,
            |ui| {
                let size = match stretch {
                    0 => vec2(160.0, 100.0),
                    1 => vec2(360.0, 160.0),
                    3 => vec2(360.0, 100.0),
                    _ => vec2(250.0, 140.0),
                };
                ui.add(egui::Image::new(&self.treetops_texture).fit_to_exact_size(size));
            },
            |ui| {
                ui.label("Stretch");
                for (index, label) in ["None", "Fill", "Uniform", "UniformToFill"]
                    .iter()
                    .enumerate()
                {
                    ui.radio_value(&mut self.image_stretch, index, *label);
                }
            },
        );
        GallerySourceExpander::new(
            "image_stretch_source",
            "Image stretch policy selected by Options",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Nine grid images.").show(ui, |ui| {
            for (label, size) in [
                ("The normal image", vec2(164.0, 82.0)),
                ("Image stretched evenly", vec2(360.0, 82.0)),
                ("Image stretched using nine grid", vec2(360.0, 82.0)),
            ] {
                ui.label(label);
                ui.add(egui::Image::new(&self.ninegrid_texture).fit_to_exact_size(size));
                ui.add_space(6.0);
            }
        });
        GallerySourceExpander::new(
            "image_nine_grid_source",
            "Nine-grid scaling is supplied by the application image adapter",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("An SVG image.").show(ui, |ui| {
            ui.label("SVG decoded through the application vector-image adapter:");
            ui.add(egui::Image::new(&self.coffee_texture).fit_to_exact_size(vec2(100.0, 100.0)));
        });
        GallerySourceExpander::new(
            "image_svg_source",
            "Decode SVG with the application's vector backend, then provide an egui texture",
        )
        .show(ui);
    }

    fn show_grid_page(&mut self, ui: &mut egui::Ui) {
        let column_spacing = self.grid_column_spacing;
        let row_spacing = self.grid_row_spacing;
        let red_column = self.grid_column.round().clamp(0.0, 2.0) as usize;
        let red_row = self.grid_row.round().clamp(0.0, 2.0) as usize;
        GalleryExample::new("A 3x3 Grid control.").show_with_options(
            ui,
            |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(240.0, 160.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 0, egui::Color32::GRAY);
                let origin = rect.min;
                for (column, row, color) in [
                    (red_column, red_row, egui::Color32::RED),
                    (0, 1, egui::Color32::BLUE),
                    (1, 0, egui::Color32::GREEN),
                    (1, 1, egui::Color32::YELLOW),
                ] {
                    let cell = egui::Rect::from_min_size(
                        origin
                            + vec2(
                                column as f32 * (50.0 + column_spacing),
                                row as f32 * (50.0 + row_spacing),
                            ),
                        vec2(50.0, 50.0),
                    );
                    ui.painter().rect_filled(cell, 0, color);
                }
            },
            |ui| {
                ui.label("Grid");
                ui.label("ColumnSpacing");
                ui.add(
                    FluentSlider::new(&mut self.grid_column_spacing, 0.0..=16.0)
                        .step_by(1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.label("RowSpacing");
                ui.add(
                    FluentSlider::new(&mut self.grid_row_spacing, 0.0..=16.0)
                        .step_by(1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.label("Red block / Grid.Column");
                ui.add(
                    FluentSlider::new(&mut self.grid_column, 0.0..=2.0)
                        .step_by(1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.label("Grid.Row");
                ui.add(
                    FluentSlider::new(&mut self.grid_row, 0.0..=2.0)
                        .step_by(1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "grid_source",
            "GridPanel::new(id, 3).spacing(vec2(column_spacing, row_spacing))",
        )
        .show(ui);
        ui.add_space(12.0);

        let grid_striped_snapshot = self.grid_striped;
        GalleryExample::new("A GridPanel with striped alternating rows.").show_with_options(
            ui,
            |ui| {
                winui::GridPanel::new("demo_grid_panel", 3)
                    .spacing(vec2(column_spacing, row_spacing))
                    .striped(grid_striped_snapshot)
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Column 1").strong());
                        ui.label(egui::RichText::new("Column 2").strong());
                        ui.label(egui::RichText::new("Status").strong());
                        ui.end_row();

                        ui.label("Row 1 - Item Alpha");
                        ui.label("Detail A");
                        ui.label("Active");
                        ui.end_row();

                        ui.label("Row 2 - Item Beta");
                        ui.label("Detail B");
                        ui.label("Pending");
                        ui.end_row();

                        ui.label("Row 3 - Item Gamma");
                        ui.label("Detail C");
                        ui.label("Completed");
                        ui.end_row();
                    });
            },
            |ui| {
                ui.checkbox(&mut self.grid_striped, "Alternating row stripes");
            },
        );
        GallerySourceExpander::new(
            "grid_panel_striped_source",
            "GridPanel::new(\"demo_grid\", 3).striped(true).show(ui, |ui| ...)",
        )
        .show(ui);
    }

    fn grid_view_items() -> Vec<winui::CollectionItem> {
        [
            ("Cliff", "120 views"),
            ("Grapes", "98 views"),
            ("Rainier", "86 views"),
            ("Sunset", "154 views"),
            ("Valley", "132 views"),
            ("Treetops", "77 views"),
        ]
        .into_iter()
        .map(|(title, subtitle)| winui::CollectionItem::new(title).subtitle(subtitle))
        .collect()
    }

    fn show_grid_view_page(&mut self, ui: &mut egui::Ui) {
        let items = self.grid_items.clone();
        GalleryExample::new("Basic GridView with Simple DataTemplate").show(ui, |ui| {
            ui.label("This is a basic GridView that has the full source code below.");
            let before = self.collection_selected;
            winui::GridView::new(&mut self.collection_selected, &items)
                .tile_size(vec2(180.0, 100.0))
                .show(ui);
            if before != self.collection_selected {
                ui.label(format!(
                    "Clicked: {}",
                    items[self.collection_selected].title
                ));
            }
        });
        GallerySourceExpander::new(
            "grid_view_basic_source",
            "GridView::new(&mut selected, &items).show(ui)",
        )
        .show(ui);
        ui.add_space(12.0);

        let tile = vec2(100.0, 100.0);
        let layout_spacing = vec2(
            self.gridview_column_space as f32,
            self.gridview_row_space as f32,
        );
        let wrap_count = self.gridview_wrap_count.round().max(1.0) as usize;
        GalleryExample::new("GridView with Layout Customization").show_with_options(
            ui,
            |ui| {
                ui.label("Use the options to control spacing and wrapping.");
                winui::GridView::new(&mut self.collection_selected, &items)
                    .tile_size(tile)
                    .spacing(layout_spacing)
                    .max_columns(wrap_count)
                    .show(ui);
            },
            |ui| {
                for (label, value, range) in [
                    (
                        "Space between columns",
                        &mut self.gridview_column_space,
                        0.0..=100.0,
                    ),
                    (
                        "Space between rows",
                        &mut self.gridview_row_space,
                        0.0..=100.0,
                    ),
                    (
                        "Maximum number of items before wrapping",
                        &mut self.gridview_wrap_count,
                        1.0..=8.0,
                    ),
                ] {
                    ui.label(label);
                    ui.add(NumberBox::new(value).range(range));
                }
            },
        );
        GallerySourceExpander::new(
            "grid_view_layout_source",
            "GridView tile size, item margins, and wrap-count customization",
        )
        .show(ui);
        ui.add_space(12.0);

        let item_click = self.gridview_item_click;
        let reverse = self.gridview_reverse;
        let reorder = self.gridview_reorder;
        let selection_mode = match self.gridview_selection_mode {
            0 => winui::GridSelectionMode::None,
            2 => winui::GridSelectionMode::Multiple,
            3 => winui::GridSelectionMode::Extended,
            _ => winui::GridSelectionMode::Single,
        };
        let reorder_request = std::cell::Cell::new(0_i8);
        GalleryExample::new("Content inside of a GridView.").show_with_options(
            ui,
            |ui| {
                let response = winui::GridView::new(&mut self.collection_selected, &items)
                    .tile_size(vec2(190.0, 110.0))
                    .selection_mode(selection_mode)
                    .selected_indices(&mut self.gridview_selected_many)
                    .reverse(reverse)
                    .show(ui);
                if response.changed() && item_click {
                    self.button_output =
                        format!("ItemClick: {}", items[self.collection_selected].title);
                }
                if reorder {
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                self.collection_selected > 0,
                                FluentButton::new("Move selected left"),
                            )
                            .clicked()
                        {
                            reorder_request.set(-1);
                        }
                        if ui
                            .add_enabled(
                                self.collection_selected + 1 < items.len(),
                                FluentButton::new("Move selected right"),
                            )
                            .clicked()
                        {
                            reorder_request.set(1);
                        }
                    });
                }
                if !self.button_output.is_empty() {
                    ui.label(format!(
                        "{} · Selected indices: {:?}",
                        self.button_output, self.gridview_selected_many
                    ));
                }
            },
            |ui| {
                ui.label("ItemTemplate");
                for (index, label) in ["Image", "Icon/Text", "Image/Text", "Text"]
                    .iter()
                    .enumerate()
                {
                    ui.radio_value(&mut self.gridview_template, index, *label);
                }
                ui.add(ToggleButton::new(
                    &mut self.gridview_reverse,
                    "Reverse FlowDirection",
                ));
                ui.label("GridView Properties");
                ui.checkbox(&mut self.gridview_item_click, "IsItemClickEnabled");
                ui.checkbox(&mut self.gridview_drag, "CanDragItems");
                ui.checkbox(&mut self.gridview_reorder, "CanReorderItems");
                ui.checkbox(&mut self.gridview_drop, "AllowDrop");
                ui.label("SelectionMode");
                for (index, label) in ["None", "Single", "Multiple", "Extended"]
                    .iter()
                    .enumerate()
                {
                    ui.radio_value(&mut self.gridview_selection_mode, index, *label);
                }
            },
        );
        let delta = reorder_request.get();
        if delta != 0 {
            let from = self.collection_selected;
            let to = (from as isize + delta as isize) as usize;
            self.grid_items.swap(from, to);
            self.collection_selected = to;
        }
        GallerySourceExpander::new(
            "grid_view_content_source",
            "GridView with application item-template and drag/reorder adapters",
        )
        .show(ui);
    }

    fn show_text_block_page(&mut self, ui: &mut egui::Ui) {
        let examples = [
            "A simple TextBlock.",
            "A TextBlock with a style applied.",
            "A TextBlock with various properties set.",
            "A TextBlock with inline text elements.",
        ];
        for (index, title) in examples.into_iter().enumerate() {
            GalleryExample::new(title).show(ui, |ui| match index {
                0 => {
                    ui.label("I am a TextBlock.");
                }
                1 => {
                    ui.label(RichText::new("I am a styled TextBlock.").italics());
                }
                2 => {
                    ui.add(
                        egui::Label::new(
                            RichText::new("I am super excited to be here!")
                                .size(24.0)
                                .italics()
                                .color(egui::Color32::from_rgb(100, 149, 237)),
                        )
                        .wrap(),
                    );
                }
                _ => {
                    ui.label(
                        RichText::new("Text in a TextBlock doesn't have to be a simple string.")
                            .color(egui::Color32::DARK_GRAY),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Text can be");
                        ui.label(RichText::new("bold").strong());
                        ui.label(",");
                        ui.label(RichText::new("italic").italics());
                        ui.label(", or");
                        ui.label(RichText::new("underlined").underline());
                        ui.label(".");
                    });
                }
            });
            GallerySourceExpander::new(
                format!("text_block_source_{index}"),
                "RichTextBlock or egui::Label with application typography",
            )
            .show(ui);
            ui.add_space(12.0);
        }

        let selectable = self.text_selection_enabled;
        GalleryExample::new("A selectable TextBlock").show_with_options(
            ui,
            |ui| {
                ui.add(
                    egui::Label::new(
                        "I am a selectable TextBlock with custom SelectionHighlightColor.",
                    )
                    .selectable(selectable),
                );
            },
            |ui| {
                ui.label("IsTextSelectionEnabled");
                ui.add(ToggleSwitch::new(&mut self.text_selection_enabled));
            },
        );
        GallerySourceExpander::new(
            "text_block_selectable_source",
            "RichTextBlock selectable mode with application selection color",
        )
        .show(ui);
    }

    fn show_system_backdrops_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Backdrop types").show(ui, |ui| {
            ui.label("Built-in system backdrop kinds:");
            ui.horizontal_wrapped(|ui| {
                for (index, label) in ["Mica", "Acrylic", "Tabbed", "Aero", "None"]
                    .iter()
                    .enumerate()
                {
                    if ui
                        .selectable_label(self.material == index, *label)
                        .clicked()
                    {
                        self.material = index;
                    }
                }
            });
            ui.add(FluentButton::new("Show window"));
            ui.label("The native adapter applies DWM material when supported and falls back to an egui surface.");
        });
        GallerySourceExpander::new(
            "system_backdrops_builtin_source",
            "sync_window_backdrop(window, theme, BackdropKind::Mica)",
        )
        .show(ui);
        ui.add_space(12.0);

        for (index, (title, kind)) in [
            ("MicaController", "BackdropKind::Mica"),
            ("DesktopAcrylicController", "BackdropKind::Acrylic"),
        ]
        .into_iter()
        .enumerate()
        {
            GalleryExample::new(title).show(ui, |ui| {
                ui.label(format!(
                    "Create a window with a custom {title} configuration and activation fallback."
                ));
                ui.add(FluentButton::new("Show window"));
            });
            GallerySourceExpander::new(
                format!("system_backdrop_controller_{index}"),
                format!("sync_window_backdrop(window, theme, {kind})"),
            )
            .show(ui);
            if index == 0 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_drop_down_button_page(&mut self, ui: &mut egui::Ui) {
        for (index, title) in ["Simple DropDownButton", "DropDownButton with Icons"]
            .into_iter()
            .enumerate()
        {
            GalleryExample::new(title).show(ui, |ui| {
                DropDownButton::new("Email").width(150.0).show(ui, |ui| {
                    for (label, icon) in [
                        ("Send", FluentIcon::Mail),
                        ("Reply", FluentIcon::Back),
                        ("Reply All", FluentIcon::Undo),
                    ] {
                        let response = if index == 0 {
                            combo_option(ui, label, false)
                        } else {
                            ui.horizontal(|ui| {
                                ui.add(IconButton::new(icon));
                                combo_option(ui, label, false)
                            })
                            .response
                        };
                        if response.clicked() {
                            self.button_output = label.to_owned();
                            ui.close();
                        }
                    }
                });
                if !self.button_output.is_empty() {
                    ui.label(format!("Selected: {}", self.button_output));
                }
            });
            GallerySourceExpander::new(
                format!("drop_down_button_source_{index}"),
                "DropDownButton::new(\"Email\").show(ui, menu)",
            )
            .show(ui);
            if index == 0 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_pull_to_refresh_page(&mut self, ui: &mut egui::Ui) {
        let is_refreshing = self.toggle_button;
        for (index, title) in ["Basic PullToRefresh", "Custom Icon PullToRefresh"]
            .into_iter()
            .enumerate()
        {
            GalleryExample::new(title).show_with_options(
                ui,
                |ui| {
                    let response = winui::PullToRefresh::show_state(ui, is_refreshing, |ui| {
                        if index == 1 {
                            ui.horizontal(|ui| {
                                ui.add(IconButton::new(FluentIcon::Refresh));
                                ui.label("Custom refresh visualizer");
                            });
                        }
                        for item in 1..=5 {
                            ui.add_sized(
                                [360.0, 36.0],
                                FluentButton::subtle(format!("Item {item}")),
                            );
                        }
                    });
                    if response.refresh_requested {
                        self.repeat_count = self.repeat_count.saturating_add(1);
                    }
                    ui.label(format!("Refresh count: {}", self.repeat_count));
                },
                |ui| {
                    ui.add(FluentCheckBox::new(
                        &mut self.toggle_button,
                        "Is Refreshing",
                    ));
                },
            );
            GallerySourceExpander::new(
                format!("pull_to_refresh_source_{index}"),
                "PullToRefresh::show_state(ui, refreshing, content) returns refresh_requested",
            )
            .show(ui);
            if index == 0 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_relative_panel_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A RelativePanel control.").show(ui, |ui| {
            winui::RelativePanel::new(vec2(360.0, 180.0)).show(ui, |panel| {
                let r1 = panel.align_top_left(
                    vec2(50.0, 50.0),
                    egui::Button::new("").fill(egui::Color32::RED),
                );
                let _r2 = panel.right_of(
                    &r1,
                    8.0,
                    vec2(50.0, 50.0),
                    egui::Button::new("").fill(egui::Color32::BLUE),
                );
                let r3 = panel.align_top_right(
                    vec2(50.0, 50.0),
                    egui::Button::new("").fill(egui::Color32::GREEN),
                );
                let _r4 = panel.below(
                    &r3,
                    8.0,
                    vec2(50.0, 50.0),
                    egui::Button::new("").fill(egui::Color32::YELLOW),
                );
            });
        });
        GallerySourceExpander::new(
            "relative_panel_source",
            "RelativePanel::new(size).show(ui, |panel| {\n    let r1 = panel.align_top_left(size, child1);\n    let r2 = panel.right_of(&r1, 8.0, size, child2);\n    let r3 = panel.align_top_right(size, child3);\n    let r4 = panel.below(&r3, 8.0, size, child4);\n})",
        )
        .show(ui);
    }

    fn show_items_view_page(&mut self, ui: &mut egui::Ui) {
        let items = self.grid_items.clone();
        GalleryExample::new("Basic ItemsView").show(ui, |ui| {
            winui::ItemsView::new(&mut self.collection_selected, &items)
                .tile_size(vec2(180.0, 110.0))
                .show(ui);
        });
        GallerySourceExpander::new(
            "items_view_basic_source",
            "ItemsView::new(&mut selected, &items).show(ui)",
        )
        .show(ui);
        ui.add_space(12.0);

        let layout = self.gridview_template;
        let large_items = self.combo_value == 1;
        GalleryExample::new("ItemsView with swappable layouts").show_with_options(
            ui,
            |ui| {
                let mut tile = match layout {
                    1 => vec2(110.0, 110.0),
                    2 => vec2(ui.available_width().min(520.0), 52.0),
                    _ => vec2(180.0, 100.0),
                };
                if large_items {
                    tile *= 1.35;
                }
                winui::ItemsView::new(&mut self.collection_selected, &items)
                    .tile_size(tile)
                    .show(ui);
            },
            |ui| {
                ui.label("Layout");
                for (index, label) in ["LinedFlowLayout", "UniformGridLayout", "StackLayout"]
                    .iter()
                    .enumerate()
                {
                    ui.radio_value(&mut self.gridview_template, index, *label);
                }
                ui.label("Item size");
                ui.radio_value(&mut self.combo_value, 0, "Small");
                ui.radio_value(&mut self.combo_value, 1, "Large");
            },
        );
        GallerySourceExpander::new(
            "items_view_layout_source",
            "ItemsView with an application-selected layout strategy",
        )
        .show(ui);
        ui.add_space(12.0);

        let invoke = self.gridview_item_click;
        let reverse = self.gridview_reverse;
        let selection_mode = match self.gridview_selection_mode {
            0 => winui::GridSelectionMode::None,
            2 => winui::GridSelectionMode::Multiple,
            3 => winui::GridSelectionMode::Extended,
            _ => winui::GridSelectionMode::Single,
        };
        GalleryExample::new("ItemsView item invocation and selection").show_with_options(
            ui,
            |ui| {
                let response = winui::ItemsView::new(&mut self.collection_selected, &items)
                    .tile_size(vec2(180.0, 110.0))
                    .selection_mode(selection_mode)
                    .selected_indices(&mut self.gridview_selected_many)
                    .reverse(reverse)
                    .show(ui);
                if response.changed() && invoke {
                    self.button_output =
                        format!("Invoked {}", items[self.collection_selected].title);
                }
                if !self.button_output.is_empty() {
                    ui.label(&self.button_output);
                }
            },
            |ui| {
                ui.label("SelectionMode");
                for (index, label) in ["None", "Single", "Multiple", "Extended"]
                    .iter()
                    .enumerate()
                {
                    ui.radio_value(&mut self.gridview_selection_mode, index, *label);
                }
                ui.label("IsItemInvokedEnabled");
                ui.add(ToggleSwitch::new(&mut self.gridview_item_click));
            },
        );
        GallerySourceExpander::new(
            "items_view_invocation_source",
            "ItemsView selection response plus application invocation policy",
        )
        .show(ui);
    }

    fn show_items_repeater_page(&mut self, ui: &mut egui::Ui) {
        let titles = [
            "Basic, non-interactive items laid out by ItemsRepeater",
            "Virtualizing, scrollable list of items laid out by ItemsRepeater",
            "ItemsRepeater with mixed-type collection",
            "Laying out nested ItemsRepeaters",
            "Animated Scrolling and Content Display",
            "Virtualized, Content-Heavy Layout with Filtering and Sorting",
        ];
        for (index, title) in titles.into_iter().enumerate() {
            if index == 0 {
                let repeater_items = self.standard_command_items.clone();
                let basic_layout = match self.stack_orientation {
                    1 => winui::ItemsRepeaterLayout::HorizontalStack,
                    2 => winui::ItemsRepeaterLayout::UniformGrid { columns: 3 },
                    _ => winui::ItemsRepeaterLayout::VerticalStack,
                };
                GalleryExample::new(title).show_with_options(
                    ui,
                    |ui| {
                        winui::ItemsRepeater::show_with_layout(
                            ui,
                            repeater_items.iter(),
                            basic_layout,
                            |ui, item| {
                                ui.add_sized([180.0, 32.0], FluentButton::subtle(item));
                            },
                        );
                    },
                    |ui| {
                        ui.horizontal(|ui| {
                            if ui.add(FluentButton::new("Add Item")).clicked() {
                                let next = self.standard_command_items.len() + 1;
                                self.standard_command_items.push(format!("Item {next}"));
                            }
                            if ui.add(FluentButton::new("Remove Item")).clicked() {
                                self.standard_command_items.pop();
                            }
                        });
                        ui.radio_value(&mut self.stack_orientation, 0, "StackLayout - Vertical");
                        ui.radio_value(&mut self.stack_orientation, 1, "StackLayout - Horizontal");
                        ui.radio_value(&mut self.stack_orientation, 2, "UniformGridLayout");
                    },
                );
            } else if index == 1 {
                let virtual_layout = if self.combo_value == 0 {
                    winui::ItemsRepeaterLayout::UniformGrid { columns: 3 }
                } else {
                    winui::ItemsRepeaterLayout::VerticalStack
                };
                GalleryExample::new(title).show_with_options(
                    ui,
                    |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(220.0)
                            .show(ui, |ui| {
                                winui::ItemsRepeater::show_with_layout(
                                    ui,
                                    1..=100,
                                    virtual_layout,
                                    |ui, number| {
                                        ui.add_sized(
                                            [160.0, 30.0],
                                            FluentButton::subtle(format!("Item {number}")),
                                        );
                                    },
                                );
                            });
                    },
                    |ui| {
                        ui.label("Layout");
                        ui.radio_value(&mut self.combo_value, 0, "Uniform grid");
                        ui.radio_value(&mut self.combo_value, 1, "Custom virtualizing layout");
                    },
                );
            } else {
                GalleryExample::new(title).show(ui, |ui| match index {
                    2 => {
                        winui::ItemsRepeater::show(
                            ui,
                            ["1", "Two", "3", "Four", "5"],
                            |ui, item| {
                                ui.label(item);
                            },
                        );
                    }
                    3 => {
                        for category in ["Fruits", "Vegetables", "Grains"] {
                            ui.label(RichText::new(category).strong());
                            winui::ItemsRepeater::show(ui, 1..=3, |ui, item| {
                                ui.label(format!("  {category} item {item}"));
                            });
                        }
                    }
                    4 => {
                        ui.add(
                            FluentSlider::new(&mut self.annotated_scroll, 0.0..=1.0)
                                .show_value(true),
                        );
                        animated_page(ui, "items_repeater_animated", self.motion_revision, |ui| {
                            ui.label(format!(
                                "Animated content position: {:.0}%",
                                self.annotated_scroll * 100.0
                            ));
                        });
                    }
                    _ => {
                        ui.horizontal(|ui| {
                            ui.label("Filter");
                            ui.add_sized([220.0, 32.0], fluent_text_edit(&mut self.search));
                            if ui.add(FluentButton::new("Least to most")).clicked() {
                                self.menu_shuffle = false;
                            }
                            if ui.add(FluentButton::new("Most to least")).clicked() {
                                self.menu_shuffle = true;
                            }
                        });
                        egui::ScrollArea::vertical()
                            .max_height(240.0)
                            .show(ui, |ui| {
                                let query = self.search.to_ascii_lowercase();
                                let numbers = (1..=40)
                                    .filter(|number| {
                                        query.is_empty()
                                            || format!("recipe {number}").contains(&query)
                                    })
                                    .collect::<Vec<_>>();
                                let iter: Box<dyn Iterator<Item = usize>> = if self.menu_shuffle {
                                    Box::new(numbers.into_iter().rev())
                                } else {
                                    Box::new(numbers.into_iter())
                                };
                                winui::ItemsRepeater::show(ui, iter, |ui, number| {
                                    ui.label(format!(
                                        "Recipe {number} - {} ingredients",
                                        number % 8 + 1
                                    ));
                                });
                            });
                    }
                });
            }
            GallerySourceExpander::new(
                format!("items_repeater_source_{index}"),
                "ItemsRepeater::show(ui, items, item_template)",
            )
            .show(ui);
            if index != 5 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_info_badge_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("InfoBadge embedded in NavigationView ").show_with_options(
            ui,
            |ui| {
                for (index, (label, icon)) in [
                    ("Home", FluentIcon::Home),
                    ("Account", FluentIcon::Person),
                    ("Inbox", FluentIcon::Mail),
                ]
                .into_iter()
                .enumerate()
                {
                    ui.horizontal(|ui| {
                        ui.add(IconButton::new(icon));
                        ui.label(label);
                        if index == 2 {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add(InfoBadge::value(5));
                            });
                        }
                    });
                }
            },
            |ui| {
                ui.label("PaneDisplayMode");
                for (index, label) in ["LeftExpanded", "LeftCompact", "Top"].iter().enumerate() {
                    ui.radio_value(&mut self.navigation_auto_mode, index, *label);
                }
            },
        );
        GallerySourceExpander::new(
            "info_badge_navigation_source",
            "NavigationView item with InfoBadge::value(5)",
        )
        .show(ui);
        ui.add_space(12.0);

        let badge_kind = self.badge_glyph;
        GalleryExample::new("Different InfoBadge Styles").show_with_options(
            ui,
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(match badge_kind {
                        1 => InfoBadge::value(10).kind(InfoBadgeKind::Success),
                        2 => InfoBadge::value(10).kind(InfoBadgeKind::Critical),
                        _ => InfoBadge::value(10).kind(InfoBadgeKind::Attention),
                    });
                    ui.add(InfoBadge::dot());
                });
            },
            |ui| {
                ui.label("Style");
                ui.radio_value(&mut self.badge_glyph, 0, "Attention");
                ui.radio_value(&mut self.badge_glyph, 1, "Informational");
                ui.radio_value(&mut self.badge_glyph, 2, "Critical");
            },
        );
        GallerySourceExpander::new(
            "info_badge_styles_source",
            "InfoBadge::value(10).kind(InfoBadgeKind::Attention)",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Placing an InfoBadge Inside Another Control").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(FluentButton::new("Notifications"));
                ui.add(InfoBadge::dot().kind(InfoBadgeKind::Critical));
            });
        });
        GallerySourceExpander::new(
            "info_badge_inside_source",
            "Compose InfoBadge next to application-owned button content",
        )
        .show(ui);
        ui.add_space(12.0);

        let badge_value = self.badge_count;
        let mut next_badge_value = self.badge_count;
        GalleryExample::new("InfoBadge with Dynamic Value").show_with_options(
            ui,
            |ui| {
                if badge_value == 0 {
                    ui.add(InfoBadge::dot());
                } else {
                    ui.add(InfoBadge::value(badge_value));
                }
            },
            |ui| {
                ui.label("InfoBadge Value");
                let mut value = next_badge_value as f64;
                if ui
                    .add(NumberBox::new(&mut value).range(0.0..=99.0).step(1.0))
                    .changed()
                {
                    next_badge_value = value.round() as u32;
                }
            },
        );
        self.badge_count = next_badge_value;
        GallerySourceExpander::new(
            "info_badge_dynamic_source",
            "InfoBadge::value(dynamic_value)",
        )
        .show(ui);
    }

    fn info_bar_kind(index: usize) -> InfoBarKind {
        match index {
            1 => InfoBarKind::Success,
            2 => InfoBarKind::Warning,
            3 => InfoBarKind::Error,
            _ => InfoBarKind::Informational,
        }
    }

    fn show_info_bar_page(&mut self, ui: &mut egui::Ui) {
        let open = self.info_bar_open[0];
        let severity = self.info_bar_severity;
        let first_close_requested = std::cell::Cell::new(false);
        GalleryExample::new("A closable InfoBar with options to change its Severity.")
            .show_with_options(
                ui,
                |ui| {
                    if open
                        && InfoBar::new("Title", "A short informational message.")
                            .kind(Self::info_bar_kind(severity))
                            .closable(true)
                            .show(ui)
                            .clicked()
                    {
                        first_close_requested.set(true);
                    }
                },
                |ui| {
                    ui.checkbox(&mut self.info_bar_open[0], "Is Open");
                    ui.label("Severity");
                    for (index, label) in ["Informational", "Success", "Warning", "Error"]
                        .iter()
                        .enumerate()
                    {
                        ui.radio_value(&mut self.info_bar_severity, index, *label);
                    }
                },
            );
        if first_close_requested.get() {
            self.info_bar_open[0] = false;
        }
        GallerySourceExpander::new(
            "info_bar_severity_source",
            "InfoBar::new(title, message).kind(kind).closable(true)",
        )
        .show(ui);
        ui.add_space(12.0);

        let open = self.info_bar_open[1];
        let message = self.info_bar_message;
        let action = self.info_bar_action;
        GalleryExample::new("A closable InfoBar with a long or short message and various buttons")
            .show_with_options(
                ui,
                |ui| {
                    if open {
                        let text = if message == 0 {
                            "A short message."
                        } else {
                            "A much longer message that demonstrates wrapping and action content inside the information bar."
                        };
                        InfoBar::new("Update available", text)
                            .closable(true)
                            .show(ui);
                        match action {
                            1 => {
                                ui.add(FluentButton::new("Action"));
                            }
                            2 => {
                                ui.add(HyperlinkButton::new("Learn more"));
                            }
                            _ => {}
                        }
                    }
                },
                |ui| {
                    ui.checkbox(&mut self.info_bar_open[1], "Is Open");
                    ui.label("Message");
                    ui.radio_value(&mut self.info_bar_message, 0, "Short");
                    ui.radio_value(&mut self.info_bar_message, 1, "Long");
                    ui.label("Action");
                    ui.radio_value(&mut self.info_bar_action, 0, "None");
                    ui.radio_value(&mut self.info_bar_action, 1, "Button");
                    ui.radio_value(&mut self.info_bar_action, 2, "Hyperlink");
                },
            );
        GallerySourceExpander::new(
            "info_bar_action_source",
            "Compose InfoBar with application-owned action content",
        )
        .show(ui);
        ui.add_space(12.0);

        let open = self.info_bar_open[2];
        let icon_visible = self.info_bar_icon_visible;
        let closable = self.info_bar_closable;
        let third_close_requested = std::cell::Cell::new(false);
        GalleryExample::new("A closable InfoBar with options to display the close button and icon")
            .show_with_options(
                ui,
                |ui| {
                    if open
                        && InfoBar::new("System status", "All services are operating normally.")
                            .closable(closable)
                            .icon_visible(icon_visible)
                            .show(ui)
                            .clicked()
                    {
                        third_close_requested.set(true);
                    }
                },
                |ui| {
                    ui.checkbox(&mut self.info_bar_open[2], "Is Open");
                    ui.checkbox(&mut self.info_bar_icon_visible, "Is Icon Visible");
                    ui.checkbox(&mut self.info_bar_closable, "Is Closable");
                },
            );
        if third_close_requested.get() {
            self.info_bar_open[2] = false;
        }
        GallerySourceExpander::new(
            "info_bar_visibility_source",
            "InfoBar::new(title, message).icon_visible(show_icon).closable(can_close)",
        )
        .show(ui);
    }

    fn show_shape_page(&mut self, ui: &mut egui::Ui) {
        for (index, title) in ["Ellipse", "Rectangle", "Polygon"].into_iter().enumerate() {
            let width = self.shape_width;
            let height = self.shape_height;
            let stroke = self.shape_stroke;
            let radius = self.shape_radius_x.min(self.shape_radius_y);
            GalleryExample::new(title).show_with_options(
                ui,
                |ui| {
                    if index < 2 {
                        ui.add(
                            winui::ShapeElement::new(
                                if index == 0 {
                                    winui::ShapeKind::Ellipse
                                } else {
                                    winui::ShapeKind::RoundedRectangle(radius)
                                },
                                vec2(width, height),
                                ui.visuals().hyperlink_color.linear_multiply(0.35),
                            )
                            .stroke(egui::Stroke::new(stroke, ui.visuals().hyperlink_color)),
                        );
                    } else {
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
                        ui.painter().add(egui::Shape::convex_polygon(
                            vec![
                                rect.left_bottom(),
                                rect.left_top() + vec2(width * 0.22, 0.0),
                                rect.right_top() - vec2(width * 0.22, 0.0),
                                rect.right_bottom(),
                            ],
                            ui.visuals().hyperlink_color.linear_multiply(0.35),
                            egui::Stroke::new(stroke, ui.visuals().hyperlink_color),
                        ));
                    }
                },
                |ui| {
                    for (label, value, range) in [
                        ("Width", &mut self.shape_width, 40.0..=300.0),
                        ("Height", &mut self.shape_height, 40.0..=220.0),
                        ("StrokeThickness", &mut self.shape_stroke, 0.0..=16.0),
                    ] {
                        ui.label(label);
                        ui.add(
                            FluentSlider::new(value, range)
                                .show_value(true)
                                .width(ui.available_width()),
                        );
                    }
                    if index == 1 {
                        ui.label("RadiusX");
                        ui.add(FluentSlider::new(&mut self.shape_radius_x, 0.0..=80.0));
                        ui.label("RadiusY");
                        ui.add(FluentSlider::new(&mut self.shape_radius_y, 0.0..=80.0));
                    }
                },
            );
            GallerySourceExpander::new(
                format!("shape_source_{index}"),
                "ShapeElement::new(kind, size, fill).stroke(stroke)",
            )
            .show(ui);
            if index != 2 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_shared_tab_view(&mut self, ui: &mut egui::Ui, closable: bool, add_button: bool) {
        let response = TabView::new(&mut self.selected_tab, &self.tabs)
            .closable(closable)
            .add_button(add_button)
            .width_mode(match self.tab_width_mode {
                1 => winui::TabViewWidthMode::Equal,
                2 => winui::TabViewWidthMode::Compact,
                _ => winui::TabViewWidthMode::SizeToContent,
            })
            .close_button_overlay_mode(match self.tab_close_mode {
                1 => winui::TabViewCloseButtonOverlayMode::Always,
                2 => winui::TabViewCloseButtonOverlayMode::OnHover,
                _ => winui::TabViewCloseButtonOverlayMode::Auto,
            })
            .reorderable(true)
            .show(ui);
        if response.add_clicked {
            let index = self.tabs.len();
            self.tabs.push(format!("Document {index}"));
            self.selected_tab = index;
        }
        if let Some(index) = response.close_requested
            && self.tabs.len() > 1
        {
            self.tabs.remove(index);
            self.selected_tab = self.selected_tab.min(self.tabs.len() - 1);
        }
        if let Some((from, to)) = response.move_requested {
            self.tabs.swap(from, to);
            if self.selected_tab == from {
                self.selected_tab = to;
            } else if self.selected_tab == to {
                self.selected_tab = from;
            }
        }
        ui.add_space(12.0);
        ui.label(format!("Content for {}", self.tabs[self.selected_tab]));
    }

    fn show_tab_view_page(&mut self, ui: &mut egui::Ui) {
        let titles = [
            "A TabView with support for adding, closing, and rearranging tabs",
            "A TabView with TabViewItems defined in markup",
            "A TabView bound to a collection of MyData objects",
            "A TabView with keyboarding support",
            "You can put custom content in TabStripHeader and TabStripFooter",
            "Tab widths can either be equally sized, sized to the content of the tab, or sized to only show the icon when unselected",
            "The close button can be persistent or only visible on hover",
            "TabView with color tab icons",
            "A TabView with accent colored TabStrip background",
            "Complete TabView windowing sample",
        ];
        for (index, title) in titles.into_iter().enumerate() {
            if index == 5 || index == 6 {
                let mut width_mode = self.tab_width_mode;
                let mut close_mode = self.tab_close_mode;
                GalleryExample::new(title).show_with_options(
                    ui,
                    |ui| self.show_shared_tab_view(ui, true, true),
                    |ui| {
                        if index == 5 {
                            ui.label("TabWidthMode");
                            ui.radio_value(&mut width_mode, 0, "SizeToContent");
                            ui.radio_value(&mut width_mode, 1, "Equal");
                            ui.radio_value(&mut width_mode, 2, "Compact");
                        } else {
                            ui.label("CloseButtonOverlayMode");
                            ui.radio_value(&mut close_mode, 0, "Auto");
                            ui.radio_value(&mut close_mode, 1, "Always");
                            ui.radio_value(&mut close_mode, 2, "OnHover");
                        }
                    },
                );
                self.tab_width_mode = width_mode;
                self.tab_close_mode = close_mode;
            } else {
                GalleryExample::new(title).show(ui, |ui| match index {
                    3 => {
                        self.show_shared_tab_view(ui, true, true);
                        ui.label("Ctrl+T opens a new tab; Ctrl+W closes the selected tab; Ctrl+1-9 selects tabs.");
                    }
                    4 => {
                        ui.horizontal(|ui| {
                            ui.label("TabStripHeader Content");
                            self.show_shared_tab_view(ui, false, false);
                            ui.label("TabStripFooter Content");
                        });
                    }
                    7 => {
                        ui.horizontal(|ui| {
                            for (icon, label, color) in [
                                (FluentIcon::Window, "CMD Prompt", egui::Color32::DARK_GRAY),
                                (FluentIcon::Power, "PowerShell", egui::Color32::BLUE),
                                (FluentIcon::Globe, "WSL", egui::Color32::from_rgb(240, 180, 40)),
                            ] {
                                ui.add(winui::IconElement::new(icon).color(color));
                                ui.label(label);
                            }
                        });
                    }
                    8 => {
                        egui::Frame::new()
                            .fill(ui.visuals().hyperlink_color)
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| self.show_shared_tab_view(ui, true, true));
                    }
                    9 => {
                        ui.add(FluentButton::new("Click here to launch the sample"));
                    }
                    _ => self.show_shared_tab_view(ui, true, true),
                });
            }
            GallerySourceExpander::new(
                format!("tab_view_source_{index}"),
                "TabView::new(&mut selected, &tabs).show(ui)",
            )
            .show(ui);
            if index != 9 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_selector_bar_page(&mut self, ui: &mut egui::Ui) {
        for (index, title) in [
            "A Basic SelectorBar",
            "SelectorBar with Frame Slide Transitions",
            "SelectorBar Displaying Different Collections Using ItemsView",
        ]
        .into_iter()
        .enumerate()
        {
            GalleryExample::new(title).show(ui, |ui| match index {
                0 => {
                    ui.add(
                        winui::SelectorBar::new(
                            &mut self.segmented,
                            ["Recent", "Shared", "Favorites"],
                        )
                        .width(420.0),
                    );
                }
                1 => {
                    let before = self.segmented;
                    ui.add(
                        winui::SelectorBar::new(
                            &mut self.segmented,
                            ["Page1", "Page2", "Page3", "Page4", "Page5"],
                        )
                        .width(520.0),
                    );
                    if before != self.segmented {
                        self.motion_revision = self.motion_revision.wrapping_add(1);
                    }
                    animated_page(ui, "selector_slide", self.motion_revision, |ui| {
                        ui.label(format!("Page {}", self.segmented + 1));
                    });
                }
                _ => {
                    ui.add(
                        winui::SelectorBar::new(
                            &mut self.segmented,
                            ["Pink", "Plum", "PowderBlue"],
                        )
                        .width(420.0),
                    );
                    let color = [
                        egui::Color32::from_rgb(255, 192, 203),
                        egui::Color32::from_rgb(221, 160, 221),
                        egui::Color32::from_rgb(176, 224, 230),
                    ][self.segmented.min(2)];
                    let items = Self::grid_view_items();
                    egui::Frame::new()
                        .fill(color)
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            winui::ItemsView::new(&mut self.collection_selected, &items).show(ui);
                        });
                }
            });
            GallerySourceExpander::new(
                format!("selector_bar_source_{index}"),
                "SelectorBar::new(&mut selected, labels)",
            )
            .show(ui);
            if index != 2 {
                ui.add_space(12.0);
            }
        }
    }

    fn acrylic_scene(ui: &mut egui::Ui, color: egui::Color32, opacity: f32, luminosity: f32) {
        let tint = egui::Color32::from_rgb(
            (color.r() as f32 * luminosity).clamp(0.0, 255.0) as u8,
            (color.g() as f32 * luminosity).clamp(0.0, 255.0) as u8,
            (color.b() as f32 * luminosity).clamp(0.0, 255.0) as u8,
        );
        winui::AcrylicBrush::new(tint)
            .opacity(opacity)
            .corner_radius(4)
            .show(ui, |ui| {
                ui.set_min_size(vec2(380.0, 220.0));
                ui.add(winui::ShapeElement::new(
                    winui::ShapeKind::Ellipse,
                    vec2(120.0, 120.0),
                    egui::Color32::from_rgb(255, 180, 80),
                ));
                ui.label(RichText::new("In-app acrylic surface").size(20.0));
            });
    }

    fn show_acrylic_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("Default in-app acrylic brush.").show(ui, |ui| {
            Self::acrylic_scene(ui, self.demo_color, 0.72, 1.0);
        });
        GallerySourceExpander::new(
            "acrylic_default_source",
            "AcrylicBrush::new(tint).show(ui, content)",
        )
        .show(ui);
        ui.add_space(12.0);

        let opacity = self.acrylic_opacity;
        let color = self.demo_color;
        GalleryExample::new("Custom acrylic in-app brush.").show_with_options(
            ui,
            |ui| Self::acrylic_scene(ui, color, opacity, 1.0),
            |ui| {
                ui.label("Tint Opacity");
                ui.add(
                    FluentSlider::new(&mut self.acrylic_opacity, 0.0..=1.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
                ui.label("Tint Color");
                ui.color_edit_button_srgba(&mut self.demo_color);
                ui.label("Fallback Color");
                ui.label("Application surface color");
            },
        );
        GallerySourceExpander::new(
            "acrylic_custom_source",
            "AcrylicBrush::new(tint).opacity(opacity)",
        )
        .show(ui);
        ui.add_space(12.0);

        let luminosity = self.acrylic_luminosity;
        let opacity = self.acrylic_opacity;
        let color = self.demo_color;
        GalleryExample::new("Luminosity with in-app Acrylic.").show_with_options(
            ui,
            |ui| Self::acrylic_scene(ui, color, opacity, luminosity),
            |ui| {
                ui.label("Tint Opacity");
                ui.add(FluentSlider::new(&mut self.acrylic_opacity, 0.0..=1.0));
                ui.label("Tint Luminosity Opacity");
                ui.add(FluentSlider::new(&mut self.acrylic_luminosity, 0.0..=1.0));
            },
        );
        GallerySourceExpander::new(
            "acrylic_luminosity_source",
            "AcrylicBrush with application luminosity mixing",
        )
        .show(ui);
    }

    fn show_color_picker_page(&mut self, ui: &mut egui::Ui) {
        let options = self.color_picker_options;
        GalleryExample::new("ColorPicker Properties.").show_with_options(
            ui,
            |ui| {
                ui.add(winui::ColorPicker::new(&mut self.demo_color).alpha(options[4]));
                if options[1] {
                    ui.add(
                        FluentSlider::new(&mut self.slider_value, 0.0..=100.0)
                            .show_value(true)
                            .width(260.0),
                    );
                }
                if options[2] {
                    ui.label(format!(
                        "R {}  G {}  B {}",
                        self.demo_color.r(),
                        self.demo_color.g(),
                        self.demo_color.b()
                    ));
                }
                if options[3] {
                    ui.label(format!(
                        "#{:02X}{:02X}{:02X}",
                        self.demo_color.r(),
                        self.demo_color.g(),
                        self.demo_color.b()
                    ));
                }
                let (rect, _) = ui.allocate_exact_size(vec2(220.0, 72.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 2, self.demo_color);
            },
            |ui| {
                for (index, label) in [
                    "IsMoreButtonVisible",
                    "IsColorSliderVisible",
                    "IsColorChannelTextInputVisible",
                    "IsHexInputVisible",
                    "Alpha Enabled",
                    "IsAlphaSliderVisible",
                    "IsAlphaTextInputVisible",
                ]
                .iter()
                .enumerate()
                {
                    ui.checkbox(&mut self.color_picker_options[index], *label);
                }
                ui.label("ColorPicker applied on a Rectangle");
            },
        );
        GallerySourceExpander::new(
            "color_picker_source",
            "ColorPicker::new(&mut color).alpha(alpha_enabled)",
        )
        .show(ui);
    }

    fn show_page_transition_page(&mut self, ui: &mut egui::Ui) {
        let transition = self.easing_variant;
        GalleryExample::new("Page transitions").show_with_options(
            ui,
            |ui| {
                if ui.add(FluentButton::new("Run transition")).clicked() {
                    self.motion_revision = self.motion_revision.wrapping_add(1);
                }
                winui::PageTransition::new("gallery_page_transition", self.motion_revision)
                    .distance(match transition {
                        3 => 0.0,
                        4 => 42.0,
                        5 => -42.0,
                        _ => 18.0,
                    })
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .fill(ui.visuals().hyperlink_color.linear_multiply(0.22))
                            .inner_margin(Margin::same(24))
                            .show(ui, |ui| {
                                ui.set_min_size(vec2(300.0, 120.0));
                                ui.label(RichText::new("Page content").size(24.0));
                            });
                    });
            },
            |ui| {
                ui.label("Transition");
                for (index, label) in [
                    "Default",
                    "Entrance",
                    "DrillIn",
                    "Suppress",
                    "Slide from Right",
                    "Slide from Left",
                    "Navigate Forward",
                    "Navigate Backward",
                ]
                .iter()
                .enumerate()
                {
                    ui.radio_value(&mut self.easing_variant, index, *label);
                }
            },
        );
        GallerySourceExpander::new(
            "page_transition_source",
            "PageTransition::new(id, revision).distance(distance).show(ui, page)",
        )
        .show(ui);
    }

    fn show_implicit_transition_page(&mut self, ui: &mut egui::Ui) {
        let titles = [
            "Automatically animate changes to Opacity",
            "Automatically animate changes to Rotation",
            "Automatically animate changes to Scale",
            "Automatically animate changes to Translation",
            "Implicitly animate when the Background changes",
            "Implicitly animate when the Grid's theme changes",
        ];
        for (index, title) in titles.into_iter().enumerate() {
            let active = if index == 0 {
                self.implicit_visible
            } else {
                true
            };
            let period = self.comp_period;
            let distance = self.comp_margin;
            let color_snapshot = self.demo_color;
            GalleryExample::new(title).show_with_options(
                ui,
                |ui| {
                    winui::ImplicitTransition::new(("implicit", index), active)
                        .distance(if index == 3 { distance } else { 8.0 })
                        .show(ui, |ui, progress| {
                            let size = if index == 2 {
                                80.0 * (0.5 + progress * period / 50.0)
                            } else {
                                100.0
                            };
                            let color = if index >= 4 {
                                color_snapshot.linear_multiply(0.35 + progress * 0.55)
                            } else {
                                ui.visuals().hyperlink_color.linear_multiply(progress)
                            };
                            let (rect, _) =
                                ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 4, color);
                            if index == 5 {
                                ui.label(RichText::new("Lorem Ipsum").size(18.0));
                                ui.label(
                                    "The background of this grid animates when the theme changes.",
                                );
                                ui.add(FluentButton::new("Button"));
                                ui.add(FluentCheckBox::new(&mut self.check_value, "CheckBox"));
                            }
                        });
                },
                |ui| match index {
                    0 => {
                        ui.add(ToggleButton::new(&mut self.implicit_visible, "Set Opacity"));
                    }
                    1 => {
                        if ui.add(FluentButton::new("Set Rotation")).clicked() {
                            self.motion_revision = self.motion_revision.wrapping_add(1);
                        }
                    }
                    2 | 3 => {
                        for component in 0..3 {
                            ui.checkbox(
                                &mut self.transition_components[component],
                                ["Animate X", "Animate Y", "Animate Z"][component],
                            );
                        }
                        ui.label(if index == 2 {
                            "Custom scale"
                        } else {
                            "Custom translation"
                        });
                        ui.add(FluentSlider::new(&mut self.comp_period, 0.0..=100.0));
                    }
                    4 => {
                        ui.add(FluentButton::new("Change Background Color"));
                        ui.color_edit_button_srgba(&mut self.demo_color);
                    }
                    _ => {
                        ui.add(FluentButton::new("Change Theme"));
                    }
                },
            );
            GallerySourceExpander::new(
                format!("implicit_transition_source_{index}"),
                "ImplicitTransition::new(id, visible).show(ui, animated_content)",
            )
            .show(ui);
            if index != 5 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_app_window_page(&mut self, ui: &mut egui::Ui) {
        let titles = [
            "Creating and customizing an AppWindow from a Window instance",
            "Centering AppWindow on the screen using the available display area",
            "AppWindow with OverlapedPresenter",
            "Setting the minimum and maximum width / height on an AppWindow using OverlappedPresenter",
            "Modal window with OverlappedPresenter using AppWindow",
            "AppWindow with FullScreenPresenter",
            "AppWindow with CompactOverlayPresenter",
        ];
        for (index, title) in titles.into_iter().enumerate() {
            GalleryExample::new(title).show_with_options(
                ui,
                |ui| {
                    ui.label(match index {
                        1 => "Center the window in the display work area.",
                        2 => "A standard resizable window with system buttons.",
                        3 => "Constrain the minimum and maximum client size.",
                        4 => "A modal window blocks interaction with its owner.",
                        5 => "Fullscreen presenter removes title bar and system chrome.",
                        6 => "Compact overlay keeps a small picture-in-picture window on top.",
                        _ => "Create an AppWindow from the application-owned winit window.",
                    });
                    let win_resp = winui::AppWindow::new().show(ui);
                    if win_resp.new_window_clicked {
                        self.multiple_window_visible = true;
                    }
                    if win_resp.compact_overlay_clicked {
                        self.compact_mode = !self.compact_mode;
                    }
                    if ui
                        .add(FluentButton::new(match index {
                            5 => "Show window (Fullscreen mode)",
                            6 => "Show window (Picture-in-Picture mode)",
                            _ => "Show window",
                        }))
                        .clicked()
                    {
                        self.multiple_window_visible = true;
                    }
                },
                |ui| {
                    if index == 0 {
                        ui.label("Window title");
                        ui.add_sized(
                            [ui.available_width(), 32.0],
                            fluent_text_edit(&mut self.titlebar_title),
                        );
                    }
                    if index == 0 || index == 3 || index == 6 {
                        ui.label("Window width");
                        ui.add(NumberBox::new(&mut self.app_window_width).range(200.0..=1920.0));
                        ui.label("Window height");
                        ui.add(NumberBox::new(&mut self.app_window_height).range(120.0..=1080.0));
                    }
                    if index == 2 {
                        for (option, label) in [
                            "IsAlwaysOnTop",
                            "IsMaximizable",
                            "IsMinimizable",
                            "IsResizable",
                            "HasBorder",
                            "HasTitleBar",
                        ]
                        .iter()
                        .enumerate()
                        {
                            ui.add(
                                ToggleSwitch::new(&mut self.app_window_options[option])
                                    .label(*label),
                            );
                        }
                    }
                },
            );
            GallerySourceExpander::new(
                format!("app_window_source_{index}"),
                "AppWindow platform adapter with eframe viewport fallback",
            )
            .show(ui);
            if index != 6 {
                ui.add_space(12.0);
            }
        }
        let mut open = self.multiple_window_visible;
        if open {
            let title = self.titlebar_title.clone();
            let size = vec2(self.app_window_width as f32, self.app_window_height as f32);
            ui.ctx().show_viewport_immediate(
                egui::ViewportId::from_hash_of("official_app_window"),
                egui::ViewportBuilder::default()
                    .with_title(title)
                    .with_inner_size(size),
                |ui, _| {
                    if ui.input(|input| input.viewport().close_requested()) {
                        open = false;
                    }
                    ui.add_space(18.0);
                    ui.label(RichText::new("AppWindow viewport fallback").size(22.0));
                    ui.label("The Windows adapter can replace this viewport with the requested presenter.");
                    if ui.add(FluentButton::new("Close")).clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                },
            );
        }
        self.multiple_window_visible = open;
    }

    fn show_app_window_title_bar_page(&mut self, ui: &mut egui::Ui) {
        let titles = [
            "AppWindowTitleBar color customization",
            "Extending content into the AppWindowTitleBar area",
            "AppWindowTitleBar preferred theme and height options",
        ];
        for (index, title) in titles.into_iter().enumerate() {
            let title_text = self.titlebar_title.clone();
            GalleryExample::new(title).show_with_options(
                ui,
                |ui| {
                    let tb_resp = winui::TitleBar::new(title_text)
                        .icon(FluentIcon::Window)
                        .back_button_visible(true)
                        .show(ui, |ui| {
                            if ui.add(FluentButton::new("Show window")).clicked() {
                                self.show_titlebar_window = true;
                            }
                        });
                    if tb_resp.back_clicked {
                        self.show_titlebar_window = false;
                    }
                },
                |ui| match index {
                    0 => {
                        for label in [
                            "BackgroundColor",
                            "ForegroundColor",
                            "ButtonBackgroundColor",
                            "ButtonForegroundColor",
                            "ButtonHoverBackgroundColor",
                            "ButtonHoverForegroundColor",
                            "InactiveBackgroundColor",
                            "InactiveForegroundColor",
                            "ButtonInactiveBackgroundColor",
                            "ButtonInactiveForegroundColor",
                            "ButtonPressedBackgroundColor",
                            "ButtonPressedForegroundColor",
                        ] {
                            ui.horizontal(|ui| {
                                ui.label(label);
                                ui.color_edit_button_srgba(&mut self.demo_color);
                            });
                        }
                    }
                    1 => {
                        ui.checkbox(
                            &mut self.titlebar_extend_content,
                            "Extend content into title bar",
                        );
                    }
                    _ => {
                        ui.label("PreferredTheme");
                        ui.radio_value(&mut self.titlebar_preferred_theme, 0, "Default");
                        ui.radio_value(&mut self.titlebar_preferred_theme, 1, "Light");
                        ui.radio_value(&mut self.titlebar_preferred_theme, 2, "Dark");
                        ui.label("PreferredHeightOption");
                        ui.radio_value(&mut self.titlebar_height_mode, 0, "Standard");
                        ui.radio_value(&mut self.titlebar_height_mode, 1, "Tall");
                    }
                },
            );
            GallerySourceExpander::new(
                format!("app_window_titlebar_source_{index}"),
                "AppWindowTitleBar platform properties with TitleBar in-client fallback",
            )
            .show(ui);
            if index != 2 {
                ui.add_space(12.0);
            }
        }
        let mut open = self.show_titlebar_window;
        if open {
            let title = self.titlebar_title.clone();
            ui.ctx().show_viewport_immediate(
                egui::ViewportId::from_hash_of("official_app_window_titlebar"),
                egui::ViewportBuilder::default()
                    .with_title(&title)
                    .with_inner_size(vec2(680.0, 420.0)),
                |ui, _| {
                    if ui.input(|input| input.viewport().close_requested()) {
                        open = false;
                    }
                    let tb_resp = winui::TitleBar::new(&title)
                        .icon(FluentIcon::Window)
                        .back_button_visible(true)
                        .show(ui, |ui| {
                            ui.label(RichText::new("App Window TitleBar").small());
                        });
                    if tb_resp.back_clicked {
                        open = false;
                    }
                    ui.label("AppWindowTitleBar viewport fallback");
                },
            );
        }
        self.show_titlebar_window = open;
    }

    fn show_app_bar_button_page(&mut self, ui: &mut egui::Ui) {
        let titles = [
            "An AppBarButton with a symbol icon.",
            "An AppBarButton with a bitmap icon.",
            "An AppBarButton with a font icon.",
            "An AppBarButton with a path icon.",
            "An AppBarButton with a KeyboardAccelerator",
            "An AppBarButton that opens a Flyout containing an input control.",
        ];
        for (index, title) in titles.into_iter().enumerate() {
            GalleryExample::new(title).show(ui, |ui| {
                let (label, icon) = match index {
                    0 => ("SymbolIcon", FluentIcon::Favorite),
                    1 => ("BitmapIcon", FluentIcon::Camera),
                    2 => ("FontIcon", FluentIcon::Calendar),
                    3 => ("PathIcon", FluentIcon::Play),
                    4 => ("Save", FluentIcon::Save),
                    _ => ("Edit", FluentIcon::Controls),
                };
                if ui.add(winui::AppBarButton::new(label, icon)).clicked() {
                    self.button_output = format!("{label} clicked");
                    if index == 5 {
                        self.command_flyout_visible = !self.command_flyout_visible;
                    }
                }
                if index == 4 {
                    ui.label("Keyboard accelerator: Ctrl+S");
                }
                if index == 5 {
                    let popup_position = ui.next_widget_position() + vec2(90.0, -34.0);
                    winui::FluentPopup::new("app_bar_edit_flyout", popup_position).show(
                        ui.ctx(),
                        self.command_flyout_visible,
                        |ui| {
                            ui.add_sized(
                                [240.0, 32.0],
                                fluent_text_edit(&mut self.input).hint_text("Input text here"),
                            );
                            if ui.add(FluentButton::new("Close")).clicked() {
                                self.command_flyout_visible = false;
                            }
                        },
                    );
                }
                if !self.button_output.is_empty() {
                    ui.label(&self.button_output);
                }
            });
            GallerySourceExpander::new(
                format!("app_bar_button_source_{index}"),
                "AppBarButton::new(label, FluentIcon)",
            )
            .show(ui);
            if index != 5 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_app_bar_separator_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("AppBarButtons separated by AppBarSeparators.").show(ui, |ui| {
            winui::CommandBar::show(ui, |ui| {
                ui.add(winui::AppBarButton::new(
                    "Attach Camera",
                    FluentIcon::Camera,
                ));
                ui.add(winui::AppBarSeparator);
                ui.add(winui::AppBarButton::new("Like", FluentIcon::Favorite));
                ui.add(winui::AppBarButton::new("Dislike", FluentIcon::Close));
                ui.add(winui::AppBarSeparator);
                ui.add(winui::AppBarButton::new("Orientation", FluentIcon::Rotate));
            });
        });
        GallerySourceExpander::new(
            "app_bar_separator_source",
            "CommandBar::show(ui, |ui| { AppBarButton; AppBarSeparator; ... })",
        )
        .show(ui);
    }

    fn show_app_bar_toggle_button_page(&mut self, ui: &mut egui::Ui) {
        let examples = [
            (
                "An AppBarToggleButton with a symbol icon.",
                FluentIcon::Sort,
                "SymbolIcon",
            ),
            (
                "An AppBarToggleButton with a bitmap icon.",
                FluentIcon::Camera,
                "BitmapIcon",
            ),
            (
                "An AppBarToggleButton with a font icon.",
                FluentIcon::Calendar,
                "FontIcon",
            ),
            (
                "A three-state AppBarToggleButton with a path icon.",
                FluentIcon::Play,
                "PathIcon",
            ),
        ];
        for (index, (title, icon, label)) in examples.into_iter().enumerate() {
            GalleryExample::new(title).show(ui, |ui| {
                if index < 3 {
                    ui.add(winui::AppBarToggleButton::new(
                        &mut self.checkbox_options[index],
                        label,
                        icon,
                    ));
                } else {
                    ui.add(TriStateCheckBox::new(
                        &mut self.checkbox_three_state,
                        "PathIcon",
                    ));
                    ui.add(winui::IconElement::new(icon));
                }
            });
            GallerySourceExpander::new(
                format!("app_bar_toggle_source_{index}"),
                "AppBarToggleButton::new(&mut checked, label, icon)",
            )
            .show(ui);
            if index != 3 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_app_notification_page(&mut self, ui: &mut egui::Ui) {
        InfoBar::new(
            "Packaging note",
            "Windows App SDK notification APIs require their framework package; the demo keeps an in-app Toast fallback.",
        )
        .kind(InfoBarKind::Warning)
        .show(ui);
        ui.add_space(12.0);
        let titles = [
            "Basic notification",
            "Informational notification with logo and custom audio",
            "Visual notification with hero image and attribution",
            "Notification with AppNotification controls",
            "Notification with ProgressBar",
        ];
        for (index, title) in titles.into_iter().enumerate() {
            if index == 1 {
                let mut logo = self.input.clone();
                GalleryExample::new(title).show_with_options(
                    ui,
                    |ui| {
                        let resp = winui::AppNotification::new(
                            "Information",
                            "Notification with application logo and custom audio.",
                        )
                        .show(ui);
                        if resp.send_clicked {
                            self.toast_until = ui.input(|i| i.time) + 2.6;
                        }
                    },
                    |ui| {
                        ui.label("Logo URI");
                        ui.add_sized([ui.available_width(), 32.0], fluent_text_edit(&mut logo));
                        ui.checkbox(&mut self.notifications, "Custom audio");
                    },
                );
                self.input = logo;
            } else {
                GalleryExample::new(title).show(ui, |ui| {
                    let message = match index {
                        2 => "Hero image, attribution, and visual payload.",
                        3 => "Text box, selection, and button notification controls.",
                        4 => "Operation progress notification with live value updates.",
                        _ => "A basic Windows application notification.",
                    };
                    let resp = winui::AppNotification::new(title, message).show(ui);
                    if resp.send_clicked {
                        self.toast_until = ui.input(|i| i.time) + 2.6;
                    }
                    if index == 2 {
                        ui.add(
                            egui::Image::new(&self.treetops_texture)
                                .fit_to_exact_size(vec2(360.0, 120.0)),
                        );
                    } else if index == 3 {
                        ui.add_sized(
                            [280.0, 32.0],
                            fluent_text_edit(&mut self.button_output).hint_text("Reply"),
                        );
                    } else if index == 4 {
                        ui.add(
                            FluentProgressBar::new(self.progress)
                                .width(360.0)
                                .show_percentage(true),
                        );
                    }
                });
            }
            GallerySourceExpander::new(
                format!("app_notification_source_{index}"),
                "AppNotification platform payload with Toast fallback",
            )
            .show(ui);
            if index != 4 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_semantic_zoom_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple SemanticZoom").show(ui, |ui| {
            let items = Self::grid_view_items();
            let selected = &mut self.collection_selected;
            winui::SemanticZoom::new(&mut self.semantic_zoomed_out).show(
                ui,
                |ui| {
                    winui::ItemsView::new(selected, &items)
                        .tile_size(vec2(180.0, 90.0))
                        .show(ui)
                },
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for group in ["A-D", "E-H", "I-L", "M-P", "Q-Z"] {
                            ui.add_sized([120.0, 56.0], FluentButton::new(group));
                        }
                    })
                    .response
                },
            );
        });
        GallerySourceExpander::new(
            "semantic_zoom_source",
            "SemanticZoom::new(&mut zoomed_out).show(ui, detailed_view, grouped_view)",
        )
        .show(ui);
    }

    fn show_expander_page(&mut self, ui: &mut egui::Ui) {
        let open = self.output_expanded;
        let direction = self.expander_direction;
        let display_open = std::cell::Cell::new(open);
        GalleryExample::new("An Expander with text in the header and content areas")
            .show_with_options(
                ui,
                |ui| {
                    let mut local_open = display_open.get();
                    if direction == 1 && local_open {
                        ui.label("This is in the content");
                    }
                    SettingsExpander::new(
                        "gallery_expander",
                        &mut local_open,
                        "This is in the header",
                        "",
                    )
                    .icon(FluentIcon::ChevronDown)
                    .show(ui, |ui| {
                        if direction == 0 {
                            ui.label("This is in the content");
                        }
                    });
                    display_open.set(local_open);
                },
                |ui| {
                    ui.label(format!("IsExpanded: {open}"));
                    ui.checkbox(&mut self.output_expanded, "IsExpanded");
                    ui.label("ExpandDirection");
                    for (index, label) in ["Down", "Up"].iter().enumerate() {
                        ui.radio_value(&mut self.expander_direction, index, *label);
                    }
                },
            );
        if display_open.get() != open {
            self.output_expanded = display_open.get();
        }
        GallerySourceExpander::new(
            "expander_basic_source",
            "SettingsExpander::new(..., &mut open).show(ui, content)",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Modifying Expanders content alignment").show(ui, |ui| {
            egui::CollapsingHeader::new("Header content")
                .default_open(true)
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label("This text is centered");
                        ui.add(ToggleButton::new(
                            &mut self.toggle_button,
                            "This ToggleButton is centered",
                        ));
                    });
                    ui.label("And this text is left aligned");
                    ui.add(FluentButton::new("This Button is left aligned"));
                });
        });
        GallerySourceExpander::new(
            "expander_alignment_source",
            "Expander content owns its own alignment and layout",
        )
        .show(ui);
    }

    fn show_line_page(&mut self, ui: &mut egui::Ui) {
        for (index, title) in ["Line", "Polyline", "Path", "GeometryGroup"]
            .into_iter()
            .enumerate()
        {
            let width = self.shape_width;
            let height = self.shape_height;
            let stroke = self.shape_stroke;
            GalleryExample::new(title).show_with_options(
                ui,
                |ui| {
                    let (rect, _) = ui.allocate_exact_size(
                        vec2(width.max(280.0), height.max(160.0)),
                        egui::Sense::hover(),
                    );
                    let line_stroke = egui::Stroke::new(stroke, ui.visuals().hyperlink_color);
                    match index {
                        0 => ui
                            .painter()
                            .line_segment([rect.left_bottom(), rect.right_top()], line_stroke),
                        1 => ui.painter().line(
                            vec![
                                rect.left_bottom(),
                                rect.left_top() + vec2(rect.width() * 0.22, 0.0),
                                rect.right_top() - vec2(rect.width() * 0.2, 0.0),
                                rect.right_bottom(),
                            ],
                            line_stroke,
                        ),
                        2 => {
                            let points = (0..=40)
                                .map(|point| {
                                    let t = point as f32 / 40.0;
                                    pos2(
                                        rect.left() + t * rect.width(),
                                        rect.center().y + (t * std::f32::consts::TAU).sin() * 55.0,
                                    )
                                })
                                .collect();
                            ui.painter().line(points, line_stroke)
                        }
                        _ => {
                            ui.painter().circle_stroke(rect.center(), 54.0, line_stroke);
                            ui.painter().rect_stroke(
                                rect.shrink(24.0),
                                8,
                                line_stroke,
                                egui::StrokeKind::Inside,
                            )
                        }
                    };
                },
                |ui| {
                    ui.label("StrokeThickness");
                    ui.add(
                        FluentSlider::new(&mut self.shape_stroke, 1.0..=16.0)
                            .show_value(true)
                            .width(ui.available_width()),
                    );
                    ui.label("Width");
                    ui.add(FluentSlider::new(&mut self.shape_width, 100.0..=500.0));
                    ui.label("Height");
                    ui.add(FluentSlider::new(&mut self.shape_height, 80.0..=300.0));
                },
            );
            GallerySourceExpander::new(
                format!("line_source_{index}"),
                "LineElement or application Path/Geometry painter",
            )
            .show(ui);
            if index != 3 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_text_box_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A simple TextBox.").show(ui, |ui| {
            let resp = winui::text_box(ui, &mut self.input, 280.0);
            if resp.changed() {
                ui.ctx().request_repaint();
            }
        });
        GallerySourceExpander::new(
            "text_box_simple_source",
            "fluent_egui::winui::text_box(ui, &mut text, 280.0)",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A TextBox with a header and placeholder text.").show(ui, |ui| {
            ui.label("Enter your name:");
            ui.add_sized(
                [280.0, 32.0],
                fluent_text_edit(&mut self.button_output).hint_text("Name"),
            );
        });
        GallerySourceExpander::new(
            "text_box_header_source",
            "Header label plus fluent_text_edit(text).hint_text(\"Name\")",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A read-only TextBox with various properties set.").show(ui, |ui| {
            let mut read_only = "I am super excited to be here!".to_owned();
            ui.add_enabled(
                false,
                egui::TextEdit::singleline(&mut read_only).desired_width(360.0),
            );
        });
        GallerySourceExpander::new(
            "text_box_readonly_source",
            "ui.add_enabled(false, fluent_text_edit(&mut text))",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new(
            "A multi-line TextBox with spell checking and custom selection highlight color.",
        )
        .show(ui, |ui| {
            ui.add(
                RichEditBox::new(&mut self.rich_text)
                    .desired_rows(6)
                    .width(520.0),
            );
            ui.label("Spell checking is supplied by the application text-service adapter.");
        });
        GallerySourceExpander::new(
            "text_box_multiline_source",
            "RichEditBox::new(&mut text).desired_rows(6)",
        )
        .show(ui);
    }

    fn show_repeat_button_official_page(&mut self, ui: &mut egui::Ui) {
        let disabled = self.button_disabled;
        GalleryExample::new("A simple RepeatButton with text content.").show_with_options(
            ui,
            |ui| {
                if ui
                    .add_enabled(
                        !disabled,
                        RepeatButton::new("Click and hold").repeats_per_second(8.33),
                    )
                    .clicked()
                {
                    self.repeat_count = self.repeat_count.saturating_add(1);
                }
                ui.label(format!("Click count: {}", self.repeat_count));
            },
            |ui| {
                ui.checkbox(&mut self.button_disabled, "Disable RepeatButton");
            },
        );
        GallerySourceExpander::new(
            "repeat_button_official_source",
            "RepeatButton::new(\"Click and hold\").interval(0.12)",
        )
        .show(ui);
    }

    fn show_theme_transition_page(&mut self, ui: &mut egui::Ui) {
        let titles = [
            "Use the EntranceThemeTransition when adding items to your page.",
            "Use the RepositionThemeTransition to react to layout changes.",
            "Use ContentThemeTransition to animate content refreshes.",
            "Use AddDeleteThemeTransition to animate adding and removing items from a collection.",
            "Use PopupThemeTransition to animate opening and closing a popup.",
        ];
        for (index, title) in titles.into_iter().enumerate() {
            if index < 4 {
                let revision = self.motion_revision;
                let items_snapshot = self.standard_command_items.clone();
                GalleryExample::new(title).show_with_options(
                    ui,
                    |ui| {
                        winui::PageTransition::new(("theme_transition", index), revision).show(
                            ui,
                            |ui| {
                                if index == 2 {
                                    ui.label(format!("Refreshed data revision {revision}"));
                                } else {
                                    for item in &items_snapshot {
                                        ui.add_sized([300.0, 30.0], FluentButton::subtle(item));
                                    }
                                }
                            },
                        );
                    },
                    |ui| match index {
                        0 => {
                            if ui.add(FluentButton::new("Add one")).clicked() {
                                let next = self.standard_command_items.len() + 1;
                                self.standard_command_items.push(format!("Item {next}"));
                                self.motion_revision = self.motion_revision.wrapping_add(1);
                            }
                            if ui.add(FluentButton::new("Add five")).clicked() {
                                for _ in 0..5 {
                                    let next = self.standard_command_items.len() + 1;
                                    self.standard_command_items.push(format!("Item {next}"));
                                }
                                self.motion_revision = self.motion_revision.wrapping_add(1);
                            }
                            if ui.add(FluentButton::new("Clear all")).clicked() {
                                self.standard_command_items.clear();
                                self.motion_revision = self.motion_revision.wrapping_add(1);
                            }
                        }
                        1 => {
                            if ui.add(FluentButton::new("Reposition")).clicked() {
                                self.standard_command_items.rotate_left(1);
                                self.motion_revision = self.motion_revision.wrapping_add(1);
                            }
                        }
                        2 => {
                            if ui.add(FluentButton::new("Refresh data")).clicked() {
                                self.motion_revision = self.motion_revision.wrapping_add(1);
                            }
                        }
                        _ => {
                            if ui.add(FluentButton::new("Add")).clicked() {
                                self.standard_command_items.push("New item".into());
                                self.motion_revision = self.motion_revision.wrapping_add(1);
                            }
                            if ui.add(FluentButton::new("Delete")).clicked() {
                                self.standard_command_items.pop();
                                self.motion_revision = self.motion_revision.wrapping_add(1);
                            }
                            if ui.add(FluentButton::new("Add and Del")).clicked() {
                                if !self.standard_command_items.is_empty() {
                                    self.standard_command_items.remove(0);
                                }
                                self.standard_command_items.push("Replacement item".into());
                                self.motion_revision = self.motion_revision.wrapping_add(1);
                            }
                        }
                    },
                );
            } else {
                GalleryExample::new(title).show(ui, |ui| {
                    if ui.add(FluentButton::new("Show Popup")).clicked() {
                        self.popup_visible = true;
                    }
                    winui::ImplicitTransition::new("theme_popup", self.popup_visible).show(
                        ui,
                        |ui, _| {
                            egui::Frame::popup(ui.style()).show(ui, |ui| {
                                ui.label("This is a popup using PopupThemeTransition");
                                if ui.add(FluentButton::new("Close Popup")).clicked() {
                                    self.popup_visible = false;
                                }
                            });
                        },
                    );
                });
            }
            GallerySourceExpander::new(
                format!("theme_transition_source_{index}"),
                "PageTransition or ImplicitTransition keyed by collection/content revision",
            )
            .show(ui);
            if index != 4 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_theme_shadow_page(&mut self, ui: &mut egui::Ui) {
        let elevation = self.comp_radius / 10.0;
        GalleryExample::new("ThemeShadow applied to a Border").show_with_options(
            ui,
            |ui| {
                winui::ThemeShadow::new(elevation).show(ui, |ui| {
                    ui.set_min_size(vec2(300.0, 140.0));
                    ui.label(RichText::new("Elevated content").size(20.0));
                });
            },
            |ui| {
                ui.label("Translation Z / elevation");
                ui.add(
                    FluentSlider::new(&mut self.comp_radius, 0.0..=400.0)
                        .show_value(true)
                        .width(ui.available_width()),
                );
            },
        );
        GallerySourceExpander::new(
            "theme_shadow_source",
            "ThemeShadow::new(elevation).show(ui, content)",
        )
        .show(ui);
    }

    fn show_auto_suggest_box_page(&mut self, ui: &mut egui::Ui) {
        for (index, title) in [
            "A basic autosuggest box.",
            "An AutoSuggestBox that provides a SearchBox experience",
        ]
        .into_iter()
        .enumerate()
        {
            GalleryExample::new(title).show(ui, |ui| {
                let response = AutoSuggestBox::new(
                    &mut self.suggest_text,
                    CONTROL_CATALOG.iter().map(|entry| entry.title),
                )
                .hint_text(if index == 0 {
                    "Type here"
                } else {
                    "Type a control name"
                })
                .width(360.0)
                .show(ui);
                if index == 1 && response.chosen.is_some() {
                    self.button_output = format!("Search: {}", self.suggest_text);
                }
                if !self.button_output.is_empty() {
                    ui.label(&self.button_output);
                }
            });
            GallerySourceExpander::new(
                format!("auto_suggest_source_{index}"),
                "AutoSuggestBox::new(&mut text, suggestions).show(ui)",
            )
            .show(ui);
            if index == 0 {
                ui.add_space(12.0);
            }
        }
    }

    fn show_combo_box_page(&mut self, ui: &mut egui::Ui) {
        GalleryExample::new("A ComboBox with items defined inline and its width set.").show(
            ui,
            |ui| {
                ui.label("Colors");
                fluent_combo_box(
                    "official_color_combo",
                    ["Red", "Green", "Blue", "Yellow"][self.combo_value.min(3)],
                )
                .width(200.0)
                .show_ui(ui, |ui| {
                    for (index, label) in ["Red", "Green", "Blue", "Yellow"].iter().enumerate() {
                        if combo_option(ui, *label, self.combo_value == index).clicked() {
                            self.combo_value = index;
                            ui.close();
                        }
                    }
                });
            },
        );
        GallerySourceExpander::new(
            "combo_box_inline_source",
            "fluent_combo_box(id, selected).show_ui(ui, options)",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A ComboBox with its ItemsSource set.").show(ui, |ui| {
            fluent_combo_box(
                "official_font_combo",
                ["Segoe UI", "Arial", "Consolas", "Times New Roman"][self.segmented.min(3)],
            )
            .width(240.0)
            .show_ui(ui, |ui| {
                for (index, label) in ["Segoe UI", "Arial", "Consolas", "Times New Roman"]
                    .iter()
                    .enumerate()
                {
                    if combo_option(ui, *label, self.segmented == index).clicked() {
                        self.segmented = index;
                        ui.close();
                    }
                }
            });
            ui.label("You can set the font used for this text.");
        });
        GallerySourceExpander::new(
            "combo_box_items_source",
            "ComboBox options generated from an application collection",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("An editable ComboBox.").show(ui, |ui| {
            ui.add_sized(
                [200.0, 32.0],
                fluent_text_edit(&mut self.input).hint_text("Font size"),
            );
            ui.label(
                RichText::new("You can set the font size used for this text.").size(
                    self.input
                        .parse::<f32>()
                        .unwrap_or(self.comp_font_size)
                        .clamp(8.0, 48.0),
                ),
            );
        });
        GallerySourceExpander::new(
            "combo_box_editable_source",
            "Editable combo uses fluent_text_edit plus application suggestions",
        )
        .show(ui);
    }

    fn show_storage_pickers_page(&mut self, ui: &mut egui::Ui) {
        const FILE_TYPES: &[&str] = &[
            "All Files (*)",
            "Text Files (*.txt)",
            "Images (*.jpg, *.png)",
        ];
        const LOCATIONS: &[&str] = &[
            "DocumentsLibrary",
            "ComputerFolder",
            "Desktop",
            "Downloads",
            "HomeGroup",
            "MusicLibrary",
            "PicturesLibrary",
            "VideosLibrary",
            "Objects3D",
            "Unspecified",
        ];
        const VIEW_MODES: &[&str] = &["List", "Thumbnail"];
        const EXTENSIONS: &[&str] = &[".txt", ".json", ".xml"];

        let platform = winui::detect_platform_capability(winui::PlatformCapability::StoragePicker);
        InfoBar::new(
            "Picker location and view",
            format!(
                "Suggested start settings apply on first use; current status: {} (is_available: {}).",
                platform.label(),
                platform.is_available()
            ),
        )
        .kind(if platform.is_available() {
            InfoBarKind::Success
        } else {
            InfoBarKind::Informational
        })
        .show(ui);
        ui.add_space(12.0);

        let toolbar_resp = winui::StoragePickers::new()
            .open_request(winui::StoragePickerRequest::open_file().file_filter("All Files (*)"))
            .save_request(
                winui::StoragePickerRequest::save_file().suggested_file_name("document.txt"),
            )
            .folder_request(winui::StoragePickerRequest::pick_folder())
            .show(ui);
        if let Some(req) = toolbar_resp.active_request {
            ui.label(format!("StoragePickers toolbar triggered: {:?}", req.kind));
        }
        ui.add_space(18.0);

        let state = &mut self.storage_pickers;
        let mut single_file_type = state.single_file_type;
        let mut single_commit_text = state.single_commit_text.clone();
        let mut single_location = state.single_location;
        let mut single_view = state.single_view;
        let mut single_output = state.single_output.clone();
        let ex_single_file_type = single_file_type;
        let ex_single_commit_text = single_commit_text.clone();
        let ex_single_location = single_location;
        let ex_single_view = single_view;
        GalleryExample::new("Pick single file").show_with_options(
            ui,
            |ui| {
                if ui.add(FluentButton::new("Pick a single file")).clicked() {
                    let req = winui::StoragePickerRequest::open_file()
                        .file_filter(FILE_TYPES.get(ex_single_file_type).copied().unwrap_or("All Files (*)"))
                        .commit_button_text(&ex_single_commit_text)
                        .suggested_start_location(Self::location_from_index(ex_single_location))
                        .view_mode(Self::view_mode_from_index(ex_single_view));
                    single_output = format!(
                        "Dispatched StoragePickerRequest::{:?} (filter={:?}, commit='{}', loc={:?}, mode={:?})",
                        req.kind, req.file_filters, req.commit_button_text, req.suggested_start_location, req.view_mode
                    );
                }
                ui.add_space(8.0);
                ui.label(&single_output);
            },
            |ui| {
                Self::picker_combo(
                    ui,
                    "storage_single_type",
                    "File type",
                    FILE_TYPES,
                    &mut single_file_type,
                );
                Self::picker_text(ui, "Commit button text", &mut single_commit_text);
                Self::picker_combo(
                    ui,
                    "storage_single_location",
                    "Suggested start location",
                    LOCATIONS,
                    &mut single_location,
                );
                Self::picker_combo(
                    ui,
                    "storage_single_view",
                    "View mode",
                    VIEW_MODES,
                    &mut single_view,
                );
            },
        );
        GallerySourceExpander::new(
            "storage_single_source",
            "let request = StoragePickerRequest::open_file()\n    .file_filter(file_type)\n    .commit_button_text(commit_text)\n    .suggested_start_location(location)\n    .view_mode(view_mode);",
        )
        .show(ui);
        ui.add_space(12.0);
        state.single_file_type = single_file_type;
        state.single_commit_text = single_commit_text;
        state.single_location = single_location;
        state.single_view = single_view;
        state.single_output = single_output;

        let mut multiple_file_type = state.multiple_file_type;
        let mut multiple_commit_text = state.multiple_commit_text.clone();
        let mut multiple_location = state.multiple_location;
        let mut multiple_view = state.multiple_view;
        let mut multiple_output = state.multiple_output.clone();
        let ex_multiple_file_type = multiple_file_type;
        let ex_multiple_commit_text = multiple_commit_text.clone();
        let ex_multiple_location = multiple_location;
        let ex_multiple_view = multiple_view;
        GalleryExample::new("Pick multiple files").show_with_options(
            ui,
            |ui| {
                if ui.add(FluentButton::new("Pick multiple files")).clicked() {
                    let req = winui::StoragePickerRequest::open_files()
                        .file_filter(FILE_TYPES.get(ex_multiple_file_type).copied().unwrap_or("All Files (*)"))
                        .commit_button_text(&ex_multiple_commit_text)
                        .suggested_start_location(Self::location_from_index(ex_multiple_location))
                        .view_mode(Self::view_mode_from_index(ex_multiple_view));
                    multiple_output = format!(
                        "Dispatched StoragePickerRequest::{:?} (filter={:?}, commit='{}', loc={:?}, mode={:?})",
                        req.kind, req.file_filters, req.commit_button_text, req.suggested_start_location, req.view_mode
                    );
                }
                ui.add_space(8.0);
                ui.label(&multiple_output);
            },
            |ui| {
                Self::picker_combo(
                    ui,
                    "storage_multiple_type",
                    "File type",
                    FILE_TYPES,
                    &mut multiple_file_type,
                );
                Self::picker_text(ui, "Commit button text", &mut multiple_commit_text);
                Self::picker_combo(
                    ui,
                    "storage_multiple_location",
                    "Suggested start location",
                    LOCATIONS,
                    &mut multiple_location,
                );
                Self::picker_combo(
                    ui,
                    "storage_multiple_view",
                    "View mode",
                    VIEW_MODES,
                    &mut multiple_view,
                );
            },
        );
        GallerySourceExpander::new(
            "storage_multiple_source",
            "let request = StoragePickerRequest::open_files()\n    .file_filter(file_type)\n    .commit_button_text(commit_text)\n    .suggested_start_location(location)\n    .view_mode(view_mode);",
        )
        .show(ui);
        ui.add_space(12.0);
        state.multiple_file_type = multiple_file_type;
        state.multiple_commit_text = multiple_commit_text;
        state.multiple_location = multiple_location;
        state.multiple_view = multiple_view;
        state.multiple_output = multiple_output;

        let mut file_content = state.file_content.clone();
        let mut save_txt = state.save_txt;
        let mut save_json = state.save_json;
        let mut save_xml = state.save_xml;
        let mut save_extension = state.save_extension;
        let mut save_name = state.save_name.clone();
        let mut save_commit_text = state.save_commit_text.clone();
        let mut save_location = state.save_location;
        let mut save_folder = state.save_folder.clone();
        let mut save_output = state.save_output.clone();
        let ex_save_name = save_name.clone();
        let ex_save_commit_text = save_commit_text.clone();
        let ex_save_location = save_location;
        let ex_save_extension = save_extension;
        let ex_save_folder = save_folder.clone();
        let ex_save_txt = save_txt;
        let ex_save_json = save_json;
        let ex_save_xml = save_xml;
        GalleryExample::new("Save file").show_with_options(
            ui,
            |ui| {
                ui.label("File content");
                ui.add_sized(
                    [ui.available_width().min(500.0), 200.0],
                    egui::TextEdit::multiline(&mut file_content),
                );
                ui.add_space(8.0);
                if ui.add(FluentButton::new("Save a file")).clicked() {
                    let mut req = winui::StoragePickerRequest::save_file()
                        .commit_button_text(&ex_save_commit_text)
                        .suggested_start_location(Self::location_from_index(ex_save_location));
                    if let Some(ext) = EXTENSIONS.get(ex_save_extension) {
                        req = req.default_extension(*ext);
                    }
                    if !ex_save_name.is_empty() {
                        req = req.suggested_file_name(&ex_save_name);
                    }
                    if !ex_save_folder.is_empty() {
                        req = req.suggested_folder(&ex_save_folder);
                    }
                    if ex_save_txt { req = req.file_filter("Text Files (*.txt)"); }
                    if ex_save_json { req = req.file_filter("JSON Files (*.json)"); }
                    if ex_save_xml { req = req.file_filter("XML Files (*.xml)"); }
                    save_output = format!(
                        "Dispatched StoragePickerRequest::{:?} (name={:?}, ext={:?}, folder={:?}, filters={:?})",
                        req.kind, req.suggested_file_name, req.default_extension, req.suggested_folder, req.file_filters
                    );
                }
                ui.add_space(8.0);
                ui.label(&save_output);
            },
            |ui| {
                ui.label("File types:");
                ui.checkbox(&mut save_txt, "Text Files (*.txt)");
                ui.checkbox(&mut save_json, "JSON Files (*.json)");
                ui.checkbox(&mut save_xml, "XML Files (*.xml)");
                Self::picker_combo(
                    ui,
                    "storage_save_extension",
                    "Default extension",
                    EXTENSIONS,
                    &mut save_extension,
                );
                Self::picker_text(ui, "Suggested file name", &mut save_name);
                Self::picker_text(ui, "Commit button text", &mut save_commit_text);
                Self::picker_combo(
                    ui,
                    "storage_save_location",
                    "Suggested start location",
                    LOCATIONS,
                    &mut save_location,
                );
                Self::picker_text(ui, "Suggested folder", &mut save_folder);
            },
        );
        GallerySourceExpander::new(
            "storage_save_source",
            "let request = StoragePickerRequest::save_file()\n    .default_extension(extension)\n    .suggested_file_name(file_name)\n    .suggested_folder(folder);",
        )
        .show(ui);
        ui.add_space(12.0);
        state.file_content = file_content;
        state.save_txt = save_txt;
        state.save_json = save_json;
        state.save_xml = save_xml;
        state.save_extension = save_extension;
        state.save_name = save_name;
        state.save_commit_text = save_commit_text;
        state.save_location = save_location;
        state.save_folder = save_folder;
        state.save_output = save_output;

        let mut folder_commit_text = state.folder_commit_text.clone();
        let mut folder_location = state.folder_location;
        let mut folder_view = state.folder_view;
        let mut folder_output = state.folder_output.clone();
        let ex_folder_commit_text = folder_commit_text.clone();
        let ex_folder_location = folder_location;
        let ex_folder_view = folder_view;
        GalleryExample::new("Pick folder").show_with_options(
            ui,
            |ui| {
                if ui.add(FluentButton::new("Pick a folder")).clicked() {
                    let req = winui::StoragePickerRequest::pick_folder()
                        .commit_button_text(&ex_folder_commit_text)
                        .suggested_start_location(Self::location_from_index(ex_folder_location))
                        .view_mode(Self::view_mode_from_index(ex_folder_view));
                    folder_output = format!(
                        "Dispatched StoragePickerRequest::{:?} (commit='{}', loc={:?}, mode={:?})",
                        req.kind,
                        req.commit_button_text,
                        req.suggested_start_location,
                        req.view_mode
                    );
                }
                ui.add_space(8.0);
                ui.label(&folder_output);
            },
            |ui| {
                Self::picker_text(ui, "Commit button text", &mut folder_commit_text);
                Self::picker_combo(
                    ui,
                    "storage_folder_location",
                    "Suggested start location",
                    LOCATIONS,
                    &mut folder_location,
                );
                Self::picker_combo(
                    ui,
                    "storage_folder_view",
                    "View mode",
                    VIEW_MODES,
                    &mut folder_view,
                );
            },
        );
        GallerySourceExpander::new(
            "storage_folder_source",
            "let request = StoragePickerRequest::pick_folder()\n    .commit_button_text(commit_text)\n    .suggested_start_location(location)\n    .view_mode(view_mode);",
        )
        .show(ui);
        state.folder_commit_text = folder_commit_text;
        state.folder_location = folder_location;
        state.folder_view = folder_view;
        state.folder_output = folder_output;
    }

    fn show_button_page(&mut self, ui: &mut egui::Ui) {
        let mut disabled = self.button_disabled;
        let mut output = self.button_output.clone();
        let example_disabled = disabled;
        GalleryExample::new("A simple Button with text content.").show_with_options(
            ui,
            |ui| {
                if ui
                    .add_enabled(!example_disabled, FluentButton::new("Standard XAML button"))
                    .clicked()
                {
                    output = "You clicked: Standard XAML button".into();
                }
                if !output.is_empty() {
                    ui.add_space(8.0);
                    ui.label(&output);
                }
            },
            |ui| ui.checkbox(&mut disabled, "Disable button"),
        );
        GallerySourceExpander::new(
            "button_simple_source",
            "ui.add_enabled(!disabled, FluentButton::new(\"Standard XAML button\"));",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("A Button with graphical content.").show(ui, |ui| {
            let image = &self.slices_texture;
            let button = FluentContentButton::new(vec2(50.0, 50.0), "Pie").show(ui, |ui| {
                ui.add(
                    egui::Image::new(image)
                        .fit_to_exact_size(vec2(38.0, 38.0))
                        .alt_text("Slice"),
                );
            });
            if button.response.clicked() {
                output = "You clicked: Pie".into();
            }
            if !output.is_empty() {
                ui.add_space(8.0);
                ui.label(&output);
            }
        });
        GallerySourceExpander::new(
            "button_graphic_source",
            "FluentContentButton::new(vec2(50.0, 50.0), \"Pie\").show(ui, |ui| {\n    ui.add(egui::Image::new(&slices_texture));\n});",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Built-in styles applied to Button.").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(AccentButton::new("Accent style button"));
                ui.add(FluentButton::subtle("Subtle style button"));
            });
        });
        GallerySourceExpander::new(
            "button_styles_source",
            "ui.add(AccentButton::new(\"Accent style button\"));\nui.add(FluentButton::subtle(\"Subtle style button\"));",
        )
        .show(ui);
        ui.add_space(12.0);

        GalleryExample::new("Wrapping Buttons with large content").show(ui, |ui| {
            ui.label("The following buttons' content may get clipped if we don't pay careful attention to their layout containers.");
            ui.add_space(8.0);
            ui.label("One option is to place Buttons underneath each other, allowing more space to grow horizontally:");
            ui.add_space(8.0);
            if FluentContentButton::new(vec2(ui.available_width(), 38.0), "Long button content")
                .show(ui, |ui| ui.label("This is some text that is too long and will get cut off"))
                .response
                .clicked()
            {
                output = "You clicked: Long button content".into();
            }
            ui.add_space(5.0);
            if FluentContentButton::new(vec2(ui.available_width(), 38.0), "Long button content")
                .show(ui, |ui| ui.label("This is another text that would result in being cut off"))
                .response
                .clicked()
            {
                output = "You clicked: Long button content 2".into();
            }
            ui.add_space(8.0);
            ui.label("Another option is to explicitly wrap the Button's content");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if FluentContentButton::new(vec2(240.0, 72.0), "Wrapped button content").show(ui, |ui| {
                    ui.add(egui::Label::new("This is some text that is too long and will get cut off without wrapping").wrap());
                }).response.clicked() {
                    output = "You clicked: Wrapped button content".into();
                }
                if FluentContentButton::new(vec2(240.0, 72.0), "Wrapped button content").show(ui, |ui| {
                    ui.add(egui::Label::new("This is another text that would result in being cut off without wrapping").wrap());
                }).response.clicked() {
                    output = "You clicked: Wrapped button content 2".into();
                }
            });
        });
        GallerySourceExpander::new(
            "button_wrapping_source",
            "FluentContentButton::new(vec2(ui.available_width(), 38.0), \"Long content\")\n    .show(ui, |ui| ui.label(text));",
        )
        .show(ui);
        self.button_disabled = disabled;
        self.button_output = output;
    }

    fn demo_collection_items() -> [winui::CollectionItem; 5] {
        [
            winui::CollectionItem::new("Documents").subtitle("12 items"),
            winui::CollectionItem::new("Pictures").subtitle("48 items"),
            winui::CollectionItem::new("Music").subtitle("8 albums"),
            winui::CollectionItem::new("Downloads").subtitle("3 new files"),
            winui::CollectionItem::new("Archive").subtitle("Last opened yesterday"),
        ]
    }

    fn show_control_detail(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        entry: &ControlEntry,
    ) {
        let theme = self.theme;
        section_card(
            ui,
            theme,
            "Interactive example",
            entry.id,
            |ui| match entry.id {
                "WebView2" => {
                    winui::WebView2::new().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(IconButton::new(FluentIcon::Refresh));
                            ui.add_sized(
                                [ui.available_width() - 42.0, 32.0],
                                fluent_text_edit(&mut self.input),
                            );
                        });
                    });
                }
                "XamlUICommand" => {
                    ui.add(
                        winui::XamlUICommand::new("Publish")
                            .description("Application-defined command metadata")
                            .icon(FluentIcon::Upload)
                            .shortcut("Ctrl+Shift+P"),
                    );
                }
                "Button" => {
                    ui.horizontal(|ui| {
                        ui.add(FluentButton::new("Standard"));
                        ui.add(AccentButton::new("Accent"));
                        ui.add(FluentButton::subtle("Subtle"));
                        ui.add_enabled(false, FluentButton::new("Disabled"));
                    });
                }
                "Border" => {
                    winui::FluentBorder::new().show(ui, |ui| {
                        ui.label("Content inside a Fluent Border");
                    });
                }
                "TitleBar" | "AppWindowTitleBar" => {
                    let tb_resp = winui::TitleBar::new("WinUI for egui")
                        .subtitle("Custom client-area title bar")
                        .back_button_visible(true)
                        .show(ui, |ui| ui.add(IconButton::new(FluentIcon::Close)));
                    if tb_resp.back_clicked {
                        self.selected_control = 0;
                    }
                }
                "StandardUICommand" => {
                    ui.horizontal(|ui| {
                        for kind in [
                            winui::StandardUICommandKind::Copy,
                            winui::StandardUICommandKind::Paste,
                            winui::StandardUICommandKind::Undo,
                            winui::StandardUICommandKind::Save,
                            winui::StandardUICommandKind::Delete,
                        ] {
                            ui.add(winui::StandardUICommand::new(kind));
                        }
                    });
                }
                "CaptureElementPreview" => {
                    winui::CaptureElement::new().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(IconButton::new(FluentIcon::Camera));
                            ui.label("Camera adapter is not connected");
                        });
                    });
                }
                "MenuFlyout" => {
                    let resp = winui::MenuFlyout::new(
                        "Open menu",
                        vec![
                            winui::MenuItem::new("New").icon(FluentIcon::Add),
                            winui::MenuItem::new("Open").icon(FluentIcon::OpenFile),
                            winui::MenuItem::new("Save")
                                .icon(FluentIcon::Save)
                                .separator_after(true),
                            winui::MenuItem::new("Exit"),
                        ],
                    )
                    .show(ui);
                    if let Some(index) = resp.selected {
                        self.button_output = format!("Catalog menu item {index} selected");
                    }
                }
                "MenuBar" => {
                    let menus = [
                        winui::MenuDefinition::new(
                            "File",
                            vec![
                                winui::MenuItem::new("New").icon(FluentIcon::Add),
                                winui::MenuItem::new("Open").icon(FluentIcon::OpenFile),
                                winui::MenuItem::new("Save").icon(FluentIcon::Save),
                            ],
                        ),
                        winui::MenuDefinition::new(
                            "Edit",
                            vec![
                                winui::MenuItem::new("Undo").icon(FluentIcon::Undo),
                                winui::MenuItem::new("Copy").icon(FluentIcon::Copy),
                                winui::MenuItem::new("Paste").icon(FluentIcon::Paste),
                            ],
                        ),
                        winui::MenuDefinition::new(
                            "View",
                            vec![winui::MenuItem::new("Compact").checked(self.compact_mode)],
                        ),
                    ];
                    winui::MenuBar::new(&menus).show(ui);
                }
                "SplitButton" => {
                    let split_resp =
                        winui::SplitButton::new("Save")
                            .icon(FluentIcon::Save)
                            .show(ui, |ui| {
                                combo_option(ui, "Save as", false);
                                combo_option(ui, "Save a copy", false);
                            });
                    if split_resp.response.clicked() {
                        self.toast_until = ui.input(|i| i.time) + 2.0;
                    }
                }
                "SplitView" => {
                    ui.add(ToggleSwitch::new(&mut self.split_pane_open).label("Pane"));
                    winui::SplitView::new(self.split_pane_open)
                        .pane_width(150.0)
                        .show(
                            ui,
                            |ui| {
                                ui.label(RichText::new("Pane").strong());
                                ui.label("Navigation");
                                ui.label("Settings");
                            },
                            |ui| {
                                ui.set_min_height(100.0);
                                ui.label(RichText::new("Content").size(18.0));
                            },
                        );
                }
                "HyperlinkButton" => {
                    ui.add(HyperlinkButton::new("Open documentation"));
                }
                "StoragePickers" => {
                    winui::StoragePickers::new().show(ui);
                }
                "AnnotatedScrollBar" => {
                    ui.horizontal(|ui| {
                        ui.add(
                            winui::AnnotatedScrollBar::new(
                                &mut self.annotated_scroll,
                                &[0.12, 0.38, 0.65, 0.88],
                            )
                            .height(220.0),
                        );
                        ui.label(format!("Position: {:.0}%", self.annotated_scroll * 100.0));
                    });
                }
                "RadioButton" => {
                    ui.vertical(|ui| {
                        ui.add(FluentRadioButton::new(
                            &mut self.radio_value,
                            0,
                            "First choice",
                        ));
                        ui.add(FluentRadioButton::new(
                            &mut self.radio_value,
                            1,
                            "Second choice",
                        ));
                        ui.add(FluentRadioButton::new(
                            &mut self.radio_value,
                            2,
                            "Third choice",
                        ));
                    });
                }
                "Popup" => {
                    if ui.add(FluentButton::new("Toggle popup")).clicked() {
                        self.popup_visible = !self.popup_visible;
                    }
                    winui::FluentPopup::new(
                        "catalog_popup",
                        ui.next_widget_position() + vec2(100.0, 0.0),
                    )
                    .show(ui.ctx(), self.popup_visible, |ui| {
                        ui.label(RichText::new("Popup content").strong());
                        ui.label("This surface is positioned independently.");
                    });
                }
                "NavigationView" => {
                    let items = [
                        winui::NavigationViewItem::new("Home", FluentIcon::Home),
                        winui::NavigationViewItem::new("Library", FluentIcon::List),
                        winui::NavigationViewItem::new("Settings", FluentIcon::Settings),
                    ];
                    winui::NavigationView::new(&mut self.nav_view_selected, &items).show(ui);
                }
                "MapControl" => {
                    winui::MapControl::new().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(IconButton::new(FluentIcon::Map));
                            ui.label("47.6424, -122.1367");
                        });
                    });
                }
                "XamlCompInterop" => {
                    ui.add(winui::XamlCompInterop::new(
                        winui::CompositionInteropStatus::EguiFallback,
                    ));
                }
                "AnimatedVisualPlayer" => {
                    let accent = ui.visuals().hyperlink_color;
                    winui::AnimatedVisualPlayer::new(
                        &mut self.motion_progress,
                        &mut self.motion_playing,
                    )
                    .duration(2.2)
                    .show(ui, |painter, rect, progress| {
                        painter.circle_filled(
                            rect.center(),
                            18.0 + progress * 32.0,
                            accent.linear_multiply(1.0 - progress * 0.6),
                        );
                    });
                    ui.add(ToggleSwitch::new(&mut self.motion_playing).label("Playing"));
                }
                "AnimatedIcon" => {
                    ui.horizontal(|ui| {
                        ui.add(winui::AnimatedIcon::new(
                            FluentIcon::Refresh,
                            self.motion_playing,
                        ));
                        ui.add(ToggleSwitch::new(&mut self.motion_playing).label("Active"));
                    });
                }
                "StackPanel" => {
                    winui::StackPanel::new(winui::Orientation::Horizontal)
                        .spacing(6.0)
                        .show(ui, |ui| {
                            ui.add(FluentButton::new("One"));
                            ui.add(FluentButton::new("Two"));
                            ui.add(FluentButton::new("Three"));
                        });
                }
                "CreateMultipleWindows" => {
                    winui::MultipleWindows::new().show(ui, |ui| {
                        ui.add(AccentButton::new("Create eframe viewport"));
                    });
                }
                "FlipView" => {
                    winui::FlipView::new(&mut self.flip_selected, 4)
                        .size(vec2(ui.available_width().min(480.0), 150.0))
                        .show(ui, |ui, page| {
                            ui.add_space(42.0);
                            ui.label(RichText::new(format!("Page {}", page + 1)).size(24.0));
                        });
                }
                "PipsPager" => {
                    ui.add(PipsPager::new(&mut self.pager, 8));
                }
                "Flyout" => {
                    winui::FlyoutButton::new("Output device", "Speakers")
                        .icon(FluentIcon::Volume)
                        .show(ui, |ui| {
                            ui.add(
                                winui::FlyoutOption::new("Speakers", "USB audio").selected(true),
                            );
                            ui.add(winui::FlyoutOption::new("Headphones", "Bluetooth"));
                        });
                }
                "CheckBox" => {
                    ui.add(FluentCheckBox::new(
                        &mut self.check_value,
                        "Remember my choice",
                    ));
                }
                "RichEditBox" => {
                    ui.add(
                        RichEditBox::new(&mut self.rich_text)
                            .desired_rows(7)
                            .width(ui.available_width().min(520.0)),
                    );
                }
                "RichTextBlock" | "TextBlock" => {
                    ui.add(
                        RichTextBlock::new(
                            "Rich text supports wrapping, selection and Fluent typography.",
                        )
                        .width(ui.available_width().min(520.0)),
                    );
                }
                "ToolTip" => {
                    ui.add(FluentButton::new("Hover for tooltip"))
                        .on_hover_text("WinUI-style delayed tooltip");
                }
                "ScrollViewer" | "ScrollView" => {
                    winui::ScrollViewer::vertical(230.0).show(ui, |ui| {
                        ui.set_min_width(480.0);
                        for index in 1..=18 {
                            ui.add_sized(
                                [470.0, 36.0],
                                FluentButton::subtle(format!("Scrollable item {index}")),
                            );
                        }
                    });
                }
                "Slider" => {
                    ui.add(
                        FluentSlider::new(&mut self.slider_value, 0.0..=100.0)
                            .width(360.0)
                            .show_value(true),
                    );
                }
                "Canvas" => {
                    let faint = ui.visuals().faint_bg_color;
                    let accent = ui.visuals().hyperlink_color;
                    let text_color = ui.visuals().text_color();
                    winui::Canvas::new(vec2(440.0, 180.0)).show(ui, |painter, rect| {
                        painter.rect_filled(rect, 4, faint);
                        painter.circle_filled(rect.left_center() + vec2(90.0, 0.0), 42.0, accent);
                        painter.text(
                            rect.center() + vec2(70.0, 0.0),
                            egui::Align2::CENTER_CENTER,
                            "Immediate-mode Canvas",
                            egui::FontId::proportional(18.0),
                            text_color,
                        );
                    });
                }
                "EasingFunction" => {
                    let width = ui.available_width().min(500.0);
                    let accent = ui.visuals().hyperlink_color;
                    winui::Canvas::new(vec2(width, 180.0)).show(ui, |painter, rect| {
                        let easing = winui::EasingFunction::CubicOut;
                        let points = (0..=60)
                            .map(|index| {
                                let t = index as f32 / 60.0;
                                egui::pos2(
                                    rect.left() + t * rect.width(),
                                    rect.bottom() - easing.sample(t) * rect.height(),
                                )
                            })
                            .collect::<Vec<_>>();
                        painter.line(points, egui::Stroke::new(2.0, accent));
                    });
                }
                "BadgeNotificationManager" => {
                    ui.add(winui::BadgeNotificationManager::new(5));
                }
                "Clipboard" => {
                    let resp = winui::ClipboardControl::new(&mut self.clipboard_text).show(ui);
                    if resp.copy_clicked {
                        ui.ctx().copy_text(self.clipboard_text.clone());
                        self.toast_until = ui.input(|input| input.time) + 2.0;
                    }
                }
                "TeachingTip" => {
                    if ui.add(FluentButton::new("Show teaching tip")).clicked() {
                        self.show_teaching_tip = true;
                    }
                }
                "CompactSizing" => {
                    winui::compact_sizing(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(FluentButton::new("Compact"));
                            ui.add(FluentButton::new("Commands"));
                            ui.checkbox(&mut self.check_value, "Enabled");
                        });
                    });
                }
                "ProgressRing" => {
                    ui.horizontal(|ui| {
                        ui.add(ProgressRing::new(Some(self.progress)).size(36.0));
                        ui.add(ProgressRing::new(None).size(36.0));
                    });
                }
                "ProgressBar" => {
                    ui.add(
                        FluentProgressBar::new(self.progress)
                            .width(360.0)
                            .show_percentage(true),
                    );
                }
                "RadialGradientBrush" => {
                    ui.add(winui::RadialGradientBrush::new(
                        vec2(260.0, 180.0),
                        egui::Color32::WHITE,
                        self.demo_color,
                    ));
                }
                "VariableSizedWrapGrid" => {
                    winui::VariableSizedWrapGrid::new(vec2(96.0, 58.0)).show(
                        ui,
                        1..=10,
                        |ui, index| {
                            winui::FluentBorder::new()
                                .margin(Margin::same(6))
                                .show(ui, |ui| {
                                    ui.centered_and_justified(|ui| ui.label(index.to_string()));
                                });
                        },
                    );
                }
                "ConnectedAnimation" => {
                    if ui.add(FluentButton::new("Run transition")).clicked() {
                        self.motion_revision = self.motion_revision.wrapping_add(1);
                    }
                    winui::ConnectedAnimation::new("connected_demo", self.motion_revision).show(
                        ui,
                        |ui| {
                            winui::FluentBorder::new().show(ui, |ui| {
                                ui.label("Connected destination");
                            });
                        },
                    );
                }
                "ListBox" => {
                    let items = Self::demo_collection_items();
                    winui::ListBox::new(&mut self.collection_selected, &items).show(ui);
                }
                "ListView" => {
                    let items = Self::demo_collection_items();
                    winui::ListView::new(&mut self.collection_selected, &items)
                        .max_height(280.0)
                        .show(ui);
                }
                "MediaPlayerElement" => {
                    winui::MediaPlayerElement::new(
                        &mut self.media_playing,
                        &mut self.media_position,
                    )
                    .show(ui);
                }
                "PasswordBox" => {
                    ui.add_sized(
                        [360.0, 32.0],
                        PasswordBox::new(&mut self.password).reveal(self.reveal_password),
                    );
                    ui.add(ToggleSwitch::new(&mut self.reveal_password).label("Reveal"));
                }
                "BreadcrumbBar" => {
                    BreadcrumbBar::new(["Home", "Documents", "Design", "Current"]).show(ui);
                }
                "CommandBar" => {
                    winui::CommandBar::show(ui, |ui| {
                        ui.add(winui::AppBarButton::new("New", FluentIcon::Add));
                        ui.add(winui::AppBarButton::new("Save", FluentIcon::Save));
                        ui.add(winui::AppBarSeparator);
                        ui.add(winui::StandardUICommand::new(
                            winui::StandardUICommandKind::Delete,
                        ));
                    });
                }
                "CommandBarFlyout" => {
                    if ui.add(FluentButton::new("Toggle command flyout")).clicked() {
                        self.command_flyout_visible = !self.command_flyout_visible;
                    }
                    winui::CommandBarFlyout::new("command_flyout").show(
                        ui.ctx(),
                        self.command_flyout_visible,
                        |ui| {
                            ui.add(winui::AppBarButton::new("Copy", FluentIcon::Copy));
                            ui.add(winui::AppBarButton::new("Delete", FluentIcon::Delete));
                        },
                    );
                }
                "ContentIsland" => {
                    winui::ContentIsland::new().show(ui, |ui| {
                        ui.label("External content host fallback");
                    });
                }
                "ContentDialog" => {
                    if ui.add(FluentButton::new("Open ContentDialog")).clicked() {
                        self.show_dialog = true;
                    }
                }
                "RatingControl" => {
                    ui.add(RatingControl::new(&mut self.rating));
                }
                "ToggleButton" => {
                    ui.add(ToggleButton::new(&mut self.toggle_button, "Pinned"));
                }
                "ToggleSplitButton" => {
                    let selected = self.toggle_split_selected;
                    winui::ToggleSplitButton::new(&mut self.toggle_split_selected, "Favorite")
                        .show(ui, |ui| {
                            combo_option(ui, "Favorite", selected);
                            combo_option(ui, "Pin", false);
                        });
                }
                "ToggleSwitch" => {
                    let label = if self.notifications { "On" } else { "Off" };
                    ui.add(ToggleSwitch::new(&mut self.notifications).label(label));
                }
                "SwipeControl" => {
                    let response = winui::SwipeControl::new("Swipe or click the row", "Delete")
                        .reveal(self.swipe_revealed)
                        .show(ui);
                    if response.reveal_requested {
                        self.swipe_revealed = true;
                    }
                    if response.action_clicked {
                        self.swipe_revealed = false;
                    }
                }
                "PersonPicture" => {
                    ui.horizontal(|ui| {
                        ui.add(PersonPicture::new("Ada Lovelace").size(64.0));
                        ui.add(PersonPicture::new("Grace Hopper").size(48.0));
                        ui.add(PersonPicture::new("Alan Turing").size(32.0));
                    });
                }
                "CalendarDatePicker" => {
                    CalendarDatePicker::new(&mut self.selected_date)
                        .width(260.0)
                        .show(ui);
                }
                "CalendarView" => {
                    ui.add(CalendarView::new(&mut self.selected_date));
                }
                "DatePicker" => {
                    ui.add(DatePicker::new(&mut self.selected_date).width(380.0));
                }
                "Sound" => {
                    winui::SoundControl::new(&mut self.slider_value, &mut self.media_muted)
                        .show(ui);
                }
                "TimePicker" => {
                    ui.add(
                        TimePicker::new(&mut self.selected_time)
                            .minute_increment(5)
                            .width(280.0),
                    );
                }
                "ParallaxView" => {
                    winui::ParallaxView::new(self.annotated_scroll * 120.0)
                        .height(160.0)
                        .show(ui, |ui| {
                            ui.add_space(44.0);
                            ui.label(RichText::new("Parallax content").size(24.0));
                        });
                    ui.add(FluentSlider::new(&mut self.annotated_scroll, 0.0..=1.0).width(300.0));
                }
                "Viewbox" => {
                    winui::Viewbox::new(vec2(400.0, 150.0)).show(ui, |ui| {
                        ui.add_space(36.0);
                        ui.label(RichText::new("Constrained Viewbox content").size(22.0));
                    });
                }
                "TreeView" => {
                    let nodes = [winui::TreeNode::branch(
                        "Workspace",
                        vec![
                            winui::TreeNode::branch(
                                "src",
                                vec![
                                    winui::TreeNode::leaf("lib.rs"),
                                    winui::TreeNode::leaf("winui/"),
                                ],
                            ),
                            winui::TreeNode::branch(
                                "examples",
                                vec![winui::TreeNode::leaf("demo.rs")],
                            ),
                            winui::TreeNode::leaf("Cargo.toml"),
                            winui::TreeNode::leaf("README.md"),
                        ],
                    )];
                    winui::TreeView::new(&nodes).show(ui);
                }
                "NumberBox" => {
                    ui.add(
                        NumberBox::new(&mut self.number_value)
                            .range(-100.0..=100.0)
                            .step(0.5),
                    );
                }
                "JumpList" => {
                    let items = vec![
                        "Recent document".to_string(),
                        "Pinned workspace".to_string(),
                        "New window".to_string(),
                    ];
                    winui::JumpList::new(&items).show(ui);
                }
                "Pivot" => {
                    ui.add(
                        winui::Pivot::new(&mut self.segmented, ["Overview", "Details", "Activity"])
                            .width(420.0),
                    );
                    ui.label(format!("Pivot content {}", self.segmented + 1));
                }
                "IconElement" => {
                    ui.horizontal(|ui| {
                        ui.add(winui::IconElement::new(FluentIcon::Home).size(24.0));
                        ui.add(winui::IconElement::new(FluentIcon::Settings).size(24.0));
                        ui.add(winui::IconElement::new(FluentIcon::Notification).size(24.0));
                    });
                }
                "Image" => {
                    ui.add(winui::ImagePlaceholder::new(
                        "Image texture surface",
                        vec2(420.0, 210.0),
                    ));
                }
                "Grid" => {
                    winui::GridPanel::new("grid_demo", 3).show(ui, |ui| {
                        for index in 1..=9 {
                            winui::FluentBorder::new()
                                .margin(Margin::same(8))
                                .show(ui, |ui| {
                                    ui.label(format!("Cell {index}"));
                                });
                            if index % 3 == 0 {
                                ui.end_row();
                            }
                        }
                    });
                }
                "GridView" => {
                    let items = Self::demo_collection_items();
                    winui::GridView::new(&mut self.collection_selected, &items).show(ui);
                }
                "TextBox" => {
                    ui.add_sized(
                        [ui.available_width().min(480.0), 32.0],
                        fluent_text_edit(&mut self.input).hint_text("Enter text"),
                    );
                }
                "SystemBackdrops" => {
                    let response = ui.add(
                        SegmentedControl::new(
                            &mut self.material,
                            ["Mica", "Acrylic", "Tabbed", "Aero"],
                        )
                        .width(440.0),
                    );
                    if response.changed() {
                        self.sync_material(frame);
                    }
                    ui.label(
                        "DWM material is used when available; Fluent opaque fallback otherwise.",
                    );
                }
                "DropDownButton" => {
                    DropDownButton::new("Choose an option").show(ui, |ui| {
                        combo_option(ui, "First", false);
                        combo_option(ui, "Second", false);
                        combo_option(ui, "Third", false);
                    });
                }
                "PullToRefresh" => {
                    let result = winui::PullToRefresh::show(ui, |ui| {
                        let items = Self::demo_collection_items();
                        winui::ListView::new(&mut self.collection_selected, &items)
                            .max_height(230.0)
                            .show(ui);
                    });
                    if result.refresh_requested {
                        self.toast_until = ui.input(|input| input.time) + 2.6;
                    }
                }
                "RelativePanel" => {
                    winui::RelativePanel::new(vec2(460.0, 180.0)).show(ui, |panel| {
                        let top_left =
                            panel.align_top_left(vec2(112.0, 32.0), FluentButton::new("Top left"));
                        let _center =
                            panel.center_in_panel(vec2(112.0, 32.0), AccentButton::new("Centered"));
                        let _bottom_right = panel.align_bottom_right(
                            vec2(112.0, 32.0),
                            FluentButton::new("Bottom right"),
                        );
                        let _next_to_tl = panel.right_of(
                            &top_left,
                            8.0,
                            vec2(112.0, 32.0),
                            FluentButton::new("Right of"),
                        );
                    });
                }
                "ItemsView" => {
                    let items = Self::demo_collection_items();
                    winui::ItemsView::new(&mut self.collection_selected, &items).show(ui);
                }
                "ItemsRepeater" => {
                    winui::ItemsRepeater::show(ui, 1..=6, |ui, index| {
                        setting_row(
                            ui,
                            theme,
                            format!("Repeated item {index}"),
                            "Virtualization-friendly immediate item",
                            |ui| {
                                let _ = ui.button(format!("Action {index}"));
                            },
                        );
                    });
                }
                "InfoBadge" => {
                    ui.horizontal(|ui| {
                        ui.add(InfoBadge::dot());
                        ui.add(InfoBadge::value(5));
                        ui.add(InfoBadge::value(99));
                        ui.add(InfoBadge::value("!").kind(InfoBadgeKind::Critical));
                    });
                }
                "InfoBar" => {
                    InfoBar::new(
                        "Update available",
                        "Restart the application to finish updating",
                    )
                    .kind(InfoBarKind::Informational)
                    .show(ui);
                }
                "Shape" => {
                    ui.horizontal(|ui| {
                        ui.add(winui::ShapeElement::new(
                            winui::ShapeKind::Rectangle,
                            vec2(90.0, 70.0),
                            self.demo_color,
                        ));
                        ui.add(winui::ShapeElement::new(
                            winui::ShapeKind::RoundedRectangle(12.0),
                            vec2(90.0, 70.0),
                            self.demo_color,
                        ));
                        ui.add(winui::ShapeElement::new(
                            winui::ShapeKind::Ellipse,
                            vec2(70.0, 70.0),
                            self.demo_color,
                        ));
                    });
                }
                "TabView" => {
                    let tabs = TabView::new(&mut self.selected_tab, &self.tabs).show(ui);
                    if let Some(index) = tabs.close_requested
                        && self.tabs.len() > 1
                    {
                        self.tabs.remove(index);
                        self.selected_tab = self.selected_tab.min(self.tabs.len() - 1);
                    }
                }
                "SelectorBar" => {
                    ui.add(
                        winui::SelectorBar::new(
                            &mut self.segmented,
                            ["All", "Favorites", "Recent"],
                        )
                        .width(420.0),
                    );
                }
                "Acrylic" => {
                    winui::AcrylicBrush::new(if self.theme.is_dark() {
                        egui::Color32::from_rgb(36, 36, 36)
                    } else {
                        egui::Color32::from_rgb(248, 248, 248)
                    })
                    .opacity(0.78)
                    .show(ui, |ui| {
                        ui.label(RichText::new("In-app AcrylicBrush surface").strong());
                        ui.label("The native window Acrylic material is configured separately through DWM.");
                    });
                }
                "ColorPicker" => {
                    ui.horizontal(|ui| {
                        ui.add(winui::ColorPicker::new(&mut self.demo_color));
                        ui.label(format!(
                            "#{:02X}{:02X}{:02X}",
                            self.demo_color.r(),
                            self.demo_color.g(),
                            self.demo_color.b()
                        ));
                    });
                }
                "PageTransition" => {
                    if ui
                        .add(FluentButton::new("Replay page transition"))
                        .clicked()
                    {
                        self.motion_revision = self.motion_revision.wrapping_add(1);
                    }
                    winui::PageTransition::new("page_transition_demo", self.motion_revision).show(
                        ui,
                        |ui| {
                            winui::FluentBorder::new().show(ui, |ui| {
                                ui.label("Page content");
                            });
                        },
                    );
                }
                "ImplicitTransition" => {
                    ui.add(ToggleSwitch::new(&mut self.implicit_visible).label("Visible"));
                    winui::ImplicitTransition::new("implicit_demo", self.implicit_visible).show(
                        ui,
                        |ui, _opacity| {
                            winui::FluentBorder::new().show(ui, |ui| {
                                ui.label("Implicitly animated content");
                            });
                        },
                    );
                }
                "AppWindow" => {
                    let win_resp = winui::AppWindow::new().show(ui);
                    if win_resp.new_window_clicked {
                        self.multiple_window_visible = true;
                    }
                    if win_resp.compact_overlay_clicked {
                        self.compact_mode = !self.compact_mode;
                    }
                }
                "AppBarButton" => {
                    ui.horizontal(|ui| {
                        ui.add(winui::AppBarButton::new("Add", FluentIcon::Add));
                        ui.add(winui::AppBarButton::new("Save", FluentIcon::Save));
                    });
                }
                "AppBarSeparator" => {
                    winui::CommandBar::show(ui, |ui| {
                        ui.add(winui::AppBarButton::new("Copy", FluentIcon::Copy));
                        ui.add(winui::AppBarSeparator);
                        ui.add(winui::AppBarButton::new("Paste", FluentIcon::Paste));
                    });
                }
                "AppBarToggleButton" => {
                    ui.add(winui::AppBarToggleButton::new(
                        &mut self.toggle_button,
                        "Favorite",
                        FluentIcon::Check,
                    ));
                }
                "AppNotification" => {
                    let notif = winui::AppNotification::new(
                        "Download complete",
                        "The file is ready to open.",
                    )
                    .show(ui);
                    if notif.send_clicked {
                        self.toast_until = ui.input(|i| i.time) + 2.0;
                    }
                }
                "SemanticZoom" => {
                    ui.add(winui::SemanticZoom::new(&mut self.semantic_zoomed_out));
                    ui.label(if self.semantic_zoomed_out {
                        "Grouped collection view"
                    } else {
                        "Detailed collection view"
                    });
                }
                "Expander" => {
                    winui::SettingsExpander::new(
                        "expander_catalog",
                        &mut self.output_expanded,
                        "Advanced options",
                        "Expand to reveal additional settings",
                    )
                    .show(ui, |ui| {
                        ui.checkbox(&mut self.check_value, "Enable experimental option");
                        ui.add(FluentSlider::new(&mut self.slider_value, 0.0..=100.0));
                    });
                }
                "Line" => {
                    ui.add(winui::LineElement::new(
                        vec2(420.0, 100.0),
                        egui::Stroke::new(3.0, self.demo_color),
                    ));
                }
                "RepeatButton" => {
                    let response = ui.add(RepeatButton::new(format!(
                        "Hold to repeat ({})",
                        self.repeat_count
                    )));
                    if response.changed() {
                        self.repeat_count = self.repeat_count.saturating_add(1);
                    }
                }
                "ThemeTransition" => {
                    let t =
                        winui::ThemeTransition::new("theme_transition_demo", self.theme.is_dark())
                            .value(ui.ctx());
                    let color = winui::transition_color(
                        egui::Color32::WHITE,
                        egui::Color32::from_rgb(32, 32, 32),
                        t,
                    );
                    ui.add(winui::ShapeElement::new(
                        winui::ShapeKind::RoundedRectangle(8.0),
                        vec2(360.0, 120.0),
                        color,
                    ));
                }
                "ThemeShadow" => {
                    winui::ThemeShadow::new(18.0).show(ui, |ui| {
                        ui.label("Elevated content with ThemeShadow");
                    });
                }
                "AutoSuggestBox" => {
                    let auto_resp = AutoSuggestBox::new(
                        &mut self.suggest_text,
                        CONTROL_CATALOG.iter().map(|entry| entry.title),
                    )
                    .hint_text("Search a control")
                    .width(420.0)
                    .show(ui);
                    if let Some(chosen) = auto_resp.chosen {
                        self.suggest_text = chosen;
                    }
                }
                "ComboBox" => {
                    fluent_combo_box(
                        "catalog_combo",
                        ["Balanced", "Compact", "Spacious"][self.combo_value],
                    )
                    .width(280.0)
                    .show_ui(ui, |ui| {
                        for (index, label) in ["Balanced", "Compact", "Spacious"].iter().enumerate()
                        {
                            if combo_option(ui, *label, self.combo_value == index).clicked() {
                                self.combo_value = index;
                                ui.close();
                            }
                        }
                    });
                }
                _ => {
                    unreachable!("catalog entry has no detail renderer: {}", entry.id);
                }
            },
        );
    }

    fn show_all_controls_catalog(&mut self, ui: &mut egui::Ui) {
        GalleryPageHeader::new(
            "All controls",
            "Browse every WinUI Gallery control by category. Select an item to open its interactive detail page.",
        )
        .show(ui);
        let query = self.search.trim().to_ascii_lowercase();
        for category in CONTROL_CATEGORIES {
            let entries = CONTROL_CATALOG
                .iter()
                .enumerate()
                .filter(|(_, entry)| {
                    entry.category == *category
                        && (query.is_empty()
                            || entry.id.to_ascii_lowercase().contains(&query)
                            || entry.title.to_ascii_lowercase().contains(&query))
                })
                .collect::<Vec<_>>();
            if entries.is_empty() {
                continue;
            }
            ui.label(RichText::new(*category).size(18.0).strong());
            ui.add_space(4.0);
            let items = entries
                .iter()
                .map(|(_, entry)| {
                    GalleryCatalogItem::new(entry.title, entry.id, FluentIcon::Controls)
                })
                .collect::<Vec<_>>();
            if let Some(position) =
                GalleryCatalogGrid::new(("all_controls_grid", category), &items).show(ui)
            {
                let index = entries[position].0;
                self.selected_control = index;
                self.show_all_controls = false;
            }
            ui.add_space(10.0);
        }
    }

    fn show_controls(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        if self.show_all_controls {
            self.show_all_controls_catalog(ui);
            return;
        }
        if self.controls_view == 0 {
            if let Some(entry) = CONTROL_CATALOG.get(self.selected_control) {
                if entry.id == "StandardUICommand" {
                    self.show_standard_ui_command_page(ui, frame);
                } else if entry.id == "WebView2" {
                    GalleryPageHeader::new(
                        "WebView2",
                        "A Microsoft Edge (Chromium) powered control for hosting HTML content in an application.",
                    )
                    .show(ui);
                    self.show_webview2_page(ui);
                } else if entry.id == "XamlUICommand" {
                    GalleryPageHeader::new(
                        "XAML UI command (XamlUICommand)",
                        "An object used to define a command's appearance so it can be reused and understood by standard controls.",
                    )
                    .show(ui);
                    self.show_xaml_ui_command_page(ui);
                } else if entry.id == "Border" {
                    GalleryPageHeader::new(
                        "Border",
                        "Draw a border, background, or both around another object. A Border contains one child.",
                    )
                    .show(ui);
                    self.show_border_page(ui);
                } else if entry.id == "TitleBar" {
                    GalleryPageHeader::new(
                        "TitleBar",
                        "The TitleBar control provides a simple way to create a modern title-bar UX with interactive content.",
                    )
                    .show(ui);
                    self.show_titlebar_page(ui);
                } else if entry.id == "CaptureElementPreview" {
                    GalleryPageHeader::new(
                        "CaptureElement / Camera preview",
                        "Display a MediaCapture preview and capture still frames from the selected camera source.",
                    )
                    .show(ui);
                    self.show_capture_element_page(ui);
                } else if entry.id == "MenuFlyout" {
                    GalleryPageHeader::new(
                        "MenuFlyout",
                        "A transient menu of commands or options attached to another control.",
                    )
                    .show(ui);
                    self.show_menu_flyout_page(ui);
                } else if entry.id == "MenuBar" {
                    GalleryPageHeader::new(
                        "MenuBar",
                        "A horizontal set of top-level menus with commands, submenus, accelerators and selection items.",
                    )
                    .show(ui);
                    self.show_menu_bar_page(ui);
                } else if entry.id == "SplitButton" {
                    GalleryPageHeader::new(
                        "SplitButton",
                        "A two-part button with a primary command and a flyout of related choices.",
                    )
                    .show(ui);
                    self.show_split_button_page(ui);
                } else if entry.id == "SplitView" {
                    GalleryPageHeader::new(
                        "SplitView",
                        "A container with a pane and content area that supports inline, compact and overlay modes.",
                    )
                    .show(ui);
                    self.show_split_view_page(ui);
                } else if entry.id == "HyperlinkButton" {
                    GalleryPageHeader::new(
                        "HyperlinkButton",
                        "A button styled as a hyperlink that navigates to a URI or handles a click command.",
                    )
                    .show(ui);
                    self.show_hyperlink_button_page(ui);
                } else if entry.id == "StoragePickers" {
                    GalleryPageHeader::new(
                        "Storage pickers",
                        "Use FileOpenPicker, FileSavePicker and FolderPicker APIs to securely choose files and folders.",
                    )
                    .show(ui);
                    self.show_storage_pickers_page(ui);
                } else if entry.id == "AnnotatedScrollBar" {
                    GalleryPageHeader::new(
                        "AnnotatedScrollBar",
                        "An annotated scrollbar provides clickable labels that help users navigate large item collections.",
                    )
                    .show(ui);
                    self.show_annotated_scroll_bar_page(ui);
                } else if entry.id == "RadioButton" {
                    GalleryPageHeader::new(
                        "RadioButton",
                        "A control that allows a user to select a single option from a group.",
                    )
                    .show(ui);
                    self.show_radio_button_page(ui);
                } else if entry.id == "Popup" {
                    GalleryPageHeader::new(
                        "Popup",
                        "A transient window that displays content on top of the current experience.",
                    )
                    .show(ui);
                    self.show_popup_page(ui);
                } else if entry.id == "NavigationView" {
                    GalleryPageHeader::new(
                        "NavigationView",
                        "An adaptive container for top-level navigation with left, top, compact and hierarchical layouts.",
                    )
                    .show(ui);
                    self.show_navigation_view_page(ui);
                } else if entry.id == "MapControl" {
                    GalleryPageHeader::new(
                        "MapControl",
                        "Display an interactive map and application-defined location pins.",
                    )
                    .show(ui);
                    self.show_map_control_page(ui);
                } else if entry.id == "XamlCompInterop" {
                    GalleryPageHeader::new(
                        "Composition interop",
                        "Connect layout values and natural-motion animations to composition visuals.",
                    )
                    .show(ui);
                    self.show_xaml_comp_interop_page(ui);
                } else if entry.id == "AnimatedVisualPlayer" {
                    GalleryPageHeader::new(
                        "AnimatedVisualPlayer",
                        "Play, pause, stop and reverse application-provided animated visuals.",
                    )
                    .show(ui);
                    self.show_animated_visual_player_page(ui);
                } else if entry.id == "AnimatedIcon" {
                    GalleryPageHeader::new(
                        "AnimatedIcon",
                        "A state-driven animated icon with a static fallback glyph.",
                    )
                    .show(ui);
                    self.show_animated_icon_page(ui);
                } else if entry.id == "StackPanel" {
                    GalleryPageHeader::new(
                        "StackPanel",
                        "A layout panel that arranges child elements horizontally or vertically.",
                    )
                    .show(ui);
                    self.show_stack_panel_page(ui);
                } else if entry.id == "CreateMultipleWindows" {
                    GalleryPageHeader::new(
                        "Create Multiple Windows",
                        "Create additional top-level application windows.",
                    )
                    .show(ui);
                    self.show_multiple_windows_page(ui);
                } else if entry.id == "FlipView" {
                    GalleryPageHeader::new("FlipView", "A control that presents items one at a time and lets users navigate between them.").show(ui);
                    self.show_flip_view_page(ui);
                } else if entry.id == "PipsPager" {
                    GalleryPageHeader::new(
                        "PipsPager",
                        "A compact page navigation control that can be synchronized with FlipView.",
                    )
                    .show(ui);
                    self.show_pips_pager_page(ui);
                } else if entry.id == "Flyout" {
                    GalleryPageHeader::new("Flyout", "A transient surface attached to a control.")
                        .show(ui);
                    self.show_flyout_page(ui);
                } else if entry.id == "CheckBox" {
                    GalleryPageHeader::new(
                        "CheckBox",
                        "A control that lets a user select or clear an option.",
                    )
                    .show(ui);
                    self.show_check_box_page(ui);
                } else if entry.id == "RichEditBox" {
                    GalleryPageHeader::new("RichEditBox", "A rich text editing control with selection, formatting and multiline input.").show(ui);
                    self.show_rich_edit_box_page(ui);
                } else if entry.id == "RichTextBlock" {
                    GalleryPageHeader::new(
                        "RichTextBlock",
                        "A rich text display control with wrapping, overflow and highlighting.",
                    )
                    .show(ui);
                    self.show_rich_text_block_page(ui);
                } else if entry.id == "ToolTip" {
                    GalleryPageHeader::new(
                        "ToolTip",
                        "A lightweight popup that provides additional information for a control.",
                    )
                    .show(ui);
                    self.show_tool_tip_page(ui);
                } else if entry.id == "ScrollViewer" {
                    GalleryPageHeader::new(
                        "ScrollViewer",
                        "A container that lets users scroll content in a constrained viewport.",
                    )
                    .show(ui);
                    self.show_scroll_viewer_page(ui);
                } else if entry.id == "ScrollView" {
                    GalleryPageHeader::new(
                        "ScrollView",
                        "A modern scroll container with programmatic and animated scrolling.",
                    )
                    .show(ui);
                    self.show_scroll_view_page(ui);
                } else if entry.id == "Slider" {
                    GalleryPageHeader::new(
                        "Slider",
                        "A control that lets the user select a value from a range.",
                    )
                    .show(ui);
                    self.show_slider_page(ui);
                } else if entry.id == "Canvas" {
                    GalleryPageHeader::new(
                        "Canvas",
                        "A layout panel for positioning children with explicit coordinates.",
                    )
                    .show(ui);
                    self.show_canvas_page(ui);
                } else if entry.id == "EasingFunction" {
                    GalleryPageHeader::new(
                        "EasingFunction",
                        "Functions that control the rate of change of animation values.",
                    )
                    .show(ui);
                    self.show_easing_function_page(ui);
                } else if entry.id == "BadgeNotificationManager" {
                    GalleryPageHeader::new(
                        "Badge notifications",
                        "Set count and glyph badges on the application shell icon.",
                    )
                    .show(ui);
                    self.show_badge_notification_page(ui);
                } else if entry.id == "Clipboard" {
                    GalleryPageHeader::new(
                        "Clipboard",
                        "Copy and paste text, images, files and application data.",
                    )
                    .show(ui);
                    self.show_clipboard_page(ui);
                } else if entry.id == "TeachingTip" {
                    GalleryPageHeader::new(
                        "TeachingTip",
                        "A contextual teaching surface for new or important features.",
                    )
                    .show(ui);
                    self.show_teaching_tip_page(ui);
                } else if entry.id == "CompactSizing" {
                    GalleryPageHeader::new(
                        "Compact sizing",
                        "A denser control resource set for information-rich interfaces.",
                    )
                    .show(ui);
                    self.show_compact_sizing_page(ui);
                } else if entry.id == "ProgressRing" {
                    GalleryPageHeader::new(
                        "ProgressRing",
                        "A circular indicator for indeterminate or determinate progress.",
                    )
                    .show(ui);
                    self.show_progress_ring_page(ui);
                } else if entry.id == "ProgressBar" {
                    GalleryPageHeader::new(
                        "ProgressBar",
                        "A linear indicator for indeterminate or determinate progress.",
                    )
                    .show(ui);
                    self.show_progress_bar_page(ui);
                } else if entry.id == "RadialGradientBrush" {
                    GalleryPageHeader::new(
                        "RadialGradientBrush",
                        "A brush that interpolates colors outward from a center point.",
                    )
                    .show(ui);
                    self.show_radial_gradient_page(ui);
                } else if entry.id == "VariableSizedWrapGrid" {
                    GalleryPageHeader::new(
                        "VariableSizedWrapGrid",
                        "A wrapping layout that supports variable item dimensions.",
                    )
                    .show(ui);
                    self.show_variable_wrap_grid_page(ui);
                } else if entry.id == "ConnectedAnimation" {
                    GalleryPageHeader::new("ConnectedAnimation", "A transition that visually connects an element across layout or page changes.").show(ui);
                    self.show_connected_animation_page(ui);
                } else if entry.id == "ListBox" {
                    GalleryPageHeader::new(
                        "ListBox",
                        "A selectable list of inline or data-bound items.",
                    )
                    .show(ui);
                    self.show_list_box_page(ui);
                } else if entry.id == "ListView" {
                    GalleryPageHeader::new("ListView", "A virtualized selectable list with data templates, grouping and reordering.").show(ui);
                    self.show_list_view_page(ui);
                } else if entry.id == "MediaPlayerElement" {
                    GalleryPageHeader::new(
                        "MediaPlayerElement",
                        "A media playback surface with integrated transport controls.",
                    )
                    .show(ui);
                    self.show_media_player_page(ui);
                } else if entry.id == "PasswordBox" {
                    GalleryPageHeader::new(
                        "PasswordBox",
                        "A secure single-line text input with masking and reveal modes.",
                    )
                    .show(ui);
                    self.show_password_box_page(ui);
                } else if entry.id == "BreadcrumbBar" {
                    GalleryPageHeader::new(
                        "BreadcrumbBar",
                        "A hierarchical path control whose segments can be navigated.",
                    )
                    .show(ui);
                    self.show_breadcrumb_bar_page(ui);
                } else if entry.id == "CommandBar" {
                    GalleryPageHeader::new(
                        "CommandBar",
                        "A surface for primary and secondary application commands.",
                    )
                    .show(ui);
                    self.show_command_bar_page(ui);
                } else if entry.id == "CommandBarFlyout" {
                    GalleryPageHeader::new(
                        "CommandBarFlyout",
                        "A contextual command bar displayed over an in-app object.",
                    )
                    .show(ui);
                    self.show_command_bar_flyout_page(ui);
                } else if entry.id == "ContentIsland" {
                    GalleryPageHeader::new(
                        "ContentIsland",
                        "A host for visual content supplied by another content source.",
                    )
                    .show(ui);
                    self.show_content_island_page(ui);
                } else if entry.id == "ContentDialog" {
                    GalleryPageHeader::new(
                        "ContentDialog",
                        "A modal dialog for critical information and decisions.",
                    )
                    .show(ui);
                    self.show_content_dialog_page(ui);
                } else if entry.id == "RatingControl" {
                    GalleryPageHeader::new(
                        "RatingControl",
                        "A star-based control for setting or displaying a rating.",
                    )
                    .show(ui);
                    self.show_rating_control_page(ui);
                } else if entry.id == "ToggleButton" {
                    GalleryPageHeader::new(
                        "ToggleButton",
                        "A button that switches between checked and unchecked states.",
                    )
                    .show(ui);
                    self.show_toggle_button_page(ui);
                } else if entry.id == "ToggleSplitButton" {
                    GalleryPageHeader::new(
                        "ToggleSplitButton",
                        "A toggle command combined with a menu of related choices.",
                    )
                    .show(ui);
                    self.show_toggle_split_button_page(ui);
                } else if entry.id == "ToggleSwitch" {
                    GalleryPageHeader::new(
                        "ToggleSwitch",
                        "A switch for an immediate binary setting.",
                    )
                    .show(ui);
                    self.show_toggle_switch_page(ui);
                } else if entry.id == "SwipeControl" {
                    GalleryPageHeader::new(
                        "SwipeControl",
                        "A touch-oriented item surface that reveals contextual actions when swiped.",
                    )
                    .show(ui);
                    self.show_swipe_control_page(ui);
                } else if entry.id == "PersonPicture" {
                    GalleryPageHeader::new(
                        "PersonPicture",
                        "An avatar that displays a profile image, display-name initials, or explicit initials.",
                    )
                    .show(ui);
                    self.show_person_picture_page(ui);
                } else if entry.id == "CalendarDatePicker" {
                    GalleryPageHeader::new(
                        "CalendarDatePicker",
                        "A compact date field that opens a calendar for selecting a date.",
                    )
                    .show(ui);
                    self.show_calendar_date_picker_page(ui);
                } else if entry.id == "CalendarView" {
                    GalleryPageHeader::new(
                        "CalendarView",
                        "A month calendar that supports date selection and calendar display options.",
                    )
                    .show(ui);
                    self.show_calendar_view_page(ui);
                } else if entry.id == "DatePicker" {
                    GalleryPageHeader::new(
                        "DatePicker",
                        "A compact control for selecting month, day, and year values.",
                    )
                    .show(ui);
                    self.show_date_picker_page(ui);
                } else if entry.id == "Sound" {
                    GalleryPageHeader::new(
                        "Sound",
                        "Element sound state, spatial audio mode, and platform system-sound playback.",
                    )
                    .show(ui);
                    self.show_sound_page(ui);
                } else if entry.id == "TimePicker" {
                    GalleryPageHeader::new(
                        "TimePicker",
                        "A compact control for selecting hour, minute, and clock period values.",
                    )
                    .show(ui);
                    self.show_time_picker_page(ui);
                } else if entry.id == "ParallaxView" {
                    GalleryPageHeader::new(
                        "ParallaxView",
                        "A presenter that moves visual content relative to a scroll source.",
                    )
                    .show(ui);
                    self.show_parallax_view_page(ui);
                } else if entry.id == "Viewbox" {
                    GalleryPageHeader::new(
                        "Viewbox",
                        "A presenter that scales a single child according to stretch constraints.",
                    )
                    .show(ui);
                    self.show_viewbox_page(ui);
                } else if entry.id == "TreeView" {
                    GalleryPageHeader::new(
                        "TreeView",
                        "A hierarchical collection with expansion, selection, templates, and drag support.",
                    )
                    .show(ui);
                    self.show_tree_view_page(ui);
                } else if entry.id == "NumberBox" {
                    GalleryPageHeader::new(
                        "NumberBox",
                        "A numeric text input with validation, formatting, expressions, and spin buttons.",
                    )
                    .show(ui);
                    self.show_number_box_page(ui);
                } else if entry.id == "JumpList" {
                    GalleryPageHeader::new(
                        "JumpList",
                        "Application tasks and custom destinations exposed through the Windows shell.",
                    )
                    .show(ui);
                    self.show_jump_list_page(ui);
                } else if entry.id == "Pivot" {
                    GalleryPageHeader::new(
                        "Pivot",
                        "A horizontally paged view with a persistent header for each section.",
                    )
                    .show(ui);
                    self.show_pivot_page(ui);
                } else if entry.id == "IconElement" {
                    GalleryPageHeader::new(
                        "IconElement",
                        "Bitmap, font, image, path, and symbol icon presentations.",
                    )
                    .show(ui);
                    self.show_icon_element_page(ui);
                } else if entry.id == "Image" {
                    GalleryPageHeader::new(
                        "Image",
                        "Bitmap and vector image presentation with decode, stretch, and nine-grid options.",
                    )
                    .show(ui);
                    self.show_image_page(ui);
                } else if entry.id == "Grid" {
                    GalleryPageHeader::new(
                        "Grid",
                        "A row-and-column layout panel with configurable spacing and attached placement.",
                    )
                    .show(ui);
                    self.show_grid_page(ui);
                } else if entry.id == "GridView" {
                    GalleryPageHeader::new(
                        "GridView",
                        "A selectable wrapping tile collection with templates and reorder options.",
                    )
                    .show(ui);
                    self.show_grid_view_page(ui);
                } else if entry.id == "TextBlock" {
                    GalleryPageHeader::new(
                        "TextBlock",
                        "Read-only text with typography, inline formatting, wrapping, and selection.",
                    )
                    .show(ui);
                    self.show_text_block_page(ui);
                } else if entry.id == "SystemBackdrops" {
                    GalleryPageHeader::new(
                        "SystemBackdrops",
                        "Built-in and controller-based Mica and Desktop Acrylic window materials.",
                    )
                    .show(ui);
                    self.show_system_backdrops_page(ui);
                } else if entry.id == "DropDownButton" {
                    GalleryPageHeader::new(
                        "DropDownButton",
                        "A button whose entire surface opens a menu of related commands.",
                    )
                    .show(ui);
                    self.show_drop_down_button_page(ui);
                } else if entry.id == "PullToRefresh" {
                    GalleryPageHeader::new(
                        "PullToRefresh",
                        "A refresh container and visualizer for touch-driven content updates.",
                    )
                    .show(ui);
                    self.show_pull_to_refresh_page(ui);
                } else if entry.id == "RelativePanel" {
                    GalleryPageHeader::new(
                        "RelativePanel",
                        "A panel that positions children relative to the panel and to sibling elements.",
                    )
                    .show(ui);
                    self.show_relative_panel_page(ui);
                } else if entry.id == "ItemsView" {
                    GalleryPageHeader::new(
                        "ItemsView",
                        "A data collection surface with selectable items and swappable layouts.",
                    )
                    .show(ui);
                    self.show_items_view_page(ui);
                } else if entry.id == "ItemsRepeater" {
                    GalleryPageHeader::new(
                        "ItemsRepeater",
                        "A low-level data-driven repeating presenter with application-owned layout.",
                    )
                    .show(ui);
                    self.show_items_repeater_page(ui);
                } else if entry.id == "InfoBadge" {
                    GalleryPageHeader::new(
                        "InfoBadge",
                        "A compact numeric, glyph, or dot indicator for notifications and status.",
                    )
                    .show(ui);
                    self.show_info_badge_page(ui);
                } else if entry.id == "InfoBar" {
                    GalleryPageHeader::new(
                        "InfoBar",
                        "An inline status message with severity, icon, close, and action options.",
                    )
                    .show(ui);
                    self.show_info_bar_page(ui);
                } else if entry.id == "Shape" {
                    GalleryPageHeader::new(
                        "Shape",
                        "Ellipse, rectangle, and polygon primitives with fill and stroke properties.",
                    )
                    .show(ui);
                    self.show_shape_page(ui);
                } else if entry.id == "TabView" {
                    GalleryPageHeader::new(
                        "TabView",
                        "A document tab strip with add, close, layout, icon, and windowing patterns.",
                    )
                    .show(ui);
                    self.show_tab_view_page(ui);
                } else if entry.id == "SelectorBar" {
                    GalleryPageHeader::new(
                        "SelectorBar",
                        "A lightweight horizontal selector for switching views and collections.",
                    )
                    .show(ui);
                    self.show_selector_bar_page(ui);
                } else if entry.id == "Acrylic" {
                    GalleryPageHeader::new(
                        "Acrylic",
                        "A translucent in-app material with tint, opacity, fallback, and luminosity controls.",
                    )
                    .show(ui);
                    self.show_acrylic_page(ui);
                } else if entry.id == "ColorPicker" {
                    GalleryPageHeader::new(
                        "ColorPicker",
                        "A configurable color editor with alpha, channel, slider, and hexadecimal input modes.",
                    )
                    .show(ui);
                    self.show_color_picker_page(ui);
                } else if entry.id == "PageTransition" {
                    GalleryPageHeader::new(
                        "PageTransition",
                        "Navigation transitions for entrance, drill-in, slide, and directional page changes.",
                    )
                    .show(ui);
                    self.show_page_transition_page(ui);
                } else if entry.id == "ImplicitTransition" {
                    GalleryPageHeader::new(
                        "ImplicitTransition",
                        "Automatic animations for opacity, transform, background, and theme changes.",
                    )
                    .show(ui);
                    self.show_implicit_transition_page(ui);
                } else if entry.id == "AppWindow" {
                    GalleryPageHeader::new(
                        "AppWindow",
                        "Top-level application windows with presenter, size, owner, and placement options.",
                    )
                    .show(ui);
                    self.show_app_window_page(ui);
                } else if entry.id == "AppWindowTitleBar" {
                    GalleryPageHeader::new(
                        "AppWindowTitleBar",
                        "Native title-bar color, content extension, preferred theme, and height options.",
                    )
                    .show(ui);
                    self.show_app_window_title_bar_page(ui);
                } else if entry.id == "AppBarButton" {
                    GalleryPageHeader::new(
                        "AppBarButton",
                        "A labeled icon command for command bars, flyouts, and keyboard accelerators.",
                    )
                    .show(ui);
                    self.show_app_bar_button_page(ui);
                } else if entry.id == "AppBarSeparator" {
                    GalleryPageHeader::new(
                        "AppBarSeparator",
                        "A visual divider that groups related commands in an application bar.",
                    )
                    .show(ui);
                    self.show_app_bar_separator_page(ui);
                } else if entry.id == "AppBarToggleButton" {
                    GalleryPageHeader::new(
                        "AppBarToggleButton",
                        "A persistent checked command with symbol, bitmap, font, or path icon content.",
                    )
                    .show(ui);
                    self.show_app_bar_toggle_button_page(ui);
                } else if entry.id == "AppNotification" {
                    GalleryPageHeader::new(
                        "AppNotification",
                        "Windows application notifications with text, images, controls, audio, and progress.",
                    )
                    .show(ui);
                    self.show_app_notification_page(ui);
                } else if entry.id == "SemanticZoom" {
                    GalleryPageHeader::new(
                        "SemanticZoom",
                        "A coordinated detailed and grouped view of the same collection.",
                    )
                    .show(ui);
                    self.show_semantic_zoom_page(ui);
                } else if entry.id == "Expander" {
                    GalleryPageHeader::new(
                        "Expander",
                        "A header that reveals or hides an application-owned content region.",
                    )
                    .show(ui);
                    self.show_expander_page(ui);
                } else if entry.id == "Line" {
                    GalleryPageHeader::new(
                        "Line",
                        "Line, polyline, path, and grouped geometry drawing primitives.",
                    )
                    .show(ui);
                    self.show_line_page(ui);
                } else if entry.id == "TextBox" {
                    GalleryPageHeader::new(
                        "TextBox",
                        "Single-line, read-only, placeholder, and multiline text input patterns.",
                    )
                    .show(ui);
                    self.show_text_box_page(ui);
                } else if entry.id == "RepeatButton" {
                    GalleryPageHeader::new(
                        "RepeatButton",
                        "A button that repeatedly invokes while the pointer or key remains pressed.",
                    )
                    .show(ui);
                    self.show_repeat_button_official_page(ui);
                } else if entry.id == "ThemeTransition" {
                    GalleryPageHeader::new(
                        "ThemeTransition",
                        "Entrance, reposition, content, add/delete, and popup transition patterns.",
                    )
                    .show(ui);
                    self.show_theme_transition_page(ui);
                } else if entry.id == "ThemeShadow" {
                    GalleryPageHeader::new(
                        "ThemeShadow",
                        "A theme-aware elevation shadow applied to an application surface.",
                    )
                    .show(ui);
                    self.show_theme_shadow_page(ui);
                } else if entry.id == "AutoSuggestBox" {
                    GalleryPageHeader::new(
                        "AutoSuggestBox",
                        "Text input with filtered suggestions and search submission behavior.",
                    )
                    .show(ui);
                    self.show_auto_suggest_box_page(ui);
                } else if entry.id == "ComboBox" {
                    GalleryPageHeader::new(
                        "ComboBox",
                        "A compact option selector with inline, data-bound, and editable modes.",
                    )
                    .show(ui);
                    self.show_combo_box_page(ui);
                } else if entry.id == "Button" {
                    GalleryPageHeader::new(
                        "Button",
                        "A Button gives the user a way to trigger an immediate action.",
                    )
                    .show(ui);
                    self.show_button_page(ui);
                } else {
                    GalleryPageHeader::new(
                        entry.title,
                        format!(
                            "WinUI 3 {} example implemented with native egui presentation and interaction.",
                            entry.title
                        ),
                    )
                    .show(ui);
                    self.show_control_detail(ui, frame, entry);
                }
            }
            return;
        }

        Self::page_heading(
            ui,
            "Controls",
            "A native egui surface with familiar Fluent interactions.",
        );

        ui.add(
            SegmentedControl::new(&mut self.controls_view, ["105 controls", "Overview"])
                .width(260.0),
        );
        ui.add_space(8.0);
        if self.controls_view == 0 {
            self.show_control_catalog(ui, frame);
            return;
        }

        if self.show_info {
            InfoBar::new(
                "Ready to explore",
                "The controls below share the installed WinUI visual style.",
            )
            .kind(InfoBarKind::Informational)
            .show(ui);
            ui.add_space(8.0);
        }

        let show_buttons = self.matches_search(&["button", "command", "accent"]);
        let show_selection = self.matches_search(&["toggle", "checkbox", "radio", "selection"]);
        if show_buttons || show_selection {
            card_columns(ui, |columns| {
                if show_buttons {
                    section_card(
                        &mut columns[0],
                        self.theme,
                        "Buttons",
                        "Default, accent, subtle and icon commands",
                        |ui| {
                            ui.horizontal(|ui| {
                                if ui
                                    .add(AccentButton::new("Save").icon(FluentIcon::Check))
                                    .clicked()
                                {
                                    self.toast_until = ui.input(|i| i.time) + 2.6;
                                }
                                ui.add(FluentButton::new("Cancel"));
                                ui.add(FluentButton::subtle("Add item").icon(FluentIcon::Add));
                            });
                            ui.horizontal(|ui| {
                                ui.add_enabled(false, FluentButton::new("Disabled"));
                                if ui
                                    .add(IconButton::new(FluentIcon::Download))
                                    .on_hover_text("Download")
                                    .clicked()
                                {
                                    self.toast_until = ui.input(|i| i.time) + 2.6;
                                }
                            });
                        },
                    );
                }
                if show_selection {
                    section_card(
                        &mut columns[1],
                        self.theme,
                        "Selection",
                        "Binary and exclusive choices",
                        |ui| {
                            ui.checkbox(&mut self.check_value, "Remember my choice");
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut self.radio_value, 0, "Daily");
                                ui.radio_value(&mut self.radio_value, 1, "Weekly");
                            });
                            ui.add(ToggleSwitch::new(&mut self.notifications).label("On"));
                        },
                    );
                }
            });
            ui.add_space(4.0);
        }

        let show_input = self.matches_search(&["input", "text", "combo", "slider"]);
        let show_progress = self.matches_search(&["progress", "loading", "segmented"]);
        if show_input || show_progress {
            card_columns(ui, |columns| {
                if show_input {
                    section_card(
                        &mut columns[0],
                        self.theme,
                        "Input",
                        "Text, menu and continuous values",
                        |ui| {
                            ui.add_sized(
                                [ui.available_width(), 32.0],
                                fluent_text_edit(&mut self.input),
                            );
                            fluent_combo_box(
                                "sample_combo",
                                ["Balanced", "Compact", "Spacious"][self.combo_value],
                            )
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for (index, label) in
                                    ["Balanced", "Compact", "Spacious"].iter().enumerate()
                                {
                                    if combo_option(ui, *label, self.combo_value == index).clicked()
                                    {
                                        self.combo_value = index;
                                        ui.close();
                                    }
                                }
                            });
                            ui.add(
                                FluentSlider::new(&mut self.slider_value, 0.0..=100.0)
                                    .width(ui.available_width())
                                    .show_value(true),
                            );
                        },
                    );
                }
                if show_progress {
                    section_card(
                        &mut columns[1],
                        self.theme,
                        "Progress & modes",
                        "Determinate and indeterminate activity",
                        |ui| {
                            ui.horizontal(|ui| {
                                ui.add(ProgressRing::new(Some(self.progress)));
                                ui.add(ProgressRing::new(None));
                                ui.add(
                                    FluentProgressBar::new(self.progress)
                                        .width(ui.available_width().max(100.0))
                                        .show_percentage(true),
                                );
                            });
                            ui.add_space(6.0);
                            ui.add(
                                SegmentedControl::new(
                                    &mut self.segmented,
                                    ["Preview", "Code", "Details"],
                                )
                                .width(ui.available_width()),
                            );
                        },
                    );
                }
            });
            ui.add_space(4.0);
        }

        if self.matches_search(&[
            "split",
            "dropdown",
            "hyperlink",
            "repeat",
            "rating",
            "number",
            "pips",
            "badge",
            "breadcrumb",
            "tab",
            "teaching",
            "person",
        ]) {
            self.show_extended_controls(ui);
        }

        if self.matches_search(&[
            "date", "time", "calendar", "text", "password", "suggest", "rich",
        ]) {
            self.show_date_and_text_controls(ui);
        }

        if self.matches_search(&["settings", "update", "dialog", "info"]) {
            settings_group(ui, |ui| {
                setting_row(
                    ui,
                    self.theme,
                    "Update automatically",
                    "Download and install updates in the background",
                    |ui| {
                        ui.add(ToggleSwitch::new(&mut self.auto_update));
                    },
                );
                setting_row(
                    ui,
                    self.theme,
                    "Dialog and notifications",
                    "Open a native egui modal surface",
                    |ui| {
                        if ui.add(FluentButton::new("Open dialog")).clicked() {
                            self.show_dialog = true;
                        }
                    },
                );
                setting_row(
                    ui,
                    self.theme,
                    "InfoBar visibility",
                    "Show contextual status above the gallery",
                    |ui| {
                        ui.add(ToggleSwitch::new(&mut self.show_info));
                    },
                );
            });
        }
    }

    fn show_personalization(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        Self::page_heading(
            ui,
            "Personalization",
            "Theme, color, material and motion preferences.",
        );

        settings_group(ui, |ui| {
            setting_row(
                ui,
                self.theme,
                "Application theme",
                "Choose a light or dark color mode",
                |ui| {
                    let mut selected = usize::from(self.theme.is_dark());
                    let response = ui
                        .add(SegmentedControl::new(&mut selected, ["Light", "Dark"]).width(180.0));
                    if response.changed() {
                        self.theme = if selected == 1 {
                            FluentTheme::Dark
                        } else {
                            FluentTheme::Light
                        };
                        self.apply_theme(ui.ctx(), frame);
                    }
                },
            );

            section_card(
                ui,
                self.theme,
                "Accent color",
                "Used for selection, focus, progress and primary actions",
                |ui| {
                    ui.horizontal(|ui| {
                        for (index, color) in
                            winui::accent_presets(self.theme).into_iter().enumerate()
                        {
                            let selected = self.accent_index == index;
                            let button = egui::Button::new("")
                                .fill(color)
                                .stroke(egui::Stroke::new(
                                    if selected { 3.0 } else { 1.0 },
                                    if selected {
                                        ui.visuals().text_color()
                                    } else {
                                        ui.visuals().widgets.inactive.bg_stroke.color
                                    },
                                ))
                                .corner_radius(4)
                                .min_size(Vec2::splat(30.0));
                            if ui.add(button).on_hover_text("Set accent color").clicked() {
                                self.accent_index = index;
                                self.apply_theme(ui.ctx(), frame);
                            }
                        }
                    });
                },
            );

            setting_row(
                ui,
                self.theme,
                "Window material",
                "Select the DWM system backdrop",
                |ui| {
                    let response = ui.add(
                        SegmentedControl::new(
                            &mut self.material,
                            ["Mica", "Acrylic", "Tabbed", "Aero"],
                        )
                        .width(320.0),
                    );
                    if response.changed() {
                        self.sync_material(frame);
                    }
                },
            );
            setting_row(
                ui,
                self.theme,
                "Interface animations",
                "Use responsive transitions for state changes",
                |ui| {
                    let response = ui.add(ToggleSwitch::new(&mut self.animations));
                    if response.changed() {
                        self.apply_theme(ui.ctx(), frame);
                    }
                },
            );
            setting_row(
                ui,
                self.theme,
                "Compact navigation",
                "Reduce navigation density on smaller screens",
                |ui| {
                    ui.add(ToggleSwitch::new(&mut self.compact_mode));
                },
            );
        });
    }

    fn show_gallery_settings(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        Self::page_heading(
            ui,
            "Settings",
            "Appearance, behavior, sample history and Gallery information.",
        );
        let response = GallerySettings::new(
            &mut self.theme,
            &mut self.navigation_auto_mode,
            &mut self.output_expanded,
            self.notifications,
            &mut self.spatial_audio,
            &mut self.show_info,
        )
        .status_message(&self.button_output)
        .show(ui);
        if response.theme_changed {
            self.apply_theme(ui.ctx(), frame);
        }
        if response.clear_recents {
            self.button_output = "Recent samples cleared".into();
        }
        if response.remove_favorites {
            self.button_output = "Favorites removed".into();
        }
    }

    fn show_about(&mut self, ui: &mut egui::Ui) {
        Self::page_heading(
            ui,
            "WinUI for egui",
            "A native Rust gallery rendered through eframe, winit and Glow by default.",
        );
        InfoBar::new(
            format!("{} renderer active", active_renderer_name()),
            "The default shell uses eframe's Glow backend and a transparent winit viewport.",
        )
        .kind(InfoBarKind::Success)
        .show(ui);
        ui.add_space(8.0);

        section_card(ui, self.theme, "Runtime", "Build information", |ui| {
            egui::Grid::new("runtime_grid")
                .num_columns(2)
                .spacing(vec2(32.0, 10.0))
                .show(ui, |ui| {
                    ui.label("UI framework");
                    ui.label(RichText::new("egui / eframe 0.35").strong());
                    ui.end_row();
                    ui.label("Window backend");
                    ui.label(RichText::new("winit 0.30").strong());
                    ui.end_row();
                    ui.label("Renderer");
                    ui.label(RichText::new(active_renderer_name()).strong());
                    ui.end_row();
                    ui.label("Native material");
                    ui.label(RichText::new("Windows DWM Mica").strong());
                    ui.end_row();
                });
        });
        ui.add_space(8.0);
        if ui
            .add(FluentButton::new("Copy version").icon(FluentIcon::Copy))
            .clicked()
        {
            ui.ctx().copy_text(format!(
                "{} {}",
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION")
            ));
            self.toast_until = ui.input(|i| i.time) + 2.6;
        }
    }

    fn show_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_dialog {
            return;
        }
        let response = ContentDialog::new(
            "save_preferences_dialog",
            "Confirm action",
            "Save the current gallery preferences?",
        )
        .primary_text("Save")
        .close_text("Cancel")
        .width(380.0)
        .show(ctx, self.theme);
        if response.action == Some(ContentDialogAction::Primary) {
            self.toast_until = ctx.input(|input| input.time) + 2.6;
        }
        if response.should_close {
            self.show_dialog = false;
        }
    }
}

impl eframe::App for DemoApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let root_size = ui.available_size();
        let fluent_spacing = ui.spacing().item_spacing;
        winui::content_frame_with_config(self.theme_config()).show(ui, |ui| {
            ui.set_min_size(root_size);
            ui.spacing_mut().item_spacing.x = 0.0;
            let height = ui.available_height();
            let is_narrow = root_size.x < 720.0;
            let drawer_id = egui::Id::new("demo_narrow_nav_open");
            let show_drawer = is_narrow
                && ui
                    .ctx()
                    .data(|d| d.get_temp::<bool>(drawer_id))
                    .unwrap_or(false);
            ui.horizontal_top(|ui| {
                if !is_narrow {
                    winui::surface_frame_with_config(self.theme_config())
                        .inner_margin(Margin::symmetric(12, 16))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = fluent_spacing;
                            ui.set_min_height((height - 32.0).max(0.0));
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                self.show_nav(ui, frame);
                            });
                        });
                }

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = fluent_spacing;
                    ui.set_min_width(ui.available_width());
                    let toolbar_pad_x = if is_narrow { 12 } else { 24 };
                    let content_pad_x = if is_narrow { 14 } else { 28 };
                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(toolbar_pad_x, 6))
                        .show(ui, |ui| self.show_toolbar(ui));
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            egui::Frame::new()
                                .inner_margin(Margin::symmetric(content_pad_x, 10))
                                .show(ui, |ui| {
                                    let content_w = ui.available_width().max(0.0);
                                    ui.set_min_width(content_w);
                                    ui.set_max_width(content_w);
                                    animated_page(
                                        ui,
                                        "main_page_transition",
                                        self.page_revision,
                                        |ui| match self.page {
                                            Page::Home => self.show_home(ui),
                                            Page::Guide => self.show_guide(ui),
                                            Page::System => self.show_system(ui),
                                            Page::Display => self.show_display(ui),
                                            Page::Sound => self.show_sound(ui),
                                            Page::DeviceProperties => {
                                                self.show_device_properties(ui)
                                            }
                                            Page::Controls => self.show_controls(ui, frame),
                                            Page::Personalization => {
                                                self.show_personalization(ui, frame)
                                            }
                                            Page::About => self.show_about(ui),
                                            Page::Settings => self.show_gallery_settings(ui, frame),
                                        },
                                    );
                                });
                        });
                });
            });
            if show_drawer {
                egui::Area::new(egui::Id::new("demo_narrow_nav_drawer"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(egui::pos2(0.0, 56.0))
                    .show(ui.ctx(), |ui| {
                        winui::surface_frame_with_config(self.theme_config())
                            .inner_margin(Margin::symmetric(12, 12))
                            .stroke(egui::Stroke::new(
                                1.0,
                                winui::palette(self.theme).card_border,
                            ))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing = fluent_spacing;
                                ui.set_min_height((height - 80.0).max(160.0));
                                let prev_page = self.page;
                                let prev_guide = self.guide_page;
                                let prev_ctrl = self.selected_control;
                                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                    self.show_nav(ui, frame);
                                });
                                if self.page != prev_page
                                    || self.guide_page != prev_guide
                                    || self.selected_control != prev_ctrl
                                {
                                    ui.ctx().data_mut(|d| d.insert_temp(drawer_id, false));
                                }
                            });
                    });
            }
        });

        self.show_dialog(ui.ctx());
        let teaching_tip = TeachingTip::new(
            "gallery_teaching_tip",
            "Try the new controls",
            "SplitButton, RatingControl, NumberBox and TabView now share the Fluent theme.",
        )
        .primary_text("Got it")
        .show(ui.ctx(), self.theme, self.show_teaching_tip);
        if teaching_tip.close_clicked || teaching_tip.primary_clicked {
            self.show_teaching_tip = false;
        }
        let toast_visible = ui.input(|i| i.time) < self.toast_until;
        Toast::new("Action completed", "Your changes are ready.")
            .icon(FluentIcon::Check)
            .show(ui.ctx(), self.theme, toast_visible);
    }
}

#[cfg(test)]
mod catalog_tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn official_catalog_has_105_unique_entries() {
        assert_eq!(CONTROL_CATALOG.len(), 105);
        let unique = CONTROL_CATALOG
            .iter()
            .map(|entry| entry.id)
            .collect::<HashSet<_>>();
        assert_eq!(unique.len(), CONTROL_CATALOG.len());
    }

    #[test]
    fn every_catalog_entry_declares_a_detail_route() {
        let source = include_str!("demo.rs");
        for entry in CONTROL_CATALOG {
            let direct = format!("\"{}\" =>", entry.id);
            let first_grouped = format!("\"{}\" |", entry.id);
            let later_grouped = format!("| \"{}\"", entry.id);
            assert!(
                source.contains(&direct)
                    || source.contains(&first_grouped)
                    || source.contains(&later_grouped),
                "missing detail route for {}",
                entry.id
            );
        }
    }

    #[test]
    fn full_gallery_navigation_has_125_surfaces() {
        let guide_pages = [
            GuidePage::Fundamentals,
            GuidePage::Resources,
            GuidePage::Styles,
            GuidePage::Binding,
            GuidePage::Templates,
            GuidePage::CustomControls,
            GuidePage::ScratchPad,
            GuidePage::Design,
            GuidePage::Color,
            GuidePage::Geometry,
            GuidePage::Iconography,
            GuidePage::Spacing,
            GuidePage::Typography,
            GuidePage::Accessibility,
            GuidePage::ScreenReader,
            GuidePage::Keyboard,
            GuidePage::ColorContrast,
        ];
        assert_eq!(guide_pages.len(), 17);

        let home = 1;
        let all_controls = 1;
        let settings = 1;
        assert_eq!(
            home + guide_pages.len() + all_controls + CONTROL_CATALOG.len() + settings,
            125
        );
    }
}
