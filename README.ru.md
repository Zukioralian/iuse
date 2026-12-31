[English](README.md)

# iuse

![iuse](docs/images/banner.svg)

Печатает `I USE ARCH BTW` большими ASCII-буквами. Любой из 454
дистрибутивов или 109 рабочих окружений и оконных менеджеров, цвет на
выбор, готово. В основном для скриншотов и r/unixporn.

Начиналось всё с Python-скрипта. Версия на Rust печатает те же
баннеры, байт в байт во всех трёх размерах. Меню на сыром
терминальном ANSI вместо curses, данные зашиты в бинарник, файлов
каталога грузить не надо.

## Установка

```bash
cargo install iuse
brew install Zukioralian/tap/iuse
```

Или `./install.sh` из клона. Ставит из GitHub Releases, из исходников
или с crates.io.

## Использование

```bash
iuse              # меню: дистрибутив или DE/WM, поиск, цвет
iuse arch         # баннер дистрибутива
iuse -d kde       # баннер DE/WM
iuse -d auto      # DE/WM из XDG_CURRENT_DESKTOP / DESKTOP_SESSION
iuse -r           # случайный дистрибутив
iuse -l           # все 454 дистрибутивов
iuse --list-de    # все 109 DE/WM
iuse arch -c red          # имя цвета, ANSI 0-255 или #RRGGBB
iuse arch -g red,blue     # градиент
iuse arch -b big          # small, big или mini
iuse arch --no-color
```

Без аргументов и без TTY дистрибутив читается из `/etc/os-release`.
Интерфейс русский на локалях `ru` и `uk`, в остальных английский.

## Раскладки, логотипы, пресеты

Три раскладки: большой баннер, компактная строка с логотипом и
карточка с логотипом. У известных дистрибутивов и окружений логотип
нарисован руками, у остальных монограмма первой буквы в скруглённой
рамке. Логотип красится цветом или градиентом баннера.

```bash
iuse arch --layout card
iuse -d hyprland --layout compact
iuse nixos --logo --preset rainbow
iuse arch --preset neon
```

Пресеты: classic, neon, pastel, sunset, ocean, matrix, mono, rainbow.
Пресет задаёт truecolor-градиент, тему и раскладку. Явные флаги и
значения конфига важнее пресета, явный цвет `-c` тоже. Раскладки
влезают в ширину терминала, тема карточки и `--bg` красят фон и в
терминале. Короткие флаги берут значение вплотную (`-cred`,
`-dhyprland`), `--` заканчивает разбор опций, булевые флаги
понимают `=false`.

Конфиг лежит в `~/.config/iuse/config` (или `$XDG_CONFIG_HOME`),
по одному `key=value` в строке: color, gradient, gradient-type,
banner, layout, theme, preset, de, distro, export, output, scale,
width, height, padding, bg, logo, no-color. `--config PATH` читает
другой файл, `--no-config` пропускает конфиг. Командная строка
важнее конфига.

## Экспорт

```bash
iuse arch --layout card --export png -o arch.png
iuse arch --export svg -o arch.svg
iuse arch --export json
iuse arch --export jpg --width 1600 -o arch.jpg
```

Форматы: txt, ansi, json, svg, html, png, jpg, gif, bmp, ppm.
Растровые форматы кодируются своими энкодерами, без зависимости от
картиночных библиотек, как в omni-fetch. `--scale` задаёт пиксели на
ячейку, `--width` и `--height` точный размер картинки, `--padding`
отступ, `--theme dark|light` и `--bg COLOR` фон. `--no-color` экспортирует монохромно. Текстовые форматы
идут в stdout, если `-o` не дал файл. Бинарные форматы в терминал
не печатаются.

## Сборка

```bash
cargo build --release
./build-small.sh   # nightly build-std и копия под UPX
```

Одна зависимость, `libc`, для размера терминала и сырого режима.

## Размер

| | байт |
|---|---|
| iuse, build-small | 265 984 |
| iuse, release | 549 176 |
| iuse.py, оригинал | 64 716, плюс интерпретатор Python |

MIT. Списки и шрифт из оригинального iuse, расширены в 0.2.0.

English version: [README.md](README.md)
