//! Persisted settings: the config record, defaults, normalization and JSON (de)serialization.

use mod_api::control_key_valid;
use mod_api::player_mod::cinnabar::extension::settings;

pub(crate) const ZOOM_MIN: f32 = 1.0;
pub(crate) const ZOOM_MAX: f32 = 100.0;
pub(crate) const CAPTURE_SECONDS: f32 = 3.0;
pub(crate) const SCROLL_STEP: f32 = 2.0;
pub(crate) const VERSION: &str = "0.1.0";

#[derive(Clone)]
pub(crate) struct Config {
    pub(crate) enabled: bool,
    /// Percent of the normal field of view: 100 is unzoomed, lower zooms in.
    /// The camera clamps the effective scale at `MIN_VIEW_FOV_SCALE`.
    pub(crate) zoom: f32,
    /// Physical key held for zoom; empty disables the hold binding.
    pub(crate) zoom_key: String,
    /// Physical key that toggles the settings panel.
    pub(crate) open_key: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            zoom: 50.0,
            zoom_key: "KeyC".to_owned(),
            open_key: "KeyJ".to_owned(),
        }
    }
}

/// The camera FOV scale for one zoom percent.
pub(crate) fn scale_for(percent: f32) -> f32 {
    (percent / ZOOM_MAX).clamp(mod_api::MIN_VIEW_FOV_SCALE, 1.0)
}

/// How fast the smoothed zoom percent chases its target, per second.
pub(crate) const ZOOM_SPEED: f32 = 12.0;
/// Snap distance below which the smoothed percent lands exactly on target.
pub(crate) const ZOOM_SNAP: f32 = 0.05;

/// Advances the smoothed zoom percent toward `target` by `dt` seconds.
pub(crate) fn zoom_step(current: f32, target: f32, dt: f32) -> f32 {
    let k = 1.0 - (-dt.max(0.0) * ZOOM_SPEED).exp();
    let next = current + (target - current) * k;
    if (target - next).abs() <= ZOOM_SNAP {
        target
    } else {
        next
    }
}

/// Stores a captured physical key name; empty or invalid names clear the binding.
pub(crate) fn set_key(config: &mut Config, key: String, zoom: bool) {
    let field = if zoom {
        &mut config.zoom_key
    } else {
        &mut config.open_key
    };
    *field = if key.eq_ignore_ascii_case("none") || !control_key_valid(&key) {
        String::new()
    } else {
        key
    };
    normalize(config);
}

pub(crate) fn apply_settings(config: &mut Config, json: &str) {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
        return;
    };
    let Some(object) = value.as_object() else {
        return;
    };
    if let Some(value) = object.get("enabled").and_then(|v| v.as_bool()) {
        config.enabled = value;
    }
    if let Some(value) = object.get("zoom").and_then(|v| v.as_f64()) {
        config.zoom = value as f32;
    }
    if let Some(value) = object.get("zoom_key").and_then(|v| v.as_str()) {
        config.zoom_key = value.to_owned();
    }
    if let Some(value) = object.get("open_key").and_then(|v| v.as_str()) {
        config.open_key = value.to_owned();
    }
}

pub(crate) fn settings_json(config: &Config) -> String {
    serde_json::json!({
        "version": VERSION,
        "enabled": config.enabled,
        "zoom": config.zoom,
        "zoom_key": config.zoom_key.as_str(),
        "open_key": config.open_key.as_str(),
    })
    .to_string()
}

pub(crate) fn save_config(config: &Config) {
    let _ = settings::save(&settings_json(config));
}

pub(crate) fn normalize(config: &mut Config) {
    config.zoom = config.zoom.clamp(ZOOM_MIN, ZOOM_MAX);
    if config.zoom_key.eq_ignore_ascii_case("none") || !control_key_valid(&config.zoom_key) {
        config.zoom_key.clear();
    }
    if config.open_key.eq_ignore_ascii_case("none") || !control_key_valid(&config.open_key) {
        config.open_key.clear();
    }
}
