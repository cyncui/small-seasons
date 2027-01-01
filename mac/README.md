# Small Seasons

the macOS menu bar app is built with Coffee and Rust. `src/panel.rs` owns the interface, `src/main.rs` the menu and render queue, and `src/wallpaper.rs` the desktop actions. the Swift library behind `Bridge.swift` handles the seasonal calendar, Accelerate painting, clocks and macOS desktop APIs. there is one app target.

run `./build.sh` here to make `.build/Small Seasons.app` on Apple silicon with Xcode and Rust installed. the build reads the 16 paintings from `../paintings/dist/seasons` or `ART_DIR`. the menu uses Espresserif Variable and Open Runde when installed. neither font is bundled.

run `./build.sh check` for the signed test build, Rust format and Clippy checks, fake display tests, seasonal rendering and Coffee driver checks. screenshots land in `.build/check/frames`. the tests never install wallpaper on your display.

## using the menu

the menu bar leaf opens the painting at local time. open the landscape menu to choose cedar bank or iris pond. click the arrows or press left and right to preview all 72 microseasons. a focused slider uses those keys for adjustments. the time slider changes the light. the weather menu previews clear skies, mist or rain. reset preview returns to the clock and keeps paint adjustments. cancel discards edits.

set wallpaper applies one painting to all connected displays. the app refreshes it about every 15 minutes, on wake, and when the clock or display configuration changes. returning to a Space with an older Small Seasons painting brings it up to date. pause holds the last frame.

a manual wallpaper change on a managed display leaves that desktop alone. the other displays continue updating. restore uses each connected display’s previous picture and settings when the file is still readable. quitting leaves the current image in place. simulated weather is preview only.

each landscape blends eight paintings with subtle changes in reflected light across 72 approximate seasonal periods. no location, live weather service, login item or remote painting service is used.
