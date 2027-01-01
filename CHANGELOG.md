# Changelog

## 0.2.2

- Release archives for aarch64 Linux and x86_64 macOS are back.
  All four targets build on one Linux runner with cargo-zigbuild.

## 0.2.1

- Renamed from omni-iuse to iuse. The binary, the crates.io package,
  the Homebrew formula and the config path `~/.config/iuse/config`
  all use the new name. The old config path is not read anymore.

## 0.2.0

- DE/WM database grows from 72 to 109: Noctalia, DankMaterialShell,
  Caelestia, xfwl4, Treeland, Umbriel, Nourish, Domicile, Denial,
  MangoWC, Scroll, SwayFX, Weston, gamescope, phoc, KWinFT, Waybox,
  Vivarium, kiwmi, Mahogany, SomeWM, Triad, KWin, Mutter, Marco,
  Metacity, Xfwm4, Gala, Muffin, berry, windowchef, 2bwm, sowm, shod,
  monsterwm, aewm.
- Distro database grows from 432 to 454: Omarchy, PikaOS, AerynOS,
  CloudLinux, Redox, 9front, ReactOS, AROS, MINIX, OpenIndiana,
  illumos, SmartOS, MidnightBSD, NomadBSD, DD-WRT, Sailfish OS,
  FydeOS, Bliss OS, GrapheneOS, e OS, iodeOS, AmogOS, UwUntu,
  Hannah Montana. Lingmo joins the DE/WM list; duplicate
  Kodachi and Clonezilla entries are gone.
- DE/WM autodetection: `-d auto` and `--detect-de` read
  XDG_CURRENT_DESKTOP, DESKTOP_SESSION, and XDG_SESSION_DESKTOP.
- Coloured ASCII logos: hand-drawn marks for well-known entries,
  a monogram in a rounded frame for the rest. `--logo` shows one
  over the banner.
- Layouts: `--layout banner|compact|card`.
- Truecolor gradient themes and presets: classic, neon, pastel,
  sunset, ocean, matrix, mono, rainbow. `--theme dark|light`.
- Config file `~/.config/iuse/config`, key=value, with
  `--config` and `--no-config`. Command line wins over the config,
  both win over the preset.
- Layouts and the banner respect terminal width, long names wrap
  instead of overflowing. Card theme and `--bg` paint the terminal
  card too. Compact honours `--no-logo` and the banner size.
- Name resolution is stricter: `linux` alone matches nothing,
  `opensuse tumbleweed` and `fedora silverblue` resolve to the
  flavour, `raspberrypi` is not the berry window manager.
  `-d deepin` and `-d lingmo` work; autodetection knows
  deepin-wayland, plasma6, pop, and zorin sessions.
- CLI: `--` ends option parsing, short flags take attached values
  (`-cred`, `-dhyprland`), boolean flags accept `=false`, missing
  values and conflicting flags are errors. Numeric options are
  validated with or without `--export`; `-o` needs `--export`.
  Config keys are case-insensitive and hex colours survive inline
  comments. An explicit colour wins over a preset gradient, and a
  CLI distro wins over a config `de`.
- Export: txt, ansi, json, svg, html, png, jpg, gif, bmp, ppm.
  `--no-color` exports monochrome. JSON and SVG stay valid with
  control characters in names, image sizes and padding are capped
  with errors instead of overflow, Cyrillic renders in raster
  formats, and GIF encoding caches palette lookups.
  Raster encoders are hand-written, no image dependency.
  `--export`, `-o`, `--scale`, `--width`, `--height`, `--padding`,
  `--bg`.

## 0.1.0

- First release. 432 distros, 72 DEs/WMs, menu, colors, gradients,
  three banner sizes, distro detection from os-release.
