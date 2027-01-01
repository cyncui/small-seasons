use coffee::*;
use std::{cell::Cell, ffi::CStr, rc::Rc};
mod check;
mod panel;
mod wallpaper;
unsafe extern "C" {
    fn ss_menu_radius(host: *mut std::ffi::c_void, radius: f64);
    fn ss_menu_fade(host: *mut std::ffi::c_void, open: bool);
    fn ss_reduce_motion() -> bool;
    fn ss_render(
        pond: i32,
        day: i32,
        minute: i32,
        sky: i32,
        knobs: *const f64,
        width: i32,
        height: i32,
        out: *mut u8,
    ) -> i32;
    fn ss_caption(day: i32, minute: i32, step: i32, buf: *mut i8) -> i32;
}
#[derive(Copy, Clone, PartialEq, Debug)]
struct Request {
    pond: bool,
    day: i32,
    minute: i32,
    sky: i32,
    levels: [f64; 6],
}
const START: Request = Request {
    pond: true,
    day: 87,
    minute: 740,
    sky: 0,
    levels: [0.5; 6],
};
impl Request {
    fn pixels(self) -> Option<Pixels> {
        let (width, height) = (752, 486);
        let mut buf = vec![0; width * height * 4];
        // The bridge validates both dimensions before writing BGRA into this buffer.
        let ok = unsafe {
            ss_render(
                self.pond as i32,
                self.day,
                self.minute,
                self.sky,
                self.levels.as_ptr(),
                width as i32,
                height as i32,
                buf.as_mut_ptr(),
            )
        };
        (ok == 1).then(|| Pixels::new(width as _, height as _, 2.0, buf))
    }
    fn caption(self, step: i32) -> (i32, Vec<String>) {
        let mut buf = [0i8; 256];
        let day = unsafe { ss_caption(self.day, self.minute, step, buf.as_mut_ptr()) };
        let text = unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap();
        (day, text.split('|').map(String::from).collect())
    }
}
fn reduced_motion() -> bool {
    // All panel updates run on AppKit's main thread.
    unsafe { ss_reduce_motion() }
}

struct Panel {
    id: StatusItemId,
    req: Request,
    current: Option<Request>,
    pixels: Option<Pixels>,
    previous: Option<(Pixels, std::time::Instant)>,
    busy: bool,
    drawer: panel::Reveal,
    notice: panel::Reveal,
    notice_text: String,
    cancel_button: panel::Reveal,
    dark: bool,
    renders: Cell<usize>,
    arrows: bool,
    hovered: Option<&'static str>,
    visible: bool,
    sampling: bool,
    wallpaper: wallpaper::Wallpaper,
}
impl Panel {
    fn new(id: StatusItemId) -> Self {
        Self {
            id,
            req: START,
            current: None,
            pixels: None,
            previous: None,
            busy: false,
            drawer: panel::Reveal::default(),
            notice: panel::Reveal::default(),
            notice_text: String::new(),
            cancel_button: panel::Reveal::default(),
            dark: false,
            renders: Cell::new(0),
            arrows: false,
            hovered: None,
            visible: true,
            sampling: true,
            wallpaper: wallpaper::Wallpaper::default(),
        }
    }
    fn refresh(&mut self, cx: &mut Cx) {
        if !self.visible || self.busy || self.current == Some(self.req) {
            return;
        }
        let req = self.req;
        self.busy = true;
        cx.spawn(
            &cx.entity(),
            move || req.pixels(),
            move |s: &mut Panel, pixels, cx| {
                s.busy = false;
                if s.visible
                    && req.pond == s.req.pond
                    && req.day == s.req.day
                    && req.sky == s.req.sky
                {
                    if let Some(pixels) = pixels {
                        s.show_painting(req, pixels);
                    } else if s.req == req {
                        s.wallpaper.message = "Couldn’t load the painting.".into();
                        return;
                    }
                }
                s.refresh(cx);
            },
        );
    }
}
type Slot = Rc<Cell<Option<Entity<Panel>>>>;
fn install(cx: &mut Cx) -> (StatusItemId, Slot) {
    cx.stay_open_without_windows();
    let slot = Rc::new(Cell::new(None));
    let dest = slot.clone();
    let id = cx.status_item(
        StatusItem::new()
            .square()
            .symbol("leaf", "Small Seasons")
            .system_menu(),
        move |cx, id| {
            let panel = cx.new(Panel::new(id));
            dest.set(Some(panel));
            panel.update(cx, |s, cx| s.connect(cx));
            panel
        },
    );
    let listener = cx.new(());
    let state = slot.clone();
    cx.on_status_item_popover(id, &listener, move |_, open, cx| {
        if !cx.is_headless()
            && let Some(w) = cx.status_item_popover_window(id)
        {
            let host = cx.ns_view(w);
            // Coffee retains this host through the closing fade.
            unsafe {
                if open {
                    ss_menu_radius(host, panel::MENU_RADIUS.into());
                }
                ss_menu_fade(host, open);
            }
        }
        if let Some(p) = state.get() {
            p.update(cx, |s, cx| {
                s.visible = open;
                if open {
                    s.sync(cx);
                } else {
                    s.hovered = None;
                    s.drawer.finish();
                    s.notice.finish();
                    s.cancel_button.finish();
                    s.previous = None;
                }
            });
        }
    });
    (id, slot)
}
fn main() {
    if std::env::args().any(|s| s == "--check") {
        coffee::run_test(|_| {}, check::run);
    } else {
        coffee::run(|cx| {
            wallpaper::start();
            let (id, _) = install(cx);
            cx.open_status_item_popover(id);
        });
    }
}
