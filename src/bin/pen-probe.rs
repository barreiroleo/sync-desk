use rune::{App, AppSpec, Cx, Drag, El, Phase, TextStyle, Tx, col, text};

#[derive(Default)]
struct Sample {
    peak: f32,
    reading: String,
}

fn view(s: &Sample, _: &mut Cx<Sample>) -> El {
    col()
        .w_full()
        .h_full()
        .center()
        .gap(24.)
        .fill(rune::Color {
            r: 0.01,
            g: 0.02,
            b: 0.035,
            a: 1.,
        })
        .child(
            text("Sync Desk · Traza aquí de suave a fuerte")
                .font(TextStyle::new(30., 600.))
                .color(rune::Color {
                    r: 0.3,
                    g: 0.9,
                    b: 0.8,
                    a: 1.,
                }),
        )
        .child(
            text(s.reading.clone())
                .font(TextStyle::new(24., 500.))
                .color(rune::Color {
                    r: 1.,
                    g: 1.,
                    b: 1.,
                    a: 1.,
                }),
        )
        .on_drag(|s: &mut Sample, d: &mut Drag, _: &mut Tx| {
            if d.phase == Phase::Down {
                s.peak = 0.;
            }
            let pressure = d.metrics().and_then(|m| m.pressure);
            s.peak = s.peak.max(pressure.unwrap_or(0.));
            s.reading = format!("{:?}   ·   Presión máxima {:.3}", d.pointer_kind(), s.peak);
            if d.phase == Phase::Up {
                eprintln!("{}", s.reading);
            }
        })
}

fn main() {
    App::new(AppSpec::new(
        "Sync Desk · Diagnóstico",
        (920., 680.),
        Sample::default,
        view,
    ))
    .run();
}
