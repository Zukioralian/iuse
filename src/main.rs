mod data;
use data::*;
use std::io::{IsTerminal, Read, Write};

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
fn rgb(c: Color) -> (u8,u8,u8) { match c { Color::Rgb(r,g,b) => (r,g,b), Color::Ansi(n) => c256_rgb(n) } }
fn gradient_at(stops: &[(u8,u8,u8)], pos: f64) -> (u8,u8,u8) {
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

fn glyph(c: char) -> &'static [&'static str; 6] {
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
fn render(text: &str, small: bool) -> String {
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
fn art_groups(phrase: &str, style: &str) -> Option<Vec<String>> {
    if style == "mini" { return None; }
    let tw = term_width();
    let order: &[bool] = if style == "big" { &[false, true] } else { &[true] };
    for &small in order {
        let mut groups = Vec::new();
        let mut cur = String::new();
        for w in phrase.split(' ') {
            let trial = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
            let width = render(&trial, small).lines().map(|l| l.chars().count()).max().unwrap_or(0);
            if !cur.is_empty() && width > tw { groups.push(cur); cur = w.to_string(); } else { cur = trial; }
        }
        if !cur.is_empty() { groups.push(cur); }
        if groups.iter().all(|g| render(g, small).lines().map(|l| l.chars().count()).max().unwrap_or(0) <= tw) {
            return Some(groups.iter().map(|g| render(g, small)).collect());
        }
    }
    None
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
                        print!("\x1b[38;2;{};{};{}m{ch}", c.0, c.1, c.2);
                    }
                    println!("\x1b[0m");
                } else { println!("{phrase}"); }
            } else { println!("{}", colorize(&phrase, color, on)); }
        }
        Some(arts) => {
            println!();
            for art in arts {
                if let Some((stops, gt)) = grad { println!("{}", render_gradient(&art, stops, gt, on)); }
                else { println!("{}", colorize(&art, color, on)); }
            }
            println!();
        }
    }
}

fn resolve<'a>(name: &str, catalog: &'a [(&str,&str,u16)], aliases: &[(&str,&str)], de: bool)
    -> Option<&'a (&'a str, &'a str, u16)> {
    let n: String = name.trim().to_lowercase().chars()
        .filter(|c| if de { !matches!(c, ' '|'_'|'-') } else { *c != ' ' }).collect();
    if n.is_empty() { return None; }
    if let Some(e) = catalog.iter().find(|e| e.0 == n) { return Some(e); }
    if let Some((_, target)) = aliases.iter().find(|(a, _)| *a == n) {
        if let Some(e) = catalog.iter().find(|e| e.0 == *target) { return Some(e); }
    }
    catalog.iter().find(|e| (!de || e.0.len() >= 4) && (n.contains(e.0) || e.0.contains(&n)))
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
    println!("{}", colorize(t(ru, if de { "list_des" } else { "list_distros" }), Color::Ansi(81), on));
    println!();
    let mut keys: Vec<_> = catalog.iter().collect();
    keys.sort_by_key(|e| e.1.to_lowercase());
    let width = keys.iter().map(|e| e.1.chars().count()).max().unwrap_or(0) + 2;
    let cols = (term_width() / (width + 2)).max(1);
    for (i, e) in keys.iter().enumerate() {
        print!("{}", colorize(&format!("{:<width$}", e.1), Color::Ansi(e.2), on));
        if (i + 1) % cols == 0 { println!(); }
    }
    if keys.len() % cols != 0 { println!(); }
    println!();
    println!("{}", t(ru, if de { "total_des" } else { "total_distros" }).replace("%d", &keys.len().to_string()));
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
    print!("{s}");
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
        println!("usage: omni-iuse [-h] [-r] [-l] [-c COLOR] [-g GRADIENT]\n                [--gradient-type {{horizontal,vertical,diagonal}}]\n                [-b {{small,big,mini}}] [-d DE] [--list-de] [--no-color]\n                [--version] [distro]\n\nI USE <DISTRO> BTW — флексим дистрибутивом.\n\npositional arguments:\n  distro                имя дистрибутива (см. -l)\n\noptions:\n  -h, --help            показать помощь\n  -r, --random          случайный дистрибутив\n  -l, --list            показать все дистрибутивы\n  -c, --color COLOR     цвет: имя (red…), код 0-255 или #RRGGBB\n  -g, --gradient GRADIENT\n                        градиент: цвета через запятую, напр. red,blue или #f00,#00f\n  --gradient-type {{horizontal,vertical,diagonal}}\n                        тип градиента: horizontal | vertical | diagonal\n  -b, --banner {{small,big,mini}}\n                        размер шрифта\n  -d, --de DE           вывести DE/WM вместо дистрибутива: kde, gnome, hyprland, i3…\n  --list-de             показать все DE и WM\n  --no-color            отключить цвет\n  --version             версия\n\nБез аргументов: меню выбора, затем меню цвета (можно градиент).");
    } else {
        println!("usage: omni-iuse [-h] [-r] [-l] [-c COLOR] [-g GRADIENT]\n                [--gradient-type {{horizontal,vertical,diagonal}}]\n                [-b {{small,big,mini}}] [-d DE] [--list-de] [--no-color]\n                [--version] [distro]\n\nI USE <DISTRO> BTW — flex your distro.\n\npositional arguments:\n  distro                distro name (see -l)\n\noptions:\n  -h, --help            show this help\n  -r, --random          random distro\n  -l, --list            list all distributions\n  -c, --color COLOR     color: name (red…), code 0-255 or #RRGGBB\n  -g, --gradient GRADIENT\n                        gradient: comma-separated colors, e.g. red,blue or #f00,#00f\n  --gradient-type {{horizontal,vertical,diagonal}}\n                        gradient type: horizontal | vertical | diagonal\n  -b, --banner {{small,big,mini}}\n                        banner size\n  -d, --de DE           print a DE/WM instead of a distro: kde, gnome, hyprland, i3…\n  --list-de             list all DEs and WMs\n  --no-color            disable color\n  --version             version\n\nNo arguments: pick menu, then color menu (gradient available).");
    }
}

fn main() {
    let ru = ru();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut distro, mut de, mut color_s, mut grad_s) = (None, None, None, None);
    let (mut random, mut list, mut list_de, mut no_color) = (false, false, false, false);
    let (mut banner, mut gtype) = ("small".to_string(), "horizontal".to_string());
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let (flag, inline) = match a.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (a.clone(), None),
        };
        let mut val = |i: &mut usize| -> String {
            if let Some(v) = &inline { return v.clone(); }
            *i += 1;
            args.get(*i).cloned().unwrap_or_default()
        };
        match flag.as_str() {
            "-h" | "--help" => { help(ru); return; }
            "--version" => { println!("omni-iuse {}", env!("CARGO_PKG_VERSION")); return; }
            "-r" | "--random" => random = true,
            "-l" | "--list" => list = true,
            "--list-de" => list_de = true,
            "--no-color" => no_color = true,
            "-c" | "--color" => color_s = Some(val(&mut i)),
            "-g" | "--gradient" => grad_s = Some(val(&mut i)),
            "--gradient-type" => gtype = val(&mut i),
            "-b" | "--banner" => banner = val(&mut i),
            "-d" | "--de" => de = Some(val(&mut i)),
            _ if flag.starts_with('-') && flag.len() > 1 && !flag.starts_with("--") => {
                // combined short flags, e.g. -rl
                for ch in flag[1..].chars() {
                    match ch {
                        'r' => random = true, 'l' => list = true, 'h' => { help(ru); return; }
                        _ => { eprintln!("omni-iuse: unknown option: -{ch}"); std::process::exit(2); }
                    }
                }
            }
            _ if flag.starts_with('-') => { eprintln!("omni-iuse: unknown option: {flag}"); std::process::exit(2); }
            _ => distro = Some(a.clone()),
        }
        i += 1;
    }
    if !["small","big","mini"].contains(&banner.as_str()) {
        eprintln!("omni-iuse: invalid banner: {banner}"); std::process::exit(2);
    }
    if !["horizontal","vertical","diagonal"].contains(&gtype.as_str()) {
        eprintln!("omni-iuse: invalid gradient-type: {gtype}"); std::process::exit(2);
    }
    let on = !no_color && std::io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && std::env::var("TERM").map(|t| t != "dumb").unwrap_or(true);
    if list { cmd_list(DISTROS, on, ru, false); return; }
    if list_de { cmd_list(DES, on, ru, true); return; }
    let cli_color = match &color_s {
        Some(s) => match parse_color(s) {
            Some(c) => Some(c),
            None => { eprintln!("{}", colorize(&t(ru,"bad_color").replace("%s", s), Color::Ansi(203), on)); std::process::exit(1); }
        },
        None => None,
    };
    let cli_grad: Option<Vec<Color>> = match &grad_s {
        Some(s) => {
            let stops: Option<Vec<Color>> = s.split(',').map(|p| parse_color(p)).collect();
            match stops {
                Some(v) if v.len() >= 2 => Some(v),
                _ => { eprintln!("{}", colorize(&t(ru,"bad_gradient").replace("%s", s), Color::Ansi(203), on)); std::process::exit(1); }
            }
        }
        None => None,
    };
    let grad_ref = cli_grad.as_deref().map(|s| (s, gtype.as_str()));
    if let Some(de_name) = &de {
        match resolve(de_name, DES, DE_ALIASES, true) {
            Some(e) => print_banner(e.1, cli_color.unwrap_or(Color::Ansi(e.2)), grad_ref, on, &banner),
            None => {
                print_banner(de_name, cli_color.unwrap_or(Color::Ansi(81)), grad_ref, on, &banner);
                eprintln!("{}", colorize(&t(ru,"not_in_base_de").replace("%s", de_name), Color::Ansi(240), on));
            }
        }
        return;
    }
    if random {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64).unwrap_or(0) ^ (std::process::id() as u64) << 32;
        let e = &DISTROS[(seed % DISTROS.len() as u64) as usize];
        print_banner(e.1, cli_color.unwrap_or(Color::Ansi(e.2)), grad_ref, on, &banner);
        return;
    }
    if let Some(name) = &distro {
        match resolve(name, DISTROS, ALIASES, false) {
            Some(e) => print_banner(e.1, cli_color.unwrap_or(Color::Ansi(e.2)), grad_ref, on, &banner),
            None => {
                print_banner(name, cli_color.unwrap_or(Color::Ansi(81)), grad_ref, on, &banner);
                eprintln!("{}", colorize(&t(ru,"not_in_base").replace("%s", name), Color::Ansi(240), on));
            }
        }
        return;
    }
    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        match interactive(ru) {
            None => println!("{}", t(ru, "cancelled")),
            Some((kind, idx, chosen)) => {
                let e = if kind == "distro" { &DISTROS[idx] } else { &DES[idx] };
                match chosen {
                    Chosen::One(c) => print_banner(e.1, cli_color.unwrap_or(c), grad_ref, on, &banner),
                    Chosen::Grad(stops, gt) => print_banner(e.1, Color::Ansi(e.2),
                        Some((&stops, gt.as_str())), on, &banner),
                }
            }
        }
        return;
    }
    match detect() {
        Some(e) => print_banner(e.1, cli_color.unwrap_or(Color::Ansi(e.2)), grad_ref, on, &banner),
        None => { eprintln!("{}", colorize(t(ru,"no_detect"), Color::Ansi(203), on)); std::process::exit(1); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() { assert_eq!(DISTROS.len(), 432); assert_eq!(DES.len(), 72); }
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
    fn fuzzy_works() {
        assert!(fuzzy("arc", "arch", "Arch"));
        assert!(fuzzy("arh", "arch", "Arch"));
        assert!(!fuzzy("zzz", "arch", "Arch"));
    }
}
