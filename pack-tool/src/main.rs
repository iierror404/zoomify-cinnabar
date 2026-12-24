use anyhow::{Context, Result, bail};
use std::borrow::Cow;
use wasm_encoder::Encode;

const GRANTS_SECTION: &str = "cinnabar:grants";
const ICON_SECTION: &str = "cinnabar:extension/icon@1";
const MAX_GRANTS_BYTES: usize = 16 * 1024;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("inspect") {
        let path = args.get(1).context("usage: pack-tool inspect COMPONENT.wasm")?;
        return inspect(path);
    }
    if args.first().map(String::as_str) == Some("icon") {
        let out = args.get(1).context("usage: pack-tool icon OUT.png")?;
        return write_icon(out);
    }
    if args.first().map(String::as_str) == Some("icon-arabic") {
        let out = args.get(1).context("usage: pack-tool icon-arabic OUT.png")?;
        return write_icon_arabic(out);
    }
    if args.first().map(String::as_str) == Some("icon-zoom") {
        let out = args.get(1).context("usage: pack-tool icon-zoom OUT.png")?;
        return write_icon_zoom(out);
    }
    let mut grants = None;
    let mut icon = None;
    let mut metadata: Vec<(&'static str, String)> = Vec::new();
    let mut rest = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--grants" => {
                grants = Some(args.next().context("--grants needs a path")?);
            }
            "--icon" => {
                icon = Some(args.next().context("--icon needs a path")?);
            }
            "--name" | "--version" | "--description" | "--authors" => {
                let value = args.next().context(format!("{arg} needs a value"))?;
                let section = match arg.as_str() {
                    "--name" => "component-name",
                    "--version" => "version",
                    "--description" => "description",
                    _ => "authors",
                };
                metadata.push((section, value));
            }
            _ => rest.push(arg),
        }
    }
    let (source, output) = match rest.as_slice() {
        [source, output] => (source.as_str(), output.as_str()),
        _ => bail!("usage: pack-tool [--grants REQUEST.json] [--icon ICON.png] [--name N] [--version V] [--description D] [--authors A] CORE.wasm COMPONENT.wasm"),
    };
    let core = std::fs::read(source).with_context(|| format!("read {source}"))?;
    let mut component = wit_component::ComponentEncoder::default()
        .module(&core)
        .context("encode core module")?
        .validate(true)
        .encode()
        .context("build component")?;
    if let Some(path) = grants {
        let request = std::fs::read(&path).with_context(|| format!("read {path}"))?;
        if request.len() > MAX_GRANTS_BYTES {
            bail!("grant request exceeds byte limit");
        }
        component.push(0);
        wasm_encoder::CustomSection {
            name: Cow::Borrowed(GRANTS_SECTION),
            data: Cow::Borrowed(request.as_slice()),
        }
        .encode(&mut component);
    }
    if let Some(path) = icon {
        let data = std::fs::read(&path).with_context(|| format!("read {path}"))?;
        component.push(0);
        wasm_encoder::CustomSection {
            name: Cow::Borrowed(ICON_SECTION),
            data: Cow::Owned(data),
        }
        .encode(&mut component);
    }
    for (section, value) in metadata {
        let data = if section == "component-name" {
            let mut names = wasm_encoder::ComponentNameSection::new();
            names.component(&value);
            let mut bytes = Vec::new();
            names.encode(&mut bytes);
            bytes
        } else {
            value.into_bytes()
        };
        component.push(0);
        wasm_encoder::CustomSection {
            name: Cow::Borrowed(section),
            data: Cow::Owned(data),
        }
        .encode(&mut component);
    }
    std::fs::write(output, component).with_context(|| format!("write {output}"))?;
    Ok(())
}

/// Renders the errox mark: a blue rounded badge with a white E, matching the panel logo.
fn write_icon(out: &str) -> Result<()> {
    const SIDE: usize = 256;
    const SS: usize = 4;
    const N: usize = SIDE * SS;
    // Badge: nearly full-bleed rounded square.
    let (bx, by, bs, br) = (4.0f64, 4.0f64, 248.0f64, 52.0f64);
    // E polygon in 24-unit view-box space, mapped to pixels (scale 6, offset 54/56).
    let e = [
        [4.0f64, 3.0],
        [20.0, 3.0],
        [20.0, 8.0],
        [8.0, 8.0],
        [8.0, 11.0],
        [16.0, 11.0],
        [16.0, 15.0],
        [8.0, 15.0],
        [8.0, 18.0],
        [20.0, 18.0],
        [20.0, 21.0],
        [4.0, 21.0],
    ];
    let map = |p: [f64; 2]| [p[0] * 6.0 + 54.0, p[1] * 6.0 + 56.0];
    let poly: Vec<[f64; 2]> = e.iter().map(|&p| map(p)).collect();
    let blue = [0.30f64, 0.62, 0.95];
    let white = [0.96f64, 0.97, 0.99];
    let mut buf = vec![0u8; SIDE * SIDE * 4];
    let mut accum = vec![[0f64; 4]; SIDE * SIDE];
    for y in 0..N {
        for x in 0..N {
            let px = (x as f64 + 0.5) / SS as f64;
            let py = (y as f64 + 0.5) / SS as f64;
            let qx = (px - (bx + bs / 2.0)).abs() - (bs / 2.0 - br);
            let qy = (py - (by + bs / 2.0)).abs() - (bs / 2.0 - br);
            let ox = qx.max(0.0);
            let oy = qy.max(0.0);
            let d = ox.hypot(oy) + qx.max(qy).min(0.0) - br;
            let badge = (0.5 - d).clamp(0.0, 1.0);
            let mut inside = false;
            for i in 0..poly.len() {
                let a = poly[i];
                let b = poly[(i + 1) % poly.len()];
                if (a[1] > py) != (b[1] > py)
                    && px < (b[0] - a[0]) * (py - a[1]) / (b[1] - a[1]) + a[0]
                {
                    inside = !inside;
                }
            }
            let e_cov = if inside { badge } else { 0.0 };
            let px_a = (y / SS) * SIDE + (x / SS);
            accum[px_a][3] += badge;
            accum[px_a][0] += white[0] * e_cov + blue[0] * (badge - e_cov);
            accum[px_a][1] += white[1] * e_cov + blue[1] * (badge - e_cov);
            accum[px_a][2] += white[2] * e_cov + blue[2] * (badge - e_cov);
        }
    }
    for (i, px) in accum.iter().enumerate() {
        let n = (SS * SS) as f64;
        buf[i * 4..i * 4 + 4].copy_from_slice(&[
            (px[0] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            (px[1] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            (px[2] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            (px[3] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
        ]);
    }
    let file = std::fs::File::create(out).with_context(|| format!("create {out}"))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), SIDE as u32, SIDE as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&buf)?;
    Ok(())
}

/// Renders the arabic-fix mark: a teal rounded badge with white "AR"
/// letters built from capsule primitives, matching the mod's name.
fn write_icon_arabic(out: &str) -> Result<()> {
    const SIDE: usize = 256;
    const SS: usize = 4;
    const N: usize = SIDE * SS;
    // Badge: nearly full-bleed rounded square.
    let (bx, by, bs, br) = (4.0f64, 4.0f64, 248.0f64, 52.0f64);
    // "AR" in 24-unit view-box space, mapped to pixels (scale 8, offset 32).
    // Capsule primitives: (ax, ay, bx, by, radius); a zero-length capsule is
    // a disc. The R bowl is a ring drawn separately below.
    const PRIMS: &[(f64, f64, f64, f64, f64)] = &[
        // A: left leg, right leg, crossbar.
        (4.0, 18.5, 8.0, 8.0, 1.05),
        (12.0, 18.5, 8.0, 8.0, 1.05),
        (5.6, 12.7, 10.4, 12.7, 0.95),
        // R: stem, diagonal leg.
        (14.6, 18.5, 14.6, 7.2, 1.0),
        (14.8, 12.6, 19.9, 18.4, 0.95),
    ];
    // R bowl: ring centered (18.2, 10.6), outer r 3.6, inner r 2.1.
    const BOWL: (f64, f64, f64, f64) = (18.2, 10.6, 3.6, 2.1);
    fn seg_dist(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
        let dx = bx - ax;
        let dy = by - ay;
        let len2 = dx * dx + dy * dy;
        let t = if len2 == 0.0 {
            0.0
        } else {
            (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
        };
        let cx = ax + t * dx;
        let cy = ay + t * dy;
        (px - cx).hypot(py - cy)
    }
    let teal = [0.08f64, 0.62, 0.55];
    let white = [0.96f64, 0.97, 0.99];
    let mut buf = vec![0u8; SIDE * SIDE * 4];
    let mut accum = vec![[0f64; 4]; SIDE * SIDE];
    for y in 0..N {
        for x in 0..N {
            let px = (x as f64 + 0.5) / SS as f64;
            let py = (y as f64 + 0.5) / SS as f64;
            let qx = (px - (bx + bs / 2.0)).abs() - (bs / 2.0 - br);
            let qy = (py - (by + bs / 2.0)).abs() - (bs / 2.0 - br);
            let ox = qx.max(0.0);
            let oy = qy.max(0.0);
            let d = ox.hypot(oy) + qx.max(qy).min(0.0) - br;
            let badge = (0.5 - d).clamp(0.0, 1.0);
            // Glyph coverage: max over capsule primitives in view-box space.
            let vx = (px - 32.0) / 8.0;
            let vy = (py - 32.0) / 8.0;
            let mut glyph = 0.0f64;
            for &(ax, ay, bx2, by2, r) in PRIMS {
                let cov = (r - seg_dist(vx, vy, ax, ay, bx2, by2) + 0.35).clamp(0.0, 1.0);
                glyph = glyph.max(cov);
            }
            // Ring coverage for the R bowl.
            let (cx, cy, ro, ri) = BOWL;
            let d = (vx - cx).hypot(vy - cy);
            let outer = (ro - d + 0.3).clamp(0.0, 1.0);
            let hole = (ri - d + 0.3).clamp(0.0, 1.0);
            glyph = glyph.max((outer - hole).max(0.0));
            let glyph = glyph * badge;
            let px_a = (y / SS) * SIDE + (x / SS);
            accum[px_a][3] += badge;
            accum[px_a][0] += white[0] * glyph + teal[0] * (badge - glyph);
            accum[px_a][1] += white[1] * glyph + teal[1] * (badge - glyph);
            accum[px_a][2] += white[2] * glyph + teal[2] * (badge - glyph);
        }
    }
    for (i, px) in accum.iter().enumerate() {
        let n = (SS * SS) as f64;
        buf[i * 4..i * 4 + 4].copy_from_slice(&[
            (px[0] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            (px[1] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            (px[2] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            (px[3] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
        ]);
    }
    let file = std::fs::File::create(out).with_context(|| format!("create {out}"))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), SIDE as u32, SIDE as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&buf)?;
    Ok(())
}

/// Renders the zoomify mark: a deep-navy rounded badge with a white magnifier —
/// a ring lens holding a plus sign, plus a diagonal handle capsule.
fn write_icon_zoom(out: &str) -> Result<()> {
    const SIDE: usize = 256;
    const SS: usize = 4;
    const N: usize = SIDE * SS;
    // Badge: nearly full-bleed rounded square.
    let (bx, by, bs, br) = (4.0f64, 4.0f64, 248.0f64, 52.0f64);
    // Glyph in 24-unit view-box space, mapped to pixels (scale 10, offset 14),
    // filling nearly the whole badge. One uniform 2.2-unit stroke throughout —
    // thick enough to survive 16px thumbnails: ring stroke = outer r - inner r,
    // handle and plus capsules at r 1.1.
    // Lens ring centered (9.0, 9.0): outer r 6.8, inner r 4.6.
    const LENS: (f64, f64, f64, f64) = (9.0, 9.0, 6.8, 4.6);
    // Plus inside the lens: two capsules through the center, half-length 2.5.
    const PLUS: [(f64, f64, f64, f64, f64); 2] = [
        (6.5, 9.0, 11.5, 9.0, 1.1),
        (9.0, 6.5, 9.0, 11.5, 1.1),
    ];
    // Handle capsule from (12.7, 12.7) to (19.5, 19.5), radius 1.1.
    const HANDLE: (f64, f64, f64, f64, f64) = (12.7, 12.7, 19.5, 19.5, 1.1);
    fn seg_dist(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
        let dx = bx - ax;
        let dy = by - ay;
        let len2 = dx * dx + dy * dy;
        let t = if len2 == 0.0 {
            0.0
        } else {
            (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
        };
        let cx = ax + t * dx;
        let cy = ay + t * dy;
        (px - cx).hypot(py - cy)
    }
    let navy = [0.08f64, 0.11, 0.20];
    let white = [0.95f64, 0.96, 0.99];
    let mut buf = vec![0u8; SIDE * SIDE * 4];
    let mut accum = vec![[0f64; 4]; SIDE * SIDE];
    for y in 0..N {
        for x in 0..N {
            let px = (x as f64 + 0.5) / SS as f64;
            let py = (y as f64 + 0.5) / SS as f64;
            let qx = (px - (bx + bs / 2.0)).abs() - (bs / 2.0 - br);
            let qy = (py - (by + bs / 2.0)).abs() - (bs / 2.0 - br);
            let ox = qx.max(0.0);
            let oy = qy.max(0.0);
            let d = ox.hypot(oy) + qx.max(qy).min(0.0) - br;
            let badge = (0.5 - d).clamp(0.0, 1.0);
            // Glyph coverage in view-box space.
            let vx = (px - 14.0) / 10.0;
            let vy = (py - 14.0) / 10.0;
            let (cx, cy, ro, ri) = LENS;
            let dist = (vx - cx).hypot(vy - cy);
            let outer = (ro - dist + 0.3).clamp(0.0, 1.0);
            let hole = (ri - dist + 0.3).clamp(0.0, 1.0);
            let mut glyph = (outer - hole).max(0.0);
            for &(ax, ay, bx2, by2, r) in &PLUS {
                glyph = glyph.max(
                    (r - seg_dist(vx, vy, ax, ay, bx2, by2) + 0.3).clamp(0.0, 1.0),
                );
            }
            let (ax, ay, bx2, by2, r) = HANDLE;
            glyph = glyph.max((r - seg_dist(vx, vy, ax, ay, bx2, by2) + 0.3).clamp(0.0, 1.0));
            let glyph = glyph * badge;
            let px_a = (y / SS) * SIDE + (x / SS);
            accum[px_a][3] += badge;
            accum[px_a][0] += white[0] * glyph + navy[0] * (badge - glyph);
            accum[px_a][1] += white[1] * glyph + navy[1] * (badge - glyph);
            accum[px_a][2] += white[2] * glyph + navy[2] * (badge - glyph);
        }
    }
    for (i, px) in accum.iter().enumerate() {
        let n = (SS * SS) as f64;
        buf[i * 4..i * 4 + 4].copy_from_slice(&[
            (px[0] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            (px[1] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            (px[2] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            (px[3] / n).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
        ]);
    }
    let file = std::fs::File::create(out).with_context(|| format!("create {out}"))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), SIDE as u32, SIDE as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&buf)?;
    Ok(())
}

fn inspect(path: &str) -> Result<()> {
    let bytes = std::fs::read(path).with_context(|| format!("read {path}"))?;
    let mut parser = wasmparser::Parser::new(0);
    let mut exports = Vec::new();
    let mut grants = None;
    for payload in parser.parse_all(&bytes) {
        match payload.context("parse component")? {
            wasmparser::Payload::CustomSection(section) => {
                if section.name() == GRANTS_SECTION {
                    grants = Some(section.data().to_vec());
                }
            }
            wasmparser::Payload::ComponentExportSection(section) => {
                for export in section {
                    let export = export.context("read export")?;
                    exports.push(export.name.0.to_owned());
                }
            }
            _ => {}
        }
    }
    println!("exports={exports:?}");
    match grants {
        Some(data) => println!("grants={}", String::from_utf8_lossy(&data)),
        None => println!("grants=<missing>"),
    }
    Ok(())
}
