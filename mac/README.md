# Small Seasons

the macOS menu bar app is built with Coffee and Rust. `src/panel.rs` owns the interface, `src/main.rs` the menu and render queue, and `src/wallpaper.rs` the desktop actions. the Swift library behind `Bridge.swift` handles the seasonal calendar, Accelerate painting, clocks and macOS desktop APIs. there is one app target.

run `./build.sh` here to make `.build/Small Seasons.app` on Apple silicon with Xcode and Rust installed. the build reads the 16 paintings from `../paintings/dist/seasons` or `ART_DIR`. the menu uses Espresserif Variable and Open Runde when installed. neither font is bundled.

run `./build.sh check` for the signed test build, Rust format and Clippy checks, fake display tests, seasonal rendering and Coffee driver checks. screenshots land in `.build/check/frames`. the tests never install wallpaper on your display.

## using the menu

the menu bar leaf opens the painting at local time. open the landscape menu to choose cedar bank or iris pond. click the arrows or press left and right to preview all 72 microseasons. a focused slider uses those keys for adjustments. the time slider changes the light. the weather menu previews clear skies, mist or rain. reset preview returns to the clock and keeps paint adjustments. cancel discards edits.

set wallpaper applies the recipe to the primary display. it refreshes about every 15 minutes while the app runs and on wake and clock changes. pause holds the last frame. if you change the desktop manually the app stops updating it. the ellipsis offers restore when the previous file is readable. quitting leaves the current image in place. simulated weather is preview only.

each landscape blends eight paintings with subtle changes in reflected light across 72 approximate seasonal periods. no location, live weather service, login item or remote painting service is used.
