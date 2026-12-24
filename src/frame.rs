//! Per-frame driver: panel events, keybind capture, hold-key zoom and scroll adjust.

use mod_api::player_mod::cinnabar::extension::{camera, hud, input, panel};
use mod_api::PlayerMod;

use crate::config::*;
use crate::panel::*;
use crate::state::*;

pub(crate) struct Zoomify;

impl PlayerMod for Zoomify {
fn init() {
        with_state(|state| {
            let _ = panel::set_content(&panel_json(&state.config));
            save_config(&state.config);
        });
    }

fn frame() {
        let Ok(controls) = input::read_controls() else {
            return;
        };
        let native_editing = input::read_native_editing().unwrap_or(false);

        let mut dirty = false;
        let mut refresh = false;
        let mut rebuild_panel = false;
        let mut capture_started = false;

        with_state(|state| {
            if state.capture.is_none()
                && !state.config.open_key.is_empty()
                && controls
                    .keys_pressed
                    .iter()
                    .any(|key| key == &state.config.open_key)
            {
                let _ = panel::toggle();
            }

            for event in &controls.events {
                match event.id.as_str() {
                    "enabled" => {
                        let value = event.value != 0.0;
                        if state.config.enabled != value {
                            state.config.enabled = value;
                            dirty = true;
                        }
                    }
                    "zoom" => {
                        let value = event.value.clamp(ZOOM_MIN, ZOOM_MAX);
                        if state.config.zoom != value {
                            state.config.zoom = value;
                            dirty = true;
                            refresh = true;
                        }
                    }
                    "zoom_key" if event.value != 0.0 && !native_editing => {
                        state.capture = Some(Capture {
                            target: CaptureTarget::ZoomKey,
                            seconds_left: CAPTURE_SECONDS,
                            shown: CAPTURE_SECONDS as u32,
                        });
                        capture_started = true;
                        refresh = true;
                    }
                    "open_key" if event.value != 0.0 && !native_editing => {
                        state.capture = Some(Capture {
                            target: CaptureTarget::OpenKey,
                            seconds_left: CAPTURE_SECONDS,
                            shown: CAPTURE_SECONDS as u32,
                        });
                        capture_started = true;
                        refresh = true;
                    }
                    "save" if event.value != 0.0 => dirty = true,
                    "reset" if event.value != 0.0 => {
                        state.config = Config::default();
                        normalize(&mut state.config);
                        state.capture = None;
                        state.zoom_current = ZOOM_MAX;
                        state.zoom_shown = false;
                        state.zoom_shown_percent = -1;
                        clear_zoom_surface();
                        dirty = true;
                        rebuild_panel = true;
                        let _ = hud::local_message("Zoomify: defaults restored");
                    }
                    _ => {}
                }
            }

            if state.capture.is_some() && !native_editing && !capture_started {
                let zoom_target = matches!(
                    state.capture.as_ref().map(|capture| capture.target),
                    Some(CaptureTarget::ZoomKey)
                );
                if let Some(key) = controls
                    .keys_pressed
                    .iter()
                    .find(|key| !key.starts_with("Mouse"))
                {
                    match key.as_str() {
                        "Escape" => {
                            state.capture = None;
                            refresh = true;
                        }
                        "Delete" | "Backspace" => {
                            set_key(&mut state.config, String::new(), zoom_target);
                            state.capture = None;
                            dirty = true;
                            refresh = true;
                        }
                        _ => {
                            set_key(&mut state.config, key.clone(), zoom_target);
                            state.capture = None;
                            dirty = true;
                            refresh = true;
                            let name = if zoom_target { "zoom" } else { "panel" };
                            let _ = hud::local_message(&format!("Zoomify: {name} key set to {key}"));
                        }
                    }
                }
            }

            let mut capture_expired = false;
            if let Some(capture) = state.capture.as_mut() {
                capture.seconds_left -= controls.seconds;
                let shown = capture.seconds_left.ceil().max(0.0) as u32;
                if shown != capture.shown {
                    capture.shown = shown;
                    refresh = true;
                }
                capture_expired = capture.seconds_left <= 0.0;
            }
            if capture_expired {
                state.capture = None;
                refresh = true;
            }

            // Hold-key zoom: the smoothed percent chases the configured level
            // while the key is held and glides back to 100 on release, so both
            // zoom-in and zoom-out animate instead of snapping.
            let zoom_active = state.config.enabled
                && controls.gameplay
                && !state.config.zoom_key.is_empty()
                && controls
                    .keys_held
                    .iter()
                    .any(|key| key == &state.config.zoom_key);
            let target = if zoom_active {
                state.config.zoom
            } else {
                ZOOM_MAX
            };
            state.zoom_current = zoom_step(state.zoom_current, target, controls.seconds);
            let engaged = zoom_active || state.zoom_current < ZOOM_MAX - ZOOM_SNAP;

            if engaged && controls.gameplay {
                let scale = scale_for(state.zoom_current);
                let _ = camera::set_view_scale(scale, scale);
            }

            if zoom_active {
                // Scroll adjusts the zoom percent; the wheel claim below keeps the
                // hotbar from switching while the zoom key is held.
                if let Ok(scroll) = input::read_scroll() {
                    let delta = scroll.line_y + scroll.pixel_y / 16.0;
                    if delta != 0.0 {
                        let next = (state.config.zoom - delta * SCROLL_STEP)
                            .clamp(ZOOM_MIN, ZOOM_MAX);
                        if next != state.config.zoom {
                            state.config.zoom = next;
                            dirty = true;
                        }
                    }
                }
            }

            if engaged && controls.gameplay {
                let percent = state.zoom_current.round() as i32;
                if !state.zoom_shown || percent != state.zoom_shown_percent {
                    state.zoom_shown = true;
                    state.zoom_shown_percent = percent;
                    let _ = hud::set_surface(&zoom_surface(percent));
                }
            } else if state.zoom_shown {
                state.zoom_shown = false;
                state.zoom_shown_percent = -1;
                clear_zoom_surface();
            }

            // Claim the wheel only while the zoom key is held so scrolling zooms
            // instead of switching hotbar slots; an empty list releases the claim.
            let scroll_keys: Vec<String> = if state.config.enabled
                && !state.config.zoom_key.is_empty()
            {
                vec![state.config.zoom_key.clone()]
            } else {
                Vec::new()
            };
            let _ = input::reserve_scroll(&scroll_keys);

            let mut reserved: Vec<String> = Vec::new();
            if !state.config.open_key.is_empty() {
                reserved.push(state.config.open_key.clone());
            }
            if !state.config.zoom_key.is_empty() {
                reserved.push(state.config.zoom_key.clone());
            }
            let _ = input::reserve_keys(&reserved);

            if dirty {
                save_config(&state.config);
            }
            let panel_open = controls.panel_open;
            let just_opened = panel_open && !state.panel_open_prev;
            state.panel_open_prev = panel_open;
            if rebuild_panel {
                if panel_open {
                    state.panel_stale = false;
                    let _ = panel::set_content(&panel_json(&state.config));
                } else {
                    state.panel_stale = true;
                }
            } else if just_opened && state.panel_stale {
                state.panel_stale = false;
                let _ = panel::set_content(&panel_json(&state.config));
            } else if panel_open && (dirty || refresh) {
                let patch = refresh_patch(state);
                let _ = panel::update_content(&patch);
            } else if dirty || refresh {
                state.panel_stale = true;
            }
        });
    }
}

mod_api::export_player_mod!(Zoomify);
