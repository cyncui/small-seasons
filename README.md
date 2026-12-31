# Small Seasons

a macOS menu bar app built with [Coffee](https://instant.coffee). the wallpaper follows local daylight and the 72 Japanese microseasons.

![cedar bank and iris pond in spring, summer, autumn and winter](four-seasons.jpg)

## paint the landscapes

use Python 3.13 from the repository root.

```sh
python3.13 -m venv .venv
.venv/bin/python -m pip install -r paintings/requirements.txt
cd paintings
../.venv/bin/python -m unittest
../.venv/bin/python build_seasons.py
open dist/seasons/index.html
```

choose a landscape and use the arrow keys to move through its eight paintings. select compare to drag the divider between two seasons. the gallery works offline.

## run the menu bar app

on Apple silicon with Xcode and Rust installed, run these commands from the repository root after painting the landscapes.

```sh
./mac/build.sh check
./mac/build.sh
open "mac/.build/Small Seasons.app"
```

the checks use simulated displays. opening the app leaves your wallpaper alone until you select set wallpaper. see [the menu guide](mac/README.md) for paint controls, automatic updates and restoring your previous wallpaper.
