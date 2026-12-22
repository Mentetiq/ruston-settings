//! Схема настроек (`Settings`), значения по умолчанию и валидирующий
//! `sanitize`: любые входные данные (старый файл, импортированный JSON,
//! `localStorage`) превращаются в корректные настройки без паник.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::regions::{CITIES, COUNTRIES, LANGUAGES};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UiLang {
    #[serde(rename = "ru")]
    #[default]
    Ru,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "tr")]
    Tr,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "ja-JP")]
    JaJp,
    #[serde(rename = "ar")]
    Ar,
}

impl UiLang {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
            Self::De => "de",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::PtBr => "pt-BR",
            Self::Pl => "pl",
            Self::Tr => "tr",
            Self::ZhCn => "zh-CN",
            Self::JaJp => "ja-JP",
            Self::Ar => "ar",
        }
    }

    #[must_use]
    pub fn intl(self) -> &'static str {
        crate::regions::language_info(self.code()).intl
    }

    #[must_use]
    pub fn native(self) -> &'static str {
        crate::regions::language_info(self.code()).native
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FontFamily {
    #[default]
    System,
    Serif,
    Mono,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LetterSpacing {
    Tight,
    #[default]
    Normal,
    Wide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DoubleClickTitle {
    #[default]
    Maximize,
    Minimize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ClockFormat {
    #[default]
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "12h")]
    H12,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FirstDay {
    #[default]
    Mon,
    Sun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DateFormat {
    #[default]
    Dmy,
    #[serde(rename = "dmyShort")]
    DmyShort,
    #[serde(rename = "ymd")]
    Ymd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PanelClock {
    #[default]
    Datetime,
    Time,
    Date,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct RegionSettings {
    pub country: String,
    pub city: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AccentMode {
    #[default]
    Preset,
    Custom,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Compact,
    #[default]
    Normal,
    Spacious,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TitlebarStyle {
    #[default]
    Full,
    Compact,
    Minimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TitlebarButtons {
    #[default]
    Right,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperFit {
    #[default]
    Cover,
    Contain,
    Tile,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum IconShape {
    #[default]
    Squircle,
    Circle,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WindowOpenStyle {
    Fade,
    #[default]
    Scale,
    Slide,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppearanceSettings {
    pub theme: Theme,
    pub accent: u8,
    pub accent_mode: AccentMode,
    pub accent_custom: String,
    pub wallpaper: u8,
    pub custom_wallpaper: bool,
    pub live_wallpaper: bool,
    pub wallpaper_fit: WallpaperFit,
    pub wallpaper_dim: i32,
    pub wallpaper_blur: i32,
    pub wallpaper_vignette: i32,
    pub wallpaper_slideshow: bool,
    pub wallpaper_interval: i32,
    pub icon_size: i32,
    pub icon_shape: IconShape,
    pub reduce_motion: bool,
    pub font_family: FontFamily,
    pub custom_font_name: String,
    pub font_scale: i32,
    pub letter_spacing: LetterSpacing,
    pub glass: bool,
    pub compact: bool,
    pub radius: i32,
    pub blur: i32,
    pub opacity: i32,
    pub density: Density,
    pub animation_speed: i32,
    pub window_open_style: WindowOpenStyle,
    pub inactive_opacity: i32,
    pub titlebar_style: TitlebarStyle,
    pub titlebar_buttons: TitlebarButtons,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            accent: 0,
            accent_mode: AccentMode::Preset,
            accent_custom: "#ffa476".to_owned(),
            wallpaper: 0,
            custom_wallpaper: false,
            live_wallpaper: true,
            wallpaper_fit: WallpaperFit::Cover,
            wallpaper_dim: 0,
            wallpaper_blur: 0,
            wallpaper_vignette: 0,
            wallpaper_slideshow: false,
            wallpaper_interval: 30,
            icon_size: 48,
            icon_shape: IconShape::Squircle,
            reduce_motion: false,
            font_family: FontFamily::System,
            custom_font_name: String::new(),
            font_scale: 100,
            letter_spacing: LetterSpacing::Normal,
            glass: true,
            compact: false,
            radius: 20,
            blur: 22,
            opacity: 90,
            density: Density::Normal,
            animation_speed: 100,
            window_open_style: WindowOpenStyle::Scale,
            inactive_opacity: 100,
            titlebar_style: TitlebarStyle::Full,
            titlebar_buttons: TitlebarButtons::Right,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ShortcutSide {
    #[default]
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum HotCornerAction {
    #[default]
    None,
    #[serde(rename = "quick")]
    QuickSettings,
    #[serde(rename = "apps")]
    AppsMenu,
    #[serde(rename = "desktop")]
    ShowDesktop,
    Notifications,
    Calendar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DesktopSettings {
    pub workspaces: i32,
    pub show_shortcuts: bool,
    pub shortcut_side: ShortcutSide,
    pub shortcuts_single_click: bool,
    pub double_click_title: DoubleClickTitle,
    pub remember_windows: bool,
    pub window_animations: bool,
    pub focus_follows_mouse: bool,
    pub scroll_switch: bool,
    pub edge_snap: bool,
    pub hot_corners: bool,
    pub hot_corner_tl: HotCornerAction,
    pub hot_corner_tr: HotCornerAction,
    pub hot_corner_bl: HotCornerAction,
    pub hot_corner_br: HotCornerAction,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            workspaces: 3,
            show_shortcuts: true,
            shortcut_side: ShortcutSide::Left,
            shortcuts_single_click: false,
            double_click_title: DoubleClickTitle::Maximize,
            remember_windows: false,
            window_animations: true,
            focus_follows_mouse: false,
            scroll_switch: false,
            edge_snap: false,
            hot_corners: false,
            hot_corner_tl: HotCornerAction::None,
            hot_corner_tr: HotCornerAction::None,
            hot_corner_bl: HotCornerAction::None,
            hot_corner_br: HotCornerAction::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TaskbarPosition {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TaskbarPreset {
    #[default]
    Ruston,
    Windows,
    Compact,
    Dock,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum StartIcon {
    #[default]
    Crab,
    Gear,
    Star,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AppsPlacement {
    #[default]
    Dock,
    Taskbar,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DockAlign {
    Start,
    #[default]
    Center,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ClockAnchor {
    #[default]
    Taskbar,
    TopLeft,
    TopCenter,
    TopRight,
    MiddleLeft,
    Center,
    MiddleRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
    Free,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AppIndicator {
    #[default]
    Dot,
    Line,
    Glow,
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TaskbarSettings {
    pub preset: TaskbarPreset,
    pub position: TaskbarPosition,
    pub size: i32,
    pub start_icon: StartIcon,
    pub show_start: bool,
    pub show_search: bool,
    pub show_tray: bool,
    pub show_network: bool,
    pub show_volume: bool,
    pub show_battery: bool,
    pub show_quick: bool,
    pub show_notifications: bool,
    pub show_clock: bool,
    pub show_date: bool,
    pub seconds: bool,
    pub glass: bool,
    pub border: bool,
    pub apps_placement: AppsPlacement,
    pub dock_position: TaskbarPosition,
    pub dock_align: DockAlign,
    pub clock_anchor: ClockAnchor,
    pub clock_x: i32,
    pub clock_y: i32,
    pub clock_size: i32,
    pub clock_card: bool,
    pub auto_hide: bool,
    pub floating: bool,
    pub margin: i32,
    pub radius: i32,
    pub opacity: i32,
    pub saturation: i32,
    pub app_icon_size: i32,
    pub start_label: bool,
    pub tray_icon_size: i32,
    pub tray_hidden_icons: bool,
    pub dock_magnify: bool,
    pub dock_hover_scale: i32,
    pub dock_gap: i32,
    pub dock_radius: i32,
    pub dock_opacity: i32,
    pub app_indicator: AppIndicator,
    pub show_workspace_switch: bool,
    pub show_task_list: bool,
    pub show_desktop_button: bool,
}

impl Default for TaskbarSettings {
    fn default() -> Self {
        Self {
            preset: TaskbarPreset::Ruston,
            position: TaskbarPosition::Top,
            size: 40,
            start_icon: StartIcon::Crab,
            show_start: true,
            show_search: true,
            show_tray: true,
            show_network: true,
            show_volume: true,
            show_battery: true,
            show_quick: true,
            show_notifications: true,
            show_clock: true,
            show_date: true,
            seconds: false,
            glass: true,
            border: true,
            apps_placement: AppsPlacement::Dock,
            dock_position: TaskbarPosition::Bottom,
            dock_align: DockAlign::Center,
            clock_anchor: ClockAnchor::Taskbar,
            clock_x: 50,
            clock_y: 12,
            clock_size: 16,
            clock_card: false,
            auto_hide: false,
            floating: false,
            margin: 0,
            radius: 0,
            opacity: 60,
            saturation: 100,
            app_icon_size: 23,
            start_label: false,
            tray_icon_size: 18,
            tray_hidden_icons: false,
            dock_magnify: true,
            dock_hover_scale: 112,
            dock_gap: 13,
            dock_radius: 24,
            dock_opacity: 60,
            app_indicator: AppIndicator::Dot,
            show_workspace_switch: false,
            show_task_list: false,
            show_desktop_button: false,
        }
    }
}

impl TaskbarSettings {
    /// Готовые варианты панели задач («на вкус»). Пользовательские правки
    /// помечаются как `TaskbarPreset::Custom`.
    #[must_use]
    pub fn preset(preset: TaskbarPreset) -> Self {
        let base = Self::default();
        match preset {
            TaskbarPreset::Ruston | TaskbarPreset::Custom => base,
            TaskbarPreset::Windows => Self {
                preset: TaskbarPreset::Windows,
                position: TaskbarPosition::Bottom,
                size: 44,
                apps_placement: AppsPlacement::Taskbar,
                ..base
            },
            TaskbarPreset::Compact => Self {
                preset: TaskbarPreset::Compact,
                size: 34,
                start_icon: StartIcon::Gear,
                show_search: false,
                show_battery: false,
                show_notifications: false,
                show_date: false,
                ..base
            },
            TaskbarPreset::Dock => Self {
                preset: TaskbarPreset::Dock,
                position: TaskbarPosition::Left,
                size: 52,
                show_date: false,
                apps_placement: AppsPlacement::Dock,
                dock_position: TaskbarPosition::Right,
                ..base
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum EqPreset {
    #[default]
    Flat,
    Bass,
    Treble,
    Vocal,
    Rock,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SoundTheme {
    #[default]
    Ruston,
    Minimal,
    Silent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SoundSettings {
    pub volume: i32,
    pub muted: bool,
    pub ui_sounds: bool,
    pub ui_volume: i32,
    pub balance: i32,
    pub mono: bool,
    pub output_device: String,
    pub input_device: String,
    pub mic_gain: i32,
    pub noise_suppression: bool,
    pub spatial_audio: bool,
    pub equalizer: EqPreset,
    pub bass_boost: i32,
    pub normalization: bool,
    pub startup_sound: bool,
    pub shutdown_sound: bool,
    pub sound_theme: SoundTheme,
    pub ducking: bool,
    pub media_keys: bool,
    pub remember_volume: bool,
    pub autoplay_media: bool,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            volume: 65,
            muted: false,
            ui_sounds: true,
            ui_volume: 70,
            balance: 50,
            mono: false,
            output_device: String::new(),
            input_device: String::new(),
            mic_gain: 50,
            noise_suppression: true,
            spatial_audio: false,
            equalizer: EqPreset::Flat,
            bass_boost: 0,
            normalization: false,
            startup_sound: true,
            shutdown_sound: false,
            sound_theme: SoundTheme::Ruston,
            ducking: false,
            media_keys: true,
            remember_volume: true,
            autoplay_media: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ColorFilter {
    #[default]
    None,
    Grayscale,
    Protanopia,
    Deuteranopia,
    Tritanopia,
    Invert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum MonitorLayout {
    #[default]
    Extend,
    Duplicate,
    SecondOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ScreensaverStyle {
    #[default]
    Clock,
    Blank,
    Slideshow,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DisplaySettings {
    pub brightness: i32,
    pub night_light: bool,
    pub night_warmth: i32,
    pub night_schedule: bool,
    pub night_start: String,
    pub night_end: String,
    pub contrast: i32,
    pub saturation: i32,
    pub gamma: i32,
    pub color_filter: ColorFilter,
    pub scale: i32,
    pub refresh_rate: i32,
    pub hdr: bool,
    pub adaptive_brightness: bool,
    pub monitor_layout: MonitorLayout,
    pub screensaver: bool,
    pub screensaver_timeout: i32,
    pub screensaver_style: ScreensaverStyle,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            brightness: 100,
            night_light: false,
            night_warmth: 16,
            night_schedule: false,
            night_start: "20:00".to_owned(),
            night_end: "07:00".to_owned(),
            contrast: 100,
            saturation: 100,
            gamma: 100,
            color_filter: ColorFilter::None,
            scale: 100,
            refresh_rate: 60,
            hdr: false,
            adaptive_brightness: false,
            monitor_layout: MonitorLayout::Extend,
            screensaver: false,
            screensaver_timeout: 10,
            screensaver_style: ScreensaverStyle::Clock,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ToastAnimation {
    #[default]
    Slide,
    Fade,
    Scale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum BadgeStyle {
    #[default]
    Dot,
    Count,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NotificationSettings {
    pub toasts: bool,
    pub sound: bool,
    pub dnd: bool,
    pub history_limit: i32,
    pub toast_duration: i32,
    pub badge: bool,
    pub position: ToastPosition,
    pub opacity: i32,
    pub animation: ToastAnimation,
    pub show_preview: bool,
    pub group: bool,
    pub fullscreen_dnd: bool,
    pub dnd_schedule: bool,
    pub dnd_start: String,
    pub dnd_end: String,
    pub snooze: i32,
    pub repeat: bool,
    pub clear_on_exit: bool,
    pub badge_style: BadgeStyle,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            toasts: true,
            sound: true,
            dnd: false,
            history_limit: 50,
            toast_duration: 4,
            badge: true,
            position: ToastPosition::BottomRight,
            opacity: 100,
            animation: ToastAnimation::Slide,
            show_preview: true,
            group: true,
            fullscreen_dnd: true,
            dnd_schedule: false,
            dnd_start: "22:00".to_owned(),
            dnd_end: "08:00".to_owned(),
            snooze: 10,
            repeat: false,
            clear_on_exit: false,
            badge_style: BadgeStyle::Dot,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CalendarView {
    #[default]
    Month,
    Year,
    Schedule,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DateTimeSettings {
    pub format: ClockFormat,
    pub seconds: bool,
    pub first_day: FirstDay,
    pub date_format: DateFormat,
    pub panel_clock: PanelClock,
    pub ntp: bool,
    pub timezone_override: String,
    pub show_week_numbers: bool,
    pub first_view: CalendarView,
    pub ntp_server: String,
    pub show_holidays: bool,
    pub date_custom: String,
}

impl Default for DateTimeSettings {
    fn default() -> Self {
        Self {
            format: ClockFormat::H24,
            seconds: false,
            first_day: FirstDay::Mon,
            date_format: DateFormat::Dmy,
            panel_clock: PanelClock::Datetime,
            ntp: true,
            timezone_override: String::new(),
            show_week_numbers: false,
            first_view: CalendarView::Month,
            ntp_server: "pool.ntp.org".to_owned(),
            show_holidays: false,
            date_custom: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PrivacySettings {
    pub clipboard_history: bool,
    pub clipboard_limit: i32,
    pub clear_clipboard_on_exit: bool,
    pub telemetry_usage: bool,
    pub telemetry_crash: bool,
    pub personalized: bool,
    pub search_history: bool,
    pub recent_documents: bool,
    pub recent_apps: bool,
    pub private_hotkey: bool,
    pub clipboard_clear_seconds: i32,
    pub clipboard_images: bool,
    pub clipboard_max_kb: i32,
    pub camera_access: bool,
    pub microphone_access: bool,
    pub location_access: bool,
    pub notifications_access: bool,
    pub clear_browser_data_on_exit: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            clipboard_history: true,
            clipboard_limit: 80,
            clear_clipboard_on_exit: false,
            telemetry_usage: false,
            telemetry_crash: false,
            personalized: false,
            search_history: true,
            recent_documents: true,
            recent_apps: true,
            private_hotkey: true,
            clipboard_clear_seconds: 0,
            clipboard_images: true,
            clipboard_max_kb: 500,
            camera_access: true,
            microphone_access: true,
            location_access: true,
            notifications_access: true,
            clear_browser_data_on_exit: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppsSettings {
    pub disabled: Vec<String>,
    pub removed: Vec<String>,
    pub autostart: Vec<String>,
    pub minimize_on_autostart: bool,
    pub start_delay_ms: i32,
    pub restore_session: bool,
    pub recent_limit: i32,
    pub default_browser: String,
    pub default_files: String,
    pub default_terminal: String,
    pub default_editor: String,
    pub default_viewer: String,
    pub default_music: String,
}

impl Default for AppsSettings {
    fn default() -> Self {
        Self {
            disabled: Vec::new(),
            removed: Vec::new(),
            autostart: vec!["qwark".to_owned()],
            minimize_on_autostart: false,
            start_delay_ms: 0,
            restore_session: false,
            recent_limit: 6,
            default_browser: "firefox".to_owned(),
            default_files: "rustyfiles".to_owned(),
            default_terminal: "wezterm".to_owned(),
            default_editor: "rscode".to_owned(),
            default_viewer: "rustyfiles".to_owned(),
            default_music: "music-cli".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FileListView {
    #[default]
    Grid,
    List,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FileSort {
    #[default]
    Name,
    Date,
    Size,
    Type,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StorageSettings {
    pub show_hidden: bool,
    pub show_extensions: bool,
    pub file_view: FileListView,
    pub sort_by: FileSort,
    pub folders_first: bool,
    pub quick_access: bool,
    pub trash_enabled: bool,
    pub trash_auto_empty_days: i32,
    pub trash_max_mb: i32,
    pub trash_confirm: bool,
    pub recent_documents_limit: i32,
    pub recent_in_search: bool,
    pub downloads_name: String,
    pub documents_name: String,
}

impl Default for StorageSettings {
    fn default() -> Self {
        Self {
            show_hidden: false,
            show_extensions: true,
            file_view: FileListView::Grid,
            sort_by: FileSort::Name,
            folders_first: true,
            quick_access: true,
            trash_enabled: true,
            trash_auto_empty_days: 0,
            trash_max_mb: 1000,
            trash_confirm: true,
            recent_documents_limit: 10,
            recent_in_search: true,
            downloads_name: "Загрузки".to_owned(),
            documents_name: "Документы".to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AccessibilitySettings {
    pub high_contrast: bool,
    pub text_scale: i32,
    pub cursor_size: i32,
    pub underline_links: bool,
    pub always_focus: bool,
    pub focus_ring: i32,
    pub reduce_transparency: bool,
    pub reduce_animations: bool,
    pub sticky_keys: bool,
    pub filter_keys: bool,
    pub on_screen_keyboard: bool,
    pub screen_reader: bool,
    pub flash_reduction: bool,
    pub scrollbar_always: bool,
    pub larger_targets: bool,
}

impl Default for AccessibilitySettings {
    fn default() -> Self {
        Self {
            high_contrast: false,
            text_scale: 100,
            cursor_size: 24,
            underline_links: false,
            always_focus: true,
            focus_ring: 2,
            reduce_transparency: false,
            reduce_animations: false,
            sticky_keys: false,
            filter_keys: false,
            on_screen_keyboard: false,
            screen_reader: false,
            flash_reduction: false,
            scrollbar_always: false,
            larger_targets: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ShortcutsSettings {
    pub enabled: bool,
    pub repeat_keys: bool,
    pub wheel_switch: bool,
    pub ai_assistant: String,
    pub search: String,
    pub apps_menu: String,
    pub quick_settings: String,
    pub settings: String,
    pub files: String,
    pub terminal: String,
    pub calendar: String,
    pub notifications: String,
    pub show_desktop: String,
    pub next_workspace: String,
    pub prev_workspace: String,
    pub maximize: String,
    pub minimize: String,
    pub tile_left: String,
    pub tile_right: String,
    pub private_hotkey: String,
    pub clipboard: String,
    pub screenshot: String,
}

impl Default for ShortcutsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            repeat_keys: true,
            wheel_switch: false,
            ai_assistant: "Super+Space".to_owned(),
            search: "Ctrl+K".to_owned(),
            apps_menu: "Super+A".to_owned(),
            quick_settings: "Super+S".to_owned(),
            settings: "Super+I".to_owned(),
            files: "Super+E".to_owned(),
            terminal: "Ctrl+Alt+T".to_owned(),
            calendar: "Super+C".to_owned(),
            notifications: "Super+N".to_owned(),
            show_desktop: "Super+D".to_owned(),
            next_workspace: "Ctrl+Alt+Right".to_owned(),
            prev_workspace: "Ctrl+Alt+Left".to_owned(),
            maximize: "Super+Up".to_owned(),
            minimize: "Super+Down".to_owned(),
            tile_left: "Super+Left".to_owned(),
            tile_right: "Super+Right".to_owned(),
            private_hotkey: "Super+L".to_owned(),
            clipboard: "Super+V".to_owned(),
            screenshot: "PrintScreen".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WidgetSize {
    Small,
    #[default]
    Medium,
    Large,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WidgetsSettings {
    pub enabled: bool,
    pub snap_to_grid: bool,
    pub grid_size: i32,
    pub opacity: i32,
    pub monitor_enabled: bool,
    pub monitor_x: i32,
    pub monitor_y: i32,
    pub monitor_size: WidgetSize,
    pub monitor_cpu: bool,
    pub monitor_memory: bool,
    pub monitor_disk: bool,
    pub monitor_network: bool,
    pub monitor_refresh: i32,
    pub notes_enabled: bool,
    pub notes_text: String,
    pub notes_x: i32,
    pub notes_y: i32,
    pub notes_size: WidgetSize,
    pub calendar_enabled: bool,
    pub calendar_x: i32,
    pub calendar_y: i32,
    pub calendar_size: WidgetSize,
}

impl Default for WidgetsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            snap_to_grid: true,
            grid_size: 16,
            opacity: 90,
            monitor_enabled: false,
            monitor_x: 80,
            monitor_y: 46,
            monitor_size: WidgetSize::Medium,
            monitor_cpu: true,
            monitor_memory: true,
            monitor_disk: true,
            monitor_network: true,
            monitor_refresh: 2,
            notes_enabled: false,
            notes_text: "Заметка".to_owned(),
            notes_x: 80,
            notes_y: 72,
            notes_size: WidgetSize::Medium,
            calendar_enabled: false,
            calendar_x: 80,
            calendar_y: 15,
            calendar_size: WidgetSize::Medium,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PowerMode {
    Saver,
    #[default]
    Balanced,
    Performance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LidAction {
    #[default]
    Sleep,
    Hibernate,
    ShutDown,
    DoNothing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PowerButtonAction {
    #[default]
    Ask,
    Sleep,
    ShutDown,
    Restart,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PowerSettings {
    pub mode: PowerMode,
    pub saver_threshold: i32,
    pub saver_dim: bool,
    pub saver_pause_wallpaper: bool,
    pub saver_pause_widgets: bool,
    pub screen_off_min: i32,
    pub sleep_min: i32,
    pub hibernate_min: i32,
    pub lid_action: LidAction,
    pub power_button_action: PowerButtonAction,
    pub usb_suspend: bool,
    pub show_battery_percent: bool,
    pub charge_limit: i32,
    pub low_battery_notify: bool,
}

impl Default for PowerSettings {
    fn default() -> Self {
        Self {
            mode: PowerMode::Balanced,
            saver_threshold: 20,
            saver_dim: true,
            saver_pause_wallpaper: true,
            saver_pause_widgets: false,
            screen_off_min: 10,
            sleep_min: 15,
            hibernate_min: 0,
            lid_action: LidAction::Sleep,
            power_button_action: PowerButtonAction::Ask,
            usb_suspend: true,
            show_battery_percent: false,
            charge_limit: 100,
            low_battery_notify: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    #[default]
    Stable,
    Beta,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdatesSettings {
    pub channel: UpdateChannel,
    pub auto_check: bool,
    pub auto_download: bool,
    pub install_on_restart: bool,
    pub check_interval_days: i32,
    pub auto_backup: bool,
    pub beta_features: bool,
}

impl Default for UpdatesSettings {
    fn default() -> Self {
        Self {
            channel: UpdateChannel::Stable,
            auto_check: true,
            auto_download: true,
            install_on_restart: true,
            check_interval_days: 7,
            auto_backup: true,
            beta_features: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    #[default]
    Warn,
    Info,
    Debug,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AdvancedSettings {
    pub experimental: bool,
    pub fps_overlay: bool,
    pub layout_debug: bool,
    pub slow_animations: bool,
    pub log_level: LogLevel,
    pub simulate_offline: bool,
    pub simulate_low_battery: bool,
    pub hardware_acceleration: bool,
    pub disable_blur_low_power: bool,
    pub experimental_widgets: bool,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            experimental: false,
            fps_overlay: false,
            layout_debug: false,
            slow_animations: false,
            log_level: LogLevel::Warn,
            simulate_offline: false,
            simulate_low_battery: false,
            hardware_acceleration: true,
            disable_blur_low_power: true,
            experimental_widgets: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BackupSettings {
    pub auto_backup: bool,
    pub interval_days: i32,
    pub keep_copies: i32,
    pub include_wallpapers: bool,
    pub include_fonts: bool,
    pub include_icons: bool,
    pub encrypt: bool,
}

impl Default for BackupSettings {
    fn default() -> Self {
        Self {
            auto_backup: false,
            interval_days: 7,
            keep_copies: 3,
            include_wallpapers: true,
            include_fonts: true,
            include_icons: false,
            encrypt: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub version: u32,
    pub language: UiLang,
    pub region: RegionSettings,
    pub appearance: AppearanceSettings,
    pub desktop: DesktopSettings,
    pub taskbar: TaskbarSettings,
    pub sound: SoundSettings,
    pub display: DisplaySettings,
    pub notifications: NotificationSettings,
    pub date_time: DateTimeSettings,
    pub privacy: PrivacySettings,
    pub apps: AppsSettings,
    pub storage: StorageSettings,
    pub accessibility: AccessibilitySettings,
    pub shortcuts: ShortcutsSettings,
    pub widgets: WidgetsSettings,
    pub power: PowerSettings,
    pub updates: UpdatesSettings,
    pub advanced: AdvancedSettings,
    pub backup: BackupSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            language: UiLang::default(),
            region: RegionSettings::default(),
            appearance: AppearanceSettings::default(),
            desktop: DesktopSettings::default(),
            taskbar: TaskbarSettings::default(),
            sound: SoundSettings::default(),
            display: DisplaySettings::default(),
            notifications: NotificationSettings::default(),
            date_time: DateTimeSettings::default(),
            privacy: PrivacySettings::default(),
            apps: AppsSettings::default(),
            storage: StorageSettings::default(),
            accessibility: AccessibilitySettings::default(),
            shortcuts: ShortcutsSettings::default(),
            widgets: WidgetsSettings::default(),
            power: PowerSettings::default(),
            updates: UpdatesSettings::default(),
            advanced: AdvancedSettings::default(),
            backup: BackupSettings::default(),
        }
    }
}

fn bool_of(map: Option<&Map<String, Value>>, key: &str, fallback: bool) -> bool {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(fallback)
}

fn num_of(map: Option<&Map<String, Value>>, key: &str, fallback: i32, min: i32, max: i32) -> i32 {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite())
        .map_or(fallback, |v| {
            (v.round() as i64).clamp(i64::from(min), i64::from(max)) as i32
        })
}

fn enum_of<T: DeserializeOwned + Default>(map: Option<&Map<String, Value>>, key: &str) -> T {
    map.and_then(|m| m.get(key))
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default()
}

fn enum_or<T: DeserializeOwned>(map: Option<&Map<String, Value>>, key: &str, fallback: T) -> T {
    map.and_then(|m| m.get(key))
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or(fallback)
}

fn pick_i32(map: Option<&Map<String, Value>>, key: &str, allowed: &[i32], fallback: i32) -> i32 {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_f64)
        .map(|v| v.round() as i64)
        .and_then(|v| i32::try_from(v).ok())
        .filter(|v| allowed.contains(v))
        .unwrap_or(fallback)
}

fn text_of(map: Option<&Map<String, Value>>, key: &str) -> String {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_str)
        .map(|s| s.chars().take(160).collect())
        .unwrap_or_default()
}

fn hex_of(map: Option<&Map<String, Value>>, key: &str, fallback: &str) -> String {
    let Some(raw) = map.and_then(|m| m.get(key)).and_then(Value::as_str) else {
        return fallback.to_owned();
    };
    let value = raw.trim();
    let valid = (value.len() == 4 || value.len() == 7)
        && value.starts_with('#')
        && value[1..].chars().all(|c| c.is_ascii_hexdigit());
    if valid {
        value.to_ascii_lowercase()
    } else {
        fallback.to_owned()
    }
}

fn time_of(map: Option<&Map<String, Value>>, key: &str, fallback: &str) -> String {
    let Some(raw) = map.and_then(|m| m.get(key)).and_then(Value::as_str) else {
        return fallback.to_owned();
    };
    let mut parts = raw.trim().split(':');
    let (Some(h), Some(m), None) = (parts.next(), parts.next(), parts.next()) else {
        return fallback.to_owned();
    };
    let (Ok(h), Ok(m)) = (h.parse::<u32>(), m.parse::<u32>()) else {
        return fallback.to_owned();
    };
    if h < 24 && m < 60 {
        format!("{h:02}:{m:02}")
    } else {
        fallback.to_owned()
    }
}

fn text_or(map: Option<&Map<String, Value>>, key: &str, fallback: &str) -> String {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_str)
        .map(|raw| raw.chars().take(160).collect::<String>())
        .filter(|raw| !raw.trim().is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

fn shortcut_of(map: Option<&Map<String, Value>>, key: &str, fallback: &str) -> String {
    let Some(raw) = map.and_then(|m| m.get(key)).and_then(Value::as_str) else {
        return fallback.to_owned();
    };
    let value: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '+' | '-' | ' ' | '_'))
        .take(32)
        .collect();
    if value.is_empty() {
        fallback.to_owned()
    } else {
        value
    }
}

fn timezone_of(map: Option<&Map<String, Value>>, key: &str) -> String {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_str)
        .filter(|id| id.is_empty() || CITIES.iter().any(|c| c.id == *id))
        .unwrap_or_default()
        .to_owned()
}

fn ntp_of(map: Option<&Map<String, Value>>, key: &str, fallback: &str) -> String {
    let Some(raw) = map.and_then(|m| m.get(key)).and_then(Value::as_str) else {
        return fallback.to_owned();
    };
    let value: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '_'))
        .take(60)
        .collect();
    if value.is_empty() {
        fallback.to_owned()
    } else {
        value
    }
}

fn list_of(map: Option<&Map<String, Value>>, key: &str, fallback: &[String]) -> Vec<String> {
    let Some(items) = map.and_then(|m| m.get(key)).and_then(Value::as_array) else {
        return fallback.to_vec();
    };
    let mut out: Vec<String> = Vec::new();
    for item in items {
        if let Some(s) = item.as_str() {
            if !out.iter().any(|existing| existing == s) {
                out.push(s.to_owned());
            }
        }
    }
    out
}

fn taskbar_from_map(tb: Option<&Map<String, Value>>) -> TaskbarSettings {
    let d = TaskbarSettings::default();
    TaskbarSettings {
        preset: enum_of(tb, "preset"),
        position: enum_of(tb, "position"),
        size: num_of(tb, "size", d.size, 32, 64),
        start_icon: enum_of(tb, "startIcon"),
        show_start: bool_of(tb, "showStart", d.show_start),
        show_search: bool_of(tb, "showSearch", d.show_search),
        show_tray: bool_of(tb, "showTray", d.show_tray),
        show_network: bool_of(tb, "showNetwork", d.show_network),
        show_volume: bool_of(tb, "showVolume", d.show_volume),
        show_battery: bool_of(tb, "showBattery", d.show_battery),
        show_quick: bool_of(tb, "showQuick", d.show_quick),
        show_notifications: bool_of(tb, "showNotifications", d.show_notifications),
        show_clock: bool_of(tb, "showClock", d.show_clock),
        show_date: bool_of(tb, "showDate", d.show_date),
        seconds: bool_of(tb, "seconds", d.seconds),
        glass: bool_of(tb, "glass", d.glass),
        border: bool_of(tb, "border", d.border),
        apps_placement: enum_of(tb, "appsPlacement"),
        dock_position: enum_or(tb, "dockPosition", d.dock_position),
        dock_align: enum_of(tb, "dockAlign"),
        clock_anchor: enum_of(tb, "clockAnchor"),
        clock_x: num_of(tb, "clockX", d.clock_x, 0, 100),
        clock_y: num_of(tb, "clockY", d.clock_y, 0, 100),
        clock_size: num_of(tb, "clockSize", d.clock_size, 12, 48),
        clock_card: bool_of(tb, "clockCard", d.clock_card),
        auto_hide: bool_of(tb, "autoHide", d.auto_hide),
        floating: bool_of(tb, "floating", d.floating),
        margin: num_of(tb, "margin", d.margin, 0, 24),
        radius: num_of(tb, "radius", d.radius, 0, 28),
        opacity: num_of(tb, "opacity", d.opacity, 20, 100),
        saturation: num_of(tb, "saturation", d.saturation, 50, 150),
        app_icon_size: num_of(tb, "appIconSize", d.app_icon_size, 14, 36),
        start_label: bool_of(tb, "startLabel", d.start_label),
        tray_icon_size: num_of(tb, "trayIconSize", d.tray_icon_size, 12, 26),
        tray_hidden_icons: bool_of(tb, "trayHiddenIcons", d.tray_hidden_icons),
        dock_magnify: bool_of(tb, "dockMagnify", d.dock_magnify),
        dock_hover_scale: num_of(tb, "dockHoverScale", d.dock_hover_scale, 100, 150),
        dock_gap: num_of(tb, "dockGap", d.dock_gap, 4, 24),
        dock_radius: num_of(tb, "dockRadius", d.dock_radius, 0, 36),
        dock_opacity: num_of(tb, "dockOpacity", d.dock_opacity, 20, 100),
        app_indicator: enum_of(tb, "appIndicator"),
        show_workspace_switch: bool_of(tb, "showWorkspaceSwitch", d.show_workspace_switch),
        show_task_list: bool_of(tb, "showTaskList", d.show_task_list),
        show_desktop_button: bool_of(tb, "showDesktopButton", d.show_desktop_button),
    }
}

/// Санитизация только секции `taskbar` (используется мостом RustonOS,
/// когда оболочка присылает частичное обновление панели задач).
#[must_use]
pub fn sanitize_taskbar(raw: Option<&Value>) -> TaskbarSettings {
    taskbar_from_map(raw.and_then(Value::as_object))
}

/// Приводит произвольный JSON к валидным настройкам: неизвестные поля
/// отбрасываются, числа зажимаются, перечисления проверяются по списку.
#[must_use]
pub fn sanitize(raw: &Value) -> Settings {
    let default = Settings::default();
    let Some(root) = raw.as_object() else {
        return default;
    };
    let sec = |key: &str| root.get(key).and_then(Value::as_object);

    let a = sec("appearance");
    let desk = sec("desktop");
    let tb = sec("taskbar");
    let snd = sec("sound");
    let dsp = sec("display");
    let ntf = sec("notifications");
    let dt = sec("dateTime");
    let prv = sec("privacy");
    let apps = sec("apps");
    let reg = sec("region");
    let sto = sec("storage");
    let a11y = sec("accessibility");
    let sc = sec("shortcuts");
    let wid = sec("widgets");
    let pwr = sec("power");
    let upd = sec("updates");
    let adv = sec("advanced");
    let bak = sec("backup");

    let da = AppearanceSettings::default();
    let dd = DesktopSettings::default();
    let ds = SoundSettings::default();
    let ddisp = DisplaySettings::default();
    let dn = NotificationSettings::default();
    let ddt = DateTimeSettings::default();
    let dp = PrivacySettings::default();
    let dapps = AppsSettings::default();
    let dsto = StorageSettings::default();
    let da11y = AccessibilitySettings::default();
    let dsc = ShortcutsSettings::default();
    let dwid = WidgetsSettings::default();
    let dpwr = PowerSettings::default();
    let dupd = UpdatesSettings::default();
    let dadv = AdvancedSettings::default();
    let dbak = BackupSettings::default();

    let country = reg
        .and_then(|m| m.get("country"))
        .and_then(Value::as_str)
        .filter(|code| COUNTRIES.iter().any(|c| c.code == *code))
        .unwrap_or_default()
        .to_owned();
    let city = reg
        .and_then(|m| m.get("city"))
        .and_then(Value::as_str)
        .filter(|id| CITIES.iter().any(|c| c.id == *id && c.country == country))
        .unwrap_or_default()
        .to_owned();

    let language = root
        .get("language")
        .and_then(|v| serde_json::from_value::<UiLang>(v.clone()).ok())
        .unwrap_or_default();
    debug_assert!(LANGUAGES.iter().any(|l| l.code == language.code()));

    Settings {
        version: 1,
        language,
        region: RegionSettings { country, city },
        appearance: AppearanceSettings {
            theme: enum_of(a, "theme"),
            accent: num_of(a, "accent", i32::from(da.accent), 0, 2) as u8,
            wallpaper: num_of(a, "wallpaper", i32::from(da.wallpaper), 0, 2) as u8,
            custom_wallpaper: bool_of(a, "customWallpaper", da.custom_wallpaper),
            live_wallpaper: bool_of(a, "liveWallpaper", da.live_wallpaper),
            icon_size: num_of(a, "iconSize", da.icon_size, 36, 60),
            reduce_motion: bool_of(a, "reduceMotion", da.reduce_motion),
            font_family: enum_of(a, "fontFamily"),
            custom_font_name: text_of(a, "customFontName"),
            font_scale: num_of(a, "fontScale", da.font_scale, 90, 120),
            letter_spacing: enum_of(a, "letterSpacing"),
            glass: bool_of(a, "glass", da.glass),
            compact: bool_of(a, "compact", da.compact),
            accent_mode: enum_of(a, "accentMode"),
            accent_custom: hex_of(a, "accentCustom", &da.accent_custom),
            wallpaper_fit: enum_of(a, "wallpaperFit"),
            wallpaper_dim: num_of(a, "wallpaperDim", da.wallpaper_dim, 0, 70),
            wallpaper_blur: num_of(a, "wallpaperBlur", da.wallpaper_blur, 0, 20),
            wallpaper_vignette: num_of(a, "wallpaperVignette", da.wallpaper_vignette, 0, 80),
            wallpaper_slideshow: bool_of(a, "wallpaperSlideshow", da.wallpaper_slideshow),
            wallpaper_interval: pick_i32(
                a,
                "wallpaperInterval",
                &[5, 15, 30, 60, 180],
                da.wallpaper_interval,
            ),
            icon_shape: enum_of(a, "iconShape"),
            radius: num_of(a, "radius", da.radius, 0, 28),
            blur: num_of(a, "blur", da.blur, 0, 40),
            opacity: num_of(a, "opacity", da.opacity, 40, 100),
            density: enum_of(a, "density"),
            animation_speed: num_of(a, "animationSpeed", da.animation_speed, 50, 200),
            window_open_style: enum_of(a, "windowOpenStyle"),
            inactive_opacity: num_of(a, "inactiveOpacity", da.inactive_opacity, 30, 100),
            titlebar_style: enum_of(a, "titlebarStyle"),
            titlebar_buttons: enum_of(a, "titlebarButtons"),
        },
        desktop: DesktopSettings {
            workspaces: num_of(desk, "workspaces", dd.workspaces, 1, 6),
            show_shortcuts: bool_of(desk, "showShortcuts", dd.show_shortcuts),
            double_click_title: enum_of(desk, "doubleClickTitle"),
            remember_windows: bool_of(desk, "rememberWindows", dd.remember_windows),
            window_animations: bool_of(desk, "windowAnimations", dd.window_animations),
            shortcut_side: enum_of(desk, "shortcutSide"),
            shortcuts_single_click: bool_of(
                desk,
                "shortcutsSingleClick",
                dd.shortcuts_single_click,
            ),
            focus_follows_mouse: bool_of(desk, "focusFollowsMouse", dd.focus_follows_mouse),
            scroll_switch: bool_of(desk, "scrollSwitch", dd.scroll_switch),
            edge_snap: bool_of(desk, "edgeSnap", dd.edge_snap),
            hot_corners: bool_of(desk, "hotCorners", dd.hot_corners),
            hot_corner_tl: enum_of(desk, "hotCornerTL"),
            hot_corner_tr: enum_of(desk, "hotCornerTR"),
            hot_corner_bl: enum_of(desk, "hotCornerBL"),
            hot_corner_br: enum_of(desk, "hotCornerBR"),
        },
        taskbar: taskbar_from_map(tb),
        sound: SoundSettings {
            volume: num_of(snd, "volume", ds.volume, 0, 100),
            muted: bool_of(snd, "muted", ds.muted),
            ui_sounds: bool_of(snd, "uiSounds", ds.ui_sounds),
            ui_volume: num_of(snd, "uiVolume", ds.ui_volume, 0, 100),
            balance: num_of(snd, "balance", ds.balance, 0, 100),
            mono: bool_of(snd, "mono", ds.mono),
            output_device: text_of(snd, "outputDevice"),
            input_device: text_of(snd, "inputDevice"),
            mic_gain: num_of(snd, "micGain", ds.mic_gain, 0, 100),
            noise_suppression: bool_of(snd, "noiseSuppression", ds.noise_suppression),
            spatial_audio: bool_of(snd, "spatialAudio", ds.spatial_audio),
            equalizer: enum_of(snd, "equalizer"),
            bass_boost: num_of(snd, "bassBoost", ds.bass_boost, 0, 12),
            normalization: bool_of(snd, "normalization", ds.normalization),
            startup_sound: bool_of(snd, "startupSound", ds.startup_sound),
            shutdown_sound: bool_of(snd, "shutdownSound", ds.shutdown_sound),
            sound_theme: enum_of(snd, "soundTheme"),
            ducking: bool_of(snd, "ducking", ds.ducking),
            media_keys: bool_of(snd, "mediaKeys", ds.media_keys),
            remember_volume: bool_of(snd, "rememberVolume", ds.remember_volume),
            autoplay_media: bool_of(snd, "autoplayMedia", ds.autoplay_media),
        },
        display: DisplaySettings {
            brightness: num_of(dsp, "brightness", ddisp.brightness, 20, 100),
            night_light: bool_of(dsp, "nightLight", ddisp.night_light),
            night_warmth: num_of(dsp, "nightWarmth", ddisp.night_warmth, 10, 40),
            night_schedule: bool_of(dsp, "nightSchedule", ddisp.night_schedule),
            night_start: time_of(dsp, "nightStart", &ddisp.night_start),
            night_end: time_of(dsp, "nightEnd", &ddisp.night_end),
            contrast: num_of(dsp, "contrast", ddisp.contrast, 50, 150),
            saturation: num_of(dsp, "saturation", ddisp.saturation, 0, 150),
            gamma: num_of(dsp, "gamma", ddisp.gamma, 60, 140),
            color_filter: enum_of(dsp, "colorFilter"),
            scale: pick_i32(dsp, "scale", &[100, 125, 150, 175, 200], ddisp.scale),
            refresh_rate: pick_i32(
                dsp,
                "refreshRate",
                &[60, 90, 120, 144, 165, 240],
                ddisp.refresh_rate,
            ),
            hdr: bool_of(dsp, "hdr", ddisp.hdr),
            adaptive_brightness: bool_of(dsp, "adaptiveBrightness", ddisp.adaptive_brightness),
            monitor_layout: enum_of(dsp, "monitorLayout"),
            screensaver: bool_of(dsp, "screensaver", ddisp.screensaver),
            screensaver_timeout: pick_i32(
                dsp,
                "screensaverTimeout",
                &[1, 5, 10, 15, 30, 60],
                ddisp.screensaver_timeout,
            ),
            screensaver_style: enum_of(dsp, "screensaverStyle"),
        },
        notifications: NotificationSettings {
            toasts: bool_of(ntf, "toasts", dn.toasts),
            sound: bool_of(ntf, "sound", dn.sound),
            dnd: bool_of(ntf, "dnd", dn.dnd),
            history_limit: pick_i32(ntf, "historyLimit", &[10, 50, 100], dn.history_limit),
            toast_duration: pick_i32(
                ntf,
                "toastDuration",
                &[1, 2, 3, 4, 5, 6, 8, 10, 15],
                dn.toast_duration,
            ),
            badge: bool_of(ntf, "badge", dn.badge),
            position: enum_of(ntf, "position"),
            opacity: num_of(ntf, "opacity", dn.opacity, 40, 100),
            animation: enum_of(ntf, "animation"),
            show_preview: bool_of(ntf, "showPreview", dn.show_preview),
            group: bool_of(ntf, "group", dn.group),
            fullscreen_dnd: bool_of(ntf, "fullscreenDnd", dn.fullscreen_dnd),
            dnd_schedule: bool_of(ntf, "dndSchedule", dn.dnd_schedule),
            dnd_start: time_of(ntf, "dndStart", &dn.dnd_start),
            dnd_end: time_of(ntf, "dndEnd", &dn.dnd_end),
            snooze: pick_i32(ntf, "snooze", &[5, 10, 15, 30], dn.snooze),
            repeat: bool_of(ntf, "repeat", dn.repeat),
            clear_on_exit: bool_of(ntf, "clearOnExit", dn.clear_on_exit),
            badge_style: enum_of(ntf, "badgeStyle"),
        },
        date_time: DateTimeSettings {
            format: enum_of(dt, "format"),
            seconds: bool_of(dt, "seconds", ddt.seconds),
            first_day: enum_of(dt, "firstDay"),
            date_format: enum_of(dt, "dateFormat"),
            panel_clock: enum_of(dt, "panelClock"),
            ntp: bool_of(dt, "ntp", ddt.ntp),
            timezone_override: timezone_of(dt, "timezoneOverride"),
            show_week_numbers: bool_of(dt, "showWeekNumbers", ddt.show_week_numbers),
            first_view: enum_of(dt, "firstView"),
            ntp_server: ntp_of(dt, "ntpServer", &ddt.ntp_server),
            show_holidays: bool_of(dt, "showHolidays", ddt.show_holidays),
            date_custom: text_of(dt, "dateCustom"),
        },
        privacy: PrivacySettings {
            clipboard_history: bool_of(prv, "clipboardHistory", dp.clipboard_history),
            clipboard_limit: pick_i32(prv, "clipboardLimit", &[20, 40, 80], dp.clipboard_limit),
            clear_clipboard_on_exit: bool_of(
                prv,
                "clearClipboardOnExit",
                dp.clear_clipboard_on_exit,
            ),
            telemetry_usage: bool_of(prv, "telemetryUsage", dp.telemetry_usage),
            telemetry_crash: bool_of(prv, "telemetryCrash", dp.telemetry_crash),
            personalized: bool_of(prv, "personalized", dp.personalized),
            search_history: bool_of(prv, "searchHistory", dp.search_history),
            recent_documents: bool_of(prv, "recentDocuments", dp.recent_documents),
            recent_apps: bool_of(prv, "recentApps", dp.recent_apps),
            private_hotkey: bool_of(prv, "privateHotkey", dp.private_hotkey),
            clipboard_clear_seconds: pick_i32(
                prv,
                "clipboardClearSeconds",
                &[0, 10, 30, 60, 300],
                dp.clipboard_clear_seconds,
            ),
            clipboard_images: bool_of(prv, "clipboardImages", dp.clipboard_images),
            clipboard_max_kb: pick_i32(
                prv,
                "clipboardMaxKb",
                &[100, 500, 1000, 5000],
                dp.clipboard_max_kb,
            ),
            camera_access: bool_of(prv, "cameraAccess", dp.camera_access),
            microphone_access: bool_of(prv, "microphoneAccess", dp.microphone_access),
            location_access: bool_of(prv, "locationAccess", dp.location_access),
            notifications_access: bool_of(prv, "notificationsAccess", dp.notifications_access),
            clear_browser_data_on_exit: bool_of(
                prv,
                "clearBrowserDataOnExit",
                dp.clear_browser_data_on_exit,
            ),
        },
        apps: AppsSettings {
            disabled: list_of(apps, "disabled", &dapps.disabled),
            removed: list_of(apps, "removed", &dapps.removed),
            autostart: list_of(apps, "autostart", &dapps.autostart),
            minimize_on_autostart: bool_of(
                apps,
                "minimizeOnAutostart",
                dapps.minimize_on_autostart,
            ),
            start_delay_ms: num_of(apps, "startDelayMs", dapps.start_delay_ms, 0, 10_000),
            restore_session: bool_of(apps, "restoreSession", dapps.restore_session),
            recent_limit: pick_i32(apps, "recentLimit", &[3, 6, 9, 12], dapps.recent_limit),
            default_browser: text_or(apps, "defaultBrowser", &dapps.default_browser),
            default_files: text_or(apps, "defaultFiles", &dapps.default_files),
            default_terminal: text_or(apps, "defaultTerminal", &dapps.default_terminal),
            default_editor: text_or(apps, "defaultEditor", &dapps.default_editor),
            default_viewer: text_or(apps, "defaultViewer", &dapps.default_viewer),
            default_music: text_or(apps, "defaultMusic", &dapps.default_music),
        },
        storage: StorageSettings {
            show_hidden: bool_of(sto, "showHidden", dsto.show_hidden),
            show_extensions: bool_of(sto, "showExtensions", dsto.show_extensions),
            file_view: enum_of(sto, "fileView"),
            sort_by: enum_of(sto, "sortBy"),
            folders_first: bool_of(sto, "foldersFirst", dsto.folders_first),
            quick_access: bool_of(sto, "quickAccess", dsto.quick_access),
            trash_enabled: bool_of(sto, "trashEnabled", dsto.trash_enabled),
            trash_auto_empty_days: pick_i32(
                sto,
                "trashAutoEmptyDays",
                &[0, 7, 14, 30, 90],
                dsto.trash_auto_empty_days,
            ),
            trash_max_mb: pick_i32(
                sto,
                "trashMaxMb",
                &[250, 500, 1000, 5000],
                dsto.trash_max_mb,
            ),
            trash_confirm: bool_of(sto, "trashConfirm", dsto.trash_confirm),
            recent_documents_limit: pick_i32(
                sto,
                "recentDocumentsLimit",
                &[5, 10, 20, 50],
                dsto.recent_documents_limit,
            ),
            recent_in_search: bool_of(sto, "recentInSearch", dsto.recent_in_search),
            downloads_name: text_or(sto, "downloadsName", &dsto.downloads_name),
            documents_name: text_or(sto, "documentsName", &dsto.documents_name),
        },
        accessibility: AccessibilitySettings {
            high_contrast: bool_of(a11y, "highContrast", da11y.high_contrast),
            text_scale: num_of(a11y, "textScale", da11y.text_scale, 90, 150),
            cursor_size: num_of(a11y, "cursorSize", da11y.cursor_size, 16, 40),
            underline_links: bool_of(a11y, "underlineLinks", da11y.underline_links),
            always_focus: bool_of(a11y, "alwaysFocus", da11y.always_focus),
            focus_ring: num_of(a11y, "focusRing", da11y.focus_ring, 1, 4),
            reduce_transparency: bool_of(a11y, "reduceTransparency", da11y.reduce_transparency),
            reduce_animations: bool_of(a11y, "reduceAnimations", da11y.reduce_animations),
            sticky_keys: bool_of(a11y, "stickyKeys", da11y.sticky_keys),
            filter_keys: bool_of(a11y, "filterKeys", da11y.filter_keys),
            on_screen_keyboard: bool_of(a11y, "onScreenKeyboard", da11y.on_screen_keyboard),
            screen_reader: bool_of(a11y, "screenReader", da11y.screen_reader),
            flash_reduction: bool_of(a11y, "flashReduction", da11y.flash_reduction),
            scrollbar_always: bool_of(a11y, "scrollbarAlways", da11y.scrollbar_always),
            larger_targets: bool_of(a11y, "largerTargets", da11y.larger_targets),
        },
        shortcuts: ShortcutsSettings {
            enabled: bool_of(sc, "enabled", dsc.enabled),
            repeat_keys: bool_of(sc, "repeatKeys", dsc.repeat_keys),
            wheel_switch: bool_of(sc, "wheelSwitch", dsc.wheel_switch),
            ai_assistant: shortcut_of(sc, "aiAssistant", &dsc.ai_assistant),
            search: shortcut_of(sc, "search", &dsc.search),
            apps_menu: shortcut_of(sc, "appsMenu", &dsc.apps_menu),
            quick_settings: shortcut_of(sc, "quickSettings", &dsc.quick_settings),
            settings: shortcut_of(sc, "settings", &dsc.settings),
            files: shortcut_of(sc, "files", &dsc.files),
            terminal: shortcut_of(sc, "terminal", &dsc.terminal),
            calendar: shortcut_of(sc, "calendar", &dsc.calendar),
            notifications: shortcut_of(sc, "notifications", &dsc.notifications),
            show_desktop: shortcut_of(sc, "showDesktop", &dsc.show_desktop),
            next_workspace: shortcut_of(sc, "nextWorkspace", &dsc.next_workspace),
            prev_workspace: shortcut_of(sc, "prevWorkspace", &dsc.prev_workspace),
            maximize: shortcut_of(sc, "maximize", &dsc.maximize),
            minimize: shortcut_of(sc, "minimize", &dsc.minimize),
            tile_left: shortcut_of(sc, "tileLeft", &dsc.tile_left),
            tile_right: shortcut_of(sc, "tileRight", &dsc.tile_right),
            private_hotkey: shortcut_of(sc, "privateHotkey", &dsc.private_hotkey),
            clipboard: shortcut_of(sc, "clipboard", &dsc.clipboard),
            screenshot: shortcut_of(sc, "screenshot", &dsc.screenshot),
        },
        widgets: WidgetsSettings {
            enabled: bool_of(wid, "enabled", dwid.enabled),
            snap_to_grid: bool_of(wid, "snapToGrid", dwid.snap_to_grid),
            grid_size: num_of(wid, "gridSize", dwid.grid_size, 8, 64),
            opacity: num_of(wid, "opacity", dwid.opacity, 30, 100),
            monitor_enabled: bool_of(wid, "monitorEnabled", dwid.monitor_enabled),
            monitor_x: num_of(wid, "monitorX", dwid.monitor_x, 0, 100),
            monitor_y: num_of(wid, "monitorY", dwid.monitor_y, 0, 100),
            monitor_size: enum_of(wid, "monitorSize"),
            monitor_cpu: bool_of(wid, "monitorCpu", dwid.monitor_cpu),
            monitor_memory: bool_of(wid, "monitorMemory", dwid.monitor_memory),
            monitor_disk: bool_of(wid, "monitorDisk", dwid.monitor_disk),
            monitor_network: bool_of(wid, "monitorNetwork", dwid.monitor_network),
            monitor_refresh: pick_i32(wid, "monitorRefresh", &[1, 2, 5], dwid.monitor_refresh),
            notes_enabled: bool_of(wid, "notesEnabled", dwid.notes_enabled),
            notes_text: text_or(wid, "notesText", &dwid.notes_text),
            notes_x: num_of(wid, "notesX", dwid.notes_x, 0, 100),
            notes_y: num_of(wid, "notesY", dwid.notes_y, 0, 100),
            notes_size: enum_of(wid, "notesSize"),
            calendar_enabled: bool_of(wid, "calendarEnabled", dwid.calendar_enabled),
            calendar_x: num_of(wid, "calendarX", dwid.calendar_x, 0, 100),
            calendar_y: num_of(wid, "calendarY", dwid.calendar_y, 0, 100),
            calendar_size: enum_of(wid, "calendarSize"),
        },
        power: PowerSettings {
            mode: enum_of(pwr, "mode"),
            saver_threshold: num_of(pwr, "saverThreshold", dpwr.saver_threshold, 5, 50),
            saver_dim: bool_of(pwr, "saverDim", dpwr.saver_dim),
            saver_pause_wallpaper: bool_of(pwr, "saverPauseWallpaper", dpwr.saver_pause_wallpaper),
            saver_pause_widgets: bool_of(pwr, "saverPauseWidgets", dpwr.saver_pause_widgets),
            screen_off_min: pick_i32(
                pwr,
                "screenOffMin",
                &[1, 2, 5, 10, 15, 30],
                dpwr.screen_off_min,
            ),
            sleep_min: pick_i32(pwr, "sleepMin", &[2, 5, 10, 15, 30, 60], dpwr.sleep_min),
            hibernate_min: pick_i32(pwr, "hibernateMin", &[0, 30, 60, 120], dpwr.hibernate_min),
            lid_action: enum_of(pwr, "lidAction"),
            power_button_action: enum_of(pwr, "powerButtonAction"),
            usb_suspend: bool_of(pwr, "usbSuspend", dpwr.usb_suspend),
            show_battery_percent: bool_of(pwr, "showBatteryPercent", dpwr.show_battery_percent),
            charge_limit: pick_i32(pwr, "chargeLimit", &[60, 80, 100], dpwr.charge_limit),
            low_battery_notify: bool_of(pwr, "lowBatteryNotify", dpwr.low_battery_notify),
        },
        updates: UpdatesSettings {
            channel: enum_of(upd, "channel"),
            auto_check: bool_of(upd, "autoCheck", dupd.auto_check),
            auto_download: bool_of(upd, "autoDownload", dupd.auto_download),
            install_on_restart: bool_of(upd, "installOnRestart", dupd.install_on_restart),
            check_interval_days: pick_i32(
                upd,
                "checkIntervalDays",
                &[1, 7, 14, 30],
                dupd.check_interval_days,
            ),
            auto_backup: bool_of(upd, "autoBackup", dupd.auto_backup),
            beta_features: bool_of(upd, "betaFeatures", dupd.beta_features),
        },
        advanced: AdvancedSettings {
            experimental: bool_of(adv, "experimental", dadv.experimental),
            fps_overlay: bool_of(adv, "fpsOverlay", dadv.fps_overlay),
            layout_debug: bool_of(adv, "layoutDebug", dadv.layout_debug),
            slow_animations: bool_of(adv, "slowAnimations", dadv.slow_animations),
            log_level: enum_of(adv, "logLevel"),
            simulate_offline: bool_of(adv, "simulateOffline", dadv.simulate_offline),
            simulate_low_battery: bool_of(adv, "simulateLowBattery", dadv.simulate_low_battery),
            hardware_acceleration: bool_of(adv, "hardwareAcceleration", dadv.hardware_acceleration),
            disable_blur_low_power: bool_of(
                adv,
                "disableBlurLowPower",
                dadv.disable_blur_low_power,
            ),
            experimental_widgets: bool_of(adv, "experimentalWidgets", dadv.experimental_widgets),
        },
        backup: BackupSettings {
            auto_backup: bool_of(bak, "autoBackup", dbak.auto_backup),
            interval_days: pick_i32(bak, "intervalDays", &[1, 7, 30], dbak.interval_days),
            keep_copies: pick_i32(bak, "keepCopies", &[1, 3, 5, 10], dbak.keep_copies),
            include_wallpapers: bool_of(bak, "includeWallpapers", dbak.include_wallpapers),
            include_fonts: bool_of(bak, "includeFonts", dbak.include_fonts),
            include_icons: bool_of(bak, "includeIcons", dbak.include_icons),
            encrypt: bool_of(bak, "encrypt", dbak.encrypt),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn defaults_match_product_spec() {
        let d = Settings::default();
        assert_eq!(d.version, 1);
        assert_eq!(d.language, UiLang::Ru);
        assert_eq!(d.appearance.theme, Theme::Dark);
        assert!(d.appearance.live_wallpaper);
        assert_eq!(d.appearance.font_scale, 100);
        assert_eq!(d.sound.volume, 65);
        assert_eq!(d.display.brightness, 100);
        assert_eq!(d.apps.autostart, vec!["qwark".to_owned()]);
        assert!(d.apps.disabled.is_empty());
        assert_eq!(d.date_time.format, ClockFormat::H24);
        assert_eq!(d.privacy.clipboard_limit, 80);
        assert_eq!(d.taskbar.preset, TaskbarPreset::Ruston);
        assert_eq!(d.taskbar.position, TaskbarPosition::Top);
        assert_eq!(d.taskbar.size, 40);
        assert_eq!(d.taskbar.start_icon, StartIcon::Crab);
        assert!(d.taskbar.show_tray && d.taskbar.show_clock && d.taskbar.show_date);
        assert!(!d.taskbar.seconds);
        assert_eq!(d.taskbar.apps_placement, AppsPlacement::Dock);
        assert_eq!(d.taskbar.dock_position, TaskbarPosition::Bottom);
        assert_eq!(d.taskbar.dock_align, DockAlign::Center);
        assert_eq!(d.taskbar.clock_anchor, ClockAnchor::Taskbar);
        assert_eq!(d.taskbar.clock_x, 50);
        assert_eq!(d.taskbar.clock_y, 12);
        assert_eq!(d.taskbar.clock_size, 16);
        assert!(!d.taskbar.clock_card);
        assert_eq!(
            TaskbarSettings::preset(TaskbarPreset::Windows).position,
            TaskbarPosition::Bottom
        );
        assert_eq!(
            TaskbarSettings::preset(TaskbarPreset::Windows).apps_placement,
            AppsPlacement::Taskbar
        );
        assert_eq!(
            TaskbarSettings::preset(TaskbarPreset::Dock).position,
            TaskbarPosition::Left
        );
        assert_eq!(
            TaskbarSettings::preset(TaskbarPreset::Dock).dock_position,
            TaskbarPosition::Right
        );
        assert_eq!(
            TaskbarSettings::preset(TaskbarPreset::Compact).start_icon,
            StartIcon::Gear
        );
    }

    #[test]
    fn taskbar_sanitize_clamps_and_keeps_toggles() {
        let s = sanitize(&json!({
            "taskbar": {
                "preset": "windows",
                "position": "left",
                "size": 999,
                "startIcon": "rocket",
                "showStart": false,
                "showTray": false,
                "showClock": "no",
                "seconds": true,
                "glass": false,
                "border": false,
                "appsPlacement": "taskbar",
                "dockPosition": "top",
                "dockAlign": "end",
                "clockAnchor": "free",
                "clockX": 999,
                "clockY": -5,
                "clockSize": 100,
                "clockCard": true,
                "unknown": 1
            }
        }));
        assert_eq!(s.taskbar.apps_placement, AppsPlacement::Taskbar);
        assert_eq!(s.taskbar.dock_position, TaskbarPosition::Top);
        assert_eq!(s.taskbar.dock_align, DockAlign::End);
        assert_eq!(s.taskbar.clock_anchor, ClockAnchor::Free);
        assert_eq!(s.taskbar.clock_x, 100);
        assert_eq!(s.taskbar.clock_y, 0);
        assert_eq!(s.taskbar.clock_size, 48);
        assert!(s.taskbar.clock_card);
        assert_eq!(s.taskbar.clock_size, 48);
        assert!(s.taskbar.clock_card);
        assert_eq!(s.taskbar.preset, TaskbarPreset::Windows);
        assert_eq!(s.taskbar.position, TaskbarPosition::Left);
        assert_eq!(s.taskbar.size, 64);
        assert_eq!(s.taskbar.start_icon, StartIcon::Crab);
        assert!(!s.taskbar.show_start);
        assert!(!s.taskbar.show_tray);
        assert!(s.taskbar.show_clock);
        assert!(s.taskbar.seconds);
        assert!(!s.taskbar.glass && !s.taskbar.border);

        let partial = sanitize_taskbar(Some(&json!({ "position": "right", "size": 10 })));
        assert_eq!(partial.position, TaskbarPosition::Right);
        assert_eq!(partial.size, 32);
        assert_eq!(partial.preset, TaskbarPreset::Ruston);
        assert_eq!(sanitize_taskbar(None), TaskbarSettings::default());

        let value = serde_json::to_value(&s).expect("serialize");
        assert_eq!(value["taskbar"]["showStart"], false);
        assert_eq!(s, sanitize(&value));
    }

    #[test]
    fn sanitize_of_garbage_returns_defaults() {
        assert_eq!(sanitize(&json!(null)), Settings::default());
        assert_eq!(sanitize(&json!("text")), Settings::default());
        assert_eq!(sanitize(&json!([1, 2, 3])), Settings::default());
        assert_eq!(sanitize(&json!({})), Settings::default());
    }

    #[test]
    fn old_settings_without_new_sections_get_defaults() {
        // Файл первой версии (до шрифтов, региона и приложений).
        let old = json!({
            "version": 1,
            "appearance": { "theme": "light", "accent": 2, "liveWallpaper": false, "iconSize": 54 }
        });
        let s = sanitize(&old);
        assert_eq!(s.appearance.theme, Theme::Light);
        assert_eq!(s.appearance.accent, 2);
        assert!(!s.appearance.live_wallpaper);
        assert_eq!(s.appearance.icon_size, 54);
        assert_eq!(s.appearance.font_family, FontFamily::System);
        assert_eq!(s.apps.autostart, vec!["qwark".to_owned()]);
        assert_eq!(s.language, UiLang::Ru);
        assert!(s.region.country.is_empty());
    }

    #[test]
    fn numbers_are_clamped_and_bad_enums_fall_back() {
        let raw = json!({
            "language": "xx",
            "appearance": {
                "theme": "neon", "accent": 9, "wallpaper": -3, "iconSize": 999,
                "fontScale": 10, "fontFamily": "comic", "letterSpacing": "mega",
                "customFontName": 42
            },
            "sound": { "volume": -10, "uiVolume": 300 },
            "display": { "brightness": 1, "nightWarmth": 99 },
            "notifications": { "historyLimit": 77, "toastDuration": 9, "badge": "yes" },
            "privacy": { "clipboardLimit": 50 },
            "desktop": { "workspaces": 100 }
        });
        let s = sanitize(&raw);
        assert_eq!(s.language, UiLang::Ru);
        assert_eq!(s.appearance.theme, Theme::Dark);
        assert_eq!(s.appearance.accent, 2);
        assert_eq!(s.appearance.wallpaper, 0);
        assert_eq!(s.appearance.icon_size, 60);
        assert_eq!(s.appearance.font_scale, 90);
        assert_eq!(s.appearance.font_family, FontFamily::System);
        assert_eq!(s.appearance.letter_spacing, LetterSpacing::Normal);
        assert_eq!(s.appearance.custom_font_name, "");
        assert_eq!(s.sound.volume, 0);
        assert_eq!(s.sound.ui_volume, 100);
        assert_eq!(s.display.brightness, 20);
        assert_eq!(s.display.night_warmth, 40);
        assert_eq!(s.notifications.history_limit, 50);
        assert_eq!(s.notifications.toast_duration, 4);
        assert!(s.notifications.badge);
        assert_eq!(s.privacy.clipboard_limit, 80);
        assert_eq!(s.desktop.workspaces, 6);
    }

    #[test]
    fn region_city_must_belong_to_country_and_be_known() {
        let ok = sanitize(&json!({ "region": { "country": "JP", "city": "Asia/Tokyo" } }));
        assert_eq!(ok.region.country, "JP");
        assert_eq!(ok.region.city, "Asia/Tokyo");

        // Токио не в России — город сбрасывается, страна остаётся.
        let mismatch = sanitize(&json!({ "region": { "country": "RU", "city": "Asia/Tokyo" } }));
        assert_eq!(mismatch.region.country, "RU");
        assert_eq!(mismatch.region.city, "");

        // Неизвестная страна и пояс — системный.
        let bad = sanitize(&json!({ "region": { "country": "XX", "city": "Not/AZone" } }));
        assert_eq!(bad.region.country, "");
        assert_eq!(bad.region.city, "");
    }

    #[test]
    fn lists_keep_only_strings_and_dedupe() {
        let s = sanitize(&json!({
            "apps": { "disabled": ["music", 5, "music", "notes"], "autostart": "nope" }
        }));
        assert_eq!(
            s.apps.disabled,
            vec!["music".to_owned(), "notes".to_owned()]
        );
        // Не массив — значит значение по умолчанию.
        assert_eq!(s.apps.autostart, vec!["qwark".to_owned()]);
        let empty = sanitize(&json!({ "apps": { "autostart": [] } }));
        assert!(empty.apps.autostart.is_empty());
    }

    #[test]
    fn serialize_deserialize_roundtrip_keeps_schema_keys() {
        let s = sanitize(&json!({
            "language": "en",
            "region": { "country": "JP", "city": "Asia/Tokyo" },
            "appearance": { "theme": "auto", "fontFamily": "custom", "customFontName": "Inter.ttf", "compact": true },
            "dateTime": { "format": "12h", "dateFormat": "ymd", "panelClock": "time", "seconds": true },
            "apps": { "removed": ["music"], "minimizeOnAutostart": true }
        }));
        let value = serde_json::to_value(&s).expect("serialize");
        assert_eq!(value["appearance"]["customFontName"], "Inter.ttf");
        assert_eq!(value["appearance"]["fontScale"], 100);
        assert_eq!(value["dateTime"]["format"], "12h");
        assert_eq!(value["apps"]["removed"][0], "music");
        let again = sanitize(&value);
        assert_eq!(s, again);
    }

    #[test]
    fn extended_sections_defaults_and_sanitize() {
        let d = Settings::default();
        assert_eq!(d.appearance.accent_mode, AccentMode::Preset);
        assert_eq!(d.appearance.accent_custom, "#ffa476");
        assert_eq!(d.appearance.radius, 20);
        assert_eq!(d.appearance.density, Density::Normal);
        assert_eq!(d.desktop.shortcut_side, ShortcutSide::Left);
        assert_eq!(d.taskbar.app_indicator, AppIndicator::Dot);
        assert_eq!(d.taskbar.app_icon_size, 23);
        assert_eq!(d.sound.equalizer, EqPreset::Flat);
        assert_eq!(d.display.color_filter, ColorFilter::None);
        assert_eq!(d.notifications.position, ToastPosition::BottomRight);
        assert_eq!(d.date_time.ntp_server, "pool.ntp.org");
        assert!(d.privacy.search_history && d.privacy.camera_access);
        assert_eq!(d.accessibility.text_scale, 100);
        assert!(d.shortcuts.enabled);
        assert_eq!(d.shortcuts.ai_assistant, "Super+Space");
        assert!(d.widgets.enabled);
        assert_eq!(d.widgets.calendar_y, 15);
        assert_eq!(d.power.mode, PowerMode::Balanced);
        assert_eq!(d.updates.check_interval_days, 7);
        assert_eq!(d.advanced.log_level, LogLevel::Warn);
        assert_eq!(d.backup.keep_copies, 3);

        let s = sanitize(&json!({
            "appearance": { "accentCustom": "red", "radius": 999, "density": "wide", "opacity": 5 },
            "desktop": { "shortcutSide": "right", "hotCornerTL": "quick" },
            "taskbar": { "appIconSize": 999, "appIndicator": "line", "opacity": 0 },
            "display": { "contrast": 999, "colorFilter": "grayscale", "nightStart": "25:99", "scale": 333 },
            "notifications": { "position": "top-center", "toastDuration": 99, "badgeStyle": "count" },
            "dateTime": { "timezoneOverride": "Not/AZone", "ntpServer": "time.example.org", "firstView": "year" },
            "shortcuts": { "aiAssistant": "Ctrl+Shift+A<script>", "search": "" },
            "widgets": { "notesX": -50, "monitorRefresh": 99, "notesSize": "large" },
            "power": { "chargeLimit": 70, "mode": "performance" },
            "updates": { "channel": "beta", "checkIntervalDays": 3 },
            "advanced": { "logLevel": "trace" },
            "backup": { "keepCopies": 4 }
        }));
        assert_eq!(s.appearance.accent_custom, "#ffa476");
        assert_eq!(s.appearance.radius, 28);
        assert_eq!(s.appearance.density, Density::Normal);
        assert_eq!(s.appearance.opacity, 40);
        assert_eq!(s.desktop.shortcut_side, ShortcutSide::Right);
        assert_eq!(s.desktop.hot_corner_tl, HotCornerAction::QuickSettings);
        assert_eq!(s.taskbar.app_icon_size, 36);
        assert_eq!(s.taskbar.app_indicator, AppIndicator::Line);
        assert_eq!(s.taskbar.opacity, 20);
        assert_eq!(s.display.contrast, 150);
        assert_eq!(s.display.color_filter, ColorFilter::Grayscale);
        assert_eq!(s.display.night_start, "20:00");
        assert_eq!(s.display.scale, 100);
        assert_eq!(s.notifications.position, ToastPosition::TopCenter);
        assert_eq!(s.notifications.toast_duration, 4);
        assert_eq!(s.notifications.badge_style, BadgeStyle::Count);
        assert_eq!(s.date_time.timezone_override, "");
        assert_eq!(s.date_time.ntp_server, "time.example.org");
        assert_eq!(s.date_time.first_view, CalendarView::Year);
        assert!(!s.shortcuts.ai_assistant.contains('<'));
        assert_eq!(s.shortcuts.search, "Ctrl+K");
        assert_eq!(s.widgets.notes_x, 0);
        assert_eq!(s.widgets.monitor_refresh, 2);
        assert_eq!(s.widgets.notes_size, WidgetSize::Large);
        assert_eq!(s.power.charge_limit, 100);
        assert_eq!(s.power.mode, PowerMode::Performance);
        assert_eq!(s.updates.channel, UpdateChannel::Beta);
        assert_eq!(s.updates.check_interval_days, 7);
        assert_eq!(s.advanced.log_level, LogLevel::Warn);
        assert_eq!(s.backup.keep_copies, 3);
    }
}
