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
const REVEAL_DURATION: Duration = Duration::from_millis(300);

fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn progress(start: Instant, duration: Duration, cx: &mut Cx) -> f32 {
    let elapsed = start.elapsed();
    if elapsed < duration {
        cx.next_frame(&cx.entity::<Panel>());
    }
    ease_in_out(elapsed.div_duration_f32(duration))
}

#[derive(Default)]
pub(super) struct Reveal {
    pub open: bool,
    started: Option<Instant>,
}

impl Reveal {
    pub fn set(&mut self, open: bool) {
        if open == self.open {
            return;
        }
        self.open = open;
        self.started = (!reduced_motion()).then(|| {
            let now = Instant::now();
            // Mirror the timeline when a second click reverses the fade.
            self.started.map_or(now, |start| {
                now - REVEAL_DURATION.saturating_sub(now - start)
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
        let eased = progress(start, REVEAL_DURATION, cx);
        if eased >= 1. {
            self.finish();
        }
        if self.open { eased } else { 1. - eased }
    }
}

const LANDSCAPES: [(&str, &str); 2] = [("Cedar Bank", "tree"), ("Iris Pond", "water.waves")];
const WEATHER: [(&str, &str); 3] = [
    ("Clear", "sun.max"),
    ("Mist", "cloud.fog"),
    ("Rain", "cloud.rain"),
];

const KNOBS: [(&str, &str); 6] = [
    ("pigment", "Pigment"),
    ("paper", "Paper"),
    ("wetness", "Wetness"),
    ("brushwork", "Brushwork"),
    ("softness", "Softness"),
    ("warmth", "Warmth"),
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
    title: &'static str,
    options: &'static [(&str, &str)],
    selected: usize,
    choose: fn(&mut Panel, usize),
) -> Node {
    control
        .key(key)
        .ax(Role::PopUpButton)
        .label(title)
        .ax_value(options[selected].0)
        .on_click(move |_: &mut Panel, _, cx| {
            let Some(mut anchor) = cx.anchor(key) else {
                return;
            };
            let panel = cx.entity::<Panel>();
            let mut menu = Menu::new(title);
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
    pub(super) fn show_painting(&mut self, req: Request, pixels: Pixels) {
        // Continuous slider renders should track the pointer without a second animation.
        let changed = self
            .current
            .is_some_and(|old| old.pond != req.pond || old.sky != req.sky || old.day != req.day);
        if changed && !reduced_motion() {
            self.previous = self.pixels.take().map(|p| (p, Instant::now()));
        }
        self.pixels = Some(pixels);
        self.current = Some(req);
    }

    fn step_season(&mut self, direction: i32, cx: &mut Cx) {
        cx.blur();
        self.sampling = true;
        self.req.day = self.req.caption(direction).0;
        self.refresh(cx);
    }

    fn slider(&self, i: usize, cx: &mut Cx) -> Node {
        let clock = i == 6;
        let (key, title) = if clock { ("time", "Time") } else { KNOBS[i] };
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
            .label(title)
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
        // A critically damped response eases into hover and press states without overshoot.
        let feedback = if reduced_motion() {
            Spring::NONE
        } else {
            Spring {
                duration: 0.18,
                damping: 1.,
            }
        };
        // Coffee applies .hover() after transitions, so update the target style on entry and exit.
        let interactive = |n: Node, key: &'static str| {
            n.transition(feedback)
                .on_hover(move |s: &mut Panel, e, _| {
                    if e.value > 0. {
                        s.hovered = Some(key);
                    } else if s.hovered == Some(key) {
                        s.hovered = None;
                    }
                })
                .on_press(move |s: &mut Panel, _, _| s.hovered = Some(key))
        };
        let pressed = cx.pressed_at().is_some();
        let tone = |key, idle, hover, down| {
            if self.hovered != Some(key) {
                idle
            } else if pressed {
                down
            } else {
                hover
            }
        };
        let tool = |content: Node, key| {
            interactive(row().ax(Role::Button).p(4).child(content), key)
                .rounded_full()
                .circular()
                .bg(ink.alpha(tone(key, 0., 0.08, 0.14)))
        };
        let sf = |s: &str, z: f32| symbol(s).size(z).color(ink);
        let reveal = self.drawer.reveal(cx);
        let drawer_height = (DRAWER_HEIGHT * reveal).round();
        let content_height = ACTION_Y + ACTION_HEIGHT + ACTION_INSET + drawer_height;
        self.notice.set(!self.wallpaper.message.is_empty());
        let notice = self.notice.reveal(cx);
        let height = content_height + (52. * notice).round();
        let root = stack()
            .self_start()
            .w(WIDTH)
            .h(height)
            .rounded(MENU_RADIUS)
            .layer_corners()
            .clip()
            .bg(base.alpha(if dark { 0.32 } else { 0.48 }))
            .on_key("left", |s: &mut Panel, _, cx| s.step_season(-1, cx))
            .on_key("right", |s: &mut Panel, _, cx| s.step_season(1, cx))
            .on_key("tab", |s: &mut Panel, _, cx| {
                let next = if s.drawer.open {
                    KNOBS
                        .iter()
                        .position(|(key, _)| cx.is_focused(key))
                        .map_or(KNOBS[0].0, |i| KNOBS.get(i + 1).map_or("time", |k| k.0))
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
            let art = |p: &Pixels| image(p).w(WIDTH).h(243).absolute();
            let mut painting = stack()
                .w(WIDTH)
                .h(TITLE_Y + 42.)
                .fade_edges(0., 0., 142., 0.);
            let mut blend = 1.;
            if let Some((old, start)) = &self.previous {
                blend = progress(*start, Duration::from_millis(240), cx);
                if blend < 1. {
                    // Both textures share the translucent lower edge. Clear the old one gradually.
                    painting = painting.child(art(old).opacity(1. - blend.powi(4)));
                } else {
                    self.previous = None;
                }
            }
            root.child(painting.child(art(a).opacity(blend)))
        } else {
            root
        };
        let (place, place_icon) = LANDSCAPES[r.pond as usize];
        let toolbar_tint = if dark {
            ESPRESSO.alpha(0.30)
        } else {
            IVORY.alpha(0.14)
        };
        let selector = interactive(
            glass(
                row()
                    .px(12)
                    .gap(7)
                    .child(sf(place_icon, 13.))
                    .child(label(place, 13.))
                    .child(sf("chevron.down", 10.)),
                TOOL_HEIGHT,
                toolbar_tint,
            ),
            "landscape",
        )
        .opacity(tone("landscape", 1., 0.92, 0.8));
        let selector = choice(
            selector,
            "landscape",
            "Landscape",
            &LANDSCAPES,
            r.pond as usize,
            |s, i| {
                s.req.pond = i == 1;
            },
        );
        let vline = || row().w(1).h(15).bg(line);
        let icon = |s: &str, title: &'static str| {
            tool(sf(s, 14.), title)
                .w(35)
                .h(TOOL_HEIGHT)
                .items_center()
                .justify_center()
                .label(title)
                .tooltip(title)
        };
        let menu = glass(
            icon("ellipsis", "More")
                .w(TOOL_HEIGHT)
                .on_click(|s: &mut Panel, _, cx| s.more(cx)),
            TOOL_HEIGHT,
            toolbar_tint.alpha(tone(
                "More",
                toolbar_tint.a,
                toolbar_tint.a + 0.1,
                toolbar_tint.a + 0.16,
            )),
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
                    "Previous Season"
                } else {
                    "Next Season"
                },
            )
            .on_click(move |s: &mut Panel, _, cx| s.step_season(if left { -1 } else { 1 }, cx))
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
                    "{}  ·  Kō {}{}",
                    meta[1],
                    meta[2],
                    if self.sampling { "  ·  Preview" } else { "" }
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
        let segment = |key, width: f32, selected: f32, content: Node| {
            interactive(row(), key)
                .w(width)
                .h(ACTION_HEIGHT)
                .p(FILL_INSET)
                .opacity(tone(key, 1., 1., 0.75))
                .child(
                    content
                        .size_full()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .circular()
                        .transition(feedback)
                        .bg(ink.alpha(tone(key, line.a * selected, 0.08 + 0.11 * selected, 0.20))),
                )
        };
        let controls = pill(
            row()
                .child(
                    segment(
                        "paint",
                        84.,
                        reveal,
                        row()
                            .key("paint-fill")
                            .gap(6)
                            .pr(2)
                            .child(sf("slider.horizontal.3", 14.))
                            .child(label("Paint", ACTION_TEXT)),
                    )
                    .key("paint")
                    .ax(Role::Button)
                    .ax_selected(self.drawer.open)
                    .on_click(|s: &mut Panel, _, _| s.drawer.set(!s.drawer.open)),
                )
                .child(vline())
                .child(choice(
                    segment(
                        "weather",
                        57.,
                        0.,
                        row()
                            .key("weather-fill")
                            .gap(4)
                            .child(sf(WEATHER[r.sky as usize].1, 15.))
                            .child(sf("chevron.down", 9.)),
                    ),
                    "weather",
                    "Weather",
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
            interactive(
                row()
                    .ax(Role::Button)
                    .gap(5)
                    .child(sf(glyph, 14.).color(fg))
                    .child(label(title, ACTION_TEXT).color(fg)),
                "primary",
            )
            .key("primary")
            .w(PRIMARY_WIDTH)
            .label(title)
            .on_click(|s: &mut Panel, _, cx| s.primary(cx)),
            ACTION_HEIGHT,
            ink.alpha(tone("primary", 0.78, 0.84, 0.74)),
        );
        self.cancel_button.set(self.edited());
        let cancel = self.cancel_button.reveal(cx);
        if cancel > 0. {
            root = root.child(at(
                tool(label("Cancel", 12.).color(sub), "cancel")
                    .opacity(cancel)
                    .key("cancel")
                    .w(51)
                    .h(ACTION_HEIGHT)
                    .items_center()
                    .justify_center()
                    .when(self.cancel_button.open, |n| {
                        n.on_click(|s: &mut Panel, _, cx| s.cancel(cx))
                    }),
                161.,
                ACTION_Y,
            ));
        }
        if self.notice.open && self.wallpaper.message != self.notice_text {
            self.notice_text.clone_from(&self.wallpaper.message);
        }
        if notice > 0. {
            root = root.child(at(
                row()
                    .opacity(notice)
                    .gap(8)
                    .items_center()
                    .child(label(&self.notice_text, 12.).w(300))
                    .child(icon("xmark", "Dismiss").on_click(|s: &mut Panel, _, cx| s.dismiss(cx))),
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
                .child(at(label("Paint", 13.), 17., 13.))
                .child(at(
                    interactive(
                        pill(row().w(51).child(label("Done", 12.)), 26., dark),
                        "done",
                    )
                    .opacity(tone("done", 1., 0.9, 0.75))
                    .on_click(|s: &mut Panel, _, _| s.drawer.set(false)),
                    308.,
                    8.,
                ))
                .child(at(
                    interactive(label("↺   Reset", 12.), "reset")
                        .opacity(tone("reset", 1., 0.8, 0.65))
                        .on_click(|s: &mut Panel, _, cx| {
                            s.req.levels = START.levels;
                            s.refresh(cx)
                        }),
                    250.,
                    14.,
                ));
            for (i, (_, title)) in KNOBS.iter().enumerate() {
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
                        text(title)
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
