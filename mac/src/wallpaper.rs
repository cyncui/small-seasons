use super::*;

unsafe extern "C" {
    fn ss_start(changed: extern "C" fn());
    fn ss_now(day: *mut i32, minute: *mut i32);
    fn ss_status(knobs: *mut f64, message: *mut i8) -> i32;
    fn ss_apply(pond: i32, knobs: *const f64);
    fn ss_pause(paused: i32);
    fn ss_restore();
    fn ss_dismiss();
}

#[derive(Default)]
pub struct Wallpaper {
    pub saved: Option<(bool, [f64; 6])>,
    pub paused: bool,
    pub restorable: bool,
    pub busy: bool,
    pub message: String,
}

// The native clock and wallpaper writer outlive each individual menu opening.
thread_local! { static PANEL: Cell<Option<Entity<Panel>>> = const { Cell::new(None) }; }

extern "C" fn changed() {
    coffee::post(|cx| {
        if let Some(panel) = PANEL.get() {
            panel.update(cx, |s, cx| s.sync(cx));
        }
    });
}

pub fn start() {
    unsafe { ss_start(changed) }
}

impl Panel {
    pub fn connect(&mut self, cx: &mut Cx) {
        if !cx.is_headless() {
            PANEL.set(Some(cx.entity()));
            self.wallpaper.read();
            self.cancel(cx);
        } else {
            self.refresh(cx);
        }
    }

    pub fn sync(&mut self, cx: &mut Cx) {
        if !cx.is_headless() {
            self.wallpaper.read();
            if !self.sampling {
                return self.now(cx);
            }
        }
        self.refresh(cx);
    }

    pub fn now(&mut self, cx: &mut Cx) {
        self.sampling = false;
        self.req.sky = 0;
        unsafe { ss_now(&mut self.req.day, &mut self.req.minute) };
        self.refresh(cx);
    }

    pub fn cancel(&mut self, cx: &mut Cx) {
        (self.req.pond, self.req.levels) = self.wallpaper.recipe();
        self.drawer.set(false);
        self.now(cx);
    }

    pub fn edited(&self) -> bool {
        self.wallpaper.recipe() != (self.req.pond, self.req.levels)
    }

    pub fn action(&self) -> (&'static str, &'static str) {
        if self.wallpaper.busy {
            ("hourglass", "Painting…")
        } else if self.sampling {
            ("clock.arrow.circlepath", "Reset Preview")
        } else if self.wallpaper.saved.is_none() {
            ("display", "Set Wallpaper")
        } else if self.edited() {
            ("display", "Apply Changes")
        } else if self.wallpaper.paused {
            ("play", "Resume Updates")
        } else {
            ("pause", "Pause Updates")
        }
    }

    pub fn primary(&mut self, cx: &mut Cx) {
        if self.wallpaper.busy {
            return;
        }
        if self.sampling {
            return self.now(cx);
        }
        let toggle = self.wallpaper.saved.is_some() && !self.edited();
        if cx.is_headless() {
            if toggle {
                self.wallpaper.paused = !self.wallpaper.paused;
            } else {
                self.wallpaper.saved = Some((self.req.pond, self.req.levels));
                self.wallpaper.paused = false;
            }
            return;
        }
        unsafe {
            if toggle {
                ss_pause(i32::from(!self.wallpaper.paused));
            } else {
                ss_apply(self.req.pond as i32, self.req.levels.as_ptr());
            }
        }
        self.sync(cx);
    }

    pub fn more(&mut self, cx: &mut Cx) {
        let mut menu = Menu::new("Small Seasons");
        if self.wallpaper.restorable && !self.wallpaper.busy && !cx.is_headless() {
            menu = menu
                .action("Restore Previous Wallpaper", |s: &mut Panel, _, cx| {
                    unsafe { ss_restore() }
                    s.sync(cx);
                })
                .separator();
        }
        menu = menu.action("Quit Small Seasons", |_: &mut Panel, _, cx| cx.quit());
        cx.context_menu(menu);
    }

    pub fn dismiss(&mut self, cx: &mut Cx) {
        if !cx.is_headless() {
            unsafe { ss_dismiss() }
        }
        self.wallpaper.message.clear();
    }
}

impl Wallpaper {
    fn recipe(&self) -> (bool, [f64; 6]) {
        self.saved.unwrap_or((START.pond, START.levels))
    }

    fn read(&mut self) {
        let mut levels = [0.; 6];
        let mut message = [0i8; 256];
        // ss_status writes six recipe values and a nul-terminated 256-byte error buffer.
        let flags = unsafe { ss_status(levels.as_mut_ptr(), message.as_mut_ptr()) };
        self.saved = (flags & 1 != 0).then_some((flags & 2 != 0, levels));
        self.paused = flags & 4 != 0;
        self.restorable = flags & 8 != 0;
        self.busy = flags & 16 != 0;
        self.message = unsafe { CStr::from_ptr(message.as_ptr()) }
            .to_string_lossy()
            .into_owned();
    }
}
