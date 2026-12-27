use crate::core::json::{JsonValue, parse_json, to_json_string};
use mod_api::{ConfigFiles, ConfigPath};

pub const MOD_VERSION: &str = "0.1.0";
pub const CONFIG_SCHEMA_VERSION: u32 = 1;
pub const CONFIG_REL_PATH: &str = "feet/feet-config.json";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudPosition {
    pub rx: f32,
    pub ry: f32,
    pub scale: f32,
    pub enabled: bool,
}

impl Default for HudPosition {
    fn default() -> Self {
        Self {
            rx: 0.008,
            ry: 0.012,
            scale: 1.0,
            enabled: true,
        }
    }
}

impl HudPosition {
    pub fn clamp(&mut self) {
        self.rx = if self.rx.is_finite() {
            self.rx.clamp(0.0, 1.0)
        } else {
            0.008
        };
        self.ry = if self.ry.is_finite() {
            self.ry.clamp(0.0, 1.0)
        } else {
            0.012
        };
        self.scale = if self.scale.is_finite() {
            self.scale.clamp(0.5, 3.0)
        } else {
            1.0
        };
    }

    pub fn clamped(mut self) -> Self {
        self.clamp();
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SettingValue {
    Bool(bool),
    Number(f64),
    Choice(usize),
    Color(u32),
    Text(String),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModuleConfigData {
    pub enabled: bool,
    pub settings: Vec<(String, SettingValue)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FeetConfig {
    pub schema: u32,
    pub modules: Vec<(String, ModuleConfigData)>,
    pub huds: Vec<(String, HudPosition)>,
}

impl Default for FeetConfig {
    fn default() -> Self {
        Self {
            schema: CONFIG_SCHEMA_VERSION,
            modules: Vec::new(),
            huds: Vec::new(),
        }
    }
}

impl FeetConfig {
    pub fn module_enabled(&self, id: &str, default: bool) -> bool {
        self.modules
            .iter()
            .find(|(k, _)| k == id)
            .map_or(default, |(_, data)| data.enabled)
    }

    pub fn set_module_enabled(&mut self, id: &str, enabled: bool) {
        if let Some((_, data)) = self.modules.iter_mut().find(|(k, _)| k == id) {
            data.enabled = enabled;
        } else {
            self.modules.push((
                id.to_owned(),
                ModuleConfigData {
                    enabled,
                    settings: Vec::new(),
                },
            ));
        }
    }

    fn setting(&self, module_id: &str, key: &str) -> Option<&SettingValue> {
        self.modules
            .iter()
            .find(|(m, _)| m == module_id)?
            .1
            .settings
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn setting_bool(&self, module_id: &str, key: &str, default: bool) -> bool {
        match self.setting(module_id, key) {
            Some(SettingValue::Bool(b)) => *b,
            _ => default,
        }
    }

    pub fn setting_number(
        &self,
        module_id: &str,
        key: &str,
        min: f64,
        max: f64,
        default: f64,
    ) -> f64 {
        match self.setting(module_id, key) {
            Some(SettingValue::Number(n)) if n.is_finite() => n.clamp(min, max),
            _ => default.clamp(min, max),
        }
    }

    pub fn setting_choice(&self, module_id: &str, key: &str, count: usize, default: usize) -> usize {
        if count == 0 {
            return 0;
        }
        match self.setting(module_id, key) {
            Some(SettingValue::Choice(idx)) if *idx < count => *idx,
            _ => default.min(count - 1),
        }
    }

    pub fn setting_text(&self, module_id: &str, key: &str, default: &str) -> String {
        match self.setting(module_id, key) {
            Some(SettingValue::Text(s)) => s.clone(),
            _ => default.to_owned(),
        }
    }

    pub fn set_setting_preserving_default(
        &mut self,
        module_id: &str,
        default_enabled: bool,
        key: &str,
        value: SettingValue,
    ) {
        let entry = match self.modules.iter_mut().find(|(m, _)| m == module_id) {
            Some((_, data)) => data,
            None => {
                self.modules.push((
                    module_id.to_owned(),
                    ModuleConfigData {
                        enabled: default_enabled,
                        settings: Vec::new(),
                    },
                ));
                &mut self.modules.last_mut().expect("just pushed module").1
            }
        };
        if let Some((_, existing)) = entry.settings.iter_mut().find(|(k, _)| k == key) {
            *existing = value;
        } else {
            entry.settings.push((key.to_owned(), value));
        }
    }

    pub fn hud_pos(&self, id: &str, default: HudPosition) -> HudPosition {
        self.huds
            .iter()
            .find(|(k, _)| k == id)
            .map_or(default, |(_, pos)| *pos)
            .clamped()
    }

    pub fn set_hud_pos(&mut self, id: &str, pos: HudPosition) {
        let pos = pos.clamped();
        if let Some((_, existing)) = self.huds.iter_mut().find(|(k, _)| k == id) {
            *existing = pos;
        } else {
            self.huds.push((id.to_owned(), pos));
        }
    }

    pub fn to_json(&self) -> JsonValue {
        let modules_obj = self
            .modules
            .iter()
            .map(|(mod_id, data)| {
                let settings_obj = data
                    .settings
                    .iter()
                    .map(|(key, val)| (key.clone(), setting_to_json(val)))
                    .collect();
                (
                    mod_id.clone(),
                    JsonValue::Object(vec![
                        ("enabled".into(), JsonValue::Bool(data.enabled)),
                        ("settings".into(), JsonValue::Object(settings_obj)),
                    ]),
                )
            })
            .collect();

        let huds_obj = self
            .huds
            .iter()
            .map(|(hud_id, pos)| {
                let pos = pos.clamped();
                (
                    hud_id.clone(),
                    JsonValue::Object(vec![
                        ("rx".into(), JsonValue::Number(f64::from(pos.rx))),
                        ("ry".into(), JsonValue::Number(f64::from(pos.ry))),
                        ("scale".into(), JsonValue::Number(f64::from(pos.scale))),
                        ("enabled".into(), JsonValue::Bool(pos.enabled)),
                    ]),
                )
            })
            .collect();

        JsonValue::Object(vec![
            ("schema".into(), JsonValue::Number(f64::from(self.schema))),
            ("modules".into(), JsonValue::Object(modules_obj)),
            ("huds".into(), JsonValue::Object(huds_obj)),
        ])
    }

    pub fn from_json(value: &JsonValue) -> Self {
        let mut cfg = Self::default();
        if let Some(schema) = value.get("schema").and_then(JsonValue::as_f64)
            && schema.is_finite()
            && schema >= 1.0
        {
            cfg.schema = schema as u32;
        }

        if let Some(modules) = value.get("modules").and_then(JsonValue::as_object) {
            for (mod_id, mod_val) in modules {
                let enabled = mod_val
                    .get("enabled")
                    .and_then(JsonValue::as_bool)
                    .unwrap_or(false);
                let mut settings = Vec::new();
                if let Some(raw_settings) = mod_val.get("settings").and_then(JsonValue::as_object) {
                    for (key, val) in raw_settings {
                        if let Some(parsed) = setting_from_json(val) {
                            settings.push((key.clone(), parsed));
                        }
                    }
                }
                cfg.modules.push((
                    mod_id.clone(),
                    ModuleConfigData { enabled, settings },
                ));
            }
        }

        if let Some(huds) = value.get("huds").and_then(JsonValue::as_object) {
            for (hud_id, hud_val) in huds {
                let mut pos = HudPosition {
                    rx: hud_val
                        .get("rx")
                        .and_then(JsonValue::as_f64)
                        .map_or(0.008, |v| v as f32),
                    ry: hud_val
                        .get("ry")
                        .and_then(JsonValue::as_f64)
                        .map_or(0.012, |v| v as f32),
                    scale: hud_val
                        .get("scale")
                        .and_then(JsonValue::as_f64)
                        .map_or(1.0, |v| v as f32),
                    enabled: hud_val
                        .get("enabled")
                        .and_then(JsonValue::as_bool)
                        .unwrap_or(true),
                };
                pos.clamp();
                cfg.huds.push((hud_id.clone(), pos));
            }
        }

        cfg
    }
}

fn setting_to_json(val: &SettingValue) -> JsonValue {
    let (kind, data) = match val {
        SettingValue::Bool(b) => ("bool", JsonValue::Bool(*b)),
        SettingValue::Number(n) => (
            "number",
            JsonValue::Number(if n.is_finite() { *n } else { 0.0 }),
        ),
        SettingValue::Choice(idx) => ("choice", JsonValue::Number(*idx as f64)),
        SettingValue::Color(argb) => ("color", JsonValue::Number(f64::from(*argb))),
        SettingValue::Text(text) => ("text", JsonValue::String(text.clone())),
    };
    JsonValue::Object(vec![
        ("type".into(), JsonValue::String(kind.into())),
        ("value".into(), data),
    ])
}

fn setting_from_json(value: &JsonValue) -> Option<SettingValue> {
    if let Some(kind) = value.get("type").and_then(JsonValue::as_str) {
        let val = value.get("value")?;
        return match kind {
            "bool" => Some(SettingValue::Bool(val.as_bool()?)),
            "number" => {
                let n = val.as_f64()?;
                n.is_finite().then_some(SettingValue::Number(n))
            }
            "choice" => {
                let n = val.as_f64()?;
                (n.is_finite() && n >= 0.0).then_some(SettingValue::Choice(n as usize))
            }
            "color" => {
                let n = val.as_f64()?;
                (n.is_finite() && n >= 0.0).then_some(SettingValue::Color(n as u32))
            }
            "text" => Some(SettingValue::Text(val.as_str()?.to_owned())),
            _ => None,
        };
    }
    match value {
        JsonValue::Bool(b) => Some(SettingValue::Bool(*b)),
        JsonValue::Number(n) if n.is_finite() => Some(SettingValue::Number(*n)),
        JsonValue::String(s) => Some(SettingValue::Text(s.clone())),
        _ => None,
    }
}

pub fn load_config(files: &dyn ConfigFiles) -> FeetConfig {
    let Ok(path) = ConfigPath::new(CONFIG_REL_PATH) else {
        return FeetConfig::default();
    };
    let Ok(bytes) = files.read(&path) else {
        return FeetConfig::default();
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return FeetConfig::default();
    };
    match parse_json(text) {
        Ok(value) => FeetConfig::from_json(&value),
        Err(_) => FeetConfig::default(),
    }
}

pub fn save_config(files: &dyn ConfigFiles, cfg: &FeetConfig) {
    let Ok(path) = ConfigPath::new(CONFIG_REL_PATH) else {
        return;
    };
    let text = to_json_string(&cfg.to_json());
    let _ = files.write(&path, text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_round_trips_modules_settings_and_huds() {
        let mut cfg = FeetConfig::default();
        cfg.set_module_enabled("click_gui", true);
        cfg.set_setting_preserving_default("click_gui", true, "banner_hud", SettingValue::Bool(false));
        cfg.set_setting_preserving_default("click_gui", true, "hud_scale", SettingValue::Number(1.4));
        cfg.set_setting_preserving_default("click_gui", true, "theme_accent", SettingValue::Choice(2));
        cfg.set_setting_preserving_default("click_gui", true, "accent_hex", SettingValue::Color(0xFF10_B981));
        cfg.set_setting_preserving_default("click_gui", true, "note", SettingValue::Text("hello".into()));
        cfg.set_hud_pos(
            "feet_banner",
            HudPosition {
                rx: 0.25,
                ry: 0.75,
                scale: 1.5,
                enabled: true,
            },
        );

        let text = to_json_string(&cfg.to_json());
        let parsed = parse_json(&text).expect("valid config json");
        let loaded = FeetConfig::from_json(&parsed);

        assert_eq!(loaded.schema, CONFIG_SCHEMA_VERSION);
        assert!(loaded.module_enabled("click_gui", false));
        assert!(!loaded.setting_bool("click_gui", "banner_hud", true));
        assert!((loaded.setting_number("click_gui", "hud_scale", 0.5, 2.0, 1.0) - 1.4).abs() < 1e-6);
        assert_eq!(loaded.setting_choice("click_gui", "theme_accent", 4, 0), 2);
        let hud = loaded.hud_pos("feet_banner", HudPosition::default());
        assert!((hud.rx - 0.25).abs() < 1e-6);
        assert!((hud.ry - 0.75).abs() < 1e-6);
        assert!((hud.scale - 1.5).abs() < 1e-6);
    }

    #[test]
    fn clamps_invalid_and_out_of_range_values() {
        let pos = HudPosition {
            rx: f32::NAN,
            ry: 99.0,
            scale: f32::INFINITY,
            enabled: true,
        }
        .clamped();
        assert!((pos.rx - 0.008).abs() < 1e-6);
        assert!((pos.ry - 1.0).abs() < 1e-6);
        assert!((pos.scale - 1.0).abs() < 1e-6);

        let parsed = parse_json(
            r#"{"schema":1,"modules":{"m":{"enabled":true,"unknown":123,"settings":{"s":{"type":"future","value":1}}}},"huds":{"h":{"rx":-5,"ry":2,"scale":0.1,"enabled":true}}}"#,
        )
        .expect("valid json");
        let cfg = FeetConfig::from_json(&parsed);
        assert!(cfg.module_enabled("m", false));
        let h = cfg.hud_pos("h", HudPosition::default());
        assert!((h.rx - 0.0).abs() < 1e-6);
        assert!((h.ry - 1.0).abs() < 1e-6);
        assert!((h.scale - 0.5).abs() < 1e-6);
    }

    #[test]
    fn setting_text_and_preserving_default_enabled() {
        let mut cfg = FeetConfig::default();
        assert_eq!(
            cfg.setting_text("slot_locking", "lock_key", "key.keyboard.l"),
            "key.keyboard.l"
        );
        cfg.set_setting_preserving_default(
            "slot_locking",
            false,
            "lock_key",
            SettingValue::Text("key.keyboard.k".to_owned()),
        );
        assert!(!cfg.module_enabled("slot_locking", false));
        assert_eq!(
            cfg.setting_text("slot_locking", "lock_key", "key.keyboard.l"),
            "key.keyboard.k"
        );
        let parsed = parse_json(&to_json_string(&cfg.to_json())).expect("valid json");
        let loaded = FeetConfig::from_json(&parsed);
        assert!(!loaded.module_enabled("slot_locking", false));
        assert_eq!(
            loaded.setting_text("slot_locking", "lock_key", "key.keyboard.l"),
            "key.keyboard.k"
        );
    }
}
