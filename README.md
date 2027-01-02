# <img width="48" alt="leaves" src="https://user-images.githubusercontent.com/52094761/156916014-b9472d73-3270-455a-be95-25e527efeaff.svg" /> LeafView

[![GitHub license](https://img.shields.io/github/license/sprout2000/leafview)](https://github.com/sprout2000/leafview/blob/main/LICENSE.md)
![GitHub contributors](https://img.shields.io/github/contributors/sprout2000/leafview)

Minimalist image viewer based on [Tauri](https://tauri.app/).

<p align="center">
<img width="640" alt="2023-07-13-171541" src="./assets/screenshot.webp">
</p>

_Image by <a href="https://pixabay.com/users/jplenio-7645255/?utm_source=link-attribution&amp;utm_medium=referral&amp;utm_campaign=image&amp;utm_content=4485609">Joe</a> from <a href="https://pixabay.com//?utm_source=link-attribution&amp;utm_medium=referral&amp;utm_campaign=image&amp;utm_content=4485609">Pixabay</a>._

## :thumbsup: Features

- Pan and zoom with the mouse wheel
- Browse images in a folder
- Grid view
- Remembers the last opened folder
- Automatically picks up files added to or removed from the folder
- Recognizes images by their content, whatever their extension is
- Available in [20 languages](#globe_with_meridians-supported-languages)

### Supported Formats

AVIF, BMP, GIF, ICNS, ICO, JPEG, JPEG XL, PNG, SVG, TIFF and WebP. HEIC on macOS only.

Animated JPEG XL images are shown as still images. So are animated AVIF images on Linux.

<img width="480" alt="2023-07-13-171712" src="./assets/grid-view.webp">

## :inbox_tray: Download

Binaries of this branch (`tauri`) are not distributed. Please [build it from source](#hammer_and_wrench-building-from-source).

Binaries of the Electron version (`main` branch) are available on the [Releases page](https://github.com/sprout2000/leafview/releases).

## :green_book: Usage

### :keyboard: Keyboard Shortcuts

Windows and Linux have no menu bar. Use the toolbar and these shortcuts.

|                                           Key                                           | Function          |
| :-------------------------------------------------------------------------------------: | :---------------- |
|                       <kbd>Cmd</kbd>/<kbd>Ctrl</kbd>+<kbd>O</kbd>                       | Open...           |
| <kbd>J</kbd>, <kbd>Ctrl</kbd>+<kbd>N</kbd>, <kbd>Cmd</kbd>/<kbd>Ctrl</kbd>+<kbd>→</kbd> | Next Image        |
| <kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>P</kbd>, <kbd>Cmd</kbd>/<kbd>Ctrl</kbd>+<kbd>←</kbd> | Previous Image    |
|                                      <kbd>+</kbd>                                       | Zoom In           |
|                                      <kbd>-</kbd>                                       | Zoom Out          |
|                                      <kbd>0</kbd>                                       | Reset Zoom        |
|                   <kbd>←</kbd> <kbd>↑</kbd> <kbd>↓</kbd> <kbd>→</kbd>                   | Pan               |
|                    <kbd>Fn</kbd>+<kbd>Delete</kbd> or <kbd>Del</kbd>                    | Move to Trash     |
|                       <kbd>H</kbd>, <kbd>Ctrl</kbd>+<kbd>G</kbd>                        | Toggle Grid View  |
|                       <kbd>Cmd</kbd>/<kbd>Ctrl</kbd>+<kbd>T</kbd>                       | Toggle Dark Mode  |
|                          <kbd>F11</kbd> _(Windows and Linux)_                           | Toggle Fullscreen |
|                       <kbd>Cmd</kbd>/<kbd>Ctrl</kbd>+<kbd>M</kbd>                       | Minimize          |
|                       <kbd>Cmd</kbd>/<kbd>Ctrl</kbd>+<kbd>W</kbd>                       | Close             |
|                       <kbd>Cmd</kbd>/<kbd>Ctrl</kbd>+<kbd>I</kbd>                       | About LeafView    |

### :computer_mouse: Mouse Controls

|    Mouse     | Function    |
| :----------: | :---------- |
|     Drag     | Pan         |
|    Wheel     | Zoom In/Out |
| Double-click | Reset Zoom  |

## :globe_with_meridians: Supported Languages

_LeafView_ uses the language of the OS, or English if it is not in this list.

| Language         |  Code   |
| :--------------- | :-----: |
| اللغة العربية    |  `ar`   |
| Čeština          |  `cs`   |
| Deutsch          |  `de`   |
| English          |  `en`   |
| Español          |  `es`   |
| Français         |  `fr`   |
| हिंदी             |  `hi`   |
| Magyar           |  `hu`   |
| Bahasa Indonesia |  `id`   |
| Italiano         |  `it`   |
| 日本語           |  `ja`   |
| 한국어           |  `ko`   |
| Bahasa Melayu    |  `ms`   |
| Polski           |  `pl`   |
| Português        |  `pt`   |
| Русский          |  `ru`   |
| Türkçe           |  `tr`   |
| Українська       |  `uk`   |
| 简体中文         | `zh-CN` |
| 繁體中文         | `zh-TW` |

## :beers: Contributing

You can easily contribute to this repository by providing a translation.

1. Create `{language_code}.json` _(e.g. `nl.json`)_ in `src-tauri/locales`, based on `en.json`. It must have the same keys as `en.json`.
2. Add the language to `LOCALES` in `src-tauri/src/i18n.rs`.

```diff
  const LOCALES: &[(&str, &str)] = &[
    ...
+   ("nl", include_str!("../locales/nl.json")),
    ...
  ];
```

3. Make sure `npm run lint` and `cargo test` _(in `src-tauri`)_ pass _(see [Development](#wrench-development))_.
4. Send a [pull request](https://github.com/sprout2000/leafview/pulls) to this repository.

## :tada: Contributors

Thanks go to these wonderful people! :slightly_smiling_face:

<a href="https://github.com/sprout2000/leafview/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=sprout2000/leafview" />
</a>

## :hammer_and_wrench: Building from Source

You will need to have [Node.js](https://nodejs.org/), [Git](https://git-scm.com/) and the [prerequisites of Tauri](https://tauri.app/start/prerequisites/) installed.

On Linux, `dav1d` is also needed to show AVIF images _(Debian 13 / Ubuntu 24.04 or later)_:

```sh
sudo apt install libdav1d-dev
```

```sh
# 1. Clone this repo
git clone -b tauri https://github.com/sprout2000/leafview.git

# 2. Install dependencies
cd leafview
npm install

# 3. Build the app and create an installer
npm run package
```

The installer will be created in the `src-tauri/target/release/bundle` directory.

Each run of `npm run package` gets a new build number: the date and a counter that restarts every day _(e.g. `20270102.1`, `20270102.2`)_. The last number is kept in `.build-number`, which is not committed.

## :wrench: Development

```sh
# Start the app in development mode
npm run dev

# Lint and format the code with Biome
npm run lint

# Test the Rust code
cd src-tauri && cargo test
```

## :copyright: Copyright

Copyright (c) 2020-present sprout2000
