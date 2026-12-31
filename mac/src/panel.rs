use super::*;
use std::time::{Duration, Instant};

const ESPRESSO: Color = rgb(0x2b231f);
const IVORY: Color = rgb(0xfaf5eb);
pub(super) const ACTION_HEIGHT: f32 = 34.;
const WIDTH: f32 = 376.;
const TOOL_HEIGHT: f32 = 32.;
const ACTION_INSET: f32 = 16.;
const PRIMARY_WIDTH: f32 = 145.;
pub(super) const MENU_RADIUS: f32 = ACTION_INSET + ACTION_HEIGHT / 2.;
const TOOL_INSET: f32 = MENU_RADIUS - TOOL_HEIGHT / 2.;
const FILL_INSET: f32 = 3.;
const TITLE_Y: f32 = 167.;
const ACTION_Y: f32 = TITLE_Y + 110.;
const ACTION_TEXT: f32 = 13.;
const DRAWER_HEIGHT: f32 = 207.;
const DRAWER_DURATION: Duration = Duration::from_millis(300);

fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Default)]
pub(super) struct Drawer {
    pub open: bool,
    started: Option<Instant>,
}

impl Drawer {
    pub fn set(&mut self, open: bool) {
        if open == self.open {
            return;
        }
        // The menu runs on the main thread, where AppKit exposes Reduce Motion.
        let reduced = unsafe { ss_reduce_motion() };
        self.open = open;
        self.started = (!reduced).then(|| {
            let now = Instant::now();
            // Mirror the timeline when a second click reverses the fade.
            self.started.map_or(now, |start| {
                now - DRAWER_DURATION.saturating_sub(now - start)
            })
        });
    }

    pub fn finish(&mut self) {
        self.started = None;
    }

    fn reveal(&mut self, cx: &mut Cx) -> f32 {
        let Some(start) = self.started else {
            return if self.open { 1. } else { 0. };
        };
        let elapsed = start.elapsed();
        if elapsed < DRAWER_DURATION {
            cx.next_frame(&cx.entity::<Panel>());
        } else {
            self.finish();
        }
        let eased = ease_in_out(elapsed.div_duration_f32(DRAWER_DURATION));
        if self.open { eased } else { 1. - eased }
    }
}

const LANDSCAPES: [(&str, &str); 2] = [("cedar bank", "tree"), ("iris pond", "water.waves")];
const WEATHER: [(&str, &str); 3] = [
    ("clear", "sun.max"),
    ("mist", "cloud.fog"),
    ("rain", "cloud.rain"),
];

const KNOBS: [&str; 6] = [
    "pigment",
    "paper",
    "wetness",
    "brushwork",
    "softness",
    "warmth",
];
fn at(n: Node, x: f32, y: f32) -> Node {
    n.absolute().left(x).top(y)
}
fn glass_surface(content: Node, radius: f32) -> Node {
    stack()
        .child(native::glass(radius).absolute().inset(0).passthrough())
        .child(content.above_native())
}
fn glass(n: Node, height: f32, tint: Color) -> Node {
    glass_surface(
        n.h(height)
            .items_center()
            .justify_center()
            .rounded_full()
            .circular()
            .bg(tint),
        height / 2.,
    )
}
fn glass_tint(dark: bool) -> Color {
    if dark { ESPRESSO } else { IVORY }.alpha(0.12)
}
fn pill(n: Node, height: f32, dark: bool) -> Node {
    glass(n, height, glass_tint(dark))
}

fn choice(
    control: Node,
    key: &'static str,
    options: &'static [(&str, &str)],
    selected: usize,
    choose: fn(&mut Panel, usize),
) -> Node {
    control
        .key(key)
        .ax(Role::PopUpButton)
        .label(key)
        .ax_value(options[selected].0)
        .on_click(move |_: &mut Panel, _, cx| {
            let Some(mut anchor) = cx.anchor(key) else {
                return;
            };
            let panel = cx.entity::<Panel>();
            let mut menu = Menu::new(key);
            for (i, &(title, icon)) in options.iter().enumerate() {
                menu = menu
                    .item(title, "", &panel, move |s, _, cx| {
                        if i != selected {
                            choose(s, i);
                            s.refresh(cx);
                        }
                    })
                    .icon(icon)
                    .checked(&panel, move |_| i == selected);
            }
            // Coffee shifts the menu 12 pt left. AppKit draws 5 pt above its anchor.
            anchor.x += 12.;
            anchor.y += anchor.h + 6. + 5.;
            cx.pop_up_menu(menu, anchor, None);
        })
}

impl Panel {
    fn slider(&self, i: usize, cx: &mut Cx) -> Node {
        let clock = i == 6;
        let key = if clock { "time" } else { KNOBS[i] };
        let (width, thumb_width, thumb_height, h) = if clock {
            (240., 30., 17., 7.)
        } else {
            (225., 26., 14., 5.)
        };
        let travel = width - thumb_width;
        let v = if clock {
            self.req.minute as f32 / 1439.
        } else {
            self.req.levels[i] as f32
        };
        let set = move |s: &mut Panel, f: f32, cx: &mut Cx| {
            let f = f.clamp(0., 1.);
            if clock {
                s.sampling = true;
                s.req.minute = ((f * 1439. / 5.).round() as i32 * 5).min(1439)
            } else {
                s.req.levels[i] = f as f64
            }
            s.refresh(cx);
        };
        let change = move |s: &mut Panel, e: &Event, cx: &mut Cx| {
            s.arrows = false;
            cx.focus(key);
            set(s, (e.pos.x - thumb_width / 2.) / travel, cx);
        };
        let step = if clock { 15. / 1439. } else { 0.05 };
        let track = if clock {
            row().bg_gradient(Gradient::linear(
                90.,
                &[
                    (0., rgb(0x475487)),
                    (0.17, rgb(0xbb9ebd)),
                    (0.33, rgb(0xffc290)),
                    (0.5, rgb(0xffefbc)),
                    (0.67, rgb(0xffb880)),
                    (0.83, rgb(0xb48cab)),
                    (1., rgb(0x475487)),
                ],
            ))
        } else {
            row()
                .bg(if self.dark {
                    IVORY.alpha(0.15)
                } else {
                    ESPRESSO.alpha(0.15)
                })
                .child(
                    row()
                        .w(travel * v + thumb_width / 2.)
                        .h(h)
                        .rounded_full()
                        .circular()
                        .bg(if self.dark {
                            IVORY.alpha(0.78)
                        } else {
                            ESPRESSO.alpha(0.78)
                        }),
                )
        };
        let ink = if self.dark { IVORY } else { ESPRESSO };
        let handle = row()
            .w(thumb_width)
            .h(thumb_height)
            .rounded_full()
            .circular()
            .items_center()
            .justify_center()
            .border(0.6, ink.alpha(0.32))
            .when(cx.is_focused(key) && self.arrows, |n| {
                n.child(row().w(5).h(5).rounded_full().bg(ink))
            });
        let handle = glass_surface(handle.bg(glass_tint(self.dark)), thumb_height / 2.);
        stack()
            .key(key)
            .w(width)
            .h(24)
            .ax(Role::Slider)
            .label(key)
            .ax_value(v as f64)
            .on_press(change)
            .on_drag(change)
            .on_adjust(move |s: &mut Panel, e, cx| set(s, v + e.value * step, cx))
            .on_key("left", move |s: &mut Panel, _, cx| {
                s.arrows = true;
                set(s, v - step, cx)
            })
            .on_key("right", move |s: &mut Panel, _, cx| {
                s.arrows = true;
                set(s, v + step, cx)
            })
            .child(at(
                track
                    .w(width)
                    .h(h)
                    .rounded_full()
                    .circular()
                    .border(0.5, ESPRESSO.alpha(0.09)),
                0.,
                (24. - h) * 0.5,
            ))
            .child(at(handle, v * travel, (24. - thumb_height) * 0.5))
    }
}
impl View for Panel {
    fn render(&mut self, cx: &mut Cx) -> Node {
        self.renders.set(self.renders.get() + 1);
        let r = self.req;
        let (_, meta) = r.caption(0);
        if !cx.is_headless() {
            self.dark = cx.is_dark();
        }
        let dark = self.dark;
        let (ink, fg) = if dark {
            (IVORY, ESPRESSO)
        } else {
            (ESPRESSO, IVORY)
        };
        let sub = ink.alpha(if dark { 0.80 } else { 0.92 });
        let base = if dark { rgb(0x383330) } else { rgb(0xf3eee6) };
        let line = ink.alpha(if dark { 0.16 } else { 0.14 });
        let sans = Font::postscript("OpenRunde-Medium");
        let serif = Font::postscript("EspresserifVariable-Medium");
        let label = |t: &str, size: f32| text(t).size(size).font(sans).color(ink);
        let tool = |content: Node| {
            button(content)
                .rounded_full()
                .circular()
                .hover(|n| n.bg(ink.alpha(0.08)))
                .active(|n| n.bg(ink.alpha(0.14)))
        };
        let sf = |s: &str, z: f32| symbol(s).size(z).color(ink);
        let reveal = self.drawer.reveal(cx);
        let drawer_height = (DRAWER_HEIGHT * reveal).round();
        let content_height = ACTION_Y + ACTION_HEIGHT + ACTION_INSET + drawer_height;
        let height = content_height
            + if self.wallpaper.message.is_empty() {
                0.
            } else {
                52.
            };
        let root = stack()
            .self_start()
            .w(WIDTH)
            .h(height)
            .rounded(MENU_RADIUS)
            .layer_corners()
            .clip()
            .bg(base.alpha(if dark { 0.32 } else { 0.48 }))
            .on_key("tab", |s: &mut Panel, _, cx| {
                let next = if s.drawer.open {
                    KNOBS
                        .iter()
                        .position(|name| cx.is_focused(name))
                        .map_or(KNOBS[0], |i| KNOBS.get(i + 1).copied().unwrap_or("time"))
                } else {
                    "time"
                };
                s.arrows = true;
                cx.focus(next);
            })
            .on_key("escape", |s: &mut Panel, _, cx| {
                cx.close_status_item_popover(s.id)
            })
            .on_key("cmd-q", |_: &mut Panel, _, cx| cx.quit());
        let root = if let Some(a) = self.pixels.as_ref() {
            root.child(
                stack()
                    .w(WIDTH)
                    .h(TITLE_Y + 42.)
                    .fade_edges(0., 0., 142., 0.)
                    .child(image(a).w(WIDTH).h(243).absolute()),
            )
        } else {
            root
        };
        let (place, place_icon) = LANDSCAPES[r.pond as usize];
        let toolbar_tint = if dark {
            ESPRESSO.alpha(0.30)
        } else {
            IVORY.alpha(0.14)
        };
        let selector = glass(
            row()
                .px(12)
                .gap(7)
                .child(sf(place_icon, 13.))
                .child(label(place, 13.))
                .child(sf("chevron.down", 10.)),
            TOOL_HEIGHT,
            toolbar_tint,
        );
        let selector = choice(
            selector,
            "landscape",
            &LANDSCAPES,
            r.pond as usize,
            |s, i| {
                s.req.pond = i == 1;
            },
        );
        let vline = || row().w(1).h(15).bg(line);
        let icon = |s: &str, title: &str| {
            tool(sf(s, 14.))
                .w(35)
                .h(TOOL_HEIGHT)
                .items_center()
                .justify_center()
                .label(title)
                .tooltip(title)
        };
        let menu = glass(
            icon("ellipsis", "more")
                .w(TOOL_HEIGHT)
                .on_click(|s: &mut Panel, _, cx| s.more(cx)),
            TOOL_HEIGHT,
            toolbar_tint,
        )
        .key("menu");
        let root = root.child(at(selector, TOOL_INSET, TOOL_INSET)).child(at(
            menu,
            WIDTH - TOOL_INSET - TOOL_HEIGHT,
            TOOL_INSET,
        ));
        let arrow = |left: bool| {
            icon(
                if left {
                    "chevron.left"
                } else {
                    "chevron.right"
                },
                if left {
                    "previous season"
                } else {
                    "next season"
                },
            )
            .on_click(move |s: &mut Panel, _, cx| {
                s.sampling = true;
                s.req.day = s.req.caption(if left { -1 } else { 1 }).0;
                s.refresh(cx);
            })
        };
        let title_width = text_width(&meta[0], 23., 400, serif);
        let title_size = 23. * (259. / title_width).min(1.);
        let mut root = root
            .child(at(
                text(&meta[0])
                    .size(title_size)
                    .font(serif)
                    .color(ink)
                    .w(260)
                    .truncate(),
                17.,
                TITLE_Y,
            ))
            .child(at(
                text(format!(
                    "{}  ·  kō {}{}",
                    meta[1],
                    meta[2],
                    if self.sampling { "  ·  preview" } else { "" }
                ))
                .size(12)
                .font(sans)
                .color(sub),
                17.,
                TITLE_Y + 31.,
            ))
            .child(at(
                pill(
                    row()
                        .w(71)
                        .child(arrow(true))
                        .child(vline())
                        .child(arrow(false)),
                    TOOL_HEIGHT,
                    dark,
                ),
                288.,
                TITLE_Y + 7.,
            ));
        let sun = match r.minute / 60 {
            5..=7 => "sunrise.fill",
            8..=16 => "sun.max.fill",
            17..=19 => "sunset.fill",
            _ => "moon.stars.fill",
        };
        root = root
            .child(at(sf(sun, 14.).color(sub), 19., TITLE_Y + 62.))
            .child(at(self.slider(6, cx), 46., TITLE_Y + 57.))
            .child(at(
                row()
                    .w(64)
                    .justify_end()
                    .child(text(&meta[3]).size(13).font(sans.tabular()).color(ink)),
                295.,
                TITLE_Y + 61.,
            ))
            .child(at(row().h(0.6).w(342).bg(line), 17., TITLE_Y + 95.));
        let segment = |width: f32, selected: f32, content: Node| {
            row()
                .w(width)
                .h(ACTION_HEIGHT)
                .p(FILL_INSET)
                .active(|n| n.opacity(0.75))
                .child(
                    content
                        .size_full()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .circular()
                        .bg(line.alpha(line.a * selected))
                        .hover(|n| n.bg(ink.alpha(0.08 + 0.11 * selected))),
                )
        };
        let controls = pill(
            row()
                .child(
                    segment(
                        84.,
                        reveal,
                        row()
                            .key("paint-fill")
                            .gap(6)
                            .pr(2)
                            .child(sf("slider.horizontal.3", 14.))
                            .child(label("paint", ACTION_TEXT)),
                    )
                    .key("paint")
                    .ax(Role::Button)
                    .ax_selected(self.drawer.open)
                    .on_click(|s: &mut Panel, _, _| s.drawer.set(!s.drawer.open)),
                )
                .child(vline())
                .child(choice(
                    segment(
                        57.,
                        0.,
                        row()
                            .key("weather-fill")
                            .gap(4)
                            .child(sf(WEATHER[r.sky as usize].1, 15.))
                            .child(sf("chevron.down", 9.)),
                    ),
                    "weather",
                    &WEATHER,
                    r.sky as usize,
                    |s, i| {
                        s.sampling = true;
                        s.req.sky = i as i32;
                    },
                )),
            ACTION_HEIGHT,
            dark,
        );
        let (glyph, title) = self.action();
        let reset = glass(
            button(
                row()
                    .gap(5)
                    .items_center()
                    .child(sf(glyph, 14.).color(fg))
                    .child(label(title, ACTION_TEXT).color(fg)),
            )
            .key("primary")
            .w(PRIMARY_WIDTH)
            .hover(|n| n.bg(ink.alpha(0.84)))
            .active(|n| n.bg(ink.alpha(0.74)))
            .label(title)
            .on_click(|s: &mut Panel, _, cx| s.primary(cx)),
            ACTION_HEIGHT,
            ink.alpha(0.78),
        );
        if self.edited() {
            root = root.child(at(
                tool(label("cancel", 12.).color(sub))
                    .key("cancel")
                    .w(51)
                    .h(ACTION_HEIGHT)
                    .items_center()
                    .justify_center()
                    .on_click(|s: &mut Panel, _, cx| s.cancel(cx)),
                161.,
                ACTION_Y,
            ));
        }
        if !self.wallpaper.message.is_empty() {
            root = root.child(at(
                row()
                    .gap(8)
                    .items_center()
                    .child(label(&self.wallpaper.message, 12.).w(300))
                    .child(icon("xmark", "dismiss").on_click(|s: &mut Panel, _, cx| s.dismiss(cx))),
                17.,
                content_height,
            ));
        }
        root = root.child(at(controls, ACTION_INSET, ACTION_Y)).child(at(
            reset,
            WIDTH - ACTION_INSET - PRIMARY_WIDTH,
            ACTION_Y,
        ));
        if drawer_height > 0. {
            let mut drawer = stack()
                .w(WIDTH)
                .h(drawer_height + 4.)
                .clip()
                .opacity(reveal)
                .child(at(row().w(342).h(0.6).bg(line), 17., 0.))
                .child(at(label("paint", 13.), 17., 13.))
                .child(at(
                    pill(row().w(51).child(label("done", 12.)), 26., dark)
                        .on_click(|s: &mut Panel, _, _| s.drawer.set(false)),
                    308.,
                    8.,
                ))
                .child(at(
                    label("↺   reset", 12.).on_click(|s: &mut Panel, _, cx| {
                        s.req.levels = START.levels;
                        s.refresh(cx)
                    }),
                    250.,
                    14.,
                ));
            for (i, k) in KNOBS.iter().enumerate() {
                let y = 41. + 26. * i as f32;
                // Fade the glass and its label together once both clear the moving edge.
                let bottom = y + 17.;
                if drawer_height <= bottom {
                    break;
                }
                let fade =
                    ease_in_out((drawer_height - bottom) / (DRAWER_HEIGHT - bottom).min(52.));
                drawer = drawer
                    .child(at(
                        text(k)
                            .size(12)
                            .font(Font::postscript("OpenRunde-Regular"))
                            .color(ink)
                            .opacity(fade),
                        17.,
                        y + 5.,
                    ))
                    .child(at(self.slider(i, cx).opacity(fade), 100., y))
                    .child(at(
                        row().w(28).justify_end().opacity(fade).child(
                            text((100. * r.levels[i]).round() as i32)
                                .size(12)
                                .font(sans.tabular())
                                .color(sub),
                        ),
                        331.,
                        y + 5.,
                    ));
            }
            if !self.drawer.open {
                drawer = drawer.ax_hidden().child(row().absolute().inset(0).opaque());
            }
            root = root.child(at(drawer, 0., ACTION_Y + 46.));
        }
        root
    }
}
