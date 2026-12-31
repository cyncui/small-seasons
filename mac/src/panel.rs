use super::*;

const ESPRESSO: Color = rgb(0x2b231f);
const IVORY: Color = rgb(0xfaf5eb);
pub(super) const ACTION_HEIGHT: f32 = 34.;
// Coffee 0.1.2 uses a 16 pt continuous curve for its system menu material.
const MENU_RADIUS: f32 = 16.;
const ACTION_TEXT: f32 = 13.;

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
                        .bg(if self.dark {
                            IVORY.alpha(0.78)
                        } else {
                            ESPRESSO.alpha(0.78)
                        }),
                )
        };
        let ink = if self.dark && !clock { IVORY } else { ESPRESSO };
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
        let handle = if clock {
            handle.bg(IVORY)
        } else {
            glass_surface(handle.bg(glass_tint(self.dark)), thumb_height / 2.)
        };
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
        let sub = ink.alpha(0.78);
        let base = if dark { rgb(0x383330) } else { rgb(0xf3eee6) };
        let backing = base.alpha(if dark { 0.84 } else { 0.78 });
        let line = ink.alpha(if dark { 0.16 } else { 0.14 });
        let sans = Font::postscript("OpenRunde-Medium");
        let serif = Font::postscript("EspresserifVariable-Medium");
        let label = |t: &str, size: f32| text(t).size(size).font(sans).color(ink);
        let tool = |content: Node| {
            button(content)
                .rounded_full()
                .hover(|n| n.bg(ink.alpha(0.08)))
                .active(|n| n.bg(ink.alpha(0.14)))
        };
        let sf = |s: &str, z: f32| symbol(s).size(z).color(ink);
        let content_height = if self.editing { 628 } else { 421 };
        let height = content_height
            + if self.wallpaper.message.is_empty() {
                0
            } else {
                52
            };
        let root = stack()
            .self_start()
            .w(376)
            .h(height)
            .rounded(MENU_RADIUS)
            .clip()
            // Keep the fade flush with the art while letting the system menu
            // material show through below it in both drawer states.
            .bg_gradient(Gradient::linear(
                180.,
                &[
                    (0., base),
                    (286. / height as f32, base),
                    (410. / height as f32, backing),
                    (1., backing),
                ],
            ))
            .on_key("tab", |s: &mut Panel, _, cx| {
                let next = if s.editing {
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
            root.child(image(a).w(376).h(286.))
        } else {
            root
        };
        let (place, place_icon) = LANDSCAPES[r.pond as usize];
        let toolbar_tint = if dark {
            ESPRESSO.alpha(0.42)
        } else {
            IVORY.alpha(0.20)
        };
        let selector = glass(
            row()
                .px(12)
                .gap(7)
                .child(sf(place_icon, 13.))
                .child(label(place, 13.))
                .child(sf("chevron.down", 10.)),
            32.,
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
        let vline = || row().w(0.7).h(15).bg(line);
        let icon = |s: &str, title: &str| {
            tool(sf(s, 14.))
                .w(34)
                .h(32)
                .items_center()
                .justify_center()
                .rounded_full()
                .label(title)
                .tooltip(title)
        };
        let menu = glass(
            icon("ellipsis", "more")
                .w(32)
                .on_click(|s: &mut Panel, _, cx| s.more(cx)),
            32.,
            toolbar_tint,
        )
        .key("menu");
        let root = root
            .child(row().w(376).h(286).bg_gradient(Gradient::linear(
                180.,
                &[
                    (0.44, base.alpha(0.)),
                    (0.55, base.alpha(0.16)),
                    (0.76, base.alpha(0.82)),
                    (0.97, base),
                ],
            )))
            .child(at(selector, 13., 13.))
            .child(at(menu, 331., 13.));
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
                211.,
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
                242.,
            ))
            .child(at(
                pill(
                    row()
                        .w(71)
                        .child(arrow(true))
                        .child(vline())
                        .child(arrow(false)),
                    32.,
                    dark,
                ),
                288.,
                218.,
            ));
        for (i, (ko, day)) in [
            (11, 87),
            (19, 127),
            (29, 180),
            (39, 232),
            (52, 298),
            (54, 308),
            (59, 333),
            (66, 2),
        ]
        .into_iter()
        .enumerate()
        {
            let path = self
                .art
                .join(if r.pond { "pond" } else { "cedar" })
                .join(format!("{ko}.png"));
            let tile = stack()
                .w(42)
                .h(38)
                .rounded(10)
                .when(meta[2] == ko.to_string(), |n| {
                    n.child(
                        row()
                            .absolute()
                            .inset(0)
                            .rounded(10)
                            .border(1.5, ink)
                            .passthrough(),
                    )
                })
                .ax_selected(meta[2] == ko.to_string())
                .child(at(
                    image(path.as_path())
                        .key(format!("art-{ko}"))
                        .w(37)
                        .h(33)
                        .rounded(8)
                        .clip(),
                    2.5,
                    2.5,
                ))
                .label(format!("season {ko}"))
                .key(format!("plate-{ko}"))
                .on_click(move |s: &mut Panel, _, cx| {
                    s.sampling = true;
                    s.req.day = day;
                    s.refresh(cx)
                });
            root = root.child(at(tile, 14.5 + i as f32 * 43.5, 268.5));
        }
        let sun = match r.minute / 60 {
            5..=7 => "sunrise.fill",
            8..=16 => "sun.max.fill",
            17..=19 => "sunset.fill",
            _ => "moon.stars.fill",
        };
        root = root
            .child(at(sf(sun, 14.).color(sub), 19., 323.))
            .child(at(self.slider(6, cx), 46., 318.))
            .child(at(
                row()
                    .w(64)
                    .justify_end()
                    .child(text(&meta[3]).size(13).font(sans.tabular()).color(ink)),
                295.,
                322.,
            ))
            .child(at(row().h(0.6).w(342).bg(line), 17., 356.));
        let segment = |width: f32, selected: bool, content: Node| {
            row()
                .w(width)
                .h(ACTION_HEIGHT)
                .p(3)
                .active(|n| n.opacity(0.75))
                .child(
                    content
                        .size_full()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .circular()
                        .when(selected, |n| n.bg(line))
                        .hover(|n| n.bg(ink.alpha(if selected { 0.19 } else { 0.08 }))),
                )
        };
        let controls = pill(
            row()
                .child(
                    segment(
                        84.,
                        self.editing,
                        row()
                            .key("paint-fill")
                            .gap(6)
                            .pr(2)
                            .child(sf("slider.horizontal.3", 14.))
                            .child(label("paint", ACTION_TEXT)),
                    )
                    .key("paint")
                    .ax(Role::Button)
                    .ax_selected(self.editing)
                    .on_click(|s: &mut Panel, _, _| s.editing = !s.editing),
                )
                .child(vline())
                .child(choice(
                    segment(
                        57.,
                        false,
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
            .w(145)
            .hover(|n| n.bg(ink.alpha(0.87)))
            .active(|n| n.bg(ink.alpha(0.81)))
            .label(title)
            .on_click(|s: &mut Panel, _, cx| s.primary(cx)),
            ACTION_HEIGHT,
            ink.alpha(0.94),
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
                371.,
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
                content_height as f32,
            ));
        }
        root = root
            .child(at(controls, 17., 371.))
            .child(at(reset, 214., 371.));
        if self.editing {
            root = root
                .child(at(row().w(342).h(0.6).bg(line), 17., 417.))
                .child(at(label("paint", 13.), 17., 430.))
                .child(at(
                    pill(row().w(51).child(label("done", 12.)), 26., dark)
                        .on_click(|s: &mut Panel, _, _| s.editing = false),
                    308.,
                    425.,
                ))
                .child(at(
                    label("↺   reset", 12.).on_click(|s: &mut Panel, _, cx| {
                        s.req.levels = START.levels;
                        s.refresh(cx)
                    }),
                    250.,
                    431.,
                ));
            for (i, k) in KNOBS.iter().enumerate() {
                let y = 458. + 26. * i as f32;
                root = root
                    .child(at(
                        text(k)
                            .size(12)
                            .font(Font::postscript("OpenRunde-Regular"))
                            .color(ink),
                        17.,
                        y + 5.,
                    ))
                    .child(at(self.slider(i, cx), 100., y))
                    .child(at(
                        row().w(28).justify_end().child(
                            text((100. * r.levels[i]).round() as i32)
                                .size(12)
                                .font(sans.tabular())
                                .color(sub),
                        ),
                        331.,
                        y + 5.,
                    ));
            }
        }
        root
    }
}
