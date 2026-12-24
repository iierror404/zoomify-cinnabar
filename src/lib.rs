//! zoomify: hold-a-key camera zoom with mouse-wheel adjustment for Cinnabar.
//!
//! Modules: [`config`] persisted settings, [`state`] per-instance state,
//! [`panel`] the JSON-UI settings document and HUD surfaces, [`frame`] the
//! per-frame driver.

mod config;
mod frame;
mod panel;
mod state;

#[cfg(test)]
mod tests;
