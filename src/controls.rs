use crate::{State, artwork::icon, view::*};
use rune::{El, Tx, col, el, row};

fn press(node: El, name: &str, f: impl Fn(&mut State) + 'static) -> El {
    node.role("button")
        .label(name.to_string())
        .on_press(move |s: &mut State, _: &mut Tx| f(s))
}
pub fn header(s: &State, w: f32) -> El {
    let logo = icon(
        "M7 16H3Q1 16 1 14V5Q1 3 3 3H16Q18 3 18 5V7M10 9H23V21H10ZM4 20H7M15 18H18",
        32.,
        MINT,
    );
    let refresh = press(label("Actualizar", MUTED), "Actualizar monitores", |s| {
        if s.session.is_none() {
            s.refresh()
        }
    });
    col()
        .w(w)
        .child(
            row()
                .size(w, 75.)
                .items_center()
                .gap(12.)
                .child(logo)
                .child(style("Sync Desk", 21., 700., WHITE))
                .child(spacer())
                .child(label(
                    if s.session.is_some() {
                        "Sunshine"
                    } else {
                        "Hyprland"
                    },
                    MUTED,
                ))
                .child(refresh),
        )
        .child(rule())
}
fn mode(s: &State, extend: bool) -> El {
    let (name, path) = if extend {
        ("Extender", "M2 4H22V18H2ZM12 8V14M9 11H15M8 21H16")
    } else {
        ("Duplicar", "M3 4H17V9M8 15H3V4M8 9H21V20H8Z")
    };
    let active = s.extend == extend;
    let ink = if active { MINT } else { MUTED };
    let node = row()
        .size(121., 40.)
        .radius(8.)
        .center()
        .gap(8.)
        .fill(color(if active { 0x283337 } else { 0x11161b }))
        .child(icon(path, 18., ink))
        .child(label(name, ink));
    press(node, name, move |s| {
        if s.session.is_none() {
            s.extend = extend;
            s.menu = None
        }
    })
}
pub fn intro(s: &State, w: f32) -> El {
    let guide = if s.extend {
        format!(
            "Arrastra la pantalla {} hasta el borde que prefieras.",
            s.screens.len() + 1
        )
    } else {
        "Selecciona el monitor que quieres ver en la tablet.".into()
    };
    let title = col()
        .gap(6.)
        .child(style("Pantallas", 27., 700., WHITE))
        .child(style(guide, 13., 400., MUTED));
    let modes = row()
        .padding(4.)
        .border(1., color(LINE))
        .radius(11.)
        .fill(color(0x11161b))
        .child(mode(s, false))
        .child(mode(s, true));
    if w < 636. {
        col().w(w).gap(14.).child(title).child(modes)
    } else {
        row()
            .size(w, 68.)
            .items_center()
            .child(title)
            .child(spacer())
            .child(modes)
    }
}
fn switch(name: &str, on: bool, toggle: fn(&mut State)) -> El {
    let node = el()
        .size(40., 23.)
        .radius(12.)
        .fill(color(if on { MINT } else { 0x434e58 }))
        .child(
            el().absolute(if on { 20. } else { 3. }, 3.)
                .size(17., 17.)
                .radius(9.)
                .fill(color(if on { 0x102724 } else { WHITE })),
        );
    press(node, name, move |s| {
        if s.session.is_none() {
            toggle(s);
        }
    })
}
const LINKS: [&str; 2] = ["Wi-Fi", "USB"];
const SIDES: [&str; 4] = ["A la derecha", "A la izquierda", "Arriba", "Abajo"];
fn choose(s: &mut State, id: usize, i: usize) {
    s.menu = None;
    if id == 0 {
        s.usb = i == 1;
        return;
    }
    if id == 1 {
        s.rate = i;
        return;
    }
    let mut p = s.tablet;
    let Some(first) = s.screens.first() else {
        return;
    };
    let mut edge = first.rect;
    let score = |r: crate::Rect| match i {
        0 => r.x + r.w,
        1 => -r.x,
        2 => -r.y,
        _ => r.y + r.h,
    };
    for output in &s.screens {
        if score(output.rect) > score(edge) {
            edge = output.rect
        }
    }
    p.x = edge.x + (edge.w - p.w) / 2;
    p.y = edge.y;
    match i {
        0 => p.x = edge.x + edge.w,
        1 => p.x = edge.x - p.w,
        2 => p.y = edge.y - p.h,
        _ => p.y = edge.y + edge.h,
    }
    s.tablet = p.snap(&s.screens);
}
pub fn select(s: &State, id: usize) -> El {
    let rates = crate::RATES.map(|(_, label)| label);
    let (options, value): (&[&str], &str) = match id {
        0 => (&LINKS, LINKS[s.usb as usize]),
        1 => (&rates, rates[s.rate]),
        _ => (&SIDES, "Posición"),
    };
    let width = if id == 2 { 148. } else { 106. };
    let node = row()
        .size(width, 36.)
        .padding(8.)
        .items_center()
        .radius(9.)
        .border(1., color(0x39414a))
        .fill(color(0x222930))
        .child(label(value, WHITE))
        .child(spacer())
        .child(icon("M6 9L12 15L18 9", 16., MUTED));
    let mut list = col().gap(2.).child(press(node, value, move |s| {
        if s.session.is_none() {
            s.menu = if s.menu == Some(id) { None } else { Some(id) }
        }
    }));
    if s.menu == Some(id) {
        for (i, &word) in options.iter().enumerate() {
            let item = el()
                .size(width, 32.)
                .center()
                .radius(6.)
                .fill(color(0x283337))
                .child(label(word, if value == word { MINT } else { WHITE }));
            list = list.child(press(item, word, move |s| choose(s, id, i)));
        }
    }
    list
}
fn option(path: &str, title: &str, control: El) -> El {
    let mut line = row().w_full().min_h(54.).gap(10.).items_center();
    if !path.is_empty() {
        line = line.child(icon(path, 22., MUTED))
    }
    line.child(label(title, WHITE))
        .child(spacer())
        .child(control)
}
pub fn settings(s: &State, w: f32) -> El {
    let narrow = w < 696.;
    let panel = |name: &str| {
        col()
            .w(if narrow { w } else { (w - 20.) / 2. })
            .padding(20.)
            .radius(16.)
            .border(1., color(LINE))
            .fill(color(0x181d23))
            .child(style(name, 16., 650., WHITE))
            .child(el().h(10.))
    };
    let pen = "S Pen · Tableta gráfica";
    let touch = "Dedos · Touchpad";
    let input = panel("Entrada")
        .child(option(
            "M4 16L17 3L21 7L8 20L3 21ZM14 6L18 10M4 16L8 20",
            pen,
            switch(pen, s.pen, |s| s.pen = !s.pen),
        ))
        .child(rule())
        .child(option(
            "M2 4H22V20H2ZM2 15H22M12 15V20",
            touch,
            switch(touch, s.touch, |s| s.touch = !s.touch),
        ));
    let transmission = panel("Transmisión")
        .child(option("", "Red de Moonlight", select(s, 0)))
        .child(rule())
        .child(if s.extend {
            option("", "Monitor virtual", select(s, 1))
        } else {
            option("", "Frecuencia", label("En Moonlight", MUTED))
        });
    let group = if narrow { col() } else { row() };
    group.w(w).gap(20.).child(input).child(transmission)
}
pub fn footer(s: &State, w: f32) -> El {
    let status = if !s.message.is_empty() {
        s.message.clone()
    } else if s.extend {
        "Extender el escritorio".into()
    } else {
        s.screens
            .get(s.selected)
            .map(|m| format!("Duplicar {}", m.name))
            .unwrap_or("Sin monitor".into())
    };
    let details = if s.usb {
        "Activa la conexión compartida USB en Android"
    } else {
        "Usa la misma red Wi-Fi en Moonlight"
    };
    let info = col()
        .gap(5.)
        .child(
            row()
                .gap(8.)
                .items_center()
                .child(el().size(8., 8.).radius(4.).fill(color(MINT)))
                .child(label(status, WHITE)),
        )
        .child(style(details, 13., 400., MUTED));
    let live = s.session.is_some();
    let name = if live {
        "Finalizar sesión"
    } else {
        "Iniciar sesión"
    };
    let action = el()
        .size(168., 48.)
        .radius(9.)
        .center()
        .fill(color(if live { 0xffc1b9 } else { MINT }))
        .child(style(name, 15., 650., 0x0c2b25));
    let line = if w < 440. {
        col().gap(12.)
    } else {
        row().items_center()
    };
    line.w(w)
        .child(info)
        .child(spacer())
        .child(
            action
                .role("button")
                .label(name)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.toggle();
                    tx.wake_after(std::time::Duration::from_millis(100));
                }),
        )
}
