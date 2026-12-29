use crate::view::{MINT, WHITE, color, style};
use rune::{El, LineCap, Shape, canvas, el};

pub fn icon(path: &str, size: f32, ink: u32) -> El {
    canvas(
        Shape::new()
            .stroke_svg(path, 1.7, LineCap::Round, color(ink))
            .view_box(24., 24.),
    )
    .size(size, size)
}

pub fn dots(w: f32, h: f32) -> El {
    let mut shape = Shape::new();
    for i in 1..(w / 18.) as usize {
        for j in 1..(h / 18.) as usize {
            let (x, y) = (i as f32 * 18., j as f32 * 18.);
            shape = shape.fill(
                vec![[x - 1., y], [x, y - 1.], [x + 1., y], [x, y + 1.]],
                color(0x363e47),
            );
        }
    }
    canvas(shape).absolute(0., 0.).size(w, h).inert()
}

pub fn screen(size: [f32; 2], i: usize, name: &str, selected: bool) -> El {
    let [w, h] = size;
    let mut panel = el()
        .size(w, h)
        .radius(8.)
        .center()
        .border(3., color(if selected { MINT } else { 0x626e7a }))
        .fill(color(if selected { 0x174448 } else { 0x243441 }))
        .child(style(
            (i + 1).to_string(),
            (h * 0.25).clamp(16., 42.),
            600.,
            WHITE,
        ));
    if selected && w > 85. {
        panel = panel.child(
            el().absolute(w - 36., 9.)
                .size(21., 21.)
                .radius(11.)
                .fill(color(MINT))
                .center()
                .child(icon("M5 12l5 5L20 6", 16., 0x12312d))
                .inert(),
        );
    }
    if !name.is_empty() && w > 64. && h > 62. {
        panel = panel.child(
            el().absolute(0., h - 28.)
                .size(w, 22.)
                .center()
                .child(style(name, 13., 500., WHITE))
                .inert(),
        );
    }
    panel
}
