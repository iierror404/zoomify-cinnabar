//! Per-instance mod state, loaded once from persisted settings.

use std::cell::RefCell;

use mod_api::player_mod::cinnabar::extension::settings;

use crate::config::{apply_settings, normalize, Config};

/// Which keybind row is recording a new key.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CaptureTarget {
    ZoomKey,
    OpenKey,
}

/// Countdown state while a keybind row records a new binding.
pub(crate) struct Capture {
    pub(crate) target: CaptureTarget,
    pub(crate) seconds_left: f32,
    pub(crate) shown: u32,
}

pub(crate) struct State {
    pub(crate) config: Config,
    pub(crate) capture: Option<Capture>,
    /// Smoothed zoom percent currently applied to the camera; 100 is unzoomed.
    pub(crate) zoom_current: f32,
    /// Whether the zoom-level HUD surface is currently posted.
    pub(crate) zoom_shown: bool,
    /// Last zoom percent drawn on the HUD surface.
    pub(crate) zoom_shown_percent: i32,
    // Panel content changed while closed; rebuild on next open.
    pub(crate) panel_stale: bool,
    pub(crate) panel_open_prev: bool,
}

impl State {
    pub(crate) fn load() -> Self {
        let mut config = Config::default();
        if let Ok(saved) = settings::load() {
            apply_settings(&mut config, &saved);
        }
        normalize(&mut config);
        Self {
            config,
            capture: None,
            zoom_current: crate::config::ZOOM_MAX,
            zoom_shown: false,
            zoom_shown_percent: -1,
            panel_stale: false,
            panel_open_prev: false,
        }
    }
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

pub(crate) fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.is_none() {
            *state = Some(State::load());
        }
        f(state.as_mut().expect("state initialized"))
    })
}
