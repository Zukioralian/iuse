//! Export: txt, ansi, json, svg, html, png, jpg, gif, bmp, ppm.
//! Raster formats are encoded by hand, no image dependency, the
//! same approach as omni-fetch. The banner is a grid of block
//! cells, so rasterising needs no font: full and half blocks,
//! box drawing and the banner font glyphs are drawn procedurally.

use crate::{glyph, gradient_at, rgb, Color};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format { Txt, Ansi, Json, Svg, Html, Png, Jpg, Gif, Bmp, Ppm }

impl Format {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.to_lowercase().as_str() {
            "txt" | "text" => Self::Txt,
            "ansi" => Self::Ansi,
            "json" => Self::Json,
            "svg" => Self::Svg,
            "html" | "htm" => Self::Html,
            "png" => Self::Png,
            "jpg" | "jpeg" => Self::Jpg,
            "gif" => Self::Gif,
            "bmp" => Self::Bmp,
            "ppm" => Self::Ppm,
            _ => return None,
        })
    }
    pub fn binary(self) -> bool {
        matches!(self, Self::Png | Self::Jpg | Self::Gif | Self::Bmp | Self::Ppm)
    }
    #[allow(dead_code)]
    pub fn ext(self) -> &'static str {
        match self {
            Self::Txt => "txt", Self::Ansi => "ansi", Self::Json => "json",
            Self::Svg => "svg", Self::Html => "html", Self::Png => "png",
            Self::Jpg => "jpg", Self::Gif => "gif", Self::Bmp => "bmp",
            Self::Ppm => "ppm",
        }
    }
}

pub struct Opts {
    pub scale: usize,          // px per cell width; height is 2x
    pub width: Option<usize>,  // exact image width px
    pub height: Option<usize>, // exact image height px
    pub padding: Option<usize>,
    pub bg: (u8, u8, u8),
}

/// One styled cell of the rendered banner.
#[derive(Clone, Copy)]
pub struct Cell {
    pub ch: char,
    pub fg: (u8, u8, u8),
    pub ansi256: Option<u16>,
}

pub struct Art {
    pub rows: Vec<Vec<Cell>>,
    pub cols: usize,
}

impl Art {
    /// Build styled cells from plain lines. Colour is solid or a
    /// gradient across the whole art, same math as the terminal.
    pub fn new(lines: &[String], color: Color, grad: Option<(&[Color], &str)>) -> Self {
        let cols = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let h = lines.len();
        let stops: Option<Vec<(u8, u8, u8)>> =
            grad.map(|(s, _)| s.iter().map(|c| rgb(*c)).collect());
        let rows = lines.iter().enumerate().map(|(y, line)| {
            let mut row: Vec<Cell> = line.chars().enumerate().map(|(x, ch)| {
                let fg = match (&stops, grad) {
                    (Some(st), Some((_, gt))) => {
                        let pos = match gt {
                            "vertical" => y as f64 / (h - 1).max(1) as f64,
                            "diagonal" => (x + y) as f64
                                / ((cols - 1) + (h - 1)).max(1) as f64,
                            _ => x as f64 / (cols - 1).max(1) as f64,
                        };
                        gradient_at(st, pos)
                    }
                    _ => rgb(color),
                };
                let ansi256 = if grad.is_none() {
                    match color { Color::Ansi(n) => Some(n), _ => None }
                } else { None };
                Cell { ch, fg, ansi256 }
            }).collect();
            row.resize(cols, Cell { ch: ' ', fg: rgb(color), ansi256: None });
            row
        }).collect();
        Art { rows, cols }
    }
    pub fn plain(&self) -> String {
        self.rows.iter()
            .map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string())
            .collect::<Vec<_>>().join("\n")
    }
    pub fn ansi(&self) -> String {
        let mut out = Vec::new();
        for row in &self.rows {
            let mut buf = String::new();
            let mut last = None;
            for c in row {
                if c.ch == ' ' {
                    if last.is_some() { buf.push_str("\x1b[39m"); last = None; }
                    buf.push(' ');
                    continue;
                }
                if Some(c.fg) != last {
                    match c.ansi256 {
                        Some(n) => buf.push_str(&format!("\x1b[38;5;{n}m")),
                        None => buf.push_str(&format!(
                            "\x1b[38;2;{};{};{}m", c.fg.0, c.fg.1, c.fg.2)),
                    }
                    last = Some(c.fg);
                }
                buf.push(c.ch);
            }
            if last.is_some() { buf.push_str("\x1b[39m"); }
            out.push(buf.trim_end().to_string());
        }
        out.join("\n")
    }
}

fn hex(c: (u8, u8, u8)) -> String { format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2) }
fn esc(s: &str) -> String {
    // XML 1.0 forbids most control characters; drop them so the
    // document stays valid whatever the label contains.
    s.chars().filter(|c| !c.is_control() || *c == '\t')
        .collect::<String>()
        .replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn jesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn json(art: &Art, kind: &str, key: &str, label: &str, phrase: &str,
            color: Color, grad: Option<(&[Color], &str)>, layout: &str) -> String {
    let lines: Vec<String> = art.plain().lines()
        .map(|l| format!("\"{}\"", jesc(l))).collect();
    let grad_json = match grad {
        Some((stops, gt)) => format!(
            "{{\"type\":\"{gt}\",\"stops\":[{}]}}",
            stops.iter().map(|c| format!("\"{}\"", hex(rgb(*c))))
                .collect::<Vec<_>>().join(",")),
        None => "null".to_string(),
    };
    format!(
        "{{\"name\":\"{}\",\"label\":\"{}\",\"kind\":\"{kind}\",\"phrase\":\"{}\",\
         \"layout\":\"{layout}\",\"color\":\"{}\",\"gradient\":{grad_json},\
         \"cols\":{},\"rows\":{},\"art\":[{}]}}\n",
        jesc(key), jesc(label), jesc(phrase), hex(rgb(color)),
        art.cols, art.rows.len(), lines.join(","))
}

/// Filled half-cell runs of one row: (x, len, top, colour).
fn runs(art: &Art) -> Vec<(usize, usize, usize, bool, (u8, u8, u8))> {
    // (x, y, len, top_half, colour); full block emits both halves
    let mut out = Vec::new();
    for (y, row) in art.rows.iter().enumerate() {
        for top in [true, false] {
            let mut x = 0;
            while x < row.len() {
                let c = row[x];
                let filled = match c.ch {
                    '█' | '▓' | '▒' | '░' => true,
                    '▀' => top,
                    '▄' => !top,
                    ' ' => false,
                    _ => true, // letters and box drawing: whole cell in svg/html text path is separate
                };
                if !filled { x += 1; continue; }
                let start = x;
                while x < row.len() {
                    let c2 = row[x];
                    let f2 = match c2.ch {
                        '█' | '▓' | '▒' | '░' => true,
                        '▀' => top,
                        '▄' => !top,
                        ' ' => false,
                        _ => true,
                    };
                    if !f2 || c2.fg != c.fg { break; }
                    x += 1;
                }
                out.push((start, y, x - start, top, c.fg));
            }
        }
    }
    out
}

pub fn svg(art: &Art, opts: &Opts, title: &str) -> String {
    let scale = opts.scale.clamp(1, 200);
    let (cw, ch) = (scale, scale * 2);
    let pad = opts.padding.unwrap_or(scale * 2).min(4096);
    let w = opts.width.unwrap_or(art.cols * cw + pad * 2).clamp(1, 8192);
    let h = opts.height.unwrap_or(art.rows.len() * ch + pad * 2).clamp(1, 8192);
    let pad = pad.min(w / 2).min(h / 2);
    let sx = w.saturating_sub(pad * 2).max(1) as f64 / art.cols.max(1) as f64;
    let sy = h.saturating_sub(pad * 2).max(1) as f64 / art.rows.len().max(1) as f64;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" \
         viewBox=\"0 0 {w} {h}\">\n<title>{}</title>\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"{}\"/>\n",
        esc(title), hex(opts.bg));
    // Block art as rects; other glyphs (card borders, logo marks)
    // as monospace text so they stay readable.
    for (x, y, len, top, fg) in runs(art) {
        let ch0 = art.rows[y][x].ch;
        if !matches!(ch0, '█' | '▀' | '▄' | '▓' | '▒' | '░') { continue; }
        let opacity = match ch0 { '▓' => 0.75, '▒' => 0.5, '░' => 0.25, _ => 1.0 };
        s.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" \
             fill=\"{}\" fill-opacity=\"{opacity}\"/>\n",
            pad as f64 + x as f64 * sx,
            pad as f64 + y as f64 * sy + if top { 0.0 } else { sy / 2.0 },
            len as f64 * sx, sy / 2.0, hex(fg)));
    }
    // Monospace advance is about 0.6em; keep text inside its cells.
    let fs = (sy * 0.92).min(sx / 0.6);
    for (y, row) in art.rows.iter().enumerate() {
        let mut x = 0;
        while x < row.len() {
            let c = row[x];
            if c.ch == ' ' || matches!(c.ch, '█' | '▀' | '▄' | '▓' | '▒' | '░') {
                x += 1; continue;
            }
            let start = x;
            let mut text = String::new();
            while x < row.len() && row[x].fg == c.fg
                && !matches!(row[x].ch, '█' | '▀' | '▄' | '▓' | '▒' | '░') {
                text.push(row[x].ch);
                x += 1;
            }
            s.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" \
                 font-size=\"{fs:.1}\" textLength=\"{:.1}\" \
                 lengthAdjust=\"spacingAndGlyphs\" fill=\"{}\" \
                 xml:space=\"preserve\">{}</text>\n",
                pad as f64 + start as f64 * sx,
                pad as f64 + (y + 1) as f64 * sy - sy * 0.12,
                text.chars().count() as f64 * sx,
                hex(c.fg), esc(&text)));
        }
    }
    s.push_str("</svg>\n");
    s
}

pub fn html(art: &Art, opts: &Opts, title: &str) -> String {
    let mut body = String::new();
    for row in &art.rows {
        let mut x = 0;
        while x < row.len() {
            let c = row[x];
            if c.ch == ' ' { body.push(' '); x += 1; continue; }
            let start = x;
            let mut text = String::new();
            while x < row.len() && row[x].ch != ' ' && row[x].fg == c.fg {
                text.push(row[x].ch);
                x += 1;
            }
            let _ = start;
            body.push_str(&format!("<span style=\"color:{}\">{}</span>",
                                   hex(c.fg), esc(&text)));
        }
        body.push('\n');
    }
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>{}</title><style>body{{background:{};margin:0;display:grid;\
         place-items:center;min-height:100vh}}pre{{font-family:ui-monospace,\
         monospace;line-height:1.15;font-size:{}px}}</style></head>\
         <body><pre>{}</pre></body></html>\n",
        esc(title), hex(opts.bg), (opts.scale * 2).max(8), body)
}

// --- raster ---

pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>, // RGB
}

const MAX_DIM: usize = 8192;
const MAX_PIXELS: usize = 33_554_432;

pub fn raster(art: &Art, opts: &Opts) -> Result<Image, String> {
    let scale = opts.scale;
    if scale == 0 || scale > 200 {
        return Err(format!("scale {scale} is out of range (1-200)"));
    }
    let pad = opts.padding.unwrap_or(scale * 2);
    if pad > 4096 {
        return Err(format!("padding {pad} is out of range (0-4096)"));
    }
    let nat_w = art.cols.checked_mul(scale)
        .and_then(|v| v.checked_add(pad * 2))
        .ok_or("image size overflow")?;
    let nat_h = art.rows.len().checked_mul(scale * 2)
        .and_then(|v| v.checked_add(pad * 2))
        .ok_or("image size overflow")?;
    let (w, h) = match (opts.width, opts.height) {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None) => (w, ((nat_h as u128 * w as u128 / nat_w.max(1) as u128) as usize).max(1)),
        (None, Some(h)) => (((nat_w as u128 * h as u128 / nat_h.max(1) as u128) as usize).max(1), h),
        (None, None) => (nat_w, nat_h),
    };
    if w == 0 || h == 0 || w > MAX_DIM || h > MAX_DIM
        || w.checked_mul(h).map(|p| p > MAX_PIXELS).unwrap_or(true) {
        return Err(format!("image size {w}x{h} is out of range (max {MAX_DIM} per side)"));
    }
    let mut img = Image { w, h, px: vec![0; w * h * 3] };
    for i in 0..w * h {
        img.px[i * 3..i * 3 + 3].copy_from_slice(&[opts.bg.0, opts.bg.1, opts.bg.2]);
    }
    let inner_w = w.saturating_sub(pad * 2).max(1);
    let inner_h = h.saturating_sub(pad * 2).max(1);
    for (cy, row) in art.rows.iter().enumerate() {
        for (cx, cell) in row.iter().enumerate() {
            if cell.ch == ' ' { continue; }
            let x0 = pad + cx * inner_w / art.cols.max(1);
            let x1 = pad + (cx + 1) * inner_w / art.cols.max(1);
            let y0 = pad + cy * inner_h / art.rows.len().max(1);
            let y1 = pad + (cy + 1) * inner_h / art.rows.len().max(1);
            draw_cell(&mut img, cell, x0, x1.max(x0 + 1), y0, y1.max(y0 + 1), opts.bg);
        }
    }
    Ok(img)
}

fn fill(img: &mut Image, x0: usize, x1: usize, y0: usize, y1: usize, c: (u8, u8, u8)) {
    for y in y0..y1.min(img.h) {
        for x in x0..x1.min(img.w) {
            let i = (y * img.w + x) * 3;
            img.px[i..i + 3].copy_from_slice(&[c.0, c.1, c.2]);
        }
    }
}
fn blend(a: (u8, u8, u8), b: (u8, u8, u8), f: f64) -> (u8, u8, u8) {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * f).round() as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

fn draw_cell(img: &mut Image, cell: &Cell, x0: usize, x1: usize,
             y0: usize, y1: usize, bg: (u8, u8, u8)) {
    let (w, h) = (x1 - x0, y1 - y0);
    let mid = y0 + h / 2;
    match cell.ch {
        '█' => fill(img, x0, x1, y0, y1, cell.fg),
        '▀' => fill(img, x0, x1, y0, mid, cell.fg),
        '▄' => fill(img, x0, x1, mid, y1, cell.fg),
        '▌' => fill(img, x0, x0 + w / 2, y0, y1, cell.fg),
        '▐' => fill(img, x0 + w / 2, x1, y0, y1, cell.fg),
        '▓' => fill(img, x0, x1, y0, y1, blend(bg, cell.fg, 0.75)),
        '▒' => fill(img, x0, x1, y0, y1, blend(bg, cell.fg, 0.5)),
        '░' => fill(img, x0, x1, y0, y1, blend(bg, cell.fg, 0.25)),
        '─' | '━' => fill(img, x0, x1, y0 + h / 2 - (h / 16).max(1),
                          y0 + h / 2 + (h / 16).max(1), cell.fg),
        '│' | '┃' => fill(img, x0 + w / 2 - (w / 8).max(1),
                          x0 + w / 2 + (w / 8).max(1), y0, y1, cell.fg),
        '╭' | '┌' | '╔' => {
            fill(img, x0 + w / 2, x1, y0 + h / 2 - (h / 16).max(1),
                 y0 + h / 2 + (h / 16).max(1), cell.fg);
            fill(img, x0 + w / 2 - (w / 8).max(1), x0 + w / 2 + (w / 8).max(1),
                 y0 + h / 2, y1, cell.fg);
        }
        '╮' | '┐' | '╗' => {
            fill(img, x0, x0 + w / 2, y0 + h / 2 - (h / 16).max(1),
                 y0 + h / 2 + (h / 16).max(1), cell.fg);
            fill(img, x0 + w / 2 - (w / 8).max(1), x0 + w / 2 + (w / 8).max(1),
                 y0 + h / 2, y1, cell.fg);
        }
        '╰' | '└' | '╚' => {
            fill(img, x0 + w / 2, x1, y0 + h / 2 - (h / 16).max(1),
                 y0 + h / 2 + (h / 16).max(1), cell.fg);
            fill(img, x0 + w / 2 - (w / 8).max(1), x0 + w / 2 + (w / 8).max(1),
                 y0, y0 + h / 2, cell.fg);
        }
        '╯' | '┘' | '╝' => {
            fill(img, x0, x0 + w / 2, y0 + h / 2 - (h / 16).max(1),
                 y0 + h / 2 + (h / 16).max(1), cell.fg);
            fill(img, x0 + w / 2 - (w / 8).max(1), x0 + w / 2 + (w / 8).max(1),
                 y0, y0 + h / 2, cell.fg);
        }
        '●' | '⬤' => {
            for y in y0..y1 {
                for x in x0..x1 {
                    let dx = (x as f64 - (x0 + x1) as f64 / 2.0) / (w as f64 / 2.0);
                    let dy = (y as f64 - (y0 + y1) as f64 / 2.0) / (h as f64 / 2.0);
                    if dx * dx + dy * dy <= 1.0 {
                        fill(img, x, x + 1, y, y + 1, cell.fg);
                    }
                }
            }
        }
        '▲' => {
            for y in y0..y1 {
                let f = (y - y0) as f64 / h.max(1) as f64;
                let half = (w as f64 / 2.0 * f) as usize;
                fill(img, x0 + w / 2 - half, x0 + w / 2 + half, y, y + 1, cell.fg);
            }
        }
        '◆' | '◇' => {
            for y in y0..y1 {
                let f = 1.0 - ((y - y0) as f64 / h.max(1) as f64 * 2.0 - 1.0).abs();
                let half = (w as f64 / 2.0 * f) as usize;
                fill(img, x0 + w / 2 - half, x0 + w / 2 + half, y, y + 1, cell.fg);
            }
        }
        '·' | '•' => fill(img, x0 + w / 2 - (w / 8).max(1),
                          x0 + w / 2 + (w / 8).max(1),
                          y0 + h / 2 - (h / 16).max(1),
                          y0 + h / 2 + (h / 16).max(1), cell.fg),
        '/' => {
            for y in y0..y1 {
                let f = (y - y0) as f64 / h.max(1) as f64;
                let cx = x0 + ((1.0 - f) * w as f64) as usize;
                fill(img, cx.saturating_sub((w / 8).max(1)),
                     (cx + (w / 8).max(1)).min(x1), y, y + 1, cell.fg);
            }
        }
        ':' => {
            fill(img, x0 + w / 2 - (w / 8).max(1), x0 + w / 2 + (w / 8).max(1),
                 y0 + h / 4, y0 + h / 4 + (h / 8).max(1), cell.fg);
            fill(img, x0 + w / 2 - (w / 8).max(1), x0 + w / 2 + (w / 8).max(1),
                 y0 + 3 * h / 4, y0 + 3 * h / 4 + (h / 8).max(1), cell.fg);
        }
        c => {
            // Banner font glyph for letters, digits, punctuation,
            // inset so neighbouring text letters keep their spacing.
            if (c as u32) >= 0x1F000 {
                // Emoji and pictographs: ring with two eyes instead
                // of a solid block.
                for y in y0..y1 {
                    for x in x0..x1 {
                        let dx = (x as f64 - (x0 + x1) as f64 / 2.0) / (w as f64 / 2.0);
                        let dy = (y as f64 - (y0 + y1) as f64 / 2.0) / (h as f64 / 2.0);
                        let d = dx * dx + dy * dy;
                        let eye = (dx.abs() - 0.35).abs() < 0.12
                            && (dy + 0.25).abs() < 0.12;
                        if (0.72..=1.0).contains(&d) || eye {
                            fill(img, x, x + 1, y, y + 1, cell.fg);
                        }
                    }
                }
                return;
            }
            let up: String = c.to_uppercase().collect();
            let g = glyph(up.chars().next().unwrap_or(c));
            if g.iter().all(|r| r.trim().is_empty()) && c != ' ' {
                // Unknown glyph: hollow box, not a solid block.
                let t = (w / 8).max(1);
                fill(img, x0, x1, y0, y0 + t, cell.fg);
                fill(img, x0, x1, y1 - t, y1, cell.fg);
                fill(img, x0, x0 + t, y0, y1, cell.fg);
                fill(img, x1 - t, x1, y0, y1, cell.fg);
                return;
            }
            for (gy, row) in g.iter().enumerate() {
                for (gx, gc) in row.chars().enumerate() {
                    if gc != '#' { continue; }
                    let ix = w / 5;
                    let iy = h / 10;
                    let px0 = x0 + ix + gx * (w - 2 * ix) / 5;
                    let px1 = x0 + ix + (gx + 1) * (w - 2 * ix) / 5;
                    let py0 = y0 + iy + gy * (h - 2 * iy) / 6;
                    let py1 = y0 + iy + (gy + 1) * (h - 2 * iy) / 6;
                    fill(img, px0, px1.max(px0 + 1), py0, py1.max(py0 + 1), cell.fg);
                }
            }
        }
    }
}

pub fn encode(img: &Image, fmt: Format) -> Result<Vec<u8>, String> {
    Ok(match fmt {
        Format::Png => png(img),
        Format::Jpg => jpeg(img, 90)?,
        Format::Gif => gif(img)?,
        Format::Bmp => bmp(img),
        Format::Ppm => ppm(img),
        _ => return Err("not a raster format".into()),
    })
}

fn ppm(img: &Image) -> Vec<u8> {
    let mut out = format!("P6\n{} {}\n255\n", img.w, img.h).into_bytes();
    out.extend_from_slice(&img.px);
    out
}

fn bmp(img: &Image) -> Vec<u8> {
    let row = (img.w * 3 + 3) & !3;
    let size = 54 + row * img.h;
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(img.w as i32).to_le_bytes());
    out.extend_from_slice(&(img.h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for y in (0..img.h).rev() {
        let start = out.len();
        for x in 0..img.w {
            let i = (y * img.w + x) * 3;
            out.extend_from_slice(&[img.px[i + 2], img.px[i + 1], img.px[i]]);
        }
        out.resize(start + row, 0);
    }
    out
}

// --- PNG: RGB8, filter choice per row, fixed-Huffman deflate ---

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { 0xEDB8_8320 ^ (crc >> 1) } else { crc >> 1 };
        }
    }
    !crc
}
fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for &x in chunk { a += x as u32; b += a; }
        a %= 65521; b %= 65521;
    }
    (b << 16) | a
}
fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc_data = Vec::with_capacity(4 + data.len());
    crc_data.extend_from_slice(kind);
    crc_data.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_data).to_be_bytes());
}

struct Bits { out: Vec<u8>, acc: u32, n: u32 }
impl Bits {
    fn new() -> Self { Bits { out: Vec::new(), acc: 0, n: 0 } }
    fn put(&mut self, value: u32, len: u32) {
        self.acc |= value << self.n;
        self.n += len;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    fn code(&mut self, code: u32, len: u32) {
        // Huffman codes are written most-significant bit first.
        self.put(code.reverse_bits() >> (32 - len), len);
    }
    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 { self.out.push(self.acc as u8); }
        self.out
    }
}

fn deflate(data: &[u8]) -> Vec<u8> {
    // Fixed Huffman block, greedy LZ77 with hash chains.
    const LEN_BASE: [u16; 29] = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258];
    const LEN_EXTRA: [u32; 29] = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
    const DIST_BASE: [u16; 30] = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577];
    const DIST_EXTRA: [u32; 30] = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];
    let lit_code = |sym: u16| -> (u32, u32) {
        match sym {
            0..=143 => (0x30 + sym as u32, 8),
            144..=255 => (0x190 + (sym - 144) as u32, 9),
            256..=279 => ((sym - 256) as u32, 7),
            _ => (0xC0 + (sym - 280) as u32, 8),
        }
    };
    let mut bits = Bits::new();
    bits.put(1, 1); // BFINAL
    bits.put(1, 2); // BTYPE fixed
    let hash = |i: usize| -> usize {
        let v = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], 0]);
        ((v.wrapping_mul(0x9E37_79B1)) >> 18) as usize & 0x3FFF
    };
    let mut head = vec![usize::MAX; 0x4000];
    let mut prev = vec![usize::MAX; data.len()];
    let mut i = 0;
    while i < data.len() {
        let (mut best_len, mut best_dist) = (0usize, 0usize);
        if i + 3 <= data.len() {
            let h = hash(i);
            let mut cand = head[h];
            let mut tries = 0;
            while cand != usize::MAX && i - cand <= 32768 && tries < 64 {
                let mut len = 0;
                while i + len < data.len() && len < 258
                    && data[cand + len] == data[i + len] { len += 1; }
                if len > best_len { best_len = len; best_dist = i - cand; }
                if len >= 258 { break; }
                cand = prev[cand];
                tries += 1;
            }
            prev[i] = head[h];
            head[h] = i;
        }
        if best_len >= 3 {
            let li = (0..29).rev().find(|&k| LEN_BASE[k] as usize <= best_len).unwrap();
            let (code, len) = lit_code(257 + li as u16);
            bits.code(code, len);
            if LEN_EXTRA[li] > 0 {
                bits.put((best_len - LEN_BASE[li] as usize) as u32, LEN_EXTRA[li]);
            }
            let di = (0..30).rev().find(|&k| DIST_BASE[k] as usize <= best_dist).unwrap();
            bits.code(di as u32, 5);
            if DIST_EXTRA[di] > 0 {
                bits.put((best_dist - DIST_BASE[di] as usize) as u32, DIST_EXTRA[di]);
            }
            // Index skipped positions so later matches stay dense.
            for j in i + 1..(i + best_len).min(data.len().saturating_sub(2)) {
                let h = hash(j);
                prev[j] = head[h];
                head[h] = j;
            }
            i += best_len;
        } else {
            let (code, len) = lit_code(data[i] as u16);
            bits.code(code, len);
            i += 1;
        }
    }
    let (code, len) = lit_code(256);
    bits.code(code, len);
    bits.finish()
}

fn png(img: &Image) -> Vec<u8> {
    let stride = img.w * 3;
    let mut raw = Vec::with_capacity((stride + 1) * img.h);
    for y in 0..img.h {
        let row = &img.px[y * stride..(y + 1) * stride];
        // Filter 1 (Sub) usually wins on flat banner art; score both.
        let score = |f: u8| -> u64 {
            row.iter().enumerate().map(|(x, &v)| {
                let pred = match f {
                    1 if x >= 3 => row[x - 3],
                    2 if y > 0 => img.px[(y - 1) * stride + x],
                    _ => 0,
                };
                (v.wrapping_sub(pred) as i8).unsigned_abs() as u64
            }).sum()
        };
        let f = [0u8, 1, 2].into_iter().min_by_key(|&f| score(f)).unwrap();
        raw.push(f);
        for (x, &v) in row.iter().enumerate() {
            let pred = match f {
                1 if x >= 3 => row[x - 3],
                2 if y > 0 => img.px[(y - 1) * stride + x],
                _ => 0,
            };
            raw.push(v.wrapping_sub(pred));
        }
    }
    let mut zlib = vec![0x78, 0x9C];
    zlib.extend_from_slice(&deflate(&raw));
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());
    let mut out = Vec::new();
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(img.w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(img.h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &zlib);
    chunk(&mut out, b"IEND", &[]);
    out
}

// --- GIF: median-cut palette, LZW ---

fn gif(img: &Image) -> Result<Vec<u8>, String> {
    if img.w > u16::MAX as usize || img.h > u16::MAX as usize {
        return Err("gif size limit is 65535 per side".into());
    }
    // Collect colours; banner art has few, gradients get cut down.
    let mut colors: Vec<[u8; 3]> = Vec::new();
    let mut seen: std::collections::HashSet<[u8; 3]> = Default::default();
    for px in img.px.chunks_exact(3) {
        let c = [px[0], px[1], px[2]];
        if seen.insert(c) {
            colors.push(c);
            if colors.len() > 4096 { break; }
        }
    }
    let cube = colors.len() > 256;
    let palette: Vec<[u8; 3]> = if colors.len() <= 256 {
        colors
    } else {
        // 3-3-2 cube fallback for gradient art.
        (0..256).map(|i| [
            ((i >> 5) & 7) as u8 * 36, ((i >> 2) & 7) as u8 * 36, (i & 3) as u8 * 85,
        ]).collect()
    };
    let nearest = |c: [u8; 3]| -> u8 {
        palette.iter().enumerate().min_by_key(|(_, p)| {
            let d = |a: u8, b: u8| (a as i32 - b as i32).pow(2);
            d(c[0], p[0]) + d(c[1], p[1]) + d(c[2], p[2])
        }).map(|(i, _)| i as u8).unwrap_or(0)
    };
    let mut cache: std::collections::HashMap<[u8; 3], u8> = Default::default();
    let indices: Vec<u8> = img.px.chunks_exact(3).map(|px| {
        let c = [px[0], px[1], px[2]];
        if cube {
            // 3-3-2 cube palette: index straight from the channels.
            return ((c[0] as usize / 36) << 5 | (c[1] as usize / 36) << 2
                | c[2] as usize / 85) as u8;
        }
        *cache.entry(c).or_insert_with(|| nearest(c))
    }).collect();
    let mut out = Vec::new();
    out.extend_from_slice(b"GIF89a");
    out.extend_from_slice(&(img.w as u16).to_le_bytes());
    out.extend_from_slice(&(img.h as u16).to_le_bytes());
    out.extend_from_slice(&[0xF7, 0, 0]); // 256-colour global palette
    for i in 0..256 {
        out.extend_from_slice(&palette.get(i).copied().unwrap_or([0, 0, 0]));
    }
    out.push(0x2C);
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(img.w as u16).to_le_bytes());
    out.extend_from_slice(&(img.h as u16).to_le_bytes());
    out.push(0);
    out.push(8); // LZW minimum code size
    let compressed = gif_lzw(&indices);
    for part in compressed.chunks(255) {
        out.push(part.len() as u8);
        out.extend_from_slice(part);
    }
    out.push(0);
    out.push(0x3B);
    Ok(out)
}

fn gif_lzw(indices: &[u8]) -> Vec<u8> {
    const CLEAR: u16 = 256;
    const EOI: u16 = 257;
    let mut bits = Bits::new();
    let mut table: std::collections::HashMap<(u16, u8), u16> = Default::default();
    let mut next = 258u16;
    let mut code_len = 9u32;
    bits.put(CLEAR as u32, code_len);
    let mut prefix: Option<u16> = None;
    for &idx in indices {
        match prefix {
            None => prefix = Some(idx as u16),
            Some(p) => {
                if let Some(&code) = table.get(&(p, idx)) {
                    prefix = Some(code);
                } else {
                    bits.put(p as u32, code_len);
                    if next < 4096 {
                        table.insert((p, idx), next);
                        next += 1;
                        if next > (1 << code_len) && code_len < 12 {
                            code_len += 1;
                        }
                    } else {
                        bits.put(CLEAR as u32, code_len);
                        table.clear();
                        next = 258;
                        code_len = 9;
                    }
                    prefix = Some(idx as u16);
                }
            }
        }
    }
    if let Some(p) = prefix { bits.put(p as u32, code_len); }
    bits.put(EOI as u32, code_len);
    bits.finish()
}

// --- JPEG: baseline DCT, 4:4:4, standard Huffman tables ---

const ZIGZAG: [usize; 64] = [
    0,1,8,16,9,2,3,10,17,24,32,25,18,11,4,5,12,19,26,33,40,48,41,34,27,20,13,6,7,14,21,28,
    35,42,49,56,57,50,43,36,29,22,15,23,30,37,44,51,58,59,52,45,38,31,39,46,53,60,61,54,47,55,62,63,
];
const QY: [u16; 64] = [
    16,11,10,16,24,40,51,61,12,12,14,19,26,58,60,55,14,13,16,24,40,57,69,56,
    14,17,22,29,51,87,80,62,18,22,37,56,68,109,103,77,24,35,55,64,81,104,113,92,
    49,64,78,87,103,121,120,101,72,92,95,98,112,100,103,99,
];
const QC: [u16; 64] = [
    17,18,24,47,99,99,99,99,18,21,26,66,99,99,99,99,24,26,56,99,99,99,99,99,
    47,66,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,
    99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,
];
// Annex K Huffman code lengths and symbols.
const DC_L_BITS: [u8; 16] = [0,1,5,1,1,1,1,1,1,0,0,0,0,0,0,0];
const DC_L_VALS: [u8; 12] = [0,1,2,3,4,5,6,7,8,9,10,11];
const DC_C_BITS: [u8; 16] = [0,3,1,1,1,1,1,1,1,1,1,0,0,0,0,0];
const DC_C_VALS: [u8; 12] = [0,1,2,3,4,5,6,7,8,9,10,11];
const AC_L_BITS: [u8; 16] = [0,2,1,3,3,2,4,3,5,5,4,4,0,0,1,0x7d];
const AC_L_VALS: [u8; 162] = [
    0x01,0x02,0x03,0x00,0x04,0x11,0x05,0x12,0x21,0x31,0x41,0x06,0x13,0x51,0x61,0x07,
    0x22,0x71,0x14,0x32,0x81,0x91,0xa1,0x08,0x23,0x42,0xb1,0xc1,0x15,0x52,0xd1,0xf0,
    0x24,0x33,0x62,0x72,0x82,0x09,0x0a,0x16,0x17,0x18,0x19,0x1a,0x25,0x26,0x27,0x28,
    0x29,0x2a,0x34,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,0x49,
    0x4a,0x53,0x54,0x55,0x56,0x57,0x58,0x59,0x5a,0x63,0x64,0x65,0x66,0x67,0x68,0x69,
    0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x83,0x84,0x85,0x86,0x87,0x88,0x89,
    0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,0xa6,0xa7,
    0xa8,0xa9,0xaa,0xb2,0xb3,0xb4,0xb5,0xb6,0xb7,0xb8,0xb9,0xba,0xc2,0xc3,0xc4,0xc5,
    0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda,0xe1,0xe2,
    0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf1,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,
    0xf9,0xfa,
];
const AC_C_BITS: [u8; 16] = [0,2,1,2,4,4,3,4,7,5,4,4,0,1,2,0x77];
const AC_C_VALS: [u8; 162] = [
    0x00,0x01,0x02,0x03,0x11,0x04,0x05,0x21,0x31,0x06,0x12,0x41,0x51,0x07,0x61,0x71,
    0x13,0x22,0x32,0x81,0x08,0x14,0x42,0x91,0xa1,0xb1,0xc1,0x09,0x23,0x33,0x52,0xf0,
    0x15,0x62,0x72,0xd1,0x0a,0x16,0x24,0x34,0xe1,0x25,0xf1,0x17,0x18,0x19,0x1a,0x26,
    0x27,0x28,0x29,0x2a,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,
    0x49,0x4a,0x53,0x54,0x55,0x56,0x57,0x58,0x59,0x5a,0x63,0x64,0x65,0x66,0x67,0x68,
    0x69,0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x82,0x83,0x84,0x85,0x86,0x87,
    0x88,0x89,0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,
    0xa6,0xa7,0xa8,0xa9,0xaa,0xb2,0xb3,0xb4,0xb5,0xb6,0xb7,0xb8,0xb9,0xba,0xc2,0xc3,
    0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda,
    0xe2,0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,
    0xf9,0xfa,
];

struct Huff { codes: [(u32, u32); 256] }
fn huff(bits: &[u8; 16], vals: &[u8]) -> Huff {
    let mut codes = [(0u32, 0u32); 256];
    let (mut code, mut k) = (0u32, 0usize);
    for (i, &count) in bits.iter().enumerate() {
        for _ in 0..count {
            codes[vals[k] as usize] = (code, i as u32 + 1);
            code += 1;
            k += 1;
        }
        code <<= 1;
    }
    Huff { codes }
}

struct JpegBits { out: Vec<u8>, acc: u32, n: u32 }
impl JpegBits {
    fn put(&mut self, value: u32, len: u32) {
        if len == 0 { return; }
        self.acc = (self.acc << len) | (value & ((1u32 << len) - 1));
        self.n += len;
        while self.n >= 8 {
            let byte = (self.acc >> (self.n - 8)) as u8;
            self.out.push(byte);
            if byte == 0xFF { self.out.push(0); }
            self.n -= 8;
            self.acc &= (1u32 << self.n) - 1;
        }
    }
    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            let byte = ((self.acc << (8 - self.n)) | ((1u32 << (8 - self.n)) - 1)) as u8;
            self.out.push(byte);
            if byte == 0xFF { self.out.push(0); }
        }
        self.out
    }
}

fn scaled_quant(base: &[u16; 64], quality: u32) -> [u16; 64] {
    let scale = if quality < 50 { 5000 / quality.max(1) } else { 200 - quality * 2 };
    let mut out = [0u16; 64];
    for i in 0..64 {
        out[i] = ((base[i] as u32 * scale + 50) / 100).clamp(1, 255) as u16;
    }
    out
}

fn jpeg(img: &Image, quality: u32) -> Result<Vec<u8>, String> {
    if img.w > u16::MAX as usize || img.h > u16::MAX as usize {
        return Err("jpeg size limit is 65535 per side".into());
    }
    let qy = scaled_quant(&QY, quality);
    let qc = scaled_quant(&QC, quality);
    let dc_l = huff(&DC_L_BITS, &DC_L_VALS);
    let ac_l = huff(&AC_L_BITS, &AC_L_VALS);
    let dc_c = huff(&DC_C_BITS, &DC_C_VALS);
    let ac_c = huff(&AC_C_BITS, &AC_C_VALS);
    let mut out = vec![0xFF, 0xD8];
    let marker = |out: &mut Vec<u8>, code: u8, payload: &[u8]| {
        out.extend_from_slice(&[0xFF, code]);
        out.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
        out.extend_from_slice(payload);
    };
    // DQT
    let mut dqt = vec![0u8];
    for &i in &ZIGZAG { dqt.push(qy[i] as u8); }
    dqt.push(1);
    for &i in &ZIGZAG { dqt.push(qc[i] as u8); }
    marker(&mut out, 0xDB, &dqt);
    // SOF0: 3 components, 4:4:4
    let mut sof = vec![8u8];
    sof.extend_from_slice(&(img.h as u16).to_be_bytes());
    sof.extend_from_slice(&(img.w as u16).to_be_bytes());
    sof.push(3);
    sof.extend_from_slice(&[1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1]);
    marker(&mut out, 0xC0, &sof);
    // DHT
    let mut dht = Vec::new();
    for (id, bits, vals) in [
        (0x00u8, &DC_L_BITS, &DC_L_VALS[..]),
        (0x10, &AC_L_BITS, &AC_L_VALS[..]),
        (0x01, &DC_C_BITS, &DC_C_VALS[..]),
        (0x11, &AC_C_BITS, &AC_C_VALS[..]),
    ] {
        dht.push(id);
        dht.extend_from_slice(bits);
        dht.extend_from_slice(vals);
    }
    marker(&mut out, 0xC4, &dht);
    // SOS
    marker(&mut out, 0xDA, &[3, 1, 0x00, 2, 0x11, 3, 0x11, 0, 63, 0]);

    let mut bits = JpegBits { out: Vec::new(), acc: 0, n: 0 };
    let mut pred = [0i32; 3];
    // Cosine table for the forward DCT.
    let mut cos = [[0f64; 8]; 8];
    for u in 0..8 {
        for x in 0..8 {
            cos[u][x] = ((2 * x + 1) as f64 * u as f64 * std::f64::consts::PI / 16.0).cos();
        }
    }
    for by in (0..img.h).step_by(8) {
        for bx in (0..img.w).step_by(8) {
            for comp in 0..3 {
                let mut block = [0f64; 64];
                for y in 0..8 {
                    for x in 0..8 {
                        let px = (bx + x).min(img.w - 1);
                        let py = (by + y).min(img.h - 1);
                        let i = (py * img.w + px) * 3;
                        let (r, g, b) = (img.px[i] as f64, img.px[i + 1] as f64,
                                         img.px[i + 2] as f64);
                        block[y * 8 + x] = match comp {
                            0 => 0.299 * r + 0.587 * g + 0.114 * b - 128.0,
                            1 => -0.168736 * r - 0.331264 * g + 0.5 * b,
                            _ => 0.5 * r - 0.418688 * g - 0.081312 * b,
                        };
                    }
                }
                let quant = if comp == 0 { &qy } else { &qc };
                let mut coef = [0i32; 64];
                for v in 0..8 {
                    for u in 0..8 {
                        let mut sum = 0.0;
                        for y in 0..8 {
                            for x in 0..8 {
                                sum += block[y * 8 + x] * cos[u][x] * cos[v][y];
                            }
                        }
                        let cu = if u == 0 { std::f64::consts::FRAC_1_SQRT_2 } else { 1.0 };
                        let cv = if v == 0 { std::f64::consts::FRAC_1_SQRT_2 } else { 1.0 };
                        let val = sum * cu * cv / 4.0;
                        coef[v * 8 + u] = (val / quant[v * 8 + u] as f64).round() as i32;
                    }
                }
                let zz: Vec<i32> = ZIGZAG.iter().map(|&i| coef[i]).collect();
                let (dc, ac) = if comp == 0 { (&dc_l, &ac_l) } else { (&dc_c, &ac_c) };
                let diff = zz[0] - pred[comp];
                pred[comp] = zz[0];
                let cat = category(diff);
                let (code, len) = dc.codes[cat as usize];
                bits.put(code, len);
                if cat > 0 { bits.put(encode_bits(diff, cat), cat); }
                let mut run = 0u32;
                for &v in &zz[1..] {
                    if v == 0 { run += 1; continue; }
                    while run > 15 {
                        let (code, len) = ac.codes[0xF0];
                        bits.put(code, len);
                        run -= 16;
                    }
                    let cat = category(v);
                    let (code, len) = ac.codes[((run << 4) | cat) as usize];
                    bits.put(code, len);
                    bits.put(encode_bits(v, cat), cat);
                    run = 0;
                }
                if run > 0 {
                    let (code, len) = ac.codes[0x00];
                    bits.put(code, len);
                }
            }
        }
    }
    out.extend_from_slice(&bits.finish());
    out.extend_from_slice(&[0xFF, 0xD9]);
    Ok(out)
}
fn category(v: i32) -> u32 {
    let mut v = v.unsigned_abs();
    let mut n = 0;
    while v > 0 { n += 1; v >>= 1; }
    n
}
fn encode_bits(v: i32, cat: u32) -> u32 {
    if v >= 0 { v as u32 } else { (v - 1) as u32 & ((1u32 << cat) - 1) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Art {
        Art::new(&["█▀▄ █".to_string(), "█ █ █".to_string()],
                 Color::Ansi(81), None)
    }
    #[test]
    fn formats_parse() {
        assert_eq!(Format::parse("PNG"), Some(Format::Png));
        assert_eq!(Format::parse("jpeg"), Some(Format::Jpg));
        assert_eq!(Format::parse("nope"), None);
    }
    #[test]
    fn raster_encoders() {
        let opts = Opts { scale: 4, width: None, height: None,
                          padding: Some(2), bg: (0, 0, 0) };
        let img = raster(&sample(), &opts).unwrap();
        assert_eq!((img.w, img.h), (5 * 4 + 4, 2 * 8 + 4));
        let png = encode(&img, Format::Png).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[12..16], b"IHDR");
        let jpg = encode(&img, Format::Jpg).unwrap();
        assert_eq!(&jpg[..2], &[0xFF, 0xD8]);
        assert_eq!(&jpg[jpg.len() - 2..], &[0xFF, 0xD9]);
        let gif = encode(&img, Format::Gif).unwrap();
        assert_eq!(&gif[..6], b"GIF89a");
        assert_eq!(*gif.last().unwrap(), 0x3B);
        let bmp = encode(&img, Format::Bmp).unwrap();
        assert_eq!(&bmp[..2], b"BM");
        assert_eq!(bmp.len(),
                   u32::from_le_bytes(bmp[2..6].try_into().unwrap()) as usize);
        let ppm = encode(&img, Format::Ppm).unwrap();
        assert!(ppm.starts_with(b"P6\n"));
    }
    #[test]
    fn text_formats() {
        let art = sample();
        let opts = Opts { scale: 10, width: None, height: None,
                          padding: None, bg: (24, 24, 37) };
        assert!(svg(&art, &opts, "t").contains("<rect"));
        assert!(html(&art, &opts, "t").contains("<pre>"));
        let j = json(&art, "distro", "arch", "Arch", "I USE ARCH BTW",
                     Color::Ansi(81), None, "banner");
        assert!(j.contains("\"label\":\"Arch\""));
        assert!(art.ansi().contains("\x1b[38;5;81m"));
    }
    #[test]
    fn escaping_control_chars() {
        let art = Art::new(&["a\x1b[31mb".to_string()], Color::Ansi(81), None);
        let j = json(&art, "distro", "x\u{1}", "l\u{2}", "p", Color::Ansi(81), None, "banner");
        assert!(!j.contains('\u{1}') && j.contains("\\u0001"));
        let opts = Opts { scale: 10, width: None, height: None,
                          padding: None, bg: (0, 0, 0) };
        let svg = svg(&art, &opts, "t\x1b[31m");
        assert!(!svg.contains('\x1b'));
        assert!(svg.contains("textLength"));
    }
    #[test]
    fn svg_geometry_saturates() {
        let opts = Opts { scale: 10, width: Some(10), height: Some(10),
                          padding: Some(4096), bg: (0, 0, 0) };
        let svg = svg(&sample(), &opts, "t");
        assert!(svg.contains("width=\"10\""));
    }
    #[test]
    fn raster_padding_caps() {
        let opts = Opts { scale: 10, width: None, height: None,
                          padding: Some(usize::MAX), bg: (0, 0, 0) };
        assert!(raster(&sample(), &opts).is_err());
        let opts = Opts { scale: 201, width: None, height: None,
                          padding: None, bg: (0, 0, 0) };
        assert!(raster(&sample(), &opts).is_err());
    }
    #[test]
    fn size_caps() {
        let opts = Opts { scale: 10, width: Some(99999), height: None,
                          padding: None, bg: (0, 0, 0) };
        assert!(raster(&sample(), &opts).is_err());
    }
}
