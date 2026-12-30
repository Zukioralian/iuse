[Русский](README.ru.md)

# omni-iuse

![omni-iuse](docs/images/banner.svg)

Prints `I USE ARCH BTW` in big ASCII letters. Pick any of 454 distros or
109 desktops and window managers, pick a color, done. For screenshots,
mostly r/unixporn.

This is a Rust rewrite of my Python [iuse](https://github.com/Zukioralian/iuse).
Same banners, byte for byte in all three sizes. The menu is raw terminal
ANSI instead of curses, and the data is baked into the binary, so there
are no catalog files to load.

## Usage

```bash
omni-iuse              # menu: distro or DE/WM, search, color
omni-iuse arch         # banner for a distro
omni-iuse -d kde       # banner for a DE/WM
omni-iuse -d auto      # DE/WM from XDG_CURRENT_DESKTOP / DESKTOP_SESSION
omni-iuse -r           # random distro
omni-iuse -l           # all 454 distros
omni-iuse --list-de    # all 109 DEs/WMs
omni-iuse arch -c red          # color name, ANSI 0-255, or #RRGGBB
omni-iuse arch -g red,blue     # gradient
omni-iuse arch -b big          # small, big, or mini
omni-iuse arch --no-color
```

Run it with no arguments and no TTY and it reads your distro from
`/etc/os-release`. The interface is Russian on `ru` and `uk` locales,
English everywhere else.

## Layouts, logos, presets

Three layouts: the big banner, a compact line with a logo, and a card
with a logo. Well-known distros and desktops have a hand-drawn ASCII
logo; the rest get a monogram of their first letter in a rounded frame.
Logos take the banner color or gradient.

```bash
omni-iuse arch --layout card
omni-iuse -d hyprland --layout compact
omni-iuse nixos --logo --preset rainbow
omni-iuse arch --preset neon
```

Presets: classic, neon, pastel, sunset, ocean, matrix, mono, rainbow.
A preset sets a truecolor gradient, a theme, and a layout. Explicit
flags and config values win over the preset, an explicit `-c` colour
included. Layouts fit the terminal width; the card theme and `--bg`
paint the terminal card background. Short flags take attached values
(`-cred`, `-dhyprland`), `--` ends option parsing, and boolean flags
accept `=false`.

Config lives at `~/.config/omni-iuse/config` (or `$XDG_CONFIG_HOME`),
one `key=value` per line: color, gradient, gradient-type, banner,
layout, theme, preset, de, distro, export, output, scale, width,
height, padding, bg, logo, no-color. `--config PATH` reads another
file, `--no-config` skips it. Command line wins over the config.

## Export

```bash
omni-iuse arch --layout card --export png -o arch.png
omni-iuse arch --export svg -o arch.svg
omni-iuse arch --export json
omni-iuse arch --export jpg --width 1600 -o arch.jpg
```

Formats: txt, ansi, json, svg, html, png, jpg, gif, bmp, ppm. Raster
formats are encoded by hand, no image dependency, the same approach as
omni-fetch. `--no-color` exports monochrome. `--scale` sets pixels per cell, `--width` and `--height`
the exact image size, `--padding` the margin, `--theme dark|light`
and `--bg COLOR` the background. Text formats go to stdout unless
`-o` gives a file. Binary formats refuse to print into a terminal.

## Build

```bash
cargo build --release
./build-small.sh   # nightly build-std, plus a UPX-packed copy
```

One dependency, `libc`, for terminal size and raw mode.

## Size

| | bytes |
|---|---|
| omni-iuse, build-small | 265 984 |
| omni-iuse, release | 549 176 |
| iuse.py, the original | 64 716, plus a Python interpreter |

MIT. Lists and font come from the original iuse, extended in 0.2.0.

Russian version: [README.ru.md](README.ru.md)
