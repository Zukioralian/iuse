[English](README.md)

# omni-iuse

![omni-iuse](docs/images/banner.svg)

Печатает `I USE ARCH BTW` большими ASCII-буквами. Выбираете любой из
432 дистрибутивов или 72 окружений и оконных менеджеров, выбираете
цвет, готово. В основном для скриншотов, чаще всего для r/unixporn.

Это мой Python-проект [iuse](https://github.com/Zukioralian/iuse),
переписанный на Rust. Списки те же, баннеры те же, байт в байт во
всех трех размерах. Меню теперь на чистом терминальном ANSI вместо
curses, а данные вшиты в бинарник, так что файлов каталога грузить не
надо.

## Использование

```bash
omni-iuse              # меню: дистрибутив или DE/WM, поиск, цвет
omni-iuse arch         # баннер дистрибутива
omni-iuse -d kde       # баннер DE/WM
omni-iuse -r           # случайный дистрибутив
omni-iuse -l           # все 432 дистрибутива
omni-iuse --list-de    # все 72 DE/WM
omni-iuse arch -c red          # имя цвета, ANSI 0-255 или #RRGGBB
omni-iuse arch -g red,blue     # градиент
omni-iuse arch -b big          # small, big или mini
omni-iuse arch --no-color
```

Если запустить без аргументов и без TTY, дистрибутив прочитается из
`/etc/os-release`. Интерфейс русский на локалях `ru` и `uk`, на
остальных английский.

## Установка

Скрипт установки спросит способ, папку и нужен ли алиас `iuse`:

```sh
curl -fsSL https://raw.githubusercontent.com/Zukioralian/omni-iuse/main/install.sh | sh
```

На Windows:

```powershell
irm https://raw.githubusercontent.com/Zukioralian/omni-iuse/main/install.ps1 | iex
```

Через Cargo:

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

Готовые архивы лежат на [странице релизов](https://github.com/Zukioralian/omni-iuse/releases).

Из исходников:

```sh
git clone https://github.com/Zukioralian/omni-iuse
cd omni-iuse
cargo build --release
```

## Размер

| | байт |
|---|---|
| omni-iuse, build-small | 165 480 |
| omni-iuse, UPX | 56 580 |
| iuse.py, оригинал | 64 716, плюс интерпретатор Python |

Упакованный бинарник меньше Python-скрипта, который он заменяет.

MIT. Списки и шрифт взяты из оригинального iuse.
