use super::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Preferences {
    #[serde(alias = "text_scale")]
    pub ui_scale: u16,
    pub notifications: bool,
    pub favorites: Vec<Kind>,
    pub language: loc::Language,
    pub theme: theme::Theme,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            ui_scale: 100,
            notifications: true,
            favorites: vec![],
            language: loc::Language::English,
            theme: theme::Theme::Foundry,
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
            "Make this universe yours.",
            250.,
            200.,
            28,
            ink(),
        );
        label(&self.font, "LANGUAGE / ЯЗЫК", 250., 245.);
        for (i, language) in loc::Language::ALL.into_iter().enumerate() {
            if button(
                &self.font,
                language.name(),
                Rect::new(530. + i as f32 * 320., 223., 300., 36.),
                self.preferences.language == language,
            ) {
                self.preferences.language = language;
                loc::set_language(language);
                self.save_preferences();
            }
        }
        line(250., 279., 922.);
        label(&self.font, "VISUAL THEME / LIVE PREVIEW", 250., 310.);
        let active = self.preferences.theme;
        for (i, variant) in theme::Theme::ALL.into_iter().enumerate() {
            let x = 250. + i as f32 * 315.;
            theme::set(variant);
            draw_rectangle(x, 333., 294., 125., bg());
            for j in 0..3 {
                theme::terrain(
                    i,
                    j,
                    j as u8,
                    Rect::new(x + 17. + j as f32 * 86., 350., 72., 72.),
                    true,
                );
            }
            for (j, k) in [Kind::Extractor, Kind::Furnace, Kind::Portal]
                .into_iter()
                .enumerate()
            {
                icon(
                    k,
                    vec2(x + 53. + j as f32 * 86., 386.),
                    49.,
                    if j == 1 { amber() } else { accent() },
                    0,
                );
            }
            label(&self.font, variant.name(), x + 14., 445.);
            theme::set(active);
            if button(
                &self.font,
                variant.name(),
                Rect::new(x, 470., 294., 35.),
                active == variant,
            ) {
                self.preferences.theme = variant;
                theme::set(variant);
                self.save_preferences();
            }
        }
        wrapped(
            &self.font,
            self.preferences.theme.description(),
            250.,
            533.,
            922.,
            13,
            muted(),
        );
        label(
            &self.font,
            "INTERFACE SCALE / NATIVE RESOLUTION IS PRESERVED",
            250.,
            593.,
        );
        for (i, scale) in [75, 100, 125, 150, 175, 200].into_iter().enumerate() {
            if button(
                &self.font,
                &format!("{scale}%"),
                Rect::new(250. + i as f32 * 156., 610., 140., 36.),
                self.preferences.ui_scale == scale,
            ) {
                self.set_ui_scale(scale);
            }
        }
        if button(
            &self.font,
            if self.preferences.notifications {
                "NOTIFICATIONS: ON"
            } else {
                "NOTIFICATIONS: OFF"
            },
            Rect::new(250., 677., 290., 35.),
            self.preferences.notifications,
        ) {
            self.preferences.notifications = !self.preferences.notifications;
            self.save_preferences();
        }
        wrapped(
            &self.font,
            "F11: fullscreen. Ctrl +/-: UI scale. Ctrl+0: fit. Middle-drag pans enlarged UI. Themes and language never change simulation rules.",
            572.,
            685.,
            590.,
            11,
            muted(),
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_preferences_migrate_and_new_choices_round_trip() {
        let mut p: Preferences =
            serde_json::from_str(r#"{"text_scale":125,"notifications":false,"favorites":[]}"#)
                .unwrap();
        assert_eq!(p.ui_scale, 125);
        assert_eq!(p.language, loc::Language::English);
        p.language = loc::Language::Russian;
        p.theme = theme::Theme::Blueprint;
        let restored: Preferences =
            serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(restored.language, p.language);
        assert_eq!(restored.theme, p.theme);
    }
}
