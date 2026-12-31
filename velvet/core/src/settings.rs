use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const FILE: &str = "Settings.json";

/// What to do with the wallpaper in a given situation.
pub mod rule {
    pub const PAUSE: i32 = 0;
    pub const IGNORE: i32 = 1;
    pub const KILL: i32 = 2;
}
pub mod arrange {
    pub const PER: i32 = 0;
    pub const SPAN: i32 = 1;
    pub const DUPLICATE: i32 = 2;
}
pub mod scaler {
    pub const NONE: i32 = 0;
    pub const FILL: i32 = 1;
    pub const UNIFORM: i32 = 2;
    pub const UNIFORM_FILL: i32 = 3;
    pub const AUTO: i32 = 4;
}

macro_rules! settings {
    ($($(#[$m:meta])* $field:ident $key:literal : $t:ty = $d:expr;)*) => {
        #[derive(Clone, Debug, Serialize, Deserialize)]
        #[serde(default)]
        pub struct Settings {
            $($(#[$m])* #[serde(rename = $key)] pub $field: $t,)*
            /// Keys this version does not use are written back untouched.
            #[serde(flatten)]
            pub rest: Map<String, Value>,
        }
        impl Default for Settings {
            fn default() -> Self {
                Settings { $($field: $d,)* rest: Map::new() }
            }
        }
    };
}

settings! {
    app_version "AppVersion": String = crate::VERSION.into();
    previous_version "AppPreviousVersion": Option<String> = None;
    startup "Startup": bool = true;
    first_run "IsFirstRun": bool = true;

    /// Another app has the focus / is full screen / the PC runs on battery / remote desktop / power saver.
    focus_pause "AppFocusPause": i32 = rule::PAUSE;
    fullscreen_pause "AppFullscreenPause": i32 = rule::PAUSE;
    battery_pause "BatteryPause": i32 = rule::IGNORE;
    remote_pause "RemoteDesktopPause": i32 = rule::PAUSE;
    saver_pause "PowerSaveModePause": i32 = rule::IGNORE;
    /// 0 = only the monitor with the window, 1 = all of them.
    pause_scope "DisplayPauseSettings": i32 = 0;
    /// 0 foreground window, 1 all windows, 2 game mode, 3 share of the desktop covered.
    pause_algorithm "ProcessMonitorAlgorithm": i32 = 0;
    grid_threshold "ProcessMonitorGridTileCoverageThreshold": f64 = 0.05;
    process_interval "ProcessTimerInterval": i32 = 500;

    live_tile "LiveTile": bool = false;
    generate_tile "GenerateTile": bool = true;
    tile_size "TileSize": i32 = 1;
    arrangement "WallpaperArrangement": i32 = arrange::PER;
    scaling "WallpaperScaling": i32 = scaler::FILL;
    wallpaper_dir "WallpaperDir": Option<String> = None;
    move_wallpapers "WallpaperDirMoveExistingWallpaperNewDir": bool = true;
    multi_import "MultiFileAutoImport": bool = true;
    wait_time "WallpaperWaitTime": i32 = 20000;
    hw_decode "VideoPlayerHwAccel": bool = true;

    /// 0 off, 1 mouse, 2 mouse and keyboard.
    input_forward "InputForward": i32 = 1;
    mouse_always "MouseInputMovAlways": bool = true;

    volume "AudioVolumeGlobal": i32 = 75;
    audio_only_desktop "AudioOnlyOnDesktop": bool = true;
    /// 0 = only the chosen display plays sound, 1 = all.
    audio_displays "DisplayAudioOutput": i32 = 1;
    audio_device "VisualizerAudioDeviceId": Option<String> = None;

    tray_icon "SysTrayIcon": bool = true;
    keep_awake_ui "KeepAwakeUI": bool = false;
    /// 0 follows Windows, 1 light, 2 dark.
    theme "ApplicationTheme": i32 = 2;
    theme_background "ApplicationThemeBackground": i32 = 0;
    theme_background_path "ApplicationThemeBackgroundPath": Option<String> = None;
    /// Look of the Windows taskbar while ours is off: 0 none, 1 clear, 2 blur, 3 fluent, 4 colour, 5 wallpaper colour, 6 wallpaper fluent.
    system_taskbar "SystemTaskbarTheme": i32 = 0;

    lock_screen_auto "LockScreenAutoWallpaper": bool = false;
    /// 0 original, 1 blur, 2 dimmed, 3 vignette.
    lock_screen_blend "LockScreenBlendMode": i32 = 0;
    lock_screen_widgets "LockScreenWidgetsJson": Option<String> = None;
    desktop_auto "DesktopAutoWallpaper": bool = false;

    /// 0 = the current wallpaper, 1 = its own.
    screensaver_type "ScreensaverType": i32 = 0;
    screensaver_arrangement "ScreensaverArragement": i32 = arrange::PER;
    /// Minutes without input, 0 = off.
    screensaver_idle "ScreensaverIdleDelay": i32 = 0;
    screensaver_black "ScreensaverEmptyScreenShowBlack": bool = true;
    screensaver_lock "ScreensaverLockOnResume": bool = false;
    screensaver_volume "ScreensaverGlobalVolume": i32 = 0;
    screensaver_fade "ScreensaverFadeIn": bool = false;
    screensaver_grace "ScreensaverGracePeriod": i32 = 5;
    screensaver_lock_wait "ScreensaverLockWaitTimeout": i32 = 5;
    screensaver_audio_check "ScreensaverAudioIdleCheck": bool = true;
    screensaver_oled "ScreensaverOledWarning": bool = false;
    screensaver_widgets "ScreensaverRainmeterEnabled": bool = true;

    beta "IsBetaOptIn": bool = false;
    skip_update "IgnoreUpdateTag": Option<String> = None;
    worker_w "IsWorkerWParent": bool = false;
    restart_after_lock "IsRestartAfterLockscreen": bool = false;
}

impl Settings {
    pub fn load() -> Settings {
        crate::load(FILE)
    }
    pub fn save(&self) {
        let _ = crate::save(FILE, self);
    }
    pub fn library(&self) -> std::path::PathBuf {
        match self.wallpaper_dir.as_deref().filter(|d| !d.is_empty()) {
            Some(d) => d.into(),
            None => crate::data_dir().join("Library"),
        }
    }
}

/// `performance_mode.json`: optimized mode and whether the welcome was already shown.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Performance {
    pub optimized: bool,
    pub welcomed: bool,
}

impl Performance {
    pub fn load() -> Performance {
        crate::load("performance_mode.json")
    }
    pub fn save(&self) {
        let _ = crate::save("performance_mode.json", self);
    }
}

/// `AppRules.json`: apps that pause, ignore or close the wallpaper.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct AppRule {
    pub app_name: String,
    pub rule: i32,
}

#[test]
fn keeps_unknown_keys_and_old_values() {
    let s: Settings = serde_json::from_str(r#"{"AudioVolumeGlobal":30,"CefDiskCache":true,"IgnoreUpdateTag":null}"#).unwrap();
    assert_eq!(s.volume, 30);
    assert!(s.startup, "missing keys take the default");
    let back: Value = serde_json::to_value(&s).unwrap();
    assert_eq!(back["CefDiskCache"], Value::Bool(true));
}
