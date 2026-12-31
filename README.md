[Русский](README.ru.md)

# iuse

![iuse](docs/images/banner.svg)

Prints `I USE ARCH BTW` in big ASCII letters. Pick any of 454 distros or
109 desktops and window managers, pick a color, done. For screenshots,
mostly r/unixporn.

It started as a Python script. The Rust version prints the same banners,
byte for byte in all three sizes. The menu is raw terminal ANSI instead
of curses, and the data is baked into the binary, so there are no
catalog files to load.

## Install

```bash
cargo install iuse
brew install Zukioralian/tap/iuse
```

Or run `./install.sh` from a clone. It installs from GitHub Releases,
from source, or from crates.io.

## Usage

```bash
iuse              # menu: distro or DE/WM, search, color
iuse arch         # banner for a distro
iuse -d kde       # banner for a DE/WM
iuse -d auto      # DE/WM from XDG_CURRENT_DESKTOP / DESKTOP_SESSION
iuse -r           # random distro
iuse -l           # all 454 distros
iuse --list-de    # all 109 DEs/WMs
iuse arch -c red          # color name, ANSI 0-255, or #RRGGBB
iuse arch -g red,blue     # gradient
iuse arch -b big          # small, big, or mini
iuse arch --no-color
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
iuse arch --layout card
iuse -d hyprland --layout compact
iuse nixos --logo --preset rainbow
iuse arch --preset neon
```

Presets: classic, neon, pastel, sunset, ocean, matrix, mono, rainbow.
A preset sets a truecolor gradient, a theme, and a layout. Explicit
flags and config values win over the preset, an explicit `-c` colour
included. Layouts fit the terminal width; the card theme and `--bg`
paint the terminal card background. Short flags take attached values
(`-cred`, `-dhyprland`), `--` ends option parsing, and boolean flags
accept `=false`.

Config lives at `~/.config/iuse/config` (or `$XDG_CONFIG_HOME`),
one `key=value` per line: color, gradient, gradient-type, banner,
layout, theme, preset, de, distro, export, output, scale, width,
height, padding, bg, logo, no-color. `--config PATH` reads another
file, `--no-config` skips it. Command line wins over the config.

## Export

```bash
iuse arch --layout card --export png -o arch.png
iuse arch --export svg -o arch.svg
iuse arch --export json
iuse arch --export jpg --width 1600 -o arch.jpg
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
| iuse, build-small | 265 984 |
| iuse, release | 549 176 |
| iuse.py, the original | 64 716, plus a Python interpreter |

MIT. Lists and font come from the original iuse, extended in 0.2.0.

Russian version: [README.ru.md](README.ru.md)
