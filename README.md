# Zoomify

A player mod for **Cinnabar** that adds hold-key camera zoom with mouse-wheel adjustment — like a spyglass, but with any key you choose.

## Features

- **Hold-to-zoom** — hold your configured key to narrow the field of view; release to restore your normal view
- **Custom zoom key** — bind any physical keyboard key from the panel (default `C`)
- **Scroll zoom** — while the zoom key is held, the mouse wheel increases or decreases the zoom level live (the wheel is claimed so the hotbar doesn't switch)
- **Zoom level HUD** — a small pill near the bottom of the screen shows the current zoom percent while active
- **Persistent settings** — keybinds and zoom level are saved between sessions
- **Settings panel** — press the panel key (default `J`) for toggles, sliders and click-to-bind key rows

## Installation

1. Import `zoomify.wasm` through the Cinnabar **Mods** library.
2. Approve the requested permissions: `controls`, `camera`, `hud`, `settings` — all standard player-mod grants.

## Usage

- **Hold `C`** (or your bound key) to zoom; **scroll** while holding to adjust the level.
- **`J`** opens the settings panel:
  - *Zoom enabled* — master toggle
  - *Zoom (%)* — field-of-view percent: `100` is normal, lower values zoom in (`10` is the strongest the camera API allows)
  - *Zoom key* / *Open key* — click the row, then press a key; `Esc` cancels, `Del`/`Backspace` clears
  - *Save* / *Reset defaults*

## How it works

- `camera.set-view-scale` narrows the FOV while the zoom key is held; omitting the call restores the player's own view automatically.
- `input.read-scroll` reads wheel deltas and `input.reserve-scroll` claims the wheel only while the zoom key is held, so scrolling zooms instead of cycling the hotbar.
- `input.reserve-keys` keeps both bound keys out of the gameplay router.
- The zoom percent persists through the `settings` grant as bounded JSON.

## Building

Requires the [Cinnabar](https://github.com/cinnabar-mc/cinnabar) workspace (`mod-api` path dependency):

```sh
cargo build -p zoomify-mod --target wasm32-unknown-unknown --release
cargo build --release --manifest-path pack-tool/Cargo.toml
pack-tool/target/release/pack-tool target/wasm32-unknown-unknown/release/zoomify.wasm zoomify.wasm \
    --grants grants.json --icon zoomify-icon.png --name "Zoomify" --version 0.1.0 \
    --description "..." --authors iierror404
```

`pack-tool/` is included in this repository — it embeds the grants request and metadata into a loadable Cinnabar component. Regenerate the icon with `pack-tool icon-zoom OUT.png`.

## Project layout

```
src/
  lib.rs     module wiring
  config.rs  persisted settings, zoom→FOV mapping, JSON (de)serialization
  state.rs   per-instance state and keybind capture
  panel.rs   JSON-UI settings document, control defs, zoom HUD surface
  frame.rs   per-frame driver: events, capture, zoom, scroll, key reserves
pack-tool/   component packer (grants + metadata + icon embedding)
```

## Known limitations

- Keyboard keys only for binds — mouse buttons are not captured as zoom keys.
- Zoom is hold-to-activate only; there is no toggle mode.
- Scroll adjusts the stored zoom level, which persists across sessions.

## License

Same as Cinnabar.
