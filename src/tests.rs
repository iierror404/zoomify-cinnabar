//! Config normalization, zoom scaling and settings round-trip checks.

use super::config::*;
use super::panel::panel_json;

#[test]
fn zoom_maps_to_fov_scale() {
    assert_eq!(scale_for(100.0), 1.0);
    assert_eq!(scale_for(50.0), 0.5);
    assert_eq!(scale_for(10.0), mod_api::MIN_VIEW_FOV_SCALE);
    assert_eq!(scale_for(1.0), mod_api::MIN_VIEW_FOV_SCALE);
}

#[test]
fn normalize_clamps_zoom_and_keys() {
    let mut config = Config {
        enabled: true,
        zoom: 250.0,
        zoom_key: "not a key!".to_owned(),
        open_key: "KeyJ".to_owned(),
    };
    normalize(&mut config);
    assert_eq!(config.zoom, ZOOM_MAX);
    assert!(config.zoom_key.is_empty());
    assert_eq!(config.open_key, "KeyJ");
}

#[test]
fn set_key_assigns_and_clears() {
    let mut config = Config::default();
    set_key(&mut config, "KeyV".to_owned(), true);
    assert_eq!(config.zoom_key, "KeyV");
    set_key(&mut config, "none".to_owned(), true);
    assert!(config.zoom_key.is_empty());
    set_key(&mut config, "KeyB".to_owned(), false);
    assert_eq!(config.open_key, "KeyB");
}

#[test]
fn settings_round_trip() {
    let mut config = Config::default();
    config.zoom = 33.0;
    config.zoom_key = "KeyN".to_owned();
    let json = settings_json(&config);
    let mut loaded = Config::default();
    apply_settings(&mut loaded, &json);
    normalize(&mut loaded);
    assert_eq!(loaded.zoom, 33.0);
    assert_eq!(loaded.zoom_key, "KeyN");
    assert_eq!(loaded.open_key, config.open_key);
}

#[test]
fn zoom_step_converges_and_snaps() {
    // Approaches the target without overshooting and lands exactly on it.
    let mut current = ZOOM_MAX;
    for _ in 0..120 {
        current = zoom_step(current, 50.0, 1.0 / 60.0);
    }
    assert_eq!(current, 50.0);
    // A single frame step stays finite, monotone and short of the target.
    let step = zoom_step(100.0, 50.0, 1.0 / 60.0);
    assert!(step > 50.0 && step < 100.0);
    // Zero dt changes nothing.
    assert_eq!(zoom_step(80.0, 50.0, 0.0), 80.0);
}

#[test]
fn panel_json_validates() {
    let json = panel_json(&Config::default());
    let panel: ui::mod_panel::Panel =
        serde_json::from_str(&json).expect("panel JSON parses");
    panel.validate().expect("panel validates");
}
