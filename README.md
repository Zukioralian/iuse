[Русский](README.ru.md)

# omni-iuse

![omni-iuse](docs/images/banner.svg)

Prints `I USE ARCH BTW` in big ASCII letters. Pick any of 432 distros or
72 desktops and window managers, pick a color, done. For screenshots,
mostly r/unixporn.

This is a Rust rewrite of my Python [iuse](https://github.com/Zukioralian/iuse).
Same lists, same banners, byte for byte in all three sizes. The menu is
raw terminal ANSI now instead of curses, and the data is baked into the
binary, so there are no catalog files to load.

## Usage

```bash
omni-iuse              # menu: distro or DE/WM, search, color
omni-iuse arch         # banner for a distro
omni-iuse -d kde       # banner for a DE/WM
omni-iuse -r           # random distro
omni-iuse -l           # all 432 distros
omni-iuse --list-de    # all 72 DEs/WMs
omni-iuse arch -c red          # color name, ANSI 0-255, or #RRGGBB
omni-iuse arch -g red,blue     # gradient
omni-iuse arch -b big          # small, big, or mini
omni-iuse arch --no-color
```

Run it with no arguments and no TTY and it reads your distro from
`/etc/os-release`. The interface is Russian on `ru` and `uk` locales,
English everywhere else.

## Install

The install script asks how to install it, where to put it, and whether to add the `iuse` alias:

```sh
curl -fsSL https://raw.githubusercontent.com/Zukioralian/omni-iuse/main/install.sh | sh
```

On Windows:

```powershell
irm https://raw.githubusercontent.com/Zukioralian/omni-iuse/main/install.ps1 | iex
```

With Cargo:

```sh
cargo install omni-iuse
```

Homebrew:

```sh
brew install Zukioralian/tap/omni-iuse
```

mise:

```sh
mise use -g github:Zukioralian/omni-iuse
```

Ready-made archives are on the [releases page](https://github.com/Zukioralian/omni-iuse/releases).

From source:

```sh
git clone https://github.com/Zukioralian/omni-iuse
cd omni-iuse
cargo build --release
```

## Size

| | bytes |
|---|---|
| omni-iuse, build-small | 165 480 |
| omni-iuse, UPX | 56 580 |
| iuse.py, the original | 64 716, plus a Python interpreter |

The packed binary is smaller than the Python script it replaces.

MIT. Lists and font come from the original iuse.
