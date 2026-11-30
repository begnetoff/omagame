use super::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Preferences {
    #[serde(alias = "text_scale")]
    pub ui_scale: u16,
    pub notifications: bool,
    pub favorites: Vec<Kind>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            ui_scale: 100,
            notifications: true,
            favorites: vec![],
        }
    }
}
fn path() -> std::path::PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(std::path::PathBuf::from)
                .unwrap_or_default()
                .join(".config")
        })
        .join("absence/settings.json")
}
impl Preferences {
    pub fn load() -> Self {
        let mut p: Self = std::fs::read(path())
            .ok()
            .filter(|b| b.len() <= 4096)
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        p.ui_scale = p.ui_scale.clamp(75, 200);
        p.favorites.truncate(KINDS.len());
        p
    }
}
impl App {
    pub(super) fn save_preferences(&mut self) {
        if CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let path = path();
        let result = (|| -> Result<(), String> {
            std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            let temp = path.with_extension("tmp");
            std::fs::write(
                &temp,
                serde_json::to_vec_pretty(&self.preferences).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            std::fs::rename(temp, path).map_err(|e| e.to_string())
        })();
        if let Err(e) = result {
            self.message(format!("Settings could not be saved: {e}"));
        }
    }
    pub(super) fn settings_panel(&mut self) {
        label(&self.font, "SETTINGS / SAVED ON THIS COMPUTER", 250., 148.);
        text(
            &self.font,
            "Make room for your thinking.",
            250.,
            200.,
            28,
            INK,
        );
        label(
            &self.font,
            "INTERFACE SCALE / NATIVE RESOLUTION IS PRESERVED",
            250.,
            276.,
        );
        for (i, scale) in [75, 100, 125, 150, 175, 200].into_iter().enumerate() {
            if button(
                &self.font,
                &format!("{scale}%"),
                Rect::new(250. + i as f32 * 156., 301., 140., 42.),
                self.preferences.ui_scale == scale,
            ) {
                self.set_ui_scale(scale);
            }
        }
        label(
            &self.font,
            "Ctrl +/- changes scale; Ctrl+0 fits. Drag the edge scrollbars or middle-drag to pan enlarged UI.",
            250.,
            365.,
        );
        if button(
            &self.font,
            if self.preferences.notifications {
                "DISCOVERY & COMMISSION NOTIFICATIONS: ON"
            } else {
                "DISCOVERY & COMMISSION NOTIFICATIONS: OFF"
            },
            Rect::new(250., 388., 922., 45.),
            self.preferences.notifications,
        ) {
            self.preferences.notifications = !self.preferences.notifications;
            self.save_preferences();
        }
        wrapped(
            &self.font,
            "Event History [F4] retains discoveries and verified commissions when notifications are off. Action confirmations and errors remain visible. Favorite buildings are kept in the F2 catalog across sessions.",
            250.,
            482.,
            880.,
            15,
            MUTED,
        );
        wrapped(
            &self.font,
            "Fullscreen: F11. Camera: WASD or arrow keys. Map zoom: mouse wheel. These preferences affect presentation; observation and simulation rules stay the same.",
            250.,
            585.,
            880.,
            14,
            MUTED,
        );
    }
}
