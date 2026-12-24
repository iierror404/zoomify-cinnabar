//! Settings panel document, control defs, keybind capture labels and HUD surfaces.

use mod_api::player_mod::cinnabar::extension::hud;

use crate::config::*;
use crate::state::{CaptureTarget, State};

pub(crate) const PANEL_WIDTH: u32 = 340;
pub(crate) const PANEL_HEIGHT: u32 = 380;
pub(crate) const ROW_X: f64 = 18.0;
pub(crate) const ROW_W: f64 = (PANEL_WIDTH as f64) - ROW_X * 2.0 - 8.0;
pub(crate) const ROW_Y0: f64 = 46.0;
pub(crate) const ROW_PITCH: f64 = 50.0;
pub(crate) const ROW_H: f64 = 44.0;
pub(crate) const PANEL_TITLE: &str = "Zoomify v0.1.0";
pub(crate) const COLOR_PANEL: [f64; 4] = [0.10, 0.11, 0.14, 0.72];
pub(crate) const COLOR_ROW: [f64; 4] = [0.17, 0.18, 0.21, 0.85];
pub(crate) const COLOR_ROW_HOVER: [f64; 4] = [0.25, 0.27, 0.31, 0.9];
pub(crate) const COLOR_ROW_PRESSED: [f64; 4] = [0.12, 0.13, 0.16, 0.9];
pub(crate) const COLOR_BUTTON: [f64; 4] = [0.16, 0.38, 0.72, 0.95];
pub(crate) const COLOR_BUTTON_HOVER: [f64; 4] = [0.23, 0.49, 0.86, 0.95];
pub(crate) const COLOR_BUTTON_PRESSED: [f64; 4] = [0.12, 0.30, 0.60, 0.95];
pub(crate) const COLOR_BORDER: [f64; 4] = [0.42, 0.52, 0.72, 0.9];
pub(crate) const COLOR_LABEL: [f64; 4] = [0.94, 0.95, 0.97, 1.0];
pub(crate) const COLOR_VALUE: [f64; 4] = [0.72, 0.80, 0.95, 1.0];
pub(crate) const COLOR_DESC: [f64; 4] = [0.52, 0.56, 0.62, 1.0];
pub(crate) const COLOR_TITLE: [f64; 4] = [0.30, 0.62, 0.95, 1.0];
pub(crate) const COLOR_TRACK: [f64; 4] = [0.07, 0.08, 0.10, 0.85];
pub(crate) const COLOR_TRACK_ON: [f64; 4] = [0.15, 0.45, 0.30, 0.9];
pub(crate) const COLOR_TRACK_OFF: [f64; 4] = [0.16, 0.18, 0.22, 0.9];
pub(crate) const COLOR_KNOB: [f64; 4] = [0.96, 0.97, 0.99, 1.0];
pub(crate) const COLOR_ACCENT: [f64; 4] = [0.30, 0.62, 0.95, 0.95];

/// One row of the settings panel.
pub(crate) struct Row {
    pub(crate) kind: &'static str,
    pub(crate) description: &'static str,
    pub(crate) button: bool,
}

pub(crate) const ROWS: &[Row] = &[
    Row { kind: "toggle", description: "Hold-key camera zoom.", button: false },
    Row { kind: "slider", description: "Field of view percent; lower zooms in.", button: false },
    Row { kind: "keybind", description: "Hold this key to zoom; scroll adjusts.", button: false },
    Row { kind: "keybind", description: "Toggle this panel.", button: false },
    Row { kind: "button", description: "Write settings to disk now.", button: true },
    Row { kind: "button", description: "Restore every default.", button: true },
];

/// Formats a slider value as a plain JSON number with fixed-point arithmetic.
pub(crate) fn num(v: f32) -> String {
    if !v.is_finite() {
        return "0.0".to_owned();
    }
    let scaled = (v * 1000.0).round() as i64;
    let int = scaled.div_euclid(1000);
    let frac = scaled.rem_euclid(1000);
    if frac == 0 {
        format!("{int}.0")
    } else {
        format!("{int}.{frac:03}")
    }
}

pub(crate) fn def_toggle(id: &str, label: &str, value: bool) -> String {
    format!(
        "{{\"kind\":\"toggle\",\"id\":\"{id}\",\"label\":\"{label}\",\"value\":{}}}",
        if value { "true" } else { "false" }
    )
}

pub(crate) fn def_slider(id: &str, label: &str, value: f32, min: f32, max: f32, step: f32) -> String {
    format!(
        "{{\"kind\":\"slider\",\"id\":\"{id}\",\"label\":\"{label}\",\"value\":{},\"min\":{},\"max\":{},\"step\":{}}}",
        num(value),
        num(min),
        num(max),
        num(step)
    )
}

pub(crate) fn def_button(id: &str, label: &str) -> String {
    format!("{{\"kind\":\"button\",\"id\":\"{id}\",\"label\":\"{label}\"}}")
}

pub(crate) fn def_keybind(id: &str, label: &str, key: &str) -> String {
    format!(
        "{{\"kind\":\"keybind\",\"id\":\"{id}\",\"label\":\"{label}\",\"key\":\"{}\",\"capturing\":false}}",
        escape_json(key)
    )
}

/// The controls array as one JSON string; order is the control index contract.
pub(crate) fn control_defs_json(config: &Config) -> String {
    let c = config;
    let defs = vec![
        def_toggle("enabled", "Zoom enabled", c.enabled),
        def_slider("zoom", "Zoom (%)", c.zoom, ZOOM_MIN, ZOOM_MAX, 1.0),
        def_keybind("zoom_key", "Zoom key", &c.zoom_key),
        def_keybind("open_key", "Open key", &c.open_key),
        def_button("save", "Save"),
        def_button("reset", "Reset defaults"),
    ];
    format!("[{}]", defs.join(","))
}

pub(crate) fn rounded(
    size: [f64; 2],
    offset: [f64; 2],
    radius: f64,
    color: [f64; 4],
) -> serde_json::Value {
    serde_json::json!({
        "type":"custom","renderer":"cinnabar_rounded_rectangle",
        "size":size,"offset":offset,
        "anchor_from":"top_left","anchor_to":"top_left",
        "radius":radius,"color":color
    })
}

pub(crate) fn label(
    name: &str,
    text: &str,
    size: [f64; 2],
    offset: [f64; 2],
    color: [f64; 4],
    scale: f64,
) -> serde_json::Value {
    serde_json::json!({
        "type":"label","text":text,"size":size,"offset":offset,
        "anchor_from":"top_left","anchor_to":"top_left",
        "text_alignment":"left","color":color,"shadow":false,
        "clip_children":true,"hide_hyphen":true,"localize":false,
        "font_scale_factor":scale,
        "bindings":[{"binding_name":name}]
    })
}

pub(crate) fn static_label(
    text: &str,
    size: [f64; 2],
    offset: [f64; 2],
    color: [f64; 4],
    scale: f64,
) -> serde_json::Value {
    let mut node = label("#unused", text, size, offset, color, scale);
    node.as_object_mut()
        .expect("label object")
        .remove("bindings");
    node
}

/// A rounded rect whose single scalar property tracks a `#row_i_*` data binding.
pub(crate) fn bound_rounded(
    size: [f64; 2],
    offset: [f64; 2],
    radius: f64,
    color: [f64; 4],
    binding: &str,
    override_: &str,
) -> serde_json::Value {
    let mut node = rounded(size, offset, radius, color);
    node["bindings"] = serde_json::json!([{
        "binding_name":binding,"binding_name_override":override_
    }]);
    node
}

/// The on/off switch drawn on toggle rows from the host's per-control bindings.
pub(crate) fn switch_node(index: usize, width: f64) -> serde_json::Value {
    serde_json::json!({"switch":{
        "type":"panel","size":[22,13],"offset":[width - 30.0,15.0],
        "anchor_from":"top_left","anchor_to":"top_left",
        "controls":[
            {"frame":rounded([24.0,15.0],[-1.0,-1.0],7.0,COLOR_BORDER)},
            {"track_off":bound_rounded([22.0,13.0],[0.0,0.0],6.5,COLOR_TRACK_OFF,
                &format!("#row_{index}_toggle_disabled"),"#visible")},
            {"track_on":bound_rounded([22.0,13.0],[0.0,0.0],6.5,COLOR_TRACK_ON,
                &format!("#row_{index}_toggle_enabled"),"#visible")},
            {"knob":bound_rounded([9.0,9.0],[1.5,2.0],4.5,COLOR_KNOB,
                &format!("#row_{index}_knob_offset"),"#offset")}
        ]
    }})
}

/// The outlined track and fill bar drawn on slider rows from `#row_i_fill`.
pub(crate) fn slider_node(index: usize, width: f64) -> serde_json::Value {
    let track = width - 16.0;
    serde_json::json!({"slider":{
        "type":"panel","size":[track,11],"offset":[8,31],
        "anchor_from":"top_left","anchor_to":"top_left",
        "controls":[
            {"frame":rounded([track + 2.0,13.0],[-1.0,-1.0],6.5,COLOR_BORDER)},
            {"track":rounded([track,11.0],[0.0,0.0],5.5,COLOR_TRACK)},
            {"fill_area":{"type":"panel","size":[track,11],"offset":[0,0],
                "anchor_from":"top_left","anchor_to":"top_left",
                "controls":[{"fill":bound_rounded(
                    [track,11.0],[0.0,0.0],5.5,COLOR_ACCENT,
                    &format!("#row_{index}_fill"),"#size_binding_x"
                )}]
            }}
        ]
    }})
}

pub(crate) fn row_node(index: usize, y: f64, row: &Row) -> serde_json::Value {
    let label_name = format!("#row_{index}_label");
    let value_name = format!("#row_{index}_value");
    let (background, hover, pressed) = if row.button {
        (COLOR_BUTTON, COLOR_BUTTON_HOVER, COLOR_BUTTON_PRESSED)
    } else {
        (COLOR_ROW, COLOR_ROW_HOVER, COLOR_ROW_PRESSED)
    };
    let mut children = Vec::new();
    children.push(serde_json::json!({
        "frame":rounded([ROW_W + 2.0, ROW_H + 2.0], [-1.0, -1.0], 7.0, COLOR_BORDER)
    }));
    for (name, color) in [
        ("bg", background),
        ("bg_hover", hover),
        ("bg_pressed", pressed),
    ] {
        children.push(serde_json::json!({
            name:rounded([ROW_W, ROW_H], [0.0, 0.0], 6.0, color)
        }));
    }
    match row.kind {
        "toggle" => children.push(switch_node(index, ROW_W)),
        "slider" => children.push(slider_node(index, ROW_W)),
        _ => {}
    }
    let label_width = if row.kind == "toggle" {
        ROW_W - 40.0
    } else {
        ROW_W - 72.0
    };
    let label_scale = if row.kind == "toggle" { 0.72 } else { 0.6 };
    children.push(serde_json::json!({
        "label":label(&label_name, &label_name, [label_width, 11.0], [8.0, 4.0], COLOR_LABEL, label_scale)
    }));
    if row.kind != "toggle" {
        children.push(serde_json::json!({
            "value":label(&value_name, &value_name, [56.0, 11.0], [ROW_W - 64.0, 4.0], COLOR_VALUE, 0.72)
        }));
    }
    children.push(serde_json::json!({
        "description":static_label(row.description, [ROW_W - 16.0, 10.0], [8.0, 20.0], COLOR_DESC, 0.62)
    }));
    serde_json::json!({
        "type":"button",
        "size":[ROW_W,ROW_H],
        "offset":[ROW_X,y],
        "anchor_from":"top_left","anchor_to":"top_left",
        "default_control":"bg",
        "hover_control":"bg_hover",
        "pressed_control":"bg_pressed",
        "button_mappings":[{"from_button_id":"button.menu_select","to_button_id":format!("mod.control:{index}"),"mapping_type":"pressed"}],
        "controls":children
    })
}

/// The full panel document: card, title, close button and one row per setting.
pub(crate) fn panel_document() -> String {
    let mut controls = vec![
        serde_json::json!({"card":rounded([PANEL_WIDTH as f64, PANEL_HEIGHT as f64], [0.0, 0.0], 8.0, COLOR_PANEL)}),
        serde_json::json!({"title":static_label(PANEL_TITLE, [220.0, 18.0], [(PANEL_WIDTH as f64 - 220.0) * 0.5, 9.0], COLOR_TITLE, 1.0)}),
        serde_json::json!({"close":close_node()}),
    ];
    for (index, row) in ROWS.iter().enumerate() {
        controls.push(serde_json::json!({format!("row_{index}"):row_node(index, ROW_Y0 + index as f64 * ROW_PITCH, row)}));
    }
    serde_json::json!({
        "namespace":"zoomify",
        "main":{"type":"panel","size":["100%","100%"],"controls":controls}
    })
    .to_string()
}

pub(crate) fn close_node() -> serde_json::Value {
    serde_json::json!({
        "type":"button","size":[22,22],"offset":[-10,10],
        "anchor_from":"top_right","anchor_to":"top_right",
        "default_control":"bg","hover_control":"bg_hover","pressed_control":"bg_pressed",
        "button_mappings":[{"from_button_id":"button.menu_select","to_button_id":"mod.close","mapping_type":"pressed"}],
        "controls":[
            {"bg":rounded([22.0,22.0],[0.0,0.0],5.0,COLOR_ROW)},
            {"bg_hover":rounded([22.0,22.0],[0.0,0.0],5.0,COLOR_ROW_HOVER)},
            {"bg_pressed":rounded([22.0,22.0],[0.0,0.0],5.0,COLOR_ROW_PRESSED)},
            {"x":{"type":"label","text":"X","size":[22,16],"offset":[0,3],
                "anchor_from":"top_left","anchor_to":"top_left",
                "color":COLOR_LABEL,"shadow":false,"localize":false,
                "text_alignment":"center"}}
        ]
    })
}

/// The full `set-content` payload for the settings panel.
pub(crate) fn panel_json(config: &Config) -> String {
    let document = panel_document();
    format!(
        "{{\"surface\":{{\"screen\":\"zoomify.main\",\"document\":\"{}\",\"bindings\":{{\"#title\":\"{}\"}}}},\"reference_size\":[{PANEL_WIDTH},{PANEL_HEIGHT}],\"controls\":{},\"capture_key\":false,\"show_gameplay_hud\":false,\"motion\":true}}",
        escape_json(&document),
        PANEL_TITLE,
        control_defs_json(config),
    )
}

/// Sparse live patch for control values and keybind capture state.
pub(crate) fn refresh_patch(state: &State) -> String {
    let config = &state.config;
    let keybind = |id: &str, key: &str, target: CaptureTarget| {
        let capturing = state
            .capture
            .as_ref()
            .is_some_and(|capture| capture.target == target);
        let shown = state.capture.as_ref().map(|capture| capture.shown).unwrap_or(0);
        let label = if capturing {
            format!("Recording {shown}s - press a key")
        } else {
            id.to_owned()
        };
        serde_json::json!({"id":id,"key":key,"capturing":capturing,"label":label})
    };
    serde_json::json!({
        "controls":[
            {"id":"enabled","value":config.enabled},
            {"id":"zoom","value":config.zoom},
            keybind("zoom_key", config.zoom_key.as_str(), CaptureTarget::ZoomKey),
            keybind("open_key", config.open_key.as_str(), CaptureTarget::OpenKey)
        ]
    })
    .to_string()
}

/// The zoom-level HUD pill shown while the zoom key is held.
pub(crate) fn zoom_surface(percent: i32) -> String {
    let document = serde_json::json!({
        "namespace":"zoomify",
        "root":{"type":"panel","size":["100%","100%"],"controls":[{
            "wrap":{"type":"panel","size":[150.0,24.0],"offset":[0.0,-96.0],
                "anchor_from":"bottom_middle","anchor_to":"bottom_middle",
                "controls":[
                    {"bg":rounded([150.0,24.0],[0.0,0.0],8.0,[0.05,0.06,0.09,0.6])},
                    {"text":{"type":"label","text":"#zoom","size":[140.0,16.0],
                        "offset":[5.0,4.0],
                        "anchor_from":"top_left","anchor_to":"top_left",
                        "color":COLOR_LABEL,"shadow":true,"clip_children":true,"hide_hyphen":true,
                        "localize":false,"font_scale_factor":0.9,
                        "text_alignment":"center",
                        "bindings":[{"binding_name":"#zoom"}]}}
                ]}
        }]}
    })
    .to_string();
    serde_json::json!({
        "screen":"zoomify.zoom",
        "document":document,
        "bindings":{"#zoom":format!("Zoom {percent}%")}
    })
    .to_string()
}

/// Clears the zoom-level HUD pill.
pub(crate) fn clear_zoom_surface() {
    let _ = hud::set_surface("");
}

/// Escapes one string the way `serde_json` does when embedding it as a JSON string value.
pub(crate) fn escape_json(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() + bytes.len() / 4);
    for &byte in bytes {
        match byte {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            0x08 => out.extend_from_slice(b"\\b"),
            0x0C => out.extend_from_slice(b"\\f"),
            0x00..=0x1F => {
                use std::fmt::Write;
                let mut buf = String::new();
                let _ = write!(buf, "\\u{byte:04x}");
                out.extend_from_slice(buf.as_bytes());
            }
            _ => out.push(byte),
        }
    }
    String::from_utf8(out).expect("JSON escaping preserves UTF-8")
}
