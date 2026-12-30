mod data;
mod export;
mod logo;
use data::*;
use std::io::{IsTerminal, Read, Write};

/// Print a line; a closed pipe is a clean exit, not a panic.
fn say(text: &str) {
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{text}").is_err() {
        std::process::exit(0);
    }
}
fn say_raw(text: &str) {
    let mut out = std::io::stdout().lock();
    if write!(out, "{text}").is_err() {
        std::process::exit(0);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Color { Ansi(u16), Rgb(u8, u8, u8) }

fn ru() -> bool {
    for v in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(s) = std::env::var(v) {
            if !s.is_empty() {
                let l = s.to_lowercase();
                return l.starts_with("ru") || l.starts_with("uk");
            }
        }
    }
    false
}
fn t(ru: bool, key: &str) -> &'static str {
    match (ru, key) {
        (true, "list_distros") => "Поддерживаемые дистрибутивы:",
        (true, "list_des") => "Поддерживаемые DE и WM:",
        (true, "total_distros") => "Всего: %d дистрибутивов.",
        (true, "total_des") => "Всего: %d DE/WM.",
        (true, "cancelled") => "Отменено.",
        (true, "not_in_base") => "(«%s» нет в базе — напечатал как есть. Список: -l)",
        (true, "not_in_base_de") => "(«%s» нет в базе DE/WM — напечатал как есть. Список: --list-de)",
        (true, "no_detect") => "Не смог определить дистрибутив. Укажи явно: omni-iuse arch",
        (true, "bad_color") => "Непонятный цвет «%s». Примеры: red, 196, #ff8800",
        (true, "bad_gradient") => "Непонятный градиент «%s». Нужно ≥2 цветов через запятую, напр.: red,blue",
        (true, "no_detect_de") => "Не смог определить DE/WM из XDG_CURRENT_DESKTOP и DESKTOP_SESSION. Укажи явно: omni-iuse -d hyprland",
        (true, "bad_export") => "Непонятный формат экспорта «%s». Форматы: txt, ansi, json, svg, html, png, jpg, gif, bmp, ppm",
        (true, "export_tty") => "Бинарный экспорт в терминал не печатаю. Укажи файл: -o banner.png",
        (true, "export_wrote") => "Записано: %s",
        (true, "bad_config") => "Ошибка конфига %s: %s",
        (_, "list_distros") => "Supported distributions:",
        (_, "list_des") => "Supported DEs and WMs:",
        (_, "total_distros") => "Total: %d distributions.",
        (_, "total_des") => "Total: %d DEs/WMs.",
        (_, "cancelled") => "Cancelled.",
        (_, "not_in_base") => "(\"%s\" is not in the database — printed as-is. List: -l)",
        (_, "not_in_base_de") => "(\"%s\" is not in the DE/WM database — printed as-is. List: --list-de)",
        (_, "no_detect") => "Could not detect your distro. Specify it: omni-iuse arch",
        (_, "bad_color") => "Unknown color \"%s\". Examples: red, 196, #ff8800",
        (_, "bad_gradient") => "Unknown gradient \"%s\". Need >=2 comma-separated colors, e.g. red,blue",
        (_, "no_detect_de") => "Could not detect a DE/WM from XDG_CURRENT_DESKTOP and DESKTOP_SESSION. Specify it: omni-iuse -d hyprland",
        (_, "bad_export") => "Unknown export format \"%s\". Formats: txt, ansi, json, svg, html, png, jpg, gif, bmp, ppm",
        (_, "export_tty") => "Refusing to print binary export to a terminal. Give a file: -o banner.png",
        (_, "export_wrote") => "Wrote: %s",
        (_, "bad_config") => "Config error %s: %s",
        _ => "",
    }
}

const NAMED: &[(&str, u16)] = &[
    ("red",196),("orange",208),("yellow",226),("green",46),("lime",118),
    ("cyan",51),("teal",37),("lightblue",39),("blue",33),("purple",129),
    ("violet",129),("magenta",201),("pink",201),("white",255),("gray",244),
    ("grey",244),("black",16),
];
const PALETTE: &[(&str, &str, u16)] = &[
    ("Красный","Red",196),("Оранжевый","Orange",208),("Жёлтый","Yellow",226),
    ("Зелёный","Green",46),("Лаймовый","Lime",118),("Бирюзовый","Cyan",51),
    ("Голубой","Light blue",39),("Синий","Blue",33),("Фиолетовый","Purple",129),
    ("Розовый","Pink",201),("Белый","White",255),("Серый","Gray",244),
];

fn parse_color(s: &str) -> Option<Color> {
    let s = s.trim().to_lowercase();
    if let Some((_, c)) = NAMED.iter().find(|(n, _)| *n == s) { return Some(Color::Ansi(*c)); }
    if let Ok(n) = s.parse::<u16>() { if n <= 255 { return Some(Color::Ansi(n)); } return None; }
    let h = s.strip_prefix('#').unwrap_or(&s);
    if h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()) {
        let v = u32::from_str_radix(h, 16).ok()?;
        return Some(Color::Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8));
    }
    if h.len() == 3 && h.chars().all(|c| c.is_ascii_hexdigit()) {
        let b: Vec<u8> = h.chars().map(|c| c.to_digit(16).unwrap() as u8 * 17).collect();
        return Some(Color::Rgb(b[0], b[1], b[2]));
    }
    None
}
fn ansi(c: Color) -> String {
    match c { Color::Ansi(n) => format!("\x1b[38;5;{n}m"), Color::Rgb(r,g,b) => format!("\x1b[38;2;{r};{g};{b}m") }
}
fn colorize(text: &str, c: Color, on: bool) -> String {
    if on { format!("{}{text}\x1b[0m", ansi(c)) } else { text.to_string() }
}
fn c256_rgb(c: u16) -> (u8,u8,u8) {
    if c < 16 {
        const B: [(u8,u8,u8);16] = [(0,0,0),(205,0,0),(0,205,0),(205,205,0),(0,0,238),(205,0,205),(0,205,205),(229,229,229),(127,127,127),(255,0,0),(0,255,0),(255,255,0),(92,92,255),(255,0,255),(0,255,255),(255,255,255)];
        return B[c as usize];
    }
    if c >= 232 { let v = 8 + (c - 232) as u8 * 10; return (v,v,v); }
    let c = c - 16;
    let conv = |x: u16| if x == 0 { 0 } else { (55 + x * 40) as u8 };
    (conv(c / 36), conv((c % 36) / 6), conv(c % 6))
}
pub(crate) fn rgb(c: Color) -> (u8,u8,u8) { match c { Color::Rgb(r,g,b) => (r,g,b), Color::Ansi(n) => c256_rgb(n) } }
pub(crate) fn gradient_at(stops: &[(u8,u8,u8)], pos: f64) -> (u8,u8,u8) {
    if stops.len() == 1 { return stops[0]; }
    let pos = pos.clamp(0.0, 1.0);
    let seg = pos * (stops.len() - 1) as f64;
    let i = seg as usize;
    if i >= stops.len() - 1 { return *stops.last().unwrap(); }
    let f = seg - i as f64;
    let (a, b) = (stops[i], stops[i+1]);
    let mix = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * f).round() as u8;
    (mix(a.0,b.0), mix(a.1,b.1), mix(a.2,b.2))
}

pub(crate) fn glyph(c: char) -> &'static [&'static str; 6] {
    FONT.iter().find(|(k, _)| *k == c).map(|(_, v)| v)
        .unwrap_or(&["   ","   ","   ","   ","   ","   "])
}
fn full_rows(text: &str) -> Vec<String> {
    let mut rows = vec![String::new(); 6];
    for ch in text.to_uppercase().chars() {
        let g = glyph(ch);
        for i in 0..6 { rows[i].push_str(&g[i].replace('#', "█")); rows[i].push(' '); }
    }
    rows
}
pub(crate) fn render(text: &str, small: bool) -> String {
    let rows = full_rows(text);
    if !small { return rows.join("\n"); }
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let pad: Vec<Vec<char>> = rows.iter().map(|r| {
        let mut v: Vec<char> = r.chars().collect(); v.resize(w, ' '); v
    }).collect();
    let mut out = Vec::new();
    for r in (0..6).step_by(2) {
        let mut line = String::new();
        for c in 0..w {
            line.push(match (pad[r][c] != ' ', pad[r+1][c] != ' ') {
                (false,false) => ' ', (true,false) => '▀', (false,true) => '▄', (true,true) => '█',
            });
        }
        out.push(line);
    }
    out.join("\n")
}
fn term_width() -> usize {
    unsafe {
        let mut ws: libc::winsize = std::mem::zeroed();
        if libc::ioctl(1, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_col > 0 { return ws.ws_col as usize; }
    }
    std::env::var("COLUMNS").ok().and_then(|s| s.parse().ok()).unwrap_or(80)
}
fn art_width(text: &str, small: bool) -> usize {
    render(text, small).lines().map(|l| l.chars().count()).max().unwrap_or(0)
}
fn split_long_word(word: &str, small: bool, tw: usize) -> Vec<String> {
    // A single word wider than the terminal is cut into chunks
    // that fit, instead of overflowing or dropping to mini.
    let mut chunks = Vec::new();
    let mut cur = String::new();
    for ch in word.chars() {
        let trial = format!("{cur}{ch}");
        if !cur.is_empty() && art_width(&trial, small) > tw {
            chunks.push(cur);
            cur = ch.to_string();
        } else {
            cur = trial;
        }
    }
    if !cur.is_empty() { chunks.push(cur); }
    chunks
}
fn art_groups_w(phrase: &str, style: &str, tw: usize) -> Option<Vec<String>> {
    if style == "mini" || tw == 0 { return None; }
    let order: &[bool] = if style == "big" { &[false, true] } else { &[true] };
    for &small in order {
        let mut words: Vec<String> = Vec::new();
        for w in phrase.split(' ') {
            if art_width(w, small) > tw {
                words.extend(split_long_word(w, small, tw));
            } else {
                words.push(w.to_string());
            }
        }
        let mut groups = Vec::new();
        let mut cur = String::new();
        for w in &words {
            let trial = if cur.is_empty() { w.clone() } else { format!("{cur} {w}") };
            if !cur.is_empty() && art_width(&trial, small) > tw {
                groups.push(cur);
                cur = w.clone();
            } else {
                cur = trial;
            }
        }
        if !cur.is_empty() { groups.push(cur); }
        if groups.iter().all(|g| art_width(g, small) <= tw) {
            return Some(groups.iter().map(|g| render(g, small)).collect());
        }
    }
    None
}
fn art_groups(phrase: &str, style: &str) -> Option<Vec<String>> {
    art_groups_w(phrase, style, term_width())
}
fn wrap_text(text: &str, width: usize) -> Vec<String> {
    if width == 0 { return vec![text.to_string()]; }
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split(' ') {
        let mut word = word.to_string();
        while word.chars().count() > width {
            if !cur.is_empty() { lines.push(cur); cur = String::new(); }
            let head: String = word.chars().take(width).collect();
            lines.push(head);
            word = word.chars().skip(width).collect();
        }
        let trial = if cur.is_empty() { word.clone() } else { format!("{cur} {word}") };
        if trial.chars().count() > width && !cur.is_empty() {
            lines.push(cur);
            cur = word;
        } else {
            cur = trial;
        }
    }
    if !cur.is_empty() || lines.is_empty() { lines.push(cur); }
    lines
}
fn render_gradient(art: &str, stops: &[Color], gtype: &str, on: bool) -> String {
    if !on { return art.to_string(); }
    let srgb: Vec<_> = stops.iter().map(|c| rgb(*c)).collect();
    let lines: Vec<&str> = art.lines().collect();
    let (h, w) = (lines.len(), lines.iter().map(|l| l.chars().count()).max().unwrap_or(1));
    let mut out = Vec::new();
    for (y, line) in lines.iter().enumerate() {
        let mut buf = String::new();
        let mut last = None;
        for (x, ch) in line.chars().enumerate() {
            if ch == ' ' {
                if last.is_some() { buf.push_str("\x1b[0m"); last = None; }
                buf.push(' '); continue;
            }
            let pos = match gtype {
                "vertical" => y as f64 / (h - 1).max(1) as f64,
                "diagonal" => (x + y) as f64 / ((w - 1) + (h - 1)).max(1) as f64,
                _ => x as f64 / (w - 1).max(1) as f64,
            };
            let col = gradient_at(&srgb, pos);
            if Some(col) != last { buf.push_str(&format!("\x1b[38;2;{};{};{}m", col.0, col.1, col.2)); last = Some(col); }
            buf.push(ch);
        }
        if last.is_some() { buf.push_str("\x1b[0m"); }
        out.push(buf);
    }
    out.join("\n")
}
fn print_banner(label: &str, color: Color, grad: Option<(&[Color], &str)>, on: bool, style: &str) {
    let phrase = format!("I USE {} BTW", label.to_uppercase());
    match art_groups(&phrase, style) {
        None => {
            if let Some((stops, _gt)) = grad {
                let srgb: Vec<_> = stops.iter().map(|c| rgb(*c)).collect();
                if on {
                    let n = phrase.chars().count();
                    for (i, ch) in phrase.chars().enumerate() {
                        let c = gradient_at(&srgb, i as f64 / (n - 1).max(1) as f64);
                        say_raw(&format!("\x1b[38;2;{};{};{}m{ch}", c.0, c.1, c.2));
                    }
                    say("\x1b[0m");
                } else { say(&phrase); }
            } else { say(&colorize(&phrase, color, on)); }
        }
        Some(arts) => {
            say("");
            for art in arts {
                if let Some((stops, gt)) = grad { say(&render_gradient(&art, stops, gt, on)); }
                else { say(&colorize(&art, color, on)); }
            }
            say("");
        }
    }
}

fn normalize(name: &str) -> String {
    name.trim().to_lowercase().chars()
        .filter(|c| !matches!(c, ' ' | '_' | '-' | '.' | '+'))
        .collect()
}
fn resolve<'a>(name: &str, catalog: &'a [(&str,&str,u16)], aliases: &[(&str,&str)], de: bool)
    -> Option<&'a (&'a str, &'a str, u16)> {
    let n = normalize(name);
    if n.is_empty() { return None; }
    if let Some(e) = catalog.iter().find(|e| e.0 == n) { return Some(e); }
    if let Some((_, target)) = aliases.iter().find(|(a, _)| normalize(a) == n) {
        if let Some(e) = catalog.iter().find(|e| e.0 == *target) { return Some(e); }
    }
    // Generic words name no entry: "linux" is not ArcoLinux.
    if matches!(n.as_str(), "linux" | "os" | "gnu" | "desktop" | "wm" | "de") {
        return None;
    }
    // Multi-word names: the longest catalog key inside the input
    // wins, so "opensuse tumbleweed" is Tumbleweed and
    // "fedora silverblue" is Silverblue, not the parent distro.
    let inside: Vec<_> = catalog.iter()
        .filter(|e| e.0.len() >= 4 && n.len() > e.0.len() && n.contains(e.0))
        .collect();
    if let Some(e) = inside.iter().max_by_key(|e| e.0.len()) {
        // Only trust it when the rest looks like a qualifier, not
        // a different word glued on: "raspberrypi" must not
        // resolve to the berry window manager.
        let pos = n.find(e.0).unwrap();
        let rest = format!("{}{}", &n[..pos], &n[pos + e.0.len()..]);
        let qualifier = catalog.iter().any(|o| o.0 == rest)
            || aliases.iter().any(|(a, _)| normalize(a) == rest)
            || matches!(rest.as_str(), "linux" | "os" | "desktop" | "wayland"
                        | "session" | "gnu" | "edition" | "live");
        if qualifier { return Some(e); }
        if de { return None; }
    }
    // Prefix match, longest key first: "archl" style partials and
    // "kdeplasma6" style suffixes, without substring accidents.
    if n.len() >= 3 {
        let mut cands: Vec<_> = catalog.iter()
            .filter(|e| e.0.starts_with(&n) || n.starts_with(e.0))
            .collect();
        cands.sort_by_key(|e| std::cmp::Reverse(e.0.len()));
        if let Some(e) = cands.first() {
            if e.0.starts_with(&n) || n.len() - e.0.len() <= 2 {
                return Some(e);
            }
        }
    }
    None
}
fn sanitize(text: &str) -> String {
    // User-supplied names go to the terminal, JSON, and SVG:
    // control characters and escape sequences never pass through.
    text.chars().filter(|c| !c.is_control()).collect::<String>()
        .trim().to_string()
}
fn detect() -> Option<&'static (&'static str, &'static str, u16)> {
    for p in ["/etc/os-release", "/usr/lib/os-release"] {
        if let Ok(text) = std::fs::read_to_string(p) {
            let mut cands = Vec::new();
            for line in text.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    if k == "ID" { cands.insert(0, v.trim_matches('"').to_lowercase()); }
                    if k == "ID_LIKE" { cands.extend(v.trim_matches('"').split_whitespace().map(|s| s.to_lowercase())); }
                }
            }
            for c in cands { if let Some(e) = resolve(&c, DISTROS, ALIASES, false) { return Some(e); } }
            break;
        }
    }
    None
}
fn cmd_list(catalog: &[(&str,&str,u16)], on: bool, ru: bool, de: bool) {
    say(&colorize(t(ru, if de { "list_des" } else { "list_distros" }), Color::Ansi(81), on));
    say("");
    let mut keys: Vec<_> = catalog.iter().collect();
    keys.sort_by_key(|e| e.1.to_lowercase());
    let tw = term_width().max(1);
    let width = (keys.iter().map(|e| e.1.chars().count()).max().unwrap_or(0) + 2)
        .min(tw);
    let cols = (tw / (width + 2)).max(1);
    for (i, e) in keys.iter().enumerate() {
        let label: String = if e.1.chars().count() > width {
            let mut t: String = e.1.chars().take(width.saturating_sub(1)).collect();
            t.push('…');
            t
        } else { e.1.to_string() };
        say_raw(&colorize(&format!("{label:<width$}"), Color::Ansi(e.2), on));
        if (i + 1) % cols == 0 { say(""); }
    }
    if keys.len() % cols != 0 { say(""); }
    say("");
    say(&t(ru, if de { "total_des" } else { "total_distros" }).replace("%d", &keys.len().to_string()));
}

// --- interactive menu (raw terminal, no curses) ---
struct Raw(libc::termios);
impl Raw {
    fn new() -> Option<Self> {
        unsafe {
            let mut old: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(0, &mut old) != 0 { return None; }
            let mut raw = old;
            libc::cfmakeraw(&mut raw);
            libc::tcsetattr(0, libc::TCSANOW, &raw);
            print!("\x1b[?1049h\x1b[?25l");
            Some(Raw(old))
        }
    }
}
impl Drop for Raw {
    fn drop(&mut self) {
        unsafe { libc::tcsetattr(0, libc::TCSANOW, &self.0); }
        print!("\x1b[?25h\x1b[?1049l");
        let _ = std::io::stdout().flush();
    }
}
#[derive(PartialEq)]
enum Key { Up, Down, Enter, Esc, Back, Char(char), Other }
fn read_key() -> Key {
    let mut buf = [0u8; 1];
    if std::io::stdin().read(&mut buf).unwrap_or(0) == 0 { return Key::Esc; }
    match buf[0] {
        b'\r' | b'\n' => Key::Enter,
        0x7f | 0x08 => Key::Back,
        0x1b => {
            let mut seq = [0u8; 2];
            // peek with poll so bare Esc does not block
            unsafe {
                let mut pfd: libc::pollfd = std::mem::zeroed();
                pfd.fd = 0; pfd.events = libc::POLLIN;
                if libc::poll(&mut pfd, 1, 30) <= 0 { return Key::Esc; }
            }
            if std::io::stdin().read(&mut seq).unwrap_or(0) < 2 { return Key::Esc; }
            match seq[1] { b'A' => Key::Up, b'B' => Key::Down, _ => Key::Other }
        }
        b if b < 0x80 => Key::Char(b as char),
        b => {
            let n = if b >= 0xf0 { 3 } else if b >= 0xe0 { 2 } else { 1 };
            let mut rest = vec![0u8; n];
            let _ = std::io::stdin().read(&mut rest);
            let mut all = vec![b]; all.extend(rest);
            Key::Char(String::from_utf8_lossy(&all).chars().next().unwrap_or('?'))
        }
    }
}
fn fuzzy(q: &str, key: &str, name: &str) -> bool {
    let q = q.to_lowercase();
    if q.is_empty() { return true; }
    let hay = format!("{key} {name}").to_lowercase();
    if hay.contains(&q) { return true; }
    let mut it = hay.chars();
    q.chars().all(|c| it.any(|h| h == c))
}
fn draw(title: &str, hint: &str, items: &[String], sel: usize, query: Option<&str>) {
    let mut s = String::from("\x1b[H\x1b[2J");
    s.push_str(&format!("\x1b[1m{title}\x1b[0m\r\n{hint}\r\n"));
    if let Some(q) = query { s.push_str(&format!("> {q}\r\n")); }
    s.push_str("\r\n");
    let page = 15usize;
    let start = if sel >= page { sel - page + 1 } else { 0 };
    for (i, item) in items.iter().enumerate().skip(start).take(page) {
        if i == sel { s.push_str(&format!("\x1b[7m  {item}  \x1b[0m\r\n")); }
        else { s.push_str(&format!("  {item}\r\n")); }
    }
    say_raw(&s);
    let _ = std::io::stdout().flush();
}
/// Returns None on Esc.
fn pick(title: &str, hint: &str, items: &[String]) -> Option<usize> {
    let mut sel = 0usize;
    loop {
        draw(title, hint, items, sel, None);
        match read_key() {
            Key::Up => sel = sel.checked_sub(1).unwrap_or(items.len() - 1),
            Key::Down => sel = (sel + 1) % items.len(),
            Key::Enter => return Some(sel),
            Key::Esc => return None,
            Key::Char('q') => return None,
            _ => {}
        }
    }
}
fn pick_search(title: &str, hint: &str, catalog: &[(&str,&str,u16)], ru: bool) -> Option<usize> {
    let mut query = String::new();
    let mut sel = 0usize;
    loop {
        let idx: Vec<usize> = catalog.iter().enumerate()
            .filter(|(_, e)| fuzzy(&query, e.0, e.1)).map(|(i, _)| i).collect();
        let items: Vec<String> = idx.iter().map(|&i| catalog[i].1.to_string()).collect();
        if sel >= items.len() { sel = items.len().saturating_sub(1); }
        if items.is_empty() {
            draw(title, hint, &[t(ru, "not_found").trim().to_string()], 0, Some(&query));
        } else {
            draw(title, hint, &items, sel, Some(&query));
        }
        match read_key() {
            Key::Up if !items.is_empty() => sel = sel.checked_sub(1).unwrap_or(items.len() - 1),
            Key::Down if !items.is_empty() => sel = (sel + 1) % items.len(),
            Key::Enter if !items.is_empty() => return Some(idx[sel]),
            Key::Esc => return None,
            Key::Back => { query.pop(); sel = 0; }
            Key::Char(c) if !c.is_control() => { query.push(c); sel = 0; }
            _ => {}
        }
    }
}
enum Chosen { One(Color), Grad(Vec<Color>, String) }
fn interactive(ru: bool) -> Option<(&'static str, usize, Chosen)> {
    let _raw = Raw::new()?;
    let mode_items = vec![
        if ru { "Дистрибутив".into() } else { "Distribution".into() },
        if ru { "DE / WM (рабочее окружение)".into() } else { "DE / WM (desktop environment)".into() },
    ];
    let mode = pick(
        if ru { "iuse — что флексим?" } else { "iuse — what are you repping?" },
        if ru { " ↑↓ · Enter — выбрать · Esc — выход" } else { " ↑↓ · Enter — select · Esc — quit" },
        &mode_items)?;
    let (catalog, kind): (&[(&str,&str,u16)], &'static str) =
        if mode == 0 { (DISTROS, "distro") } else { (DES, "de") };
    let idx = pick_search(
        if ru { if mode == 0 { " iuse — шаг 2/3: выбери дистрибутив" } else { " iuse — шаг 2/3: выбери DE / WM" } }
        else if mode == 0 { " iuse — step 2/3: pick a distro" } else { " iuse — step 2/3: pick a DE / WM" },
        if ru { " Печатай для поиска · ↑↓ · Enter — далее · Esc — назад" }
        else { " Type to search · ↑↓ · Enter — next · Esc — back" },
        catalog, ru)?;
    let entry = catalog[idx];
    let mut items = vec![if ru { format!("По умолчанию (цвет {})", entry.1) }
                         else { format!("Default ({} color)", entry.1) }];
    for (r, e, _) in PALETTE { items.push(if ru { r.to_string() } else { e.to_string() }); }
    items.push(if ru { "Градиент (несколько цветов)…".into() } else { "Gradient (multiple colors)…".into() });
    let c = pick(
        &format!(" iuse — {}: {} {}", if ru { "шаг 3/3" } else { "step 3/3" },
                 if ru { "цвет для" } else { "color for" }, entry.1),
        if ru { " ↑↓ · Enter — выбрать · Esc — назад" } else { " ↑↓ · Enter — select · Esc — back" },
        &items)?;
    let chosen = if c == 0 { Chosen::One(Color::Ansi(entry.2)) }
        else if c <= PALETTE.len() { Chosen::One(Color::Ansi(PALETTE[c - 1].2)) }
        else {
            // gradient: pick 2..=4 palette colors, then type
            let counts: Vec<String> = (2..=4).map(|n| n.to_string()).collect();
            let n = pick(if ru { " iuse — градиент: сколько цветов?" } else { " iuse — gradient: how many colors?" },
                         " ↑↓ · Enter · Esc", &counts)? + 2;
            let names: Vec<String> = PALETTE.iter().map(|(r, e, _)| if ru { r.to_string() } else { e.to_string() }).collect();
            let mut stops = Vec::new();
            for i in 0..n {
                let p = pick(&format!(" iuse — {} {}/{}", if ru { "градиент: цвет" } else { "gradient: color" }, i + 1, n),
                             " ↑↓ · Enter · Esc", &names)?;
                stops.push(Color::Ansi(PALETTE[p].2));
            }
            let types = vec![
                if ru { "Горизонтальный (→)".into() } else { "Horizontal (→)".into() },
                if ru { "Вертикальный (↓)".into() } else { "Vertical (↓)".into() },
                if ru { "Диагональный (↘)".into() } else { "Diagonal (↘)".into() },
            ];
            let gt = pick(if ru { " iuse — тип градиента" } else { " iuse — gradient type" },
                          " ↑↓ · Enter · Esc", &types)?;
            Chosen::Grad(stops, ["horizontal","vertical","diagonal"][gt].to_string())
        };
    Some((kind, idx, chosen))
}

fn help(ru: bool) {
    if ru {
        say("usage: omni-iuse [-h] [-r] [-l] [-c COLOR] [-g GRADIENT]\n                [--gradient-type {{horizontal,vertical,diagonal}}]\n                [-b {{small,big,mini}}] [-d DE] [--list-de] [--no-color]\n                [--layout {{banner,compact,card}}] [--logo] [--theme {{dark,light}}]\n                [--preset NAME] [--config PATH] [--no-config]\n                [--export FORMAT] [-o PATH] [--scale N] [--width PX]\n                [--height PX] [--padding PX] [--bg COLOR]\n                [--version] [distro]\n\nI USE <DISTRO> BTW — флексим дистрибутивом.\n\npositional arguments:\n  distro                имя дистрибутива (см. -l)\n\noptions:\n  -h, --help            показать помощь\n  -r, --random          случайный дистрибутив\n  -l, --list            показать все дистрибутивы\n  -c, --color COLOR     цвет: имя (red…), код 0-255 или #RRGGBB\n  -g, --gradient GRADIENT\n                        градиент: цвета через запятую, напр. red,blue или #f00,#00f\n  --gradient-type {{horizontal,vertical,diagonal}}\n                        тип градиента: horizontal | vertical | diagonal\n  -b, --banner {{small,big,mini}}\n                        размер шрифта\n  -d, --de DE           вывести DE/WM вместо дистрибутива: kde, gnome, hyprland, i3…\n                        auto — определить из XDG_CURRENT_DESKTOP и DESKTOP_SESSION\n  --detect-de           то же, что -d auto\n  --list-de             показать все DE и WM\n  --layout {{banner,compact,card}}\n                        раскладка: большой баннер, компактная строка с логотипом\n                        или карточка с логотипом\n  --logo, --no-logo     показать или скрыть ASCII-логотип\n  --theme {{dark,light}}  тема экспорта и карточки\n  --preset NAME         classic, neon, pastel, sunset, ocean, matrix, mono, rainbow\n  --config PATH         конфиг key=value (по умолчанию ~/.config/omni-iuse/config)\n  --no-config           не читать конфиг\n  --export FORMAT       txt, ansi, json, svg, html, png, jpg, gif, bmp, ppm\n  -o, --output PATH     файл экспорта (текст по умолчанию в stdout)\n  --scale N             пикселей на ячейку картинки (высота ячейки вдвое больше)\n  --width PX, --height PX\n                        размер картинки в пикселях\n  --padding PX          отступ картинки в пикселях\n  --bg COLOR            фон картинки и карточки\n  --no-color            отключить цвет\n  --version             версия\n\nБез аргументов: меню выбора, затем меню цвета (можно градиент).");
    } else {
        say("usage: omni-iuse [-h] [-r] [-l] [-c COLOR] [-g GRADIENT]\n                [--gradient-type {{horizontal,vertical,diagonal}}]\n                [-b {{small,big,mini}}] [-d DE] [--list-de] [--no-color]\n                [--layout {{banner,compact,card}}] [--logo] [--theme {{dark,light}}]\n                [--preset NAME] [--config PATH] [--no-config]\n                [--export FORMAT] [-o PATH] [--scale N] [--width PX]\n                [--height PX] [--padding PX] [--bg COLOR]\n                [--version] [distro]\n\nI USE <DISTRO> BTW — flex your distro.\n\npositional arguments:\n  distro                distro name (see -l)\n\noptions:\n  -h, --help            show this help\n  -r, --random          random distro\n  -l, --list            list all distributions\n  -c, --color COLOR     color: name (red…), code 0-255 or #RRGGBB\n  -g, --gradient GRADIENT\n                        gradient: comma-separated colors, e.g. red,blue or #f00,#00f\n  --gradient-type {{horizontal,vertical,diagonal}}\n                        gradient type: horizontal | vertical | diagonal\n  -b, --banner {{small,big,mini}}\n                        banner size\n  -d, --de DE           print a DE/WM instead of a distro: kde, gnome, hyprland, i3…\n                        auto — detect from XDG_CURRENT_DESKTOP and DESKTOP_SESSION\n  --detect-de           same as -d auto\n  --list-de             list all DEs and WMs\n  --layout {{banner,compact,card}}\n                        layout: big banner, compact line with logo,\n                        or a card with logo\n  --logo, --no-logo     show or hide the ASCII logo\n  --theme {{dark,light}}  export and card theme\n  --preset NAME         classic, neon, pastel, sunset, ocean, matrix, mono, rainbow\n  --config PATH         key=value config (default ~/.config/omni-iuse/config)\n  --no-config           do not read the config\n  --export FORMAT       txt, ansi, json, svg, html, png, jpg, gif, bmp, ppm\n  -o, --output PATH     export file (text formats default to stdout)\n  --scale N             pixels per image cell (cell height is twice that)\n  --width PX, --height PX\n                        image size in pixels\n  --padding PX          image padding in pixels\n  --bg COLOR            image and card background\n  --no-color            disable color\n  --version             version\n\nNo arguments: pick menu, then color menu (gradient available).");
    }
}

// --- config, presets, themes ---

#[derive(Default, Clone)]
struct Opts {
    distro: Option<String>,
    de: Option<String>,
    color: Option<String>,
    gradient: Option<String>,
    gradient_type: Option<String>,
    banner: Option<String>,
    layout: Option<String>,
    theme: Option<String>,
    preset: Option<String>,
    logo: Option<bool>,
    no_color: Option<bool>,
    export: Option<String>,
    output: Option<String>,
    scale: Option<String>,
    width: Option<String>,
    height: Option<String>,
    padding: Option<String>,
    bg: Option<String>,
}

impl Opts {
    fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        let v = value.trim().to_string();
        // Config keys are case-insensitive, _ and - are the same.
        let key = &key.trim().to_lowercase().replace('_', "-");
        match key.as_str() {
            "color" => self.color = Some(v),
            "gradient" => self.gradient = Some(v),
            "gradient-type" => self.gradient_type = Some(v),
            "banner" => self.banner = Some(v),
            "layout" => self.layout = Some(v),
            "theme" => self.theme = Some(v),
            "preset" => self.preset = Some(v),
            "de" => self.de = Some(v),
            "distro" => self.distro = Some(v),
            "export" => self.export = Some(v),
            "output" => self.output = Some(v),
            "scale" => self.scale = Some(v),
            "width" => self.width = Some(v),
            "height" => self.height = Some(v),
            "padding" => self.padding = Some(v),
            "bg" => self.bg = Some(v),
            "logo" => self.logo = Some(parse_bool(&v)?),
            "no-color" => self.no_color = Some(parse_bool(&v)?),
            "color-enabled" => self.no_color = Some(!parse_bool(&v)?),
            _ => return Err(format!("unknown key: {key}")),
        }
        Ok(())
    }
    /// CLI wins over config, field by field.
    fn over(&mut self, cli: &Opts) {
        macro_rules! take {
            ($f:ident) => { if cli.$f.is_some() { self.$f = cli.$f.clone(); } };
        }
        take!(distro); take!(de); take!(color); take!(gradient);
        take!(gradient_type); take!(banner); take!(layout); take!(theme);
        take!(preset); take!(logo); take!(export); take!(output);
        take!(scale); take!(width); take!(height); take!(padding); take!(bg);
        take!(no_color);
    }
}

fn parse_bool(v: &str) -> Result<bool, String> {
    match v.to_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => Ok(true),
        "false" | "no" | "off" | "0" => Ok(false),
        _ => Err(format!("expected a boolean, got: {v}")),
    }
}

fn config_path() -> Option<std::path::PathBuf> {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        if !x.is_empty() {
            return Some(std::path::PathBuf::from(x).join("omni-iuse/config"));
        }
    }
    std::env::var("HOME").ok()
        .map(|h| std::path::PathBuf::from(h).join(".config/omni-iuse/config"))
}

fn load_config(path: &std::path::Path) -> Result<Opts, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut opts = Opts::default();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('#') { continue; }
        let (key, value) = line.split_once('=')
            .ok_or_else(|| format!("{}:{}: expected key=value", path.display(), n + 1))?;
        // Inline comment starts at " #"; a hex colour like
        // #ff8800 at the start of the value is not a comment.
        let value = match value.find(" #") {
            Some(pos) => value[..pos].trim(),
            None => value.trim(),
        };
        opts.set(key.trim(), value)
            .map_err(|e| format!("{}:{}: {e}", path.display(), n + 1))?;
    }
    Ok(opts)
}

/// Presets in the ecosystem style: gradient, theme, layout.
/// Applied under config and CLI values, never over them.
fn apply_preset(opts: &mut Opts, name: &str) -> Result<(), String> {
    let (grad, theme, layout) = match name {
        "classic" => (None, "dark", "banner"),
        "neon" => (Some("#b967ff,#01cdfe"), "dark", "banner"),
        "pastel" => (Some("#f4b8e4,#a6d189"), "light", "card"),
        "sunset" => (Some("#ff5e3a,#ff2a68,#7b2ff7"), "dark", "banner"),
        "ocean" => (Some("#00c9ff,#92fe9d"), "dark", "card"),
        "matrix" => (Some("#00ff41,#008f11"), "dark", "compact"),
        "mono" => (Some("#ffffff,#808080"), "dark", "compact"),
        "rainbow" => (Some("#ff0000,#ff7f00,#ffff00,#00ff00,#0000ff,#8b00ff"),
                      "dark", "banner"),
        _ => return Err(format!("unknown preset: {name}")),
    };
    if opts.gradient.is_none() && opts.color.is_none() {
        opts.gradient = grad.map(|s| s.to_string());
    }
    if opts.theme.is_none() { opts.theme = Some(theme.to_string()); }
    if opts.layout.is_none() { opts.layout = Some(layout.to_string()); }
    Ok(())
}

fn theme_bg(theme: &str) -> (u8, u8, u8) {
    if theme == "light" { (239, 241, 245) } else { (24, 24, 37) }
}

// --- DE/WM autodetection ---

fn detect_de() -> Option<&'static (&'static str, &'static str, u16)> {
    detect_de_from(|k| std::env::var(k).ok())
}

fn detect_de_from(get: impl Fn(&str) -> Option<String>)
    -> Option<&'static (&'static str, &'static str, u16)> {
    for var in ["XDG_CURRENT_DESKTOP", "DESKTOP_SESSION", "XDG_SESSION_DESKTOP"] {
        let Some(value) = get(var) else { continue };
        for part in value.split([':', ';']) {
            let name = part.trim().rsplit('/').next().unwrap_or("")
                .to_lowercase()
                .trim_end_matches(".desktop").to_string();
            let name = name.strip_suffix("-session").unwrap_or(&name).to_string();
            let mapped = match name.as_str() {
                "deepin" | "deepin-wayland" | "deepin-x11" => "dde",
                "ubuntu" | "ubuntu-wayland" | "pop" | "zorin" => "gnome",
                "plasma" | "plasmawayland" | "plasma6" | "plasma5" => "kde",
                "x-cinnamon" => "cinnamon",
                other => other,
            };
            if let Some(e) = resolve(mapped, DES, DE_ALIASES, true) {
                return Some(e);
            }
        }
    }
    None
}

// --- layouts ---

struct Choice {
    kind: &'static str, // "distro" or "de"
    key: String,
    label: String,
    color: Color,
    grad: Option<(Vec<Color>, String)>,
    warn: Option<String>,
}

fn phrase(label: &str) -> String { format!("I USE {} BTW", label.to_uppercase()) }

fn banner_lines_w(label: &str, style: &str, wrap: bool,
                  width: Option<usize>) -> Vec<String> {
    let phrase = phrase(label);
    if style == "mini" {
        return match (wrap, width) {
            (true, Some(w)) => wrap_text(&phrase, w),
            _ => vec![phrase],
        };
    }
    if wrap {
        let tw = width.unwrap_or_else(term_width);
        if let Some(arts) = art_groups_w(&phrase, style, tw) {
            let mut lines = Vec::new();
            for art in arts {
                lines.extend(art.lines().map(|l| l.to_string()));
            }
            return lines;
        }
        return wrap_text(&phrase, tw);
    }
    let small = style != "big";
    render(&phrase, small).lines().map(|l| l.to_string()).collect()
}

fn layout_lines(choice: &Choice, layout: &str, style: &str,
                show_logo: bool, wrap: bool) -> Vec<String> {
    layout_lines_w(choice, layout, style, show_logo, wrap, None)
}
fn layout_lines_w(choice: &Choice, layout: &str, style: &str,
                  show_logo: bool, wrap: bool,
                  width: Option<usize>) -> Vec<String> {
    match layout {
        "compact" => {
            let kind = if choice.kind == "de" { "DE / WM" } else { "distro" };
            let sub = format!("{} · {kind}", choice.label);
            let mut logo = if show_logo {
                logo::logo(&choice.key, &choice.label)
            } else { Vec::new() };
            let mut lw = logo.iter().map(|l| l.chars().count()).max().unwrap_or(0);
            // Narrow terminal: the logo goes first, text stays.
            if let Some(w) = width {
                if !logo.is_empty() && w < lw + 24 {
                    logo = Vec::new();
                    lw = 0;
                }
            }
            let avail = width.map(|w| w.saturating_sub(if lw > 0 { lw + 2 } else { 0 }).max(1));
            let mut right: Vec<String> = Vec::new();
            if style == "mini" {
                if !logo.is_empty() { right.push(String::new()); }
                match avail {
                    Some(w) => right.extend(wrap_text(&phrase(&choice.label), w)),
                    None => right.push(phrase(&choice.label)),
                }
            } else {
                // Banner size applies to compact too.
                right.extend(banner_lines_w(&choice.label, style, wrap, avail));
            }
            match avail {
                Some(w) => right.extend(wrap_text(&sub, w)),
                None => right.push(sub),
            }
            let n = logo.len().max(right.len());
            (0..n).map(|i| {
                let l = logo.get(i).cloned().unwrap_or_default();
                let r = right.get(i).cloned().unwrap_or_default();
                if lw > 0 {
                    format!("{l:<lw$}  {r}").trim_end().to_string()
                } else {
                    r.trim_end().to_string()
                }
            }).collect()
        }
        "card" => {
            let budget = width.map(|w| w.saturating_sub(6).max(1));
            let mut inner: Vec<String> = Vec::new();
            if show_logo {
                let logo = logo::logo(&choice.key, &choice.label);
                let lw = logo.iter().map(|l| l.chars().count()).max().unwrap_or(0);
                if budget.map(|b| lw <= b).unwrap_or(true) {
                    inner.extend(logo);
                    inner.push(String::new());
                }
            }
            inner.extend(banner_lines_w(&choice.label, style, wrap, budget));
            if let Some(b) = budget {
                inner = inner.iter().flat_map(|l| {
                    if l.chars().count() > b { wrap_text(l, b) } else { vec![l.clone()] }
                }).collect();
            }
            let w = inner.iter().map(|l| l.chars().count()).max().unwrap_or(0);
            let mut out = vec![format!("╭{}╮", "─".repeat(w + 4))];
            out.push(format!("│{}│", " ".repeat(w + 4)));
            for line in &inner {
                out.push(format!("│  {line:<w$}  │"));
            }
            out.push(format!("│{}│", " ".repeat(w + 4)));
            out.push(format!("╰{}╯", "─".repeat(w + 4)));
            out
        }
        _ => {
            let mut lines = Vec::new();
            if show_logo {
                lines.extend(logo::logo(&choice.key, &choice.label));
                lines.push(String::new());
            }
            lines.extend(banner_lines_w(&choice.label, style, wrap, width));
            lines
        }
    }
}

fn print_choice(choice: &Choice, layout: &str, style: &str,
                show_logo: bool, on: bool, bg: Option<(u8, u8, u8)>) {
    if layout == "banner" && !show_logo && bg.is_none() {
        // Original path, byte for byte.
        let grad = choice.grad.as_ref().map(|(s, gt)| (s.as_slice(), gt.as_str()));
        print_banner(&choice.label, choice.color, grad, on, style);
        return;
    }
    let lines = layout_lines_w(choice, layout, style, show_logo, true,
                               Some(term_width()));
    let art = export::Art::new(&lines, choice.color,
        choice.grad.as_ref().map(|(s, gt)| (s.as_slice(), gt.as_str())));
    say("");
    if on {
        match bg {
            // Theme/--bg paints the card background in terminal too.
            Some((r, g, b)) => {
                let w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
                for (plain, line) in lines.iter().zip(art.ansi().lines()) {
                    let pad = " ".repeat(w - plain.chars().count());
                    say(&format!("\x1b[48;2;{r};{g};{b}m{line}{pad}\x1b[0m"));
                }
            }
            None => say(&art.ansi()),
        }
    } else {
        say(&art.plain());
    }
    say("");
}

fn do_export(choice: &Choice, opts: &Opts, layout: &str, style: &str,
             show_logo: bool, ru: bool) -> Result<(), String> {
    let fmt_s = opts.export.as_deref().unwrap_or("");
    let fmt = export::Format::parse(fmt_s)
        .ok_or_else(|| t(ru, "bad_export").replace("%s", fmt_s))?;
    let theme_owned = opts.theme.clone().unwrap_or_else(|| "dark".into()).to_lowercase();
    let theme = theme_owned.as_str();
    let bg = match &opts.bg {
        Some(s) => parse_color(s).map(rgb)
            .ok_or_else(|| t(ru, "bad_color").replace("%s", s))?,
        None => theme_bg(theme),
    };
    let num = |v: &Option<String>, name: &str| -> Result<Option<usize>, String> {
        match v {
            None => Ok(None),
            Some(s) => s.parse::<usize>().map(Some)
                .map_err(|_| format!("invalid {name}: {s}")),
        }
    };
    let eopts = export::Opts {
        scale: num(&opts.scale, "scale")?.unwrap_or(10),
        width: num(&opts.width, "width")?,
        height: num(&opts.height, "height")?,
        padding: num(&opts.padding, "padding")?,
        bg,
    };
    let lines = layout_lines(choice, layout, style, show_logo, false);
    // --no-color exports monochrome: theme foreground, no gradient.
    let no_color = opts.no_color == Some(true);
    let fg = if no_color {
        let (r, g, b) = if theme == "light" { (30, 30, 46) } else { (205, 214, 244) };
        Color::Rgb(r, g, b)
    } else { choice.color };
    let grad = if no_color { None } else {
        choice.grad.as_ref().map(|(s, gt)| (s.as_slice(), gt.as_str()))
    };
    let art = export::Art::new(&lines, fg, grad);
    let title = phrase(&choice.label);
    let bytes: Vec<u8> = match fmt {
        export::Format::Txt => format!("{}\n", art.plain()).into_bytes(),
        export::Format::Ansi => format!("{}\n",
            if no_color { art.plain() } else { art.ansi() }).into_bytes(),
        export::Format::Json => export::json(&art, choice.kind, &choice.key,
            &choice.label, &title, fg, grad, layout).into_bytes(),
        export::Format::Svg => export::svg(&art, &eopts, &title).into_bytes(),
        export::Format::Html => export::html(&art, &eopts, &title).into_bytes(),
        _ => export::encode(&export::raster(&art, &eopts)?, fmt)?,
    };
    match &opts.output {
        Some(path) => {
            std::fs::write(path, &bytes)
                .map_err(|e| format!("{path}: {e}"))?;
            eprintln!("{}", t(ru, "export_wrote").replace("%s", path));
        }
        None => {
            if fmt.binary() && std::io::stdout().is_terminal() {
                return Err(t(ru, "export_tty").to_string());
            }
            std::io::stdout().write_all(&bytes)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn main() {
    let ru = ru();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cli = Opts::default();
    let (mut random, mut list, mut list_de, mut detect_de_flag) =
        (false, false, false, false);
    let (mut config_arg, mut no_config) = (None::<String>, false);
    let mut config_explicit = false;
    let mut positional_only = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].clone();
        if positional_only || !a.starts_with('-') || a == "-" {
            if cli.distro.is_some() {
                eprintln!("omni-iuse: unexpected argument: {a}");
                std::process::exit(2);
            }
            cli.distro = Some(a);
            i += 1;
            continue;
        }
        if a == "--" {
            positional_only = true;
            i += 1;
            continue;
        }
        // Short cluster: -rl, attached values -cred, -dhyprland,
        // -oFILE, and -c=red. A value-taking letter eats the rest
        // of the cluster or the next argument.
        if !a.starts_with("--") {
            let chars: Vec<char> = a[1..].chars().collect();
            let mut j = 0;
            while j < chars.len() {
                let ch = chars[j];
                let key = match ch {
                    'c' => Some("color"), 'g' => Some("gradient"),
                    'b' => Some("banner"), 'd' => Some("de"),
                    'o' => Some("output"), _ => None,
                };
                if let Some(key) = key {
                    let rest: String = chars[j + 1..].iter().collect();
                    let v = if !rest.is_empty() {
                        rest.strip_prefix('=').unwrap_or(&rest).to_string()
                    } else {
                        i += 1;
                        match args.get(i) {
                            Some(v) if !v.starts_with('-') || v == "-" => v.clone(),
                            _ => {
                                eprintln!("omni-iuse: option -{ch} requires a value");
                                std::process::exit(2);
                            }
                        }
                    };
                    if let Err(e) = cli.set(key, &v) {
                        eprintln!("omni-iuse: {e}");
                        std::process::exit(2);
                    }
                    break;
                }
                match ch {
                    'r' => random = true,
                    'l' => list = true,
                    'h' => { help(ru); return; }
                    _ => {
                        eprintln!("omni-iuse: unknown option: -{ch}");
                        std::process::exit(2);
                    }
                }
                j += 1;
            }
            i += 1;
            continue;
        }
        let (flag, inline) = match a.split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (a.clone(), None),
        };
        let val = |i: &mut usize| -> String {
            if let Some(v) = &inline {
                if v.is_empty() {
                    eprintln!("omni-iuse: option {flag} requires a value");
                    std::process::exit(2);
                }
                return v.clone();
            }
            *i += 1;
            match args.get(*i) {
                Some(v) if !v.starts_with('-') || v == "-" => v.clone(),
                _ => {
                    eprintln!("omni-iuse: option {flag} requires a value");
                    std::process::exit(2);
                }
            }
        };
        // Boolean long flags accept =true/=false and honour them.
        let bool_val = |inline: &Option<String>, flag: &str| -> bool {
            match inline {
                None => true,
                Some(v) => parse_bool(v).unwrap_or_else(|_| {
                    eprintln!("omni-iuse: option {flag} expects a boolean, got: {v}");
                    std::process::exit(2);
                }),
            }
        };
        let set = |cli: &mut Opts, key: &str, v: String| {
            if let Err(e) = cli.set(key, &v) {
                eprintln!("omni-iuse: {e}");
                std::process::exit(2);
            }
        };
        match flag.as_str() {
            "--help" => {
                if bool_val(&inline, &flag) { help(ru); return; }
            }
            "--version" => {
                if bool_val(&inline, &flag) {
                    say(&format!("omni-iuse {}", env!("CARGO_PKG_VERSION")));
                    return;
                }
            }
            "--random" => random = bool_val(&inline, &flag),
            "--list" => list = bool_val(&inline, &flag),
            "--list-de" => list_de = bool_val(&inline, &flag),
            "--detect-de" => detect_de_flag = bool_val(&inline, &flag),
            "--no-config" => no_config = bool_val(&inline, &flag),
            "--config" => { config_explicit = true; config_arg = Some(val(&mut i)); }
            "--no-color" => cli.no_color = Some(bool_val(&inline, &flag)),
            "--color-enabled" => cli.no_color = Some(!bool_val(&inline, &flag)),
            "--logo" => cli.logo = Some(bool_val(&inline, &flag)),
            "--no-logo" => cli.logo = Some(!bool_val(&inline, &flag)),
            "--color" => { let v = val(&mut i); set(&mut cli, "color", v); }
            "--gradient" => { let v = val(&mut i); set(&mut cli, "gradient", v); }
            "--gradient-type" => { let v = val(&mut i); set(&mut cli, "gradient-type", v); }
            "--banner" => { let v = val(&mut i); set(&mut cli, "banner", v); }
            "--de" => { let v = val(&mut i); set(&mut cli, "de", v); }
            "--layout" => { let v = val(&mut i); set(&mut cli, "layout", v); }
            "--theme" => { let v = val(&mut i); set(&mut cli, "theme", v); }
            "--preset" => { let v = val(&mut i); set(&mut cli, "preset", v); }
            "--export" => { let v = val(&mut i); set(&mut cli, "export", v); }
            "--output" => { let v = val(&mut i); set(&mut cli, "output", v); }
            "--scale" => { let v = val(&mut i); set(&mut cli, "scale", v); }
            "--width" => { let v = val(&mut i); set(&mut cli, "width", v); }
            "--height" => { let v = val(&mut i); set(&mut cli, "height", v); }
            "--padding" => { let v = val(&mut i); set(&mut cli, "padding", v); }
            "--bg" => { let v = val(&mut i); set(&mut cli, "bg", v); }
            _ => {
                eprintln!("omni-iuse: unknown option: {flag}");
                std::process::exit(2);
            }
        }
        i += 1;
    }

    // Config under CLI, preset under both. Help and version above
    // never touch the config.
    let mut opts = Opts::default();
    if !no_config {
        let path = config_arg.map(std::path::PathBuf::from).or_else(config_path);
        if let Some(path) = path {
            if path.exists() {
                match load_config(&path) {
                    Ok(cfg) => opts = cfg,
                    Err(e) => {
                        eprintln!("omni-iuse: {e}");
                        std::process::exit(2);
                    }
                }
            } else if config_explicit {
                eprintln!("omni-iuse: cannot read config: {}", path.display());
                std::process::exit(2);
            }
        }
    }
    // An explicit CLI distro beats a config de and the reverse:
    // the config must not silently switch what was asked for.
    if cli.distro.is_some() && cli.de.is_none() { opts.de = None; }
    if cli.de.is_some() && cli.distro.is_none() { opts.distro = None; }
    opts.over(&cli);
    if let Some(preset) = opts.preset.clone() {
        // Preset fills gaps only; config and CLI already in opts win,
        // including an explicit colour over the preset gradient.
        if let Err(e) = apply_preset(&mut opts, &preset.to_lowercase()) {
            eprintln!("omni-iuse: {e}");
            std::process::exit(2);
        }
    }

    // Conflicting requests are errors, not silent precedence.
    let conflict = |msg: &str| -> ! {
        eprintln!("omni-iuse: {msg}");
        std::process::exit(2);
    };
    if list && list_de { conflict("--list and --list-de conflict"); }
    if (list || list_de) && opts.export.is_some() {
        conflict("list and --export conflict");
    }
    if cli.distro.is_some() && cli.de.is_some() {
        conflict("distro and --de conflict");
    }
    if random && (opts.distro.is_some() || opts.de.is_some() || detect_de_flag) {
        conflict("--random conflicts with a named distro or DE");
    }
    if detect_de_flag && opts.distro.is_some() {
        conflict("--detect-de conflicts with a named distro");
    }
    if opts.output.is_some() && opts.export.is_none() {
        conflict("-o/--output needs --export");
    }
    // Numeric and export options validate even without --export.
    let check_num = |v: &Option<String>, name: &str, lo: usize, hi: usize| {
        if let Some(s) = v {
            match s.parse::<usize>() {
                Ok(n) if (lo..=hi).contains(&n) => {}
                _ => conflict(&format!("invalid {name}: {s} (expected {lo}-{hi})")),
            }
        }
    };
    check_num(&opts.scale, "scale", 1, 200);
    check_num(&opts.width, "width", 1, 8192);
    check_num(&opts.height, "height", 1, 8192);
    check_num(&opts.padding, "padding", 0, 4096);
    if let (Some(w), Some(pad)) = (&opts.width, &opts.padding) {
        if pad.parse::<usize>().unwrap_or(0) * 2 >= w.parse::<usize>().unwrap_or(0) {
            conflict("padding must be less than half the width");
        }
    }
    if let Some(fmt) = &opts.export {
        if export::Format::parse(fmt).is_none() {
            eprintln!("{}", t(ru, "bad_export").replace("%s", fmt));
            std::process::exit(2);
        }
    }
    if let Some(bg) = &opts.bg {
        if parse_color(bg).is_none() {
            eprintln!("{}", t(ru, "bad_color").replace("%s", bg));
            std::process::exit(2);
        }
    }

    let banner = opts.banner.clone().unwrap_or_else(|| "small".into()).to_lowercase();
    let gtype = opts.gradient_type.clone().unwrap_or_else(|| "horizontal".into()).to_lowercase();
    let layout = opts.layout.clone().unwrap_or_else(|| "banner".into()).to_lowercase();
    let theme = opts.theme.clone().unwrap_or_else(|| "dark".into()).to_lowercase();
    if !["small", "big", "mini"].contains(&banner.as_str()) {
        eprintln!("omni-iuse: invalid banner: {banner}"); std::process::exit(2);
    }
    if !["horizontal", "vertical", "diagonal"].contains(&gtype.as_str()) {
        eprintln!("omni-iuse: invalid gradient-type: {gtype}"); std::process::exit(2);
    }
    if !["banner", "compact", "card"].contains(&layout.as_str()) {
        eprintln!("omni-iuse: invalid layout: {layout}"); std::process::exit(2);
    }
    if !["dark", "light"].contains(&theme.as_str()) {
        eprintln!("omni-iuse: invalid theme: {theme}"); std::process::exit(2);
    }
    let show_logo = opts.logo.unwrap_or(layout != "banner");
    let on = opts.no_color != Some(true) && std::io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && std::env::var("TERM").map(|t| t != "dumb").unwrap_or(true);
    if list { cmd_list(DISTROS, on, ru, false); return; }
    if list_de { cmd_list(DES, on, ru, true); return; }
    let cli_color = match &opts.color {
        Some(s) => match parse_color(s) {
            Some(c) => Some(c),
            None => {
                eprintln!("{}", colorize(&t(ru, "bad_color").replace("%s", s),
                                         Color::Ansi(203), on));
                std::process::exit(1);
            }
        },
        None => None,
    };
    let cli_grad: Option<Vec<Color>> = match &opts.gradient {
        Some(s) => {
            let stops: Option<Vec<Color>> =
                s.split(',').map(|p| parse_color(p)).collect();
            match stops {
                Some(v) if v.len() >= 2 => Some(v),
                _ => {
                    eprintln!("{}", colorize(
                        &t(ru, "bad_gradient").replace("%s", s),
                        Color::Ansi(203), on));
                    std::process::exit(1);
                }
            }
        }
        None => None,
    };
    let make_choice = |kind: &'static str, key: &str, label: &str,
                       entry_color: u16, warn: Option<String>| -> Choice {
        Choice {
            kind,
            key: sanitize(key),
            label: sanitize(label),
            color: cli_color.unwrap_or(Color::Ansi(entry_color)),
            grad: cli_grad.clone().map(|s| (s, gtype.clone())),
            warn: warn.map(|w| sanitize(&w)),
        }
    };

    let choice: Choice = if detect_de_flag
        || opts.de.as_deref().map(|d| d.eq_ignore_ascii_case("auto")) == Some(true) {
        match detect_de() {
            Some(e) => make_choice("de", e.0, e.1, e.2, None),
            None => {
                eprintln!("{}", colorize(t(ru, "no_detect_de"), Color::Ansi(203), on));
                std::process::exit(1);
            }
        }
    } else if let Some(de_name) = &opts.de {
        match resolve(de_name, DES, DE_ALIASES, true) {
            Some(e) => make_choice("de", e.0, e.1, e.2, None),
            None => make_choice("de", de_name, de_name, 81,
                Some(t(ru, "not_in_base_de").replace("%s", de_name))),
        }
    } else if random {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64).unwrap_or(0)
            ^ (std::process::id() as u64) << 32;
        let e = &DISTROS[(seed % DISTROS.len() as u64) as usize];
        make_choice("distro", e.0, e.1, e.2, None)
    } else if let Some(name) = &opts.distro {
        match resolve(name, DISTROS, ALIASES, false) {
            Some(e) => make_choice("distro", e.0, e.1, e.2, None),
            None => make_choice("distro", name, name, 81,
                Some(t(ru, "not_in_base").replace("%s", name))),
        }
    } else if std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
        && opts.export.is_none() {
        match interactive(ru) {
            None => { say(t(ru, "cancelled")); return; }
            Some((kind, idx, chosen)) => {
                let e = if kind == "distro" { &DISTROS[idx] } else { &DES[idx] };
                let mut c = make_choice(kind, e.0, e.1, e.2, None);
                match chosen {
                    Chosen::One(col) => {
                        if cli_color.is_none() && cli_grad.is_none() { c.color = col; }
                    }
                    Chosen::Grad(stops, gt) => {
                        if cli_grad.is_none() { c.grad = Some((stops, gt)); }
                    }
                }
                c
            }
        }
    } else {
        match detect() {
            Some(e) => make_choice("distro", e.0, e.1, e.2, None),
            None => {
                eprintln!("{}", colorize(t(ru, "no_detect"), Color::Ansi(203), on));
                std::process::exit(1);
            }
        }
    };

    if opts.export.is_some() {
        if let Err(e) = do_export(&choice, &opts, &layout, &banner, show_logo, ru) {
            eprintln!("omni-iuse: {e}");
            std::process::exit(1);
        }
    } else {
        let card_bg = if layout == "card" || opts.bg.is_some() {
            Some(match &opts.bg {
                Some(s) => rgb(parse_color(s).unwrap()),
                None => theme_bg(&theme),
            })
        } else { None };
        print_choice(&choice, &layout, &banner, show_logo, on, card_bg);
    }
    if let Some(warn) = &choice.warn {
        eprintln!("{}", colorize(warn, Color::Ansi(240), on));
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() { assert_eq!(DISTROS.len(), 454); assert_eq!(DES.len(), 109); }
    #[test]
    fn resolve_works() {
        assert_eq!(resolve("arch", DISTROS, ALIASES, false).unwrap().1, "Arch");
        assert_eq!(resolve("archlinux", DISTROS, ALIASES, false).unwrap().0, "arch");
        assert_eq!(resolve("kde", DES, DE_ALIASES, true).unwrap().1, "KDE Plasma");
        assert!(resolve("zzzzqq", DISTROS, ALIASES, false).is_none());
    }
    #[test]
    fn colors() {
        assert_eq!(parse_color("red"), Some(Color::Ansi(196)));
        assert_eq!(parse_color("196"), Some(Color::Ansi(196)));
        assert_eq!(parse_color("#ff8800"), Some(Color::Rgb(255,136,0)));
        assert_eq!(parse_color("#f80"), Some(Color::Rgb(255,136,0)));
        assert_eq!(parse_color("nope"), None);
        assert_eq!(parse_color("999"), None);
    }
    #[test]
    fn banner_sizes() {
        assert_eq!(render("I USE ARCH BTW", true).lines().count(), 3);
        assert_eq!(render("I USE ARCH BTW", false).lines().count(), 6);
        assert!(render("ARCH", true).contains('█'));
    }

    #[test]
    fn detect_de_env() {
        let get = |v: &'static str| move |k: &str| {
            if k == "XDG_CURRENT_DESKTOP" { Some(v.to_string()) } else { None }
        };
        assert_eq!(detect_de_from(get("Hyprland")).unwrap().0, "hyprland");
        assert_eq!(detect_de_from(get("KDE")).unwrap().0, "kde");
        assert_eq!(detect_de_from(get("X-Cinnamon")).unwrap().0, "cinnamon");
        assert_eq!(detect_de_from(get("budgie:GNOME")).unwrap().0, "budgie");
        assert_eq!(detect_de_from(get("mango")).unwrap().0, "mangowc");
        assert!(detect_de_from(get("")).is_none());
        let session = |k: &str| {
            if k == "DESKTOP_SESSION" { Some("plasma".to_string()) } else { None }
        };
        assert_eq!(detect_de_from(session).unwrap().0, "kde");
    }
    #[test]
    fn new_entries_resolve() {
        assert_eq!(resolve("umbriel", DES, DE_ALIASES, true).unwrap().1, "Umbriel");
        assert_eq!(resolve("omarchy", DISTROS, ALIASES, false).unwrap().1, "Omarchy");
        assert_eq!(resolve("grapheneos", DISTROS, ALIASES, false).unwrap().1, "GrapheneOS");
    }
    #[test]
    fn presets_and_config() {
        let mut opts = Opts::default();
        apply_preset(&mut opts, "neon").unwrap();
        assert!(opts.gradient.is_some());
        assert!(apply_preset(&mut opts, "bogus").is_err());
        let mut o = Opts::default();
        o.set("layout", "card").unwrap();
        o.set("logo", "true").unwrap();
        assert_eq!(o.logo, Some(true));
        assert!(o.set("nope", "1").is_err());
    }
    #[test]
    fn layouts() {
        let choice = Choice { kind: "distro", key: "arch".into(),
            label: "Arch".into(), color: Color::Ansi(81), grad: None, warn: None };
        let card = layout_lines(&choice, "card", "small", true, false);
        assert!(card[0].starts_with('╭'));
        assert!(card.iter().any(|l| l.contains('█')));
        let compact = layout_lines(&choice, "compact", "mini", true, false);
        assert!(compact.iter().any(|l| l.contains("I USE ARCH BTW")));
        // Banner size applies to compact: small is block art.
        let compact_art = layout_lines(&choice, "compact", "small", true, false);
        assert!(compact_art.iter().any(|l| l.contains('█')));
        // --no-logo hides the logo in compact.
        let no_logo = layout_lines(&choice, "compact", "mini", false, false);
        assert!(no_logo.iter().all(|l| !l.contains('▄')));
        // Card and compact respect terminal width.
        let narrow_card = layout_lines_w(&choice, "card", "small", true, true, Some(40));
        assert!(narrow_card.iter().all(|l| l.chars().count() <= 40));
        let narrow_compact = layout_lines_w(&choice, "compact", "small", true, true, Some(40));
        assert!(narrow_compact.iter().all(|l| l.chars().count() <= 40));
    }
    #[test]
    fn resolve_strict() {
        assert!(resolve("linux", DISTROS, ALIASES, false).is_none());
        assert_eq!(resolve("opensuse tumbleweed", DISTROS, ALIASES, false).unwrap().0, "tumbleweed");
        assert_eq!(resolve("fedora silverblue", DISTROS, ALIASES, false).unwrap().0, "silverblue");
        assert!(resolve("raspberrypi", DES, DE_ALIASES, true).is_none());
        assert_eq!(resolve("deepin", DES, DE_ALIASES, true).unwrap().0, "dde");
        assert_eq!(resolve("lingmo", DES, DE_ALIASES, true).unwrap().0, "lingmo");
        assert_eq!(resolve("plasma6", DES, DE_ALIASES, true).unwrap().0, "kde");
        // Duplicates are gone.
        assert!(DISTROS.iter().all(|e| e.0 != "linuxkodachi" && e.0 != "clonezillalive"));
    }
    #[test]
    fn detect_de_more() {
        let get = |v: &'static str| move |k: &str| {
            if k == "XDG_CURRENT_DESKTOP" { Some(v.to_string()) } else { None }
        };
        assert_eq!(detect_de_from(get("deepin-wayland")).unwrap().0, "dde");
        assert_eq!(detect_de_from(get("plasma6")).unwrap().0, "kde");
        assert_eq!(detect_de_from(get("pop:GNOME")).unwrap().0, "gnome");
        assert_eq!(detect_de_from(get("zorin:GNOME")).unwrap().0, "gnome");
        assert!(detect_de_from(get("raspberrypi")).is_none());
    }
    #[test]
    fn long_word_banner_wraps() {
        let lines = banner_lines_w("Supercalifragilisticexpialidocious",
                                   "small", true, Some(40));
        assert!(lines.iter().all(|l| l.chars().count() <= 40));
        assert!(lines.iter().any(|l| l.contains('█')));
    }
    #[test]
    fn config_hex_and_keys() {
        let dir = std::env::temp_dir().join("omni-iuse-test-config");
        std::fs::write(&dir, "COLOR=#ff8800 # warm\nLayout=Card\nno_color=true\n").unwrap();
        let opts = load_config(&dir).unwrap();
        assert_eq!(opts.color.as_deref(), Some("#ff8800"));
        assert_eq!(opts.layout.as_deref(), Some("Card"));
        assert_eq!(opts.no_color, Some(true));
        let _ = std::fs::remove_file(&dir);
    }
    #[test]
    fn preset_keeps_explicit_color() {
        let mut opts = Opts::default();
        opts.color = Some("red".into());
        apply_preset(&mut opts, "neon").unwrap();
        assert!(opts.gradient.is_none());
    }
    #[test]
    fn sanitize_strips_escapes() {
        assert_eq!(sanitize("a\x1b[31mb\x07"), "a[31mb");
    }
    #[test]
    fn cyrillic_glyphs() {
        assert!(render("АРЧ", true).contains('█'));
        assert!(render("?", true).chars().any(|c| "█▀▄".contains(c)));
    }
    #[test]
    fn fuzzy_works() {
        assert!(fuzzy("arc", "arch", "Arch"));
        assert!(fuzzy("arh", "arch", "Arch"));
        assert!(!fuzzy("zzz", "arch", "Arch"));
    }
}
