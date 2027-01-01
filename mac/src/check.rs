use super::*;
use std::time::{Duration, Instant};

fn open_menu(cx: &mut Cx, w: WindowId, key: &str) -> String {
    let mut driver = cx.driver(w);
    let a = driver.anchor(key).unwrap();
    driver.click(a.x + a.w / 2., a.y + a.h / 2.);
    // AppKit builds pop-up menus on the next run loop turn.
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFRunLoopDefaultMode: *const std::ffi::c_void;
        fn CFRunLoopRunInMode(mode: *const std::ffi::c_void, seconds: f64, once: u8) -> i32;
    }
    let start = Instant::now();
    loop {
        unsafe {
            CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.005, 0);
        }
        let menu = driver.command("menu");
        if menu.starts_with("popped up over") {
            let placement = format!(
                "at ({}, {}), by a positioning call",
                a.x + 12.,
                a.y + a.h + 11.
            );
            assert!(menu.contains(&placement), "{key} misplaced: {menu}");
            return menu;
        }
        assert!(
            start.elapsed().as_secs() < 1,
            "{key} menu failed to open: {menu}"
        );
    }
}

fn settle(cx: &mut Cx, window: WindowId, p: Entity<Panel>) {
    let start = Instant::now();
    loop {
        // Coffee caps a single driver pass even if a timed fade is still drawing.
        let idle = cx.driver(window).settle() == 0;
        let panel = p.read(cx);
        if idle && panel.current == Some(panel.req) && !panel.busy {
            return;
        }
        assert!(start.elapsed().as_secs() < 4, "render timed out");
        std::thread::sleep(Duration::from_micros(500));
    }
}
fn check_action_contrast(cx: &mut Cx, w: WindowId) {
    let mut d = cx.driver(w);
    let rect = d.anchor("primary").unwrap();
    d.move_to(rect.x + rect.w / 2., rect.y + rect.h / 2.);
    d.settle();
    let shot = d.pixels();
    let scale = shot.width as f32 / 376.;
    // Sample only the interior, excluding rounded corners and the panel backdrop.
    let (mut low, mut high) = (1.0_f32, 0.0_f32);
    for y in ((rect.y + 9.) * scale) as u32..((rect.y + rect.h - 9.) * scale) as u32 {
        for x in ((rect.x + 22.) * scale) as u32..((rect.x + rect.w - 22.) * scale) as u32 {
            let start = ((y * shot.width + x) * 4) as usize;
            let channel = |c: usize| {
                let v = shot.bgra[start + c] as f32 / 255.;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            let l = 0.2126 * channel(2) + 0.7152 * channel(1) + 0.0722 * channel(0);
            low = low.min(l);
            high = high.max(l);
        }
    }
    assert!(
        (high + 0.05) / (low + 0.05) >= 4.5,
        "primary action lost contrast on hover"
    );
}

fn check_segments(cx: &mut Cx, w: WindowId) {
    let mut d = cx.driver(w);
    if let Some(cancel) = d.anchor("cancel") {
        let weather = d.anchor("weather").unwrap();
        assert!(weather.x + weather.w < cancel.x);
        assert!(cancel.x + cancel.w < d.anchor("primary").unwrap().x);
    }
    for key in ["paint", "weather"] {
        let hit = d.anchor(key).unwrap();
        let fill = d.anchor(&format!("{key}-fill")).unwrap();
        assert_eq!(hit.h, panel::ACTION_HEIGHT);
        assert_eq!(
            fill,
            Rect::new(hit.x + 3., hit.y + 3., hit.w - 6., hit.h - 6.)
        );
        let x = hit.x + hit.w / 2.;
        let mut sample = |y| {
            let before = d.frames_drawn();
            d.move_to(x, y);
            d.settle();
            if y > hit.y && !reduced_motion() {
                assert!(d.frames_drawn() > before + 1, "{key} hover snapped");
            }
            let shot = d.pixels();
            let scale = shot.width as f32 / 376.;
            [1., 5.].map(|dy| {
                let row = ((hit.y + dy) * scale) as usize;
                shot.bgra[(row * shot.width as usize + (x * scale) as usize) * 4]
            })
        };
        let idle = sample(hit.y - 5.);
        let hover = sample(hit.y + hit.h / 2.);
        assert_eq!(idle[0], hover[0], "{key} hover reached the glass edge");
        assert_ne!(idle[1], hover[1], "{key} hover is missing");
    }
}

fn click_drawer(cx: &mut Cx, w: WindowId, p: Entity<Panel>, x: f32, y: f32, height: f32) {
    let mut d = cx.driver(w);
    let before = d.frames_drawn();
    d.click(x, y);
    let frames = d.frames_drawn() - before;
    if !reduced_motion() {
        assert!(frames > 3, "paint drawer jumped to its final height");
    }
    drop(d);
    settle(cx, w, p);
    assert_eq!(cx.window_frame(w).h, height);
}

fn check_material(cx: &mut Cx, w: WindowId, editing: bool) {
    check_segments(cx, w);
    let mut driver = cx.driver(w);
    let tree = driver.tree(None);
    assert_eq!(
        tree.matches("native Glass").count(),
        if editing { 13 } else { 6 }
    );
    assert!(
        tree.lines()
            .any(|line| line.contains("native Glass { radius: 8.5,") && line.contains("30×17"))
    );
    let thumbs = tree
        .lines()
        .filter(|line| line.contains("native Glass { radius: 7.0,") && line.contains("26×14"));
    assert_eq!(thumbs.count(), if editing { 6 } else { 0 });
    let menu = driver.anchor("menu").unwrap();
    assert_eq!((menu.w, menu.h), (32., 32.));
    let landscape = driver.anchor("landscape").unwrap();
    let radius = panel::MENU_RADIUS;
    assert_eq!(landscape.x + landscape.h / 2., radius);
    assert_eq!(landscape.y + landscape.h / 2., radius);
    assert_eq!(376. - menu.x - menu.w / 2., radius);
    assert_eq!(menu.y + menu.h / 2., radius);
    if !editing {
        let primary = driver.anchor("primary").unwrap();
        let paint = driver.anchor("paint").unwrap();
        assert_eq!(paint.x + paint.h / 2., radius);
        assert_eq!(376. - primary.x - primary.w + primary.h / 2., radius);
        assert_eq!(327. - primary.y - primary.h / 2., radius);
    }
    let shot = driver.pixels();
    let alpha = |x, y| shot.bgra[((y * shot.width + x) * 4 + 3) as usize];
    let tint = alpha(shot.width / 2, shot.height - 4);
    assert!((1..128).contains(&tint), "menu tint obscures system glass");
    for (inset, covered) in [(6, false), (12, true)] {
        let d = inset * shot.width / 376;
        for x in [d, shot.width - 1 - d] {
            for y in [d, shot.height - 1 - d] {
                assert_eq!(alpha(x, y) > tint / 2, covered, "corner at {x},{y}");
            }
        }
    }
}

pub(super) fn run(cx: &mut Cx) {
    let (id, slot) = install(cx);
    let w = cx.open_status_item_popover(id).unwrap();
    let p = slot.get().unwrap();
    settle(cx, w, p);
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(6));
        cx.driver(w).settle();
    }
    check_material(cx, w, false);
    let mut d = cx.driver(w);
    let tree = d.tree(None);
    for label in [
        "First Cherry Blossoms",
        "Mar 28  ·  Kō 11  ·  Preview",
        "12:20 PM",
        "Reset Preview",
    ] {
        assert!(tree.contains(label), "missing {label}");
    }
    std::fs::write("frames/coffee-tree.txt", tree).unwrap();
    d.shot("frames/coffee-spring.png");
    let paint = d.anchor("paint").unwrap();
    let reset = d.anchor("primary").unwrap();
    assert_eq!(paint.h, panel::ACTION_HEIGHT);
    assert_eq!((paint.y, paint.h), (reset.y, reset.h));
    let time = d.anchor("time").unwrap();
    let time_y = time.y + time.h / 2.;
    let action_y = reset.y + reset.h / 2.;
    let frames = d.frames_drawn();
    for _ in 0..15 {
        d.settle();
    }
    assert_eq!(frames, d.frames_drawn());
    drop(d);
    cx.driver(w).key("left");
    settle(cx, w, p);
    assert_eq!(p.read(cx).req.day, 82);
    cx.driver(w).key("right");
    settle(cx, w, p);
    assert_eq!(p.read(cx).req, START);
    let menu = open_menu(cx, w, "landscape");
    assert!(menu.contains("Iris Pond  ✓") && menu.contains("Cedar Bank"));
    assert!(p.read(cx).req.pond);
    cx.driver(w).key("escape");
    assert!(cx.status_item_popover_window(id).is_some());
    assert!(p.read(cx).req.pond);
    open_menu(cx, w, "landscape");
    cx.driver(w).command("menu 0");
    check_action_contrast(cx, w);
    settle(cx, w, p);
    assert!(!p.read(cx).req.pond);
    assert!(open_menu(cx, w, "landscape").contains("Cedar Bank  ✓"));
    cx.driver(w).command("menu 1");
    settle(cx, w, p);
    assert!(p.read(cx).req.pond);
    let before = p.read(cx).renders.get();
    cx.driver(w).click(340., 190.);
    settle(cx, w, p);
    assert_eq!(p.read(cx).req.day, 92);
    assert!(p.read(cx).previous.is_none());
    if !reduced_motion() {
        assert!(
            p.read(cx).renders.get() - before > 3,
            "season jumped without blending"
        );
    }
    assert_eq!(cx.driver(w).anchor("time"), Some(time));
    let menu = open_menu(cx, w, "weather");
    assert!(menu.contains("Clear  ✓") && menu.contains("Mist") && menu.contains("Rain"));
    assert_eq!(p.read(cx).req.sky, 0);
    cx.driver(w).command("menu 2");
    settle(cx, w, p);
    assert_eq!(p.read(cx).req.sky, 2);
    assert!(open_menu(cx, w, "weather").contains("Rain  ✓"));
    cx.driver(w).command("menu 1");
    settle(cx, w, p);
    assert_eq!(p.read(cx).req.sky, 1);
    assert!(open_menu(cx, w, "weather").contains("Mist  ✓"));
    cx.driver(w).key("escape");
    for (x, minute) in [(47., 0), (285., 1439)] {
        cx.driver(w).click(x, time_y);
        assert_eq!(p.read(cx).req.minute, minute);
    }
    cx.driver(w).drag(pt(70., time_y), pt(249., time_y), 22);
    settle(cx, w, p);
    let minute = p.read(cx).req.minute;
    assert!(minute > 1200);
    cx.driver(w).key("left");
    settle(cx, w, p);
    assert_eq!(p.read(cx).req.minute, minute - 15);
    assert_eq!(p.read(cx).req.day, 92);
    click_drawer(cx, w, p, paint.x + paint.w / 2., paint.y + 1., 534.);
    assert!(p.read(cx).drawer.open);
    check_material(cx, w, true);
    assert_eq!(cx.driver(w).anchor("paint"), Some(paint));
    assert_eq!(cx.driver(w).anchor("primary"), Some(reset));
    cx.driver(w).key("tab");
    assert!(cx.driver(w).is_focused("pigment"));
    cx.driver(w).key("right");
    settle(cx, w, p);
    assert!((p.read(cx).req.levels[0] - 0.55).abs() < 1e-6);
    for (x, level) in [(101., 0.), (324., 1.)] {
        cx.driver(w).click(x, 376.);
        assert_eq!(p.read(cx).req.levels[0], level);
    }
    for i in 0..6 {
        let y = 376. + 26. * i as f32;
        cx.driver(w).drag(pt(203., y), pt(267., y), 6);
        settle(cx, w, p);
    }
    assert!(p.read(cx).req.levels.iter().all(|v| *v > 0.7));
    p.update(cx, |s, cx| {
        s.req = Request {
            day: 232,
            minute: 440,
            sky: 1,
            levels: [0.73, 0.31, 0.62, 0.83, 0.39, 0.57],
            ..START
        };
        s.dark = true;
        s.refresh(cx)
    });
    settle(cx, w, p);
    for _ in 0..15 {
        std::thread::sleep(Duration::from_millis(6));
        cx.driver(w).settle();
    }
    check_material(cx, w, true);
    cx.driver(w).shot("frames/coffee-mist.png");
    assert_eq!(cx.window_frame(w).h, 534.);
    click_drawer(cx, w, p, 332., 345., 327.);
    check_material(cx, w, false);
    assert_eq!(cx.driver(w).anchor("paint"), Some(paint));
    assert_eq!(cx.driver(w).anchor("primary"), Some(reset));
    cx.driver(w).click(305., 190.);
    settle(cx, w, p);
    assert_eq!(p.read(cx).req.day, 227);
    cx.driver(w).key("right");
    settle(cx, w, p);
    assert_eq!(p.read(cx).req.day, 232);
    assert!(!p.read(cx).drawer.open);
    cx.driver(w).click(273., action_y);
    settle(cx, w, p);
    assert!(!p.read(cx).sampling && p.read(cx).wallpaper.saved.is_none());
    assert_eq!(p.read(cx).req.levels[0], 0.73);
    assert_eq!(p.read(cx).action().1, "Set Wallpaper");
    check_action_contrast(cx, w);
    cx.driver(w).shot("frames/now.png");
    cx.driver(w).click(273., action_y);
    assert_eq!(p.read(cx).action().1, "Pause Updates");
    cx.driver(w).click(273., action_y);
    assert_eq!(p.read(cx).action().1, "Resume Updates");
    cx.driver(w).shot("frames/paused.png");
    p.update(cx, |s, _| {
        s.wallpaper.message = "The desktop changed. Automatic updates have stopped.".into()
    });
    settle(cx, w, p);
    assert_eq!(cx.window_frame(w).h, 379.);
    cx.driver(w).click(342., 343.);
    settle(cx, w, p);
    assert!(p.read(cx).wallpaper.message.is_empty());
    assert_eq!(cx.window_frame(w).h, 327.);
    p.update(cx, |s, cx| {
        s.req.day = 365;
        s.req.minute = 23 * 60;
        s.refresh(cx);
    });
    settle(cx, w, p);
    cx.driver(w).shot("frames/antlers.png");
    let winter = cx.driver(w).pixels();
    cx.driver(w).click(340., 190.);
    settle(cx, w, p);
    assert!(p.read(cx).sampling);
    assert_eq!(p.read(cx).req.day, 2);
    assert!(cx.driver(w).tree(None).contains("Wheat Stirs Beneath Snow"));
    cx.driver(w).shot("frames/snow.png");
    let snow = cx.driver(w).pixels();
    // Sample the painting between the toolbar and title.
    let row = (winter.height / 4 * winter.width * 4) as usize;
    let strip = row..row + winter.width as usize * 4;
    assert!(winter.bgra[strip.clone()] != snow.bgra[strip]);
    assert!(p.read(cx).wallpaper.paused);
    cx.driver(w).key("escape");
    assert!(cx.status_item_popover_window(id).is_none());
    let (_, preview) = p.read(cx).req.caption(0);
    for _ in 0..20 {
        let reopened = cx.open_status_item_popover(id).unwrap();
        settle(cx, reopened, p);
        assert!(cx.driver(reopened).tree(None).contains(&preview[0]));
        cx.close_status_item_popover(id);
        assert!(cx.status_item_popover_window(id).is_none());
    }
    println!("passed: switch, season, sky, time, 6 knobs, Escape, idle, 20 reopen cycles");
}
