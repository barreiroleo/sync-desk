use crate::{Rect, State, artwork, controls};
use rune::{Color, Cx, Drag, El, Phase, ScrollSpec, TextStyle, Tx, col, el, row, text};

pub fn color(rgb: u32) -> Color {
    let channel = |v: u32| {
        let x = ((v & 255) as f32) / 255.;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    Color {
        r: channel(rgb >> 16),
        g: channel(rgb >> 8),
        b: channel(rgb),
        a: 1.,
    }
}
pub const MINT: u32 = 0x79ecd2;
pub const WHITE: u32 = 0xf1f4f7;
pub const MUTED: u32 = 0xa2adb8;
pub const LINE: u32 = 0x30373e;
pub fn style(value: impl Into<String>, size: f32, weight: f32, ink: u32) -> El {
    text(value.into())
        .font(TextStyle::new(size, weight))
        .color(color(ink))
}
pub fn label(value: impl Into<String>, ink: u32) -> El {
    style(value, 14., 450., ink)
}
pub fn spacer() -> El {
    el().grow(1.)
}
pub fn rule() -> El {
    el().w_full().h(1.).fill(color(LINE))
}
fn drag(s: &mut State, d: &mut Drag, scale: f32) {
    if s.session.is_some() {
        return;
    }
    let p = d.window_point();
    match d.phase {
        Phase::Down => s.drag = Some((p, s.tablet)),
        Phase::Move | Phase::Up => {
            if let Some((start, r)) = s.drag {
                let x = r.x + ((p[0] - start[0]) / scale).round() as i32;
                let y = r.y + ((p[1] - start[1]) / scale).round() as i32;
                s.tablet = if d.cancelled() {
                    r
                } else {
                    Rect::tablet(x, y).snap(&s.screens)
                };
            }
            if matches!(d.phase, Phase::Up) {
                s.drag = None;
            }
        }
    }
}
fn map(s: &State, w: f32, h: f32) -> El {
    let mut panel = el()
        .size(w, h)
        .radius(15.)
        .fill(color(0x13181e))
        .child(artwork::dots(w, h));
    if s.screens.is_empty() {
        return panel.center().child(label(&s.message, WHITE));
    }
    let (mut l, mut t, mut r, mut b) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for screen in &s.screens {
        let a = screen.rect;
        l = l.min(a.x);
        t = t.min(a.y);
        r = r.max(a.x + a.w);
        b = b.max(a.y + a.h);
    }
    let (pw, ph) = if s.extend {
        (s.tablet.w, s.tablet.h)
    } else {
        (0, 0)
    };
    let k = if s.extend {
        ((w * 0.94) / (r - l + 2 * pw) as f32).min((h - 36.) / (b - t + 2 * ph) as f32)
    } else {
        (w * 0.88 / (r - l) as f32).min((h - 86.) / (b - t) as f32)
    };
    let x = (w - (r - l) as f32 * k) / 2.;
    let y = (h - (b - t) as f32 * k) / 2. - if s.extend { 0. } else { 10. };
    for i in 0..s.screens.len() + usize::from(s.extend) {
        let virtual_screen = i == s.screens.len();
        let (a, name) = if virtual_screen {
            (s.tablet, "Virtual")
        } else {
            let screen = &s.screens[i];
            (screen.rect, screen.name.as_str())
        };
        let selected = if s.extend {
            virtual_screen
        } else {
            i == s.selected
        };
        let gap = if s.extend { 2. } else { w * 0.009 };
        let width = (a.w as f32 * k - 2. * gap).max(4.);
        let height = (a.h as f32 * k - 2. * gap).max(4.);
        let left = x + (a.x - l) as f32 * k + gap;
        let top = y + (a.y - t) as f32 * k + gap;
        let screen = artwork::screen(
            [width, height],
            i,
            if s.extend { name } else { "" },
            selected,
        )
        .key(format!("screen-{name}"))
        .role("button")
        .label(name.to_string())
        .absolute(left, top)
        .instant_changes();
        if !s.extend {
            panel = panel.child(
                el().absolute(left, top + height + 10.)
                    .size(width, 22.)
                    .center()
                    .child(label(name, if selected { MINT } else { MUTED }))
                    .inert(),
            );
        }
        panel = panel.child(if s.session.is_some() {
            screen
        } else if virtual_screen {
            screen
                .touch_drags_at_once()
                .on_drag(move |s: &mut State, d: &mut Drag, _: &mut Tx| drag(s, d, k))
        } else {
            screen.on_press(move |s: &mut State, _: &mut Tx| {
                s.selected = i;
                s.extend = false;
                s.menu = None;
            })
        });
    }
    panel
}
fn details(s: &State, w: f32) -> El {
    let (summary, ratio) = if s.extend {
        (
            format!(
                "{} × {}  ·  X {}  ·  Y {}",
                s.tablet.w, s.tablet.h, s.tablet.x, s.tablet.y
            ),
            "16:10 · Pantalla completa".into(),
        )
    } else if let Some(m) = s.screens.get(s.selected) {
        let (width, height) = (s.tablet.w as f32, s.tablet.h as f32);
        let k = (width / m.rect.w as f32).min(height / m.rect.h as f32);
        let dx = ((width - m.rect.w as f32 * k) / 2.).round() as i32;
        let dy = ((height - m.rect.h as f32 * k) / 2.).round() as i32;
        let ratio = if dx > 0 {
            format!("Bandas laterales de {dx} px")
        } else if dy > 0 {
            format!("Bandas de {dy} px arriba y abajo")
        } else {
            "Pantalla completa".into()
        };
        (format!("{}  ·  {}", m.name, m.resolution), ratio)
    } else {
        (String::new(), String::new())
    };
    let mut line = row()
        .w(w - 36.)
        .min_h(if s.menu == Some(2) { 190. } else { 84. })
        .gap(12.)
        .items_center()
        .child(artwork::icon(
            "M4 4H20Q22 4 22 6V18Q22 20 20 20H4Q2 20 2 18V6Q2 4 4 4ZM11 17H13",
            34.,
            MUTED,
        ))
        .child(
            col()
                .gap(5.)
                .child(style("Galaxy Tab S10 FE", 14., 650., WHITE))
                .child(style(ratio, 13., 400., MUTED)),
        )
        .child(spacer());
    if s.extend && w > 660. {
        line = line.child(controls::select(s, 2));
    }
    if w > 545. {
        line = line.child(label(summary, MUTED));
    }
    line
}
pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (width, height) = cx.window_size();
    let w = (width * 0.92).clamp(300., 1038.);
    let h = if s.extend {
        w * 0.35 + 44.
    } else {
        w * 0.175 + 128.
    };
    let panel = col()
        .w(w)
        .items_center()
        .radius(16.)
        .border(1., color(LINE))
        .fill(color(0x181d23))
        .child(map(s, w - 2., h))
        .child(rule())
        .child(details(s, w));
    let content = col()
        .w(w)
        .gap(20.)
        .items_center()
        .child(controls::header(s, w))
        .child(controls::intro(s, w))
        .child(panel)
        .child(controls::settings(s, w))
        .child(controls::footer(s, w))
        .child(el().h(12.));
    col()
        .key("desktop")
        .size(width, height)
        .fill(color(0x0e1115))
        .items_center()
        .scroll(ScrollSpec::default())
        .child(content)
}

#[test]
#[ignore = "Requires Hyprland and a writable preview directory"]
fn preview() {
    for (name, extend) in [("mirror", false), ("extend", true)] {
        let mut state = State::new();
        state.extend = extend;
        let mut runtime = rune::Runtime::new(state, view, (1100., 1000.), rune::Env::new(true, 1.));
        runtime.frame(0.);
        let image = runtime
            .capture_subtree_pixels("desktop")
            .unwrap()
            .to_png()
            .unwrap();
        std::fs::write(
            std::path::Path::new(&std::env::var("PREVIEW_DIR").unwrap())
                .join(format!("{name}.png")),
            image,
        )
        .unwrap();
    }
}
