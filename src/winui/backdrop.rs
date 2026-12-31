use super::FluentTheme;

/// Native Windows backdrop material.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BackdropKind {
    /// Let DWM select the appropriate material. The shell currently resolves this to Mica.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    #[default]
    Auto,
    /// The `Mica` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Mica,
    /// The `Acrylic` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Acrylic,
    /// The `Tabbed` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Tabbed,
    /// Legacy Aero Glass on Windows 7, with Background Acrylic fallback on newer Windows.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Aero,
    /// The `None` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    None,
}

/// Result of attempting to configure the native window material.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackdropStatus {
    /// The `Applied` option.
    ///
    /// # Examples
    ///
    /// ```
    /// let theme = fluent_egui::winui::FluentTheme::Light;
    /// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
    /// ```
    Applied,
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
    Failed(i32),
}

/// Synchronizes DWM dark mode, rounded corners, and backdrop material for a winit window.
///
/// # Examples
///
/// ```
/// let theme = fluent_egui::winui::FluentTheme::Light;
/// assert!(matches!(theme, fluent_egui::winui::FluentTheme::Light));
/// ```
pub fn sync_window_backdrop(
    window: &winit::window::Window,
    theme: FluentTheme,
    kind: BackdropKind,
) -> BackdropStatus {
    window.set_theme(Some(if theme.is_dark() {
        winit::window::Theme::Dark
    } else {
        winit::window::Theme::Light
    }));
    platform::sync_window_backdrop(window, theme, kind)
}

#[cfg(windows)]
mod platform {
    use std::{cell::RefCell, collections::HashMap, ffi::c_void, mem::size_of};

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::{
        Foundation::HWND,
        Graphics::Dwm::{
            DWM_BB_ENABLE, DWM_BLURBEHIND, DWMWA_SYSTEMBACKDROP_TYPE,
            DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
            DwmEnableBlurBehindWindow, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
        },
        UI::{Controls::MARGINS, WindowsAndMessaging::IsWindow},
    };

    use super::{BackdropKind, BackdropStatus, FluentTheme};

    const MAX_BACKDROP_CACHE_ENTRIES: usize = 16;

    thread_local! {
        static BACKDROP_CACHE: RefCell<HashMap<isize, (bool, i32, bool)>> = RefCell::new(HashMap::new());
    }

    pub(super) fn sync_window_backdrop(
        window: &winit::window::Window,
        theme: FluentTheme,
        kind: BackdropKind,
    ) -> BackdropStatus {
        let Ok(window_handle) = window.window_handle() else {
            return BackdropStatus::Unsupported;
        };
        let RawWindowHandle::Win32(handle) = window_handle.as_raw() else {
            return BackdropStatus::Unsupported;
        };
        let raw_hwnd = handle.hwnd.get();
        if raw_hwnd == 0 {
            return BackdropStatus::Unsupported;
        }
        let hwnd = raw_hwnd as HWND;
        if unsafe { IsWindow(hwnd) } == 0 {
            BACKDROP_CACHE.with(|cache| {
                cache.borrow_mut().remove(&raw_hwnd);
            });
            return BackdropStatus::Unsupported;
        }

        let dark_mode: i32 = i32::from(theme.is_dark());
        let material_key: i32 = match kind {
            BackdropKind::Auto | BackdropKind::Mica => 2, // DWMSBT_MAINWINDOW
            BackdropKind::Acrylic => 3,                   // DWMSBT_TRANSIENTWINDOW
            BackdropKind::Tabbed => 4,                    // DWMSBT_TABBEDWINDOW
            BackdropKind::Aero => 5,
            BackdropKind::None => 1, // DWMSBT_NONE
        };

        let previous = BACKDROP_CACHE.with(|cache| cache.borrow().get(&raw_hwnd).copied());
        if let Some((prev_dark, prev_material, _)) = previous
            && prev_dark == theme.is_dark()
            && prev_material == material_key
        {
            return BackdropStatus::Applied;
        }

        let theme_changed = previous.is_none_or(|state| state.0 != theme.is_dark());
        let material_changed = previous.is_none_or(|state| state.1 != material_key);

        let mut legacy_fallback = previous.is_some_and(|state| state.2);
        if material_changed {
            // A negative margin makes DWM's material cover the entire OpenGL client area.
            let margin = if matches!(kind, BackdropKind::None) {
                0
            } else {
                -1
            };
            let margins = MARGINS {
                cxLeftWidth: margin,
                cxRightWidth: margin,
                cyTopHeight: margin,
                cyBottomHeight: margin,
            };
            let extend_result = unsafe { DwmExtendFrameIntoClientArea(hwnd, &margins) };
            if extend_result < 0 {
                return BackdropStatus::Failed(extend_result);
            }

            if matches!(kind, BackdropKind::Aero) {
                if let Err(error) = enable_legacy_aero(hwnd) {
                    return BackdropStatus::Failed(error);
                }
                legacy_fallback = true;
                // Windows 11 no longer has Aero Glass; use Background Acrylic when available.
                // Failure is expected on Windows 7 and keeps the legacy blur active.
                if set_attribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, 3).is_ok() {
                    let _ = disable_legacy_aero(hwnd);
                    legacy_fallback = false;
                }
            } else if matches!(kind, BackdropKind::None) {
                // Removing a backdrop must also clear a blur enabled by an earlier fallback.
                let _ = disable_legacy_aero(hwnd);
                legacy_fallback = false;
                // Unsupported is expected before Windows 11; the zero margins and disabled
                // blur above are sufficient for the requested opaque fallback.
                let _ = set_attribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, material_key);
            } else {
                let backdrop = material_key;
                if let Err(error) = set_attribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, backdrop) {
                    if let Err(blur_error) = enable_legacy_aero(hwnd) {
                        return BackdropStatus::Failed(if blur_error < 0 {
                            blur_error
                        } else {
                            error
                        });
                    }
                    legacy_fallback = true;
                } else {
                    let _ = disable_legacy_aero(hwnd);
                    legacy_fallback = false;
                }
            }

            // Window corner preference (rounded corners) is a Windows 11 feature.
            // On Windows 10 or older environments, this returns E_INVALIDARG (0x80070057).
            // We ignore errors here so that backdrops remain functional on Windows 10.
            if !matches!(kind, BackdropKind::None) {
                let _ = set_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, 2);
            }
        }

        if theme_changed {
            // Attribute 20 (DWMWA_USE_IMMERSIVE_DARK_MODE) is supported on Windows 10 2004+ and Windows 11.
            // On Windows 10 versions 1809 to 1909, attribute 19 was used.
            if set_attribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, dark_mode).is_err() {
                let _ = set_attribute(hwnd, 19, dark_mode);
            }
        }

        BACKDROP_CACHE.with(|cache| {
            let mut map = cache.borrow_mut();
            if map.len() >= MAX_BACKDROP_CACHE_ENTRIES {
                map.retain(|&id, _| unsafe { IsWindow(id as HWND) != 0 });
                if map.len() >= MAX_BACKDROP_CACHE_ENTRIES {
                    map.clear();
                }
            }
            map.insert(raw_hwnd, (theme.is_dark(), material_key, legacy_fallback));
        });
        BackdropStatus::Applied
    }

    fn set_attribute(hwnd: HWND, attribute: i32, value: i32) -> Result<(), i32> {
        let result = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                attribute as u32,
                (&value as *const i32).cast::<c_void>(),
                size_of::<i32>() as u32,
            )
        };
        if result < 0 { Err(result) } else { Ok(()) }
    }

    fn enable_legacy_aero(hwnd: HWND) -> Result<(), i32> {
        set_legacy_aero(hwnd, true)
    }

    fn disable_legacy_aero(hwnd: HWND) -> Result<(), i32> {
        set_legacy_aero(hwnd, false)
    }

    fn set_legacy_aero(hwnd: HWND, enabled: bool) -> Result<(), i32> {
        let blur = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE,
            fEnable: i32::from(enabled),
            hRgnBlur: std::ptr::null_mut(),
            fTransitionOnMaximized: 0,
        };
        let result = unsafe { DwmEnableBlurBehindWindow(hwnd, &blur) };
        if result < 0 { Err(result) } else { Ok(()) }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::{BackdropKind, BackdropStatus, FluentTheme};

    pub(super) fn sync_window_backdrop(
        _window: &winit::window::Window,
        _theme: FluentTheme,
        _kind: BackdropKind,
    ) -> BackdropStatus {
        BackdropStatus::Unsupported
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backdrop_kind_properties() {
        assert_eq!(BackdropKind::default(), BackdropKind::Auto);
        let kinds = [
            BackdropKind::Auto,
            BackdropKind::Mica,
            BackdropKind::Acrylic,
            BackdropKind::Tabbed,
            BackdropKind::Aero,
            BackdropKind::None,
        ];
        for kind in kinds {
            let cloned = kind;
            assert_eq!(cloned, kind);
        }
    }

    #[test]
    fn test_backdrop_status_variants() {
        assert_eq!(BackdropStatus::Applied, BackdropStatus::Applied);
        assert_ne!(BackdropStatus::Applied, BackdropStatus::Unsupported);
        assert_eq!(BackdropStatus::Failed(-1), BackdropStatus::Failed(-1));
    }
}
