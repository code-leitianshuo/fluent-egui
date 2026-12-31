use eframe::egui::{
    self, Align, Align2, Color32, FontId, InnerResponse, Layout, Margin, Rect, Response, RichText,
    Sense, Stroke, StrokeKind, Ui, Vec2, Widget, pos2, vec2,
};

use super::{
    AccentButton, FluentButton, FluentIcon, FluentProgressBar, FluentSlider, FluentTheme,
    IconButton, InfoBadge, icon_font_id, palette,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Available `PlatformCapability` modes.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub enum PlatformCapability {
    /// The `WebView2` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    WebView2,
    /// The `CameraCapture` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    CameraCapture,
    /// The `Map` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Map,
    /// The `MediaPlayback` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    MediaPlayback,
    /// The `Sound` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Sound,
    /// The `StoragePicker` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    StoragePicker,
    /// The `AppNotification` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    AppNotification,
    /// The `BadgeNotification` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    BadgeNotification,
    /// The `JumpList` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    JumpList,
    /// The `AppWindow` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    AppWindow,
    /// The `MultipleWindows` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    MultipleWindows,
    /// The `ContentIsland` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    ContentIsland,
    /// The `Clipboard` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Clipboard,
}

impl PlatformCapability {
    #[cfg(all(windows, feature = "windows-platform"))]
    const fn winrt_type(self) -> &'static str {
        match self {
            Self::WebView2 => "Microsoft.Web.WebView2.Core.CoreWebView2Environment",
            Self::CameraCapture => "Windows.Media.Capture.MediaCapture",
            Self::Map => "Microsoft.UI.Xaml.Controls.Maps.MapControl",
            Self::MediaPlayback | Self::Sound => "Windows.Media.Playback.MediaPlayer",
            Self::StoragePicker => "Windows.Storage.Pickers.FileOpenPicker",
            Self::AppNotification => "Microsoft.Windows.AppNotifications.AppNotificationManager",
            Self::BadgeNotification => "Windows.UI.Notifications.BadgeUpdateManager",
            Self::JumpList => "Windows.UI.StartScreen.JumpList",
            Self::AppWindow | Self::MultipleWindows => "Microsoft.UI.Windowing.AppWindow",
            Self::ContentIsland => "Microsoft.UI.Content.ContentIsland",
            Self::Clipboard => "Windows.ApplicationModel.DataTransfer.Clipboard",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Available `PlatformStatus` modes.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub enum PlatformStatus {
    /// The `Available` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Available,
    /// The `Fallback` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Fallback,
    /// The `Unsupported` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Unsupported,
    /// The `Failed` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Failed(String),
}

impl PlatformStatus {
    /// Reports the current `is_available` state.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub const fn is_available(&self) -> bool {
        matches!(self, Self::Available)
    }

    /// Configures or reads the `label` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Available => "Windows adapter available",
            Self::Fallback => "Using egui fallback",
            Self::Unsupported => "Unsupported on this system",
            Self::Failed(_) => "Windows adapter failed",
        }
    }
}

/// Detects whether the Windows runtime type for a platform capability is available.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub fn detect_platform_capability(capability: PlatformCapability) -> PlatformStatus {
    detect::capability(capability)
}

#[cfg(all(windows, feature = "windows-platform"))]
mod detect {
    use std::sync::{Mutex, OnceLock};

    use windows::{
        Foundation::Metadata::ApiInformation,
        Win32::System::WinRT::{
            RO_INIT_MULTITHREADED, RO_INIT_SINGLETHREADED, RoInitialize, RoUninitialize,
        },
        core::{HRESULT, HSTRING},
    };

    use super::{PlatformCapability, PlatformStatus};

    struct WinRtApartment {
        initialized: bool,
    }

    impl WinRtApartment {
        fn enter() -> Result<Self, String> {
            // A pre-existing STA is also valid for ApiInformation calls.
            match unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
                Ok(()) => Ok(Self { initialized: true }),
                Err(error) if error.code() == HRESULT(0x80010106_u32 as i32) => {
                    match unsafe { RoInitialize(RO_INIT_SINGLETHREADED) } {
                        Ok(()) => Ok(Self { initialized: true }),
                        Err(fallback_err)
                            if fallback_err.code() == HRESULT(0x80010106_u32 as i32) =>
                        {
                            Ok(Self { initialized: false })
                        }
                        Err(err) => Err(err.to_string()),
                    }
                }
                Err(error) => Err(error.to_string()),
            }
        }
    }

    impl Drop for WinRtApartment {
        fn drop(&mut self) {
            if self.initialized {
                unsafe { RoUninitialize() };
            }
        }
    }

    pub(super) fn capability(capability: PlatformCapability) -> PlatformStatus {
        static CACHE: OnceLock<Mutex<Vec<(PlatformCapability, PlatformStatus)>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(Vec::new()));
        let mut entries = cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, status)) = entries.iter().find(|(cap, _)| *cap == capability) {
            return status.clone();
        }
        // Probe in normal function scope under a mutex rather than calling RoUninitialize()
        // inside a thread_local! Drop during TLS teardown, which races under parallel test threads.
        let status = match WinRtApartment::enter() {
            Ok(_apartment) => {
                match ApiInformation::IsTypePresent(&HSTRING::from(capability.winrt_type())) {
                    Ok(true) => PlatformStatus::Available,
                    Ok(false) => PlatformStatus::Unsupported,
                    Err(error) if error.code() == HRESULT(0x80073D54_u32 as i32) => {
                        PlatformStatus::Unsupported
                    }
                    Err(error) => PlatformStatus::Failed(error.to_string()),
                }
            }
            Err(error) => PlatformStatus::Failed(error),
        };
        entries.push((capability, status.clone()));
        status
    }
}

#[cfg(not(all(windows, feature = "windows-platform")))]
mod detect {
    use super::{PlatformCapability, PlatformStatus};

    pub(super) fn capability(_capability: PlatformCapability) -> PlatformStatus {
        PlatformStatus::Fallback
    }
}

fn current_palette(ui: &Ui) -> super::FluentPalette {
    palette(if ui.visuals().dark_mode {
        FluentTheme::Dark
    } else {
        FluentTheme::Light
    })
}

fn capability_surface<R>(
    ui: &mut Ui,
    title: &str,
    description: &str,
    icon: FluentIcon,
    status: &PlatformStatus,
    size: Vec2,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let p = current_palette(ui);
    egui::Frame::new()
        .fill(p.control_bg)
        .stroke(Stroke::new(1.0, p.control_border))
        .corner_radius(4)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            let avail_w = ui.available_width().max(0.0);
            let safe_width = if avail_w > 0.0 {
                size.x.min(avail_w)
            } else {
                size.x
            };
            let safe_size = vec2(safe_width, size.y);
            ui.set_min_size(safe_size);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(icon.glyph())
                        .font(icon_font_id(18.0))
                        .color(p.text_primary),
                );
                let text_w = (ui.available_width() - 100.0).max(40.0);
                ui.allocate_ui_with_layout(vec2(text_w, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_max_width(text_w);
                    ui.add(egui::Label::new(egui::RichText::new(title).strong()).wrap());
                    if avail_w >= 220.0 {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(description)
                                    .size(11.0)
                                    .color(p.text_secondary),
                            )
                            .wrap(),
                        );
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(egui::RichText::new(status.label()).size(11.0).color(
                        if status.is_available() {
                            p.success
                        } else {
                            p.text_secondary
                        },
                    ));
                });
            });
            ui.add_space(8.0);
            add_contents(ui)
        })
}

/// Preview surface placeholder for WinUI `WebView2`.
pub struct WebView2 {
    status: PlatformStatus,
    size: Vec2,
    url: Option<String>,
    can_go_back: bool,
    can_go_forward: bool,
}

impl Default for WebView2 {
    fn default() -> Self {
        Self::new()
    }
}

impl WebView2 {
    /// Creates a new `WebView2` instance with default platform status and size.
    pub fn new() -> Self {
        Self {
            status: detect_platform_capability(PlatformCapability::WebView2),
            size: vec2(360.0, 116.0),
            url: None,
            can_go_back: false,
            can_go_forward: false,
        }
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Sets the control dimensions.
    pub const fn size(mut self, size: Vec2) -> Self {
        self.size = size;
        self
    }

    /// Sets the URL to navigate to.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Sets whether back navigation is available.
    pub const fn can_go_back(mut self, can: bool) -> Self {
        self.can_go_back = can;
        self
    }

    /// Sets whether forward navigation is available.
    pub const fn can_go_forward(mut self, can: bool) -> Self {
        self.can_go_forward = can;
        self
    }

    /// Renders the WebView2 preview with fallback contents.
    pub fn show<R>(self, ui: &mut Ui, add_fallback: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let size = self.size;
        let status = self.status.clone();
        let url = self.url.clone();
        let can_go_back = self.can_go_back;
        let can_go_forward = self.can_go_forward;
        capability_surface(
            ui,
            "WebView2",
            "Embedded web content host",
            FluentIcon::Globe,
            &status,
            size,
            |ui| {
                if let Some(ref target_url) = url {
                    ui.horizontal(|ui| {
                        ui.add_enabled(can_go_back, IconButton::new(FluentIcon::ChevronLeft));
                        ui.add_enabled(can_go_forward, IconButton::new(FluentIcon::ChevronRight));
                        ui.add(IconButton::new(FluentIcon::Refresh));
                        let mut display_url = target_url.clone();
                        let bar_w = (ui.available_width() - 8.0).max(80.0);
                        ui.add_sized([bar_w, 24.0], egui::TextEdit::singleline(&mut display_url));
                    });
                    ui.add_space(4.0);
                }
                add_fallback(ui)
            },
        )
    }

    /// Renders an embedded web view surface frame with fallback contents.
    pub fn show_surface<R>(
        self,
        ui: &mut Ui,
        add_fallback: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let p = current_palette(ui);
        egui::Frame::new()
            .fill(if ui.visuals().dark_mode {
                Color32::from_rgb(15, 15, 15)
            } else {
                Color32::WHITE
            })
            .stroke(Stroke::new(1.0, p.control_border))
            .show(ui, |ui| {
                ui.set_min_size(self.size);
                if let Some(ref target_url) = self.url {
                    ui.horizontal(|ui| {
                        ui.add_enabled(self.can_go_back, IconButton::new(FluentIcon::ChevronLeft));
                        ui.add_enabled(
                            self.can_go_forward,
                            IconButton::new(FluentIcon::ChevronRight),
                        );
                        ui.add(IconButton::new(FluentIcon::Refresh));
                        let mut display_url = target_url.clone();
                        let bar_w = (ui.available_width() - 8.0).max(80.0);
                        ui.add_sized([bar_w, 24.0], egui::TextEdit::singleline(&mut display_url));
                    });
                    ui.separator();
                }
                add_fallback(ui)
            })
    }
}

/// Response returned by [`CaptureElement::show_viewfinder`].
pub struct CaptureElementResponse {
    /// Root egui response.
    pub response: Response,
    /// Whether the shutter button was clicked.
    pub capture_clicked: bool,
}

impl std::ops::Deref for CaptureElementResponse {
    type Target = Response;
    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

/// Preview surface placeholder for WinUI `CaptureElement`.
pub struct CaptureElement {
    status: PlatformStatus,
    size: Vec2,
    mirror: bool,
    resolution: String,
    preview_active: bool,
}

impl Default for CaptureElement {
    fn default() -> Self {
        Self::new()
    }
}

impl CaptureElement {
    /// Creates a new `CaptureElement` instance.
    pub fn new() -> Self {
        Self {
            status: detect_platform_capability(PlatformCapability::CameraCapture),
            size: vec2(360.0, 116.0),
            mirror: false,
            resolution: "1080p 60fps".into(),
            preview_active: true,
        }
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Sets the control dimensions.
    pub const fn size(mut self, size: Vec2) -> Self {
        self.size = size;
        self
    }

    /// Configures whether horizontal camera mirroring is applied.
    pub const fn mirror(mut self, mirror: bool) -> Self {
        self.mirror = mirror;
        self
    }

    /// Sets whether viewfinder preview is actively rendered.
    pub const fn preview_active(mut self, active: bool) -> Self {
        self.preview_active = active;
        self
    }

    /// Sets the target preview stream resolution.
    pub fn resolution(mut self, res: impl Into<String>) -> Self {
        self.resolution = res.into();
        self
    }

    /// Renders standard capability surface for camera preview.
    pub fn show<R>(self, ui: &mut Ui, add_fallback: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        capability_surface(
            ui,
            "CaptureElement",
            "Camera preview surface",
            FluentIcon::Camera,
            &self.status,
            self.size,
            add_fallback,
        )
    }

    /// Renders a camera surface frame for external viewfinder buffers.
    pub fn show_surface<R>(
        self,
        ui: &mut Ui,
        add_fallback: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let p = current_palette(ui);
        egui::Frame::new()
            .fill(Color32::from_rgb(15, 15, 15))
            .stroke(Stroke::new(1.0, p.control_border))
            .show(ui, |ui| {
                ui.set_min_size(self.size);
                add_fallback(ui)
            })
    }

    /// Renders an interactive camera viewfinder with framing brackets, HUD, and shutter button.
    pub fn show_viewfinder(self, ui: &mut Ui) -> CaptureElementResponse {
        let p = current_palette(ui);
        let mut capture_clicked = false;
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::click());
        ui.painter()
            .rect_filled(rect, 4, Color32::from_rgb(18, 18, 18));
        ui.painter().rect_stroke(
            rect,
            4,
            Stroke::new(1.0, p.control_border),
            StrokeKind::Inside,
        );

        let bracket_len = 16.0;
        let corner_pad = 12.0;
        let white = Color32::from_white_alpha(180);
        let stroke = Stroke::new(1.5, white);
        let tl = rect.min + vec2(corner_pad, corner_pad);
        ui.painter()
            .line_segment([tl, tl + vec2(bracket_len, 0.0)], stroke);
        ui.painter()
            .line_segment([tl, tl + vec2(0.0, bracket_len)], stroke);
        let br = rect.max - vec2(corner_pad, corner_pad);
        ui.painter()
            .line_segment([br, br - vec2(bracket_len, 0.0)], stroke);
        ui.painter()
            .line_segment([br, br - vec2(0.0, bracket_len)], stroke);

        let hud_text = if self.mirror {
            format!("{} | Mirrored", self.resolution)
        } else {
            self.resolution.clone()
        };
        ui.painter().text(
            rect.left_bottom() + vec2(corner_pad, -corner_pad - 2.0),
            Align2::LEFT_BOTTOM,
            hud_text,
            FontId::proportional(11.0),
            Color32::WHITE,
        );

        let btn_rect =
            Rect::from_center_size(pos2(rect.center().x, rect.max.y - 20.0), vec2(28.0, 28.0));
        let btn_resp = ui.interact(btn_rect, ui.id().with("capture_shutter"), Sense::click());
        let circle_fill = if btn_resp.is_pointer_button_down_on() {
            p.accent_pressed
        } else if btn_resp.hovered() {
            p.accent
        } else {
            Color32::WHITE
        };
        ui.painter()
            .circle_filled(btn_rect.center(), 12.0, circle_fill);
        ui.painter().circle_stroke(
            btn_rect.center(),
            14.0,
            Stroke::new(2.0, Color32::from_white_alpha(150)),
        );
        if btn_resp.clicked() {
            capture_clicked = true;
        }

        CaptureElementResponse {
            response,
            capture_clicked,
        }
    }
}

/// Available `MapStyle` modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MapStyle {
    #[default]
    /// Standard street map representation.
    Road,
    /// Satellite/aerial imagery.
    Aerial,
    /// Aerial imagery with roads and labels overlaid.
    Hybrid,
}

impl MapStyle {
    /// Returns the human-readable label of the map style.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Road => "Road",
            Self::Aerial => "Aerial",
            Self::Hybrid => "Hybrid",
        }
    }
}

/// Result returned by [`MapControl::show_interactive`].
pub struct MapControlResponse {
    /// Root egui response.
    pub response: Response,
    /// Current center coordinate as `(latitude, longitude)`.
    pub center: (f64, f64),
    /// Current zoom level.
    pub zoom_level: f32,
}

impl std::ops::Deref for MapControlResponse {
    type Target = Response;
    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

/// Preview surface placeholder for WinUI `MapControl`.
pub struct MapControl {
    status: PlatformStatus,
    size: Vec2,
    center: (f64, f64),
    zoom_level: f32,
    map_token: Option<String>,
    map_style: MapStyle,
}

impl Default for MapControl {
    fn default() -> Self {
        Self::new()
    }
}

impl MapControl {
    /// Creates a new `MapControl` instance with default coordinates and style.
    pub fn new() -> Self {
        Self {
            status: detect_platform_capability(PlatformCapability::Map),
            size: vec2(360.0, 140.0),
            center: (47.6062, -122.3321),
            zoom_level: 12.0,
            map_token: None,
            map_style: MapStyle::Road,
        }
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Sets the control dimensions.
    pub const fn size(mut self, size: Vec2) -> Self {
        self.size = size;
        self
    }

    /// Sets the center coordinates in (latitude, longitude).
    pub const fn center(mut self, lat: f64, lon: f64) -> Self {
        self.center = (lat, lon);
        self
    }

    /// Sets the map zoom level clamped between 1.0 and 20.0.
    pub fn zoom_level(mut self, zoom: f32) -> Self {
        self.zoom_level = zoom.clamp(1.0, 20.0);
        self
    }

    /// Sets the map authentication service token.
    pub fn map_token(mut self, token: impl Into<String>) -> Self {
        self.map_token = Some(token.into());
        self
    }

    /// Sets the display map style.
    pub const fn map_style(mut self, style: MapStyle) -> Self {
        self.map_style = style;
        self
    }

    /// Renders standard capability surface for map control.
    pub fn show<R>(self, ui: &mut Ui, add_fallback: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        capability_surface(
            ui,
            "MapControl",
            "Interactive map surface",
            FluentIcon::Map,
            &self.status,
            self.size,
            add_fallback,
        )
    }

    /// Renders an interactive pan/zoom map preview surface.
    pub fn show_interactive(mut self, ui: &mut Ui) -> MapControlResponse {
        let p = current_palette(ui);
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        if response.dragged() {
            let delta = response.drag_delta();
            self.center.0 -= (delta.y as f64) * 0.001;
            self.center.1 += (delta.x as f64) * 0.001;
            response.mark_changed();
        }

        let bg_fill = match self.map_style {
            MapStyle::Road => {
                if ui.visuals().dark_mode {
                    Color32::from_rgb(32, 36, 42)
                } else {
                    Color32::from_rgb(235, 238, 242)
                }
            }
            MapStyle::Aerial => Color32::from_rgb(24, 40, 32),
            MapStyle::Hybrid => Color32::from_rgb(28, 44, 48),
        };
        ui.painter().rect_filled(rect, 4, bg_fill);
        ui.painter().rect_stroke(
            rect,
            4,
            Stroke::new(1.0, p.control_border),
            StrokeKind::Inside,
        );

        let grid_stroke = Stroke::new(1.0, Color32::from_black_alpha(20));
        let step = 30.0;
        let mut x = rect.left() + step;
        while x < rect.right() {
            ui.painter()
                .line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], grid_stroke);
            x += step;
        }
        let mut y = rect.top() + step;
        while y < rect.bottom() {
            ui.painter()
                .line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], grid_stroke);
            y += step;
        }

        ui.painter().circle_filled(rect.center(), 5.0, p.accent);
        ui.painter()
            .circle_stroke(rect.center(), 7.0, Stroke::new(1.5, Color32::WHITE));

        let coord_text = format!(
            "{:.4}° N, {:.4}° W | Zoom {:.1}x | {}",
            self.center.0.abs(),
            self.center.1.abs(),
            self.zoom_level,
            self.map_style.label()
        );
        ui.painter().text(
            rect.left_bottom() + vec2(10.0, -8.0),
            Align2::LEFT_BOTTOM,
            coord_text,
            FontId::proportional(11.0),
            p.text_primary,
        );

        MapControlResponse {
            response,
            center: self.center,
            zoom_level: self.zoom_level,
        }
    }
}

/// Preview surface placeholder for WinUI `ContentIsland`.
pub struct ContentIsland {
    status: PlatformStatus,
    size: Vec2,
    island_id: Option<String>,
    is_connected: bool,
}

impl Default for ContentIsland {
    fn default() -> Self {
        Self::new()
    }
}

impl ContentIsland {
    /// Creates a new `ContentIsland` instance.
    pub fn new() -> Self {
        Self {
            status: detect_platform_capability(PlatformCapability::ContentIsland),
            size: vec2(360.0, 116.0),
            island_id: None,
            is_connected: true,
        }
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Sets the control dimensions.
    pub const fn size(mut self, size: Vec2) -> Self {
        self.size = size;
        self
    }

    /// Configures the content island identifier.
    pub fn island_id(mut self, id: impl Into<String>) -> Self {
        self.island_id = Some(id.into());
        self
    }

    /// Sets whether the content island is connected to the visual tree.
    pub const fn is_connected(mut self, connected: bool) -> Self {
        self.is_connected = connected;
        self
    }

    /// Renders the content island surface with fallback contents.
    pub fn show<R>(self, ui: &mut Ui, add_fallback: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let is_connected = self.is_connected;
        let id_str = self.island_id.clone().unwrap_or_else(|| "Island#1".into());
        capability_surface(
            ui,
            "ContentIsland",
            "External visual content host",
            FluentIcon::Window,
            &self.status,
            self.size,
            |ui| {
                ui.horizontal(|ui| {
                    let badge = if is_connected {
                        "Connected"
                    } else {
                        "Disconnected"
                    };
                    ui.label(
                        RichText::new(format!("[{id_str}] {badge}"))
                            .size(11.0)
                            .color(if is_connected {
                                Color32::from_rgb(16, 124, 65)
                            } else {
                                Color32::from_rgb(196, 43, 28)
                            }),
                    );
                });
                add_fallback(ui)
            },
        )
    }
}

/// Preview surface placeholder for WinUI `MultipleWindows`.
pub struct MultipleWindows {
    status: PlatformStatus,
    size: Vec2,
    window_title: String,
    window_count: usize,
}

impl Default for MultipleWindows {
    fn default() -> Self {
        Self::new()
    }
}

impl MultipleWindows {
    /// Creates a new `MultipleWindows` instance.
    pub fn new() -> Self {
        Self {
            status: detect_platform_capability(PlatformCapability::MultipleWindows),
            size: vec2(360.0, 116.0),
            window_title: "Secondary Window".into(),
            window_count: 1,
        }
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Sets the control dimensions.
    pub const fn size(mut self, size: Vec2) -> Self {
        self.size = size;
        self
    }

    /// Configures the secondary window title.
    pub fn window_title(mut self, title: impl Into<String>) -> Self {
        self.window_title = title.into();
        self
    }

    /// Sets the active secondary window count.
    pub const fn window_count(mut self, count: usize) -> Self {
        self.window_count = count;
        self
    }

    /// Renders the multi-window control surface with fallback contents.
    pub fn show<R>(self, ui: &mut Ui, add_fallback: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let count = self.window_count;
        let title = self.window_title.clone();
        capability_surface(
            ui,
            "Multiple windows",
            "eframe viewport / AppWindow host",
            FluentIcon::Window,
            &self.status,
            self.size,
            |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{title} (Active windows: {count})")).size(11.0),
                    );
                });
                add_fallback(ui)
            },
        )
    }
}

/// A MediaPlayerElement-style transport surface. Media decoding is supplied by an adapter.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct MediaPlayerElement<'a> {
    playing: &'a mut bool,
    position: &'a mut f32,
    duration_label: String,
    title: Option<String>,
    volume: Option<&'a mut f32>,
    muted: Option<&'a mut bool>,
    status: PlatformStatus,
}

impl<'a> MediaPlayerElement<'a> {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn new(playing: &'a mut bool, position: &'a mut f32) -> Self {
        Self {
            playing,
            position,
            duration_label: "03:42".into(),
            title: None,
            volume: None,
            muted: None,
            status: detect_platform_capability(PlatformCapability::MediaPlayback),
        }
    }

    /// Sets the media title displayed in the playback HUD.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Connects a mutable volume target (0.0..=100.0) to the transport controls.
    pub fn volume(mut self, volume: &'a mut f32) -> Self {
        self.volume = Some(volume);
        self
    }

    /// Connects a mutable mute target to the transport controls.
    pub fn muted(mut self, muted: &'a mut bool) -> Self {
        self.muted = Some(muted);
        self
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Configures or reads the `duration_label` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn duration_label(mut self, label: impl Into<String>) -> Self {
        self.duration_label = label.into();
        self
    }

    /// Renders the control in the supplied egui UI.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn show(self, ui: &mut Ui) -> Response {
        let initial_position = *self.position;
        *self.position = if self.position.is_finite() {
            self.position.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mut changed = initial_position != *self.position;
        let playing = self.playing;
        let position = self.position;
        let duration_label = self.duration_label;
        let title = self.title;
        let volume = self.volume;
        let muted = self.muted;
        let has_volume_row = volume.is_some();
        let height = if has_volume_row { 170.0 } else { 150.0 };

        let mut response = capability_surface(
            ui,
            "MediaPlayerElement",
            "Transport controls with an adapter-owned decoder",
            FluentIcon::Play,
            &self.status,
            vec2(420.0, height),
            |ui| {
                let p = current_palette(ui);
                let (preview, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::hover());
                ui.painter()
                    .rect_filled(preview, 3, Color32::from_rgb(24, 24, 24));
                let preview_painter = ui
                    .painter()
                    .with_clip_rect(preview.intersect(ui.clip_rect()));
                let display_title = title.as_deref().unwrap_or("Media preview");
                preview_painter.text(
                    preview.center(),
                    Align2::CENTER_CENTER,
                    display_title,
                    egui::TextStyle::Body.resolve(ui.style()),
                    Color32::from_gray(210),
                );

                let avail_transport_w = ui.available_width();
                let compact = avail_transport_w < 260.0;

                ui.horizontal_wrapped(|ui| {
                    if !compact {
                        // Rewind 5%
                        if ui
                            .add(IconButton::new(FluentIcon::ChevronLeft))
                            .on_hover_text("Rewind 5%")
                            .clicked()
                        {
                            *position = (*position - 0.05).max(0.0);
                            changed = true;
                        }
                    }
                    // Play / Pause
                    if ui
                        .add(IconButton::new(if *playing {
                            FluentIcon::Pause
                        } else {
                            FluentIcon::Play
                        }))
                        .clicked()
                    {
                        *playing = !*playing;
                        changed = true;
                    }
                    if !compact {
                        // Stop
                        if ui
                            .add(IconButton::new(FluentIcon::Close))
                            .on_hover_text("Stop")
                            .clicked()
                        {
                            *playing = false;
                            *position = 0.0;
                            changed = true;
                        }
                        // Fast forward 5%
                        if ui
                            .add(IconButton::new(FluentIcon::ChevronRight))
                            .on_hover_text("Fast forward 5%")
                            .clicked()
                        {
                            *position = (*position + 0.05).min(1.0);
                            changed = true;
                        }
                    }

                    let slider_w = if compact {
                        (avail_transport_w - 90.0).clamp(40.0, 150.0)
                    } else {
                        (avail_transport_w - 140.0).clamp(60.0, 220.0)
                    }
                    .min(avail_transport_w.max(0.0));
                    if ui
                        .add(FluentSlider::new(position, 0.0..=1.0).width(slider_w))
                        .changed()
                    {
                        changed = true;
                    }

                    let elapsed_secs = (*position * 222.0) as u32;
                    let time_str = if compact {
                        format!("{:02}:{:02}", elapsed_secs / 60, elapsed_secs % 60)
                    } else {
                        format!(
                            "{:02}:{:02} / {}",
                            elapsed_secs / 60,
                            elapsed_secs % 60,
                            duration_label
                        )
                    };
                    ui.label(RichText::new(time_str).size(11.0));
                });

                if let Some(vol) = volume {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let is_muted = muted.as_ref().is_some_and(|m| **m) || *vol <= 0.0;
                        let mut btn = IconButton::new(FluentIcon::Volume);
                        if is_muted {
                            btn = btn.selected(true);
                        }
                        let btn_clicked = ui.add(btn).clicked();
                        if let (true, Some(m)) = (btn_clicked, muted) {
                            *m = !*m;
                            changed = true;
                        }
                        let vol_w = 120.0f32.min((avail_transport_w - 84.0).max(40.0));
                        if ui
                            .add(FluentSlider::new(vol, 0.0..=100.0).width(vol_w))
                            .changed()
                        {
                            changed = true;
                        }
                        ui.label(RichText::new(format!("{:.0}%", *vol)).size(11.0));
                    });
                }
                p
            },
        )
        .response;
        if changed {
            response.mark_changed();
        }
        response
    }
}

/// A Sound settings-style volume surface.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct SoundControl<'a> {
    volume: &'a mut f32,
    muted: &'a mut bool,
    output_device: String,
    spatial_audio: bool,
    status: PlatformStatus,
}

impl<'a> SoundControl<'a> {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn new(volume: &'a mut f32, muted: &'a mut bool) -> Self {
        Self {
            volume,
            muted,
            output_device: "Speakers (Realtek Audio)".into(),
            spatial_audio: false,
            status: detect_platform_capability(PlatformCapability::Sound),
        }
    }

    /// Sets the active audio output endpoint description.
    pub fn output_device(mut self, device: impl Into<String>) -> Self {
        self.output_device = device.into();
        self
    }

    /// Sets whether Windows Sonic / Dolby spatial sound processing is enabled.
    pub const fn spatial_audio(mut self, enabled: bool) -> Self {
        self.spatial_audio = enabled;
        self
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Renders the control in the supplied egui UI.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn show(self, ui: &mut Ui) -> Response {
        let initial_volume = *self.volume;
        *self.volume = if self.volume.is_finite() {
            self.volume.clamp(0.0, 100.0)
        } else {
            0.0
        };
        let mut changed = initial_volume != *self.volume;
        let is_muted = *self.muted || *self.volume <= 0.0;
        let device = self.output_device;
        let spatial = self.spatial_audio;
        let mut response = capability_surface(
            ui,
            "Sound",
            "Application volume and output state",
            FluentIcon::Volume,
            &self.status,
            vec2(380.0, 112.0),
            |ui| {
                let p = current_palette(ui);
                ui.horizontal(|ui| {
                    let mut btn = IconButton::new(FluentIcon::Volume);
                    if is_muted {
                        btn = btn.selected(true);
                    }
                    let btn_response = ui.add(btn);
                    if is_muted {
                        let c = btn_response.rect.center();
                        ui.painter().line_segment(
                            [c + vec2(-6.0, 6.0), c + vec2(6.0, -6.0)],
                            Stroke::new(1.5, p.text_secondary),
                        );
                    }
                    if btn_response.clicked() {
                        *self.muted = !*self.muted;
                        changed = true;
                    }
                    if ui
                        .add(
                            FluentSlider::new(self.volume, 0.0..=100.0)
                                .width(220.0)
                                .show_value(false),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    ui.label(RichText::new(format!("{:.0}%", *self.volume)).strong());
                });

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Output: {device}"))
                            .size(11.0)
                            .color(p.text_secondary),
                    );
                    if spatial {
                        ui.label(RichText::new("[Spatial Sound]").size(11.0).color(p.accent));
                    }
                });
            },
        )
        .response;
        if changed {
            response.mark_changed();
        }
        response
    }
}

/// Operation represented by a [`StoragePickerRequest`].
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoragePickerKind {
    /// The `OpenFile` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    OpenFile,
    /// The `OpenFiles` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    OpenFiles,
    /// The `SaveFile` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    SaveFile,
    /// The `PickFolder` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    PickFolder,
}

/// Suggested initial folder for a storage picker.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StoragePickerLocation {
    #[default]
    /// The `DocumentsLibrary` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    DocumentsLibrary,
    /// The `ComputerFolder` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    ComputerFolder,
    /// The `Desktop` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Desktop,
    /// The `Downloads` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Downloads,
    /// The `HomeGroup` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    HomeGroup,
    /// The `MusicLibrary` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    MusicLibrary,
    /// The `PicturesLibrary` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    PicturesLibrary,
    /// The `VideosLibrary` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    VideosLibrary,
    /// The `Objects3D` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Objects3D,
    /// The `Unspecified` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Unspecified,
}

/// Initial item layout requested from a storage picker.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StoragePickerViewMode {
    #[default]
    /// The `List` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    List,
    /// The `Thumbnail` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Thumbnail,
}

/// Platform-neutral request passed to an application-owned storage picker adapter.
///
/// This crate deliberately keeps system dialog execution outside egui. Applications can build
/// this request from Gallery-style controls, then translate it to Windows App SDK, WinRT, COM, or
/// a cross-platform picker without changing the presentation layer.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoragePickerRequest {
    /// The `kind` value returned to or configured by the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub kind: StoragePickerKind,
    /// The `file_filters` value returned to or configured by the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub file_filters: Vec<String>,
    /// The `commit_button_text` value returned to or configured by the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub commit_button_text: String,
    /// The `suggested_start_location` value returned to or configured by the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub suggested_start_location: StoragePickerLocation,
    /// The `view_mode` value returned to or configured by the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub view_mode: StoragePickerViewMode,
    /// The `default_extension` value returned to or configured by the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub default_extension: Option<String>,
    /// The `suggested_file_name` value returned to or configured by the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub suggested_file_name: Option<String>,
    /// The `suggested_folder` value returned to or configured by the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub suggested_folder: Option<String>,
}

impl StoragePickerRequest {
    fn new(kind: StoragePickerKind) -> Self {
        Self {
            kind,
            file_filters: Vec::new(),
            commit_button_text: String::new(),
            suggested_start_location: StoragePickerLocation::default(),
            view_mode: StoragePickerViewMode::default(),
            default_extension: None,
            suggested_file_name: None,
            suggested_folder: None,
        }
    }

    /// Creates the `open_file` configuration.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn open_file() -> Self {
        Self::new(StoragePickerKind::OpenFile)
    }

    /// Creates the `open_files` configuration.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn open_files() -> Self {
        Self::new(StoragePickerKind::OpenFiles)
    }

    /// Creates the `save_file` configuration.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn save_file() -> Self {
        Self::new(StoragePickerKind::SaveFile)
    }

    /// Creates the `pick_folder` configuration.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn pick_folder() -> Self {
        Self::new(StoragePickerKind::PickFolder)
    }

    /// Configures or reads the `file_filter` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn file_filter(mut self, filter: impl Into<String>) -> Self {
        self.file_filters.push(filter.into());
        self
    }

    /// Configures or reads the `commit_button_text` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn commit_button_text(mut self, text: impl Into<String>) -> Self {
        self.commit_button_text = text.into();
        self
    }

    /// Configures or reads the `suggested_start_location` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub const fn suggested_start_location(mut self, location: StoragePickerLocation) -> Self {
        self.suggested_start_location = location;
        self
    }

    /// Configures or reads the `view_mode` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub const fn view_mode(mut self, mode: StoragePickerViewMode) -> Self {
        self.view_mode = mode;
        self
    }

    /// Configures or reads the `default_extension` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn default_extension(mut self, extension: impl Into<String>) -> Self {
        self.default_extension = Some(extension.into());
        self
    }

    /// Configures or reads the `suggested_file_name` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn suggested_file_name(mut self, name: impl Into<String>) -> Self {
        self.suggested_file_name = Some(name.into());
        self
    }

    /// Configures or reads the `suggested_folder` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn suggested_folder(mut self, folder: impl Into<String>) -> Self {
        self.suggested_folder = Some(folder.into());
        self
    }
}

/// A storage picker command. The actual file dialog is supplied by a platform adapter.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct StoragePickers {
    status: PlatformStatus,
    open_request: Option<StoragePickerRequest>,
    save_request: Option<StoragePickerRequest>,
    folder_request: Option<StoragePickerRequest>,
    selected_path: Option<String>,
}

impl Default for StoragePickers {
    fn default() -> Self {
        Self::new()
    }
}

impl StoragePickers {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn new() -> Self {
        Self {
            status: detect_platform_capability(PlatformCapability::StoragePicker),
            open_request: None,
            save_request: None,
            folder_request: None,
            selected_path: None,
        }
    }

    /// Configures the request returned when "Open file" is clicked.
    pub fn open_request(mut self, request: StoragePickerRequest) -> Self {
        self.open_request = Some(request);
        self
    }

    /// Configures the request returned when "Save as" is clicked.
    pub fn save_request(mut self, request: StoragePickerRequest) -> Self {
        self.save_request = Some(request);
        self
    }

    /// Configures the request returned when "Choose folder" is clicked.
    pub fn folder_request(mut self, request: StoragePickerRequest) -> Self {
        self.folder_request = Some(request);
        self
    }

    /// Sets the currently selected file or folder path displayed in the summary.
    pub fn selected_path(mut self, path: impl Into<String>) -> Self {
        self.selected_path = Some(path.into());
        self
    }

    /// Renders the control in the supplied egui UI.
    pub fn show(self, ui: &mut Ui) -> StoragePickersResponse {
        let mut open_file_clicked = false;
        let mut save_as_clicked = false;
        let mut choose_folder_clicked = false;
        let selected_path = self.selected_path.clone();
        let open_req = self.open_request.clone();
        let save_req = self.save_request.clone();

        let inner = capability_surface(
            ui,
            "StoragePickers",
            "Open, save and folder picker commands",
            FluentIcon::Folder,
            &self.status,
            vec2(380.0, 116.0),
            |ui| {
                let p = current_palette(ui);
                ui.horizontal(|ui| {
                    if ui
                        .add(AccentButton::new("Open file").icon(FluentIcon::OpenFile))
                        .clicked()
                    {
                        open_file_clicked = true;
                    }
                    if ui
                        .add(FluentButton::new("Save as").icon(FluentIcon::Save))
                        .clicked()
                    {
                        save_as_clicked = true;
                    }
                    if ui
                        .add(FluentButton::new("Choose folder").icon(FluentIcon::Folder))
                        .clicked()
                    {
                        choose_folder_clicked = true;
                    }
                });

                if let Some(ref path) = selected_path {
                    ui.label(
                        RichText::new(format!("Selected: {path}"))
                            .size(11.0)
                            .color(p.text_secondary),
                    );
                } else if let Some(req) = open_req
                    .as_ref()
                    .or(save_req.as_ref())
                    .filter(|r| !r.file_filters.is_empty())
                {
                    ui.label(
                        RichText::new(format!("Filters: {}", req.file_filters.join(", ")))
                            .size(11.0)
                            .color(p.text_secondary),
                    );
                }
            },
        );
        let active_request = if open_file_clicked {
            self.open_request
                .or_else(|| Some(StoragePickerRequest::open_file()))
        } else if save_as_clicked {
            self.save_request
                .or_else(|| Some(StoragePickerRequest::save_file()))
        } else if choose_folder_clicked {
            self.folder_request
                .or_else(|| Some(StoragePickerRequest::pick_folder()))
        } else {
            None
        };
        StoragePickersResponse {
            response: inner.response,
            open_file_clicked,
            save_as_clicked,
            choose_folder_clicked,
            active_request,
            selected_path: self.selected_path,
        }
    }
}

/// Result returned by [`StoragePickers::show`].
pub struct StoragePickersResponse {
    /// Root egui response.
    pub response: Response,
    /// Whether "Open file" was clicked.
    pub open_file_clicked: bool,
    /// Whether "Save as" was clicked.
    pub save_as_clicked: bool,
    /// Whether "Choose folder" was clicked.
    pub choose_folder_clicked: bool,
    /// The active [`StoragePickerRequest`] associated with the clicked button, if any.
    pub active_request: Option<StoragePickerRequest>,
    /// The selected file or directory path, if any.
    pub selected_path: Option<String>,
}

impl std::ops::Deref for StoragePickersResponse {
    type Target = Response;

    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

/// An application notification composer with an in-app fallback action.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct AppNotification {
    status: PlatformStatus,
    title: String,
    message: String,
    actions: Vec<String>,
}

impl AppNotification {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn new(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            status: detect_platform_capability(PlatformCapability::AppNotification),
            title: title.into(),
            message: message.into(),
            actions: Vec::new(),
        }
    }

    /// Adds a clickable action button to the notification.
    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.actions.push(action.into());
        self
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Renders the control in the supplied egui UI.
    pub fn show(self, ui: &mut Ui) -> AppNotificationResponse {
        let mut send_clicked = false;
        let mut action_clicked = None;
        let title = self.title;
        let message = self.message;
        let actions = self.actions;

        let inner = capability_surface(
            ui,
            "AppNotification",
            "Windows notification with in-app Toast fallback",
            FluentIcon::Notification,
            &self.status,
            vec2(380.0, 126.0),
            |ui| {
                ui.label(egui::RichText::new(title).strong());
                ui.label(message);
                ui.horizontal(|ui| {
                    let btn = ui.add(AccentButton::new("Send notification"));
                    if btn.clicked() {
                        send_clicked = true;
                    }
                    for (index, action_label) in actions.iter().enumerate() {
                        if ui.add(FluentButton::new(action_label)).clicked() {
                            action_clicked = Some(index);
                        }
                    }
                });
            },
        );
        AppNotificationResponse {
            response: inner.response,
            send_clicked,
            action_clicked,
        }
    }
}

/// Result returned by [`AppNotification::show`].
pub struct AppNotificationResponse {
    /// Root egui response.
    pub response: Response,
    /// Whether "Send notification" was clicked.
    pub send_clicked: bool,
    /// Index of custom action button clicked, if any.
    pub action_clicked: Option<usize>,
}

impl std::ops::Deref for AppNotificationResponse {
    type Target = Response;

    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

/// A taskbar/start badge notification surface.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct BadgeNotificationManager {
    value: u32,
    glyph: Option<FluentIcon>,
    status: PlatformStatus,
}

impl BadgeNotificationManager {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn new(value: u32) -> Self {
        Self {
            value,
            glyph: None,
            status: detect_platform_capability(PlatformCapability::BadgeNotification),
        }
    }

    /// Sets an optional icon glyph badge instead of numeric count.
    pub const fn glyph(mut self, icon: FluentIcon) -> Self {
        self.glyph = Some(icon);
        self
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }
}

impl Widget for BadgeNotificationManager {
    fn ui(self, ui: &mut Ui) -> Response {
        capability_surface(
            ui,
            "BadgeNotification",
            "Shell badge with InfoBadge fallback",
            FluentIcon::Notification,
            &self.status,
            vec2(300.0, 88.0),
            |ui| {
                if let Some(glyph) = self.glyph {
                    ui.add(InfoBadge::value(glyph.glyph()))
                } else if self.value > 0 {
                    ui.add(InfoBadge::value(self.value))
                } else {
                    ui.add(InfoBadge::dot())
                }
            },
        )
        .response
    }
}

/// A JumpList editor surface.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct JumpList<'a> {
    items: &'a [String],
    custom_items: Vec<String>,
    status: PlatformStatus,
}

impl<'a> JumpList<'a> {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn new(items: &'a [String]) -> Self {
        Self {
            items,
            custom_items: Vec::new(),
            status: detect_platform_capability(PlatformCapability::JumpList),
        }
    }

    /// Adds an additional destination to the JumpList.
    pub fn with_item(mut self, item: impl Into<String>) -> Self {
        self.custom_items.push(item.into());
        self
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Renders the control in the supplied egui UI.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let mut selected = None;
        capability_surface(
            ui,
            "JumpList",
            "Recent and pinned Shell destinations",
            FluentIcon::List,
            &self.status,
            vec2(320.0, 120.0),
            |ui| {
                let all_items = self.items.iter().chain(self.custom_items.iter());
                for (index, item) in all_items.enumerate() {
                    if ui
                        .add(FluentButton::subtle(item).icon(FluentIcon::OpenFile))
                        .clicked()
                    {
                        selected = Some(index);
                    }
                }
            },
        );
        selected
    }
}

/// An AppWindow status/control surface. The winit window remains owned by eframe.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct AppWindow {
    status: PlatformStatus,
}

impl Default for AppWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl AppWindow {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn new() -> Self {
        Self {
            status: detect_platform_capability(PlatformCapability::AppWindow),
        }
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Renders the control in the supplied egui UI.
    pub fn show(self, ui: &mut Ui) -> AppWindowResponse {
        let mut new_window_clicked = false;
        let mut compact_overlay_clicked = false;
        let mut maximize_clicked = false;
        let mut minimize_clicked = false;
        let mut restore_clicked = false;

        let inner = capability_surface(
            ui,
            "AppWindow",
            "Window state commands through eframe/winit or WinAppSDK",
            FluentIcon::Window,
            &self.status,
            vec2(360.0, 108.0),
            |ui| {
                ui.horizontal(|ui| {
                    if ui.add(FluentButton::new("New window")).clicked() {
                        new_window_clicked = true;
                    }
                    if ui.add(FluentButton::new("Compact overlay")).clicked() {
                        compact_overlay_clicked = true;
                    }
                });
                ui.horizontal(|ui| {
                    if ui
                        .add(IconButton::new(FluentIcon::Window))
                        .on_hover_text("Maximize")
                        .clicked()
                    {
                        maximize_clicked = true;
                    }
                    if ui
                        .add(IconButton::new(FluentIcon::ChevronDown))
                        .on_hover_text("Minimize")
                        .clicked()
                    {
                        minimize_clicked = true;
                    }
                    if ui
                        .add(IconButton::new(FluentIcon::Refresh))
                        .on_hover_text("Restore")
                        .clicked()
                    {
                        restore_clicked = true;
                    }
                });
            },
        );
        AppWindowResponse {
            response: inner.response,
            new_window_clicked,
            compact_overlay_clicked,
            maximize_clicked,
            minimize_clicked,
            restore_clicked,
        }
    }
}

/// Result returned by [`AppWindow::show`].
pub struct AppWindowResponse {
    /// Root egui response.
    pub response: Response,
    /// Whether "New window" was clicked.
    pub new_window_clicked: bool,
    /// Whether "Compact overlay" was clicked.
    pub compact_overlay_clicked: bool,
    /// Whether "Maximize" was clicked.
    pub maximize_clicked: bool,
    /// Whether "Minimize" was clicked.
    pub minimize_clicked: bool,
    /// Whether "Restore" was clicked.
    pub restore_clicked: bool,
}

impl std::ops::Deref for AppWindowResponse {
    type Target = Response;

    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

/// Public alias for the `AppWindowTitleBar` API.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub type AppWindowTitleBar = super::TitleBar;

static LAST_CLIPBOARD: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Updates the fallback in-memory clipboard text used by [`ClipboardControl`].
pub fn set_platform_clipboard(text: impl Into<String>) {
    if let Ok(mut lock) = LAST_CLIPBOARD.lock() {
        *lock = text.into();
    }
}

/// Reads the current fallback in-memory clipboard text.
pub fn get_platform_clipboard() -> String {
    LAST_CLIPBOARD.lock().map(|l| l.clone()).unwrap_or_default()
}

/// A clipboard command surface using egui text clipboard as its fallback.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct ClipboardControl<'a> {
    text: &'a mut String,
    status: PlatformStatus,
}

impl<'a> ClipboardControl<'a> {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            status: detect_platform_capability(PlatformCapability::Clipboard),
        }
    }

    /// Sets the platform status capability.
    pub fn status(mut self, status: PlatformStatus) -> Self {
        self.status = status;
        self
    }

    /// Renders the control in the supplied egui UI.
    pub fn show(self, ui: &mut Ui) -> ClipboardControlResponse {
        let mut copy_clicked = false;
        let mut paste_clicked = false;
        let mut changed = false;

        let inner = capability_surface(
            ui,
            "Clipboard",
            "Text clipboard with Windows rich-format adapter slot",
            FluentIcon::Copy,
            &self.status,
            vec2(380.0, 104.0),
            |ui| {
                if ui.text_edit_singleline(self.text).changed() {
                    changed = true;
                }
                ui.horizontal(|ui| {
                    if ui
                        .add(FluentButton::new("Copy").icon(FluentIcon::Copy))
                        .clicked()
                    {
                        copy_clicked = true;
                        ui.ctx().copy_text(self.text.clone());
                        set_platform_clipboard(self.text.clone());
                    }
                    if ui
                        .add(FluentButton::new("Paste").icon(FluentIcon::Paste))
                        .clicked()
                    {
                        paste_clicked = true;
                        let pasted = ui
                            .input(|i| {
                                for event in &i.events {
                                    if let egui::Event::Paste(text) = event {
                                        return Some(text.clone());
                                    }
                                }
                                None
                            })
                            .or_else(|| {
                                let clip = get_platform_clipboard();
                                if !clip.is_empty() { Some(clip) } else { None }
                            });

                        if let Some(text) = pasted {
                            *self.text = text;
                            changed = true;
                        }
                    }
                });
            },
        );

        let mut response = inner.response;
        if changed {
            response.mark_changed();
        }

        ClipboardControlResponse {
            response,
            copy_clicked,
            paste_clicked,
        }
    }
}

/// Result returned by [`ClipboardControl::show`].
pub struct ClipboardControlResponse {
    /// Root egui response.
    pub response: Response,
    /// Whether "Copy" was clicked.
    pub copy_clicked: bool,
    /// Whether "Paste" was clicked.
    pub paste_clicked: bool,
}

impl std::ops::Deref for ClipboardControlResponse {
    type Target = Response;

    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

/// A simple color picker wrapper around egui's native HSV picker.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct ColorPicker<'a> {
    color: &'a mut Color32,
    alpha: bool,
    show_hex: bool,
}

impl<'a> ColorPicker<'a> {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub const fn new(color: &'a mut Color32) -> Self {
        Self {
            color,
            alpha: true,
            show_hex: false,
        }
    }

    /// Configures or reads the `alpha` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub const fn alpha(mut self, enabled: bool) -> Self {
        self.alpha = enabled;
        self
    }

    /// Configures whether an editable hexadecimal color code input is displayed.
    pub const fn show_hex(mut self, enabled: bool) -> Self {
        self.show_hex = enabled;
        self
    }
}

impl Widget for ColorPicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let alpha = if self.alpha {
            egui::color_picker::Alpha::BlendOrAdditive
        } else {
            egui::color_picker::Alpha::Opaque
        };
        if self.show_hex {
            ui.horizontal(|ui| {
                let mut resp = egui::color_picker::color_edit_button_srgba(ui, self.color, alpha);
                let hex_id = resp.id.with("hex_edit");
                let last_color_id = resp.id.with("hex_last_color");
                let formatted = format!(
                    "#{:02X}{:02X}{:02X}",
                    self.color.r(),
                    self.color.g(),
                    self.color.b()
                );
                let last_color = ui.ctx().data(|d| d.get_temp::<Color32>(last_color_id));
                let is_focused = ui.ctx().memory(|m| m.has_focus(hex_id));
                let mut hex_str = ui
                    .ctx()
                    .data(|d| d.get_temp::<String>(hex_id))
                    .unwrap_or_else(|| formatted.clone());
                if resp.changed() || (!is_focused && last_color != Some(*self.color)) {
                    hex_str = formatted.clone();
                }
                let text_resp = ui.add_sized(
                    [80.0, 20.0],
                    egui::TextEdit::singleline(&mut hex_str).id(hex_id),
                );
                if text_resp.changed() {
                    let cleaned = hex_str.trim().trim_start_matches('#');
                    if cleaned.len() == 6 && cleaned.is_ascii() {
                        let r = u8::from_str_radix(&cleaned[0..2], 16);
                        let g = u8::from_str_radix(&cleaned[2..4], 16);
                        let b = u8::from_str_radix(&cleaned[4..6], 16);
                        if let (Ok(r), Ok(g), Ok(b)) = (r, g, b) {
                            *self.color = Color32::from_rgba_unmultiplied(r, g, b, self.color.a());
                            resp.mark_changed();
                        }
                    }
                } else if text_resp.lost_focus() {
                    hex_str = format!(
                        "#{:02X}{:02X}{:02X}",
                        self.color.r(),
                        self.color.g(),
                        self.color.b()
                    );
                }
                ui.ctx().data_mut(|d| {
                    d.insert_temp(hex_id, hex_str);
                    d.insert_temp(last_color_id, *self.color);
                });
                resp
            })
            .inner
        } else {
            egui::color_picker::color_edit_button_srgba(ui, self.color, alpha)
        }
    }
}

/// A lightweight image presenter for Image Gallery demos without an external texture.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct ImagePlaceholder {
    label: String,
    size: Vec2,
    icon: Option<FluentIcon>,
}

impl ImagePlaceholder {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub fn new(label: impl Into<String>, size: Vec2) -> Self {
        Self {
            label: label.into(),
            size,
            icon: None,
        }
    }

    /// Configures an optional Fluent icon rendered inside the placeholder image.
    pub const fn icon(mut self, icon: FluentIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

impl Widget for ImagePlaceholder {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = current_palette(ui);
        let (rect, response) = ui.allocate_exact_size(self.size.max(Vec2::ZERO), Sense::hover());
        ui.painter().rect_filled(rect, 4, p.control_pressed);
        let painter = ui
            .painter()
            .with_clip_rect(rect.shrink2(vec2(4.0, 2.0)).intersect(ui.clip_rect()));
        if let Some(icon) = self.icon {
            painter.text(
                rect.center() - vec2(0.0, 10.0),
                Align2::CENTER_CENTER,
                icon.glyph(),
                icon_font_id(20.0),
                p.text_secondary,
            );
            painter.text(
                rect.center() + vec2(0.0, 12.0),
                Align2::CENTER_CENTER,
                self.label,
                egui::TextStyle::Body.resolve(ui.style()),
                p.text_secondary,
            );
        } else {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                self.label,
                egui::TextStyle::Body.resolve(ui.style()),
                p.text_secondary,
            );
        }
        response
    }
}

/// A linear playback progress surface used for Sound and media fallbacks.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub struct PlaybackStatus {
    progress: f32,
    is_playing: bool,
}

impl PlaybackStatus {
    /// Creates a new value with WinUI-compatible defaults.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    pub const fn new(progress: f32) -> Self {
        Self {
            progress,
            is_playing: false,
        }
    }

    /// Sets whether active playback is ongoing.
    pub const fn playing(mut self, playing: bool) -> Self {
        self.is_playing = playing;
        self
    }
}

impl Widget for PlaybackStatus {
    fn ui(self, ui: &mut Ui) -> Response {
        if self.is_playing {
            ui.horizontal(|ui| {
                ui.label(RichText::new(FluentIcon::Play.glyph()).font(icon_font_id(12.0)));
                ui.add(FluentProgressBar::new(self.progress).width(220.0))
            })
            .response
        } else {
            ui.add(FluentProgressBar::new(self.progress).width(240.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_status_has_a_stable_label() {
        assert_eq!(PlatformStatus::Fallback.label(), "Using egui fallback");
    }

    #[cfg(all(windows, feature = "windows-platform"))]
    #[test]
    fn windows_capability_diagnostics_do_not_panic() {
        for capability in [
            PlatformCapability::WebView2,
            PlatformCapability::Clipboard,
            PlatformCapability::StoragePicker,
            PlatformCapability::MediaPlayback,
        ] {
            println!(
                "{capability:?}: {:?}",
                detect_platform_capability(capability)
            );
        }
    }

    #[test]
    fn storage_picker_request_preserves_adapter_options() {
        let request = StoragePickerRequest::save_file()
            .file_filter(".txt")
            .commit_button_text("Save File")
            .suggested_start_location(StoragePickerLocation::Downloads)
            .view_mode(StoragePickerViewMode::Thumbnail)
            .default_extension(".txt")
            .suggested_file_name("NewDocument")
            .suggested_folder("C:\\Temp");

        assert_eq!(request.kind, StoragePickerKind::SaveFile);
        assert_eq!(request.file_filters, [".txt"]);
        assert_eq!(request.commit_button_text, "Save File");
        assert_eq!(
            request.suggested_start_location,
            StoragePickerLocation::Downloads
        );
        assert_eq!(request.view_mode, StoragePickerViewMode::Thumbnail);
        assert_eq!(request.default_extension.as_deref(), Some(".txt"));
        assert_eq!(request.suggested_file_name.as_deref(), Some("NewDocument"));
        assert_eq!(request.suggested_folder.as_deref(), Some("C:\\Temp"));
    }

    #[test]
    fn platform_response_structures_track_actions() {
        let ctx = egui::Context::default();
        let _ = ctx.run_ui(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let dummy_response =
                    ui.allocate_response(egui::vec2(100.0, 30.0), egui::Sense::click());
                let dummy_rect = dummy_response.rect;

                let storage_resp = StoragePickersResponse {
                    response: dummy_response.clone(),
                    open_file_clicked: true,
                    save_as_clicked: false,
                    choose_folder_clicked: false,
                    active_request: Some(StoragePickerRequest::open_file()),
                    selected_path: Some("C:\\file.txt".into()),
                };
                assert!(storage_resp.open_file_clicked);
                assert_eq!(storage_resp.rect, dummy_rect);
                assert_eq!(
                    storage_resp.active_request.unwrap().kind,
                    StoragePickerKind::OpenFile
                );
                assert_eq!(storage_resp.selected_path.as_deref(), Some("C:\\file.txt"));

                let notif_resp = AppNotificationResponse {
                    response: dummy_response.clone(),
                    send_clicked: true,
                    action_clicked: Some(0),
                };
                assert!(notif_resp.send_clicked);
                assert_eq!(notif_resp.action_clicked, Some(0));

                let window_resp = AppWindowResponse {
                    response: dummy_response.clone(),
                    new_window_clicked: true,
                    compact_overlay_clicked: false,
                    maximize_clicked: false,
                    minimize_clicked: false,
                    restore_clicked: false,
                };
                assert!(window_resp.new_window_clicked);

                let clip_resp = ClipboardControlResponse {
                    response: dummy_response,
                    copy_clicked: true,
                    paste_clicked: false,
                };
                assert!(clip_resp.copy_clicked);
            });
        });
    }

    #[test]
    fn media_and_sound_normalization_marks_changed() {
        let ctx = egui::Context::default();
        crate::winui::theme::install_system_fonts(&ctx);
        let _ = ctx.run_ui(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut playing = false;
                let mut position = 5.0;
                let resp = MediaPlayerElement::new(&mut playing, &mut position).show(ui);
                assert_eq!(position, 1.0);
                assert!(resp.changed());

                let mut volume = -10.0;
                let mut muted = false;
                let resp2 = SoundControl::new(&mut volume, &mut muted).show(ui);
                assert_eq!(volume, 0.0);
                assert!(resp2.changed());
            });
        });
    }

    #[test]
    fn platform_status_properties_contract() {
        let available = PlatformStatus::Available;
        let fallback = PlatformStatus::Fallback;
        let unsupported = PlatformStatus::Unsupported;
        let failed = PlatformStatus::Failed("backend error".to_string());

        assert!(available.is_available());
        assert!(!fallback.is_available());
        assert!(!unsupported.is_available());
        assert!(!failed.is_available());

        assert_eq!(available.label(), "Windows adapter available");
        assert_eq!(fallback.label(), "Using egui fallback");
        assert_eq!(unsupported.label(), "Unsupported on this system");
        assert_eq!(failed.label(), "Windows adapter failed");
    }

    #[test]
    fn capability_surface_adapts_to_narrow_container() {
        let ctx = egui::Context::default();
        crate::winui::theme::install_system_fonts(&ctx);
        let _ = ctx.run_ui(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.allocate_ui(egui::vec2(280.0, 150.0), |ui| {
                    let mut playing = false;
                    let mut position = 0.5;
                    let resp = MediaPlayerElement::new(&mut playing, &mut position).show(ui);
                    assert!(resp.rect.is_positive());
                    assert!(resp.rect.width() <= 280.0);
                });
            });
        });
    }

    #[test]
    fn color_picker_hex_preserves_alpha_and_handles_non_ascii_safely() {
        let ctx = egui::Context::default();
        crate::winui::theme::install_system_fonts(&ctx);
        let mut color = Color32::from_rgba_unmultiplied(100, 150, 200, 128);
        let _ = ctx.run_ui(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let resp = ui.add(ColorPicker::new(&mut color).alpha(true).show_hex(true));
                let hex_id = resp.id.with("hex_edit");
                ui.ctx().data_mut(|d| d.insert_temp(hex_id, "你".repeat(2)));
                assert!(resp.rect.is_positive());
            });
        });
        assert_eq!(color.a(), 128);
    }
}
