[English](README.md)

# omni-iuse

![omni-iuse](docs/images/banner.svg)

Печатает `I USE ARCH BTW` большими ASCII-буквами. Любой из 454
дистрибутивов или 109 рабочих окружений и оконных менеджеров, цвет на
выбор, готово. В основном для скриншотов и r/unixporn.

Это рерайт моего Python [iuse](https://github.com/Zukioralian/iuse) на
Rust. Баннеры те же, байт в байт во всех трёх размерах. Меню на сыром
терминальном ANSI вместо curses, данные зашиты в бинарник, файлов
каталога грузить не надо.

## Использование

```bash
omni-iuse              # меню: дистрибутив или DE/WM, поиск, цвет
omni-iuse arch         # баннер дистрибутива
omni-iuse -d kde       # баннер DE/WM
omni-iuse -d auto      # DE/WM из XDG_CURRENT_DESKTOP / DESKTOP_SESSION
omni-iuse -r           # случайный дистрибутив
omni-iuse -l           # все 454 дистрибутивов
omni-iuse --list-de    # все 109 DE/WM
omni-iuse arch -c red          # имя цвета, ANSI 0-255 или #RRGGBB
omni-iuse arch -g red,blue     # градиент
omni-iuse arch -b big          # small, big или mini
omni-iuse arch --no-color
```

Без аргументов и без TTY дистрибутив читается из `/etc/os-release`.
Интерфейс русский на локалях `ru` и `uk`, в остальных английский.

## Раскладки, логотипы, пресеты

Три раскладки: большой баннер, компактная строка с логотипом и
карточка с логотипом. У известных дистрибутивов и окружений логотип
нарисован руками, у остальных монограмма первой буквы в скруглённой
рамке. Логотип красится цветом или градиентом баннера.

```bash
omni-iuse arch --layout card
omni-iuse -d hyprland --layout compact
omni-iuse nixos --logo --preset rainbow
omni-iuse arch --preset neon
```

Пресеты: classic, neon, pastel, sunset, ocean, matrix, mono, rainbow.
Пресет задаёт truecolor-градиент, тему и раскладку. Явные флаги и
значения конфига важнее пресета, явный цвет `-c` тоже. Раскладки
влезают в ширину терминала, тема карточки и `--bg` красят фон и в
терминале. Короткие флаги берут значение вплотную (`-cred`,
`-dhyprland`), `--` заканчивает разбор опций, булевые флаги
понимают `=false`.

Конфиг лежит в `~/.config/omni-iuse/config` (или `$XDG_CONFIG_HOME`),
по одному `key=value` в строке: color, gradient, gradient-type,
banner, layout, theme, preset, de, distro, export, output, scale,
width, height, padding, bg, logo, no-color. `--config PATH` читает
другой файл, `--no-config` пропускает конфиг. Командная строка
важнее конфига.

## Экспорт

```bash
omni-iuse arch --layout card --export png -o arch.png
omni-iuse arch --export svg -o arch.svg
omni-iuse arch --export json
omni-iuse arch --export jpg --width 1600 -o arch.jpg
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
| omni-iuse, build-small | 265 984 |
| omni-iuse, release | 549 176 |
| iuse.py, оригинал | 64 716, плюс интерпретатор Python |

MIT. Списки и шрифт из оригинального iuse, расширены в 0.2.0.

English version: [README.md](README.md)
