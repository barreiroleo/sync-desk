use serde::Deserialize;
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn tablet(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            w: 2304,
            h: 1440,
        }
    }

    fn overlaps(self, b: Self) -> bool {
        self.x < b.x + b.w && b.x < self.x + self.w && self.y < b.y + b.h && b.y < self.y + self.h
    }

    // Corners of other outputs can split an otherwise usable edge.
    pub fn snap(self, screens: &[Screen]) -> Self {
        let mut choices = vec![];
        for screen in screens {
            let r = screen.rect;
            let mut xs = vec![
                self.x.clamp(r.x - self.w + 1, r.x + r.w - 1),
                r.x,
                r.x + r.w - self.w,
            ];
            let mut ys = vec![
                self.y.clamp(r.y - self.h + 1, r.y + r.h - 1),
                r.y,
                r.y + r.h - self.h,
            ];
            for other in screens {
                let b = other.rect;
                xs.extend([b.x - self.w, b.x + b.w]);
                ys.extend([b.y - self.h, b.y + b.h]);
            }
            for x in xs
                .into_iter()
                .filter(|x| *x < r.x + r.w && *x + self.w > r.x)
            {
                choices.extend([r.y - self.h, r.y + r.h].map(|y| Self { x, y, ..self }));
            }
            for y in ys
                .into_iter()
                .filter(|y| *y < r.y + r.h && *y + self.h > r.y)
            {
                choices.extend([r.x - self.w, r.x + r.w].map(|x| Self { x, y, ..self }));
            }
        }
        choices
            .into_iter()
            .filter(|c| !screens.iter().any(|s| c.overlaps(s.rect)))
            .min_by_key(|c| i64::from(c.x - self.x).pow(2) + i64::from(c.y - self.y).pow(2))
            .unwrap_or(self)
    }
}

pub struct Screen {
    pub name: String,
    pub rect: Rect,
    pub resolution: String,
}

#[derive(Deserialize)]
struct Output {
    name: String,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    scale: f32,
    transform: u8,
}

pub fn detect() -> Result<Vec<Screen>, String> {
    let result = Command::new("hyprctl")
        .args(["-j", "monitors"])
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err("No se pudo consultar Hyprland".into());
    }
    let outputs: Vec<Output> = serde_json::from_slice(&result.stdout).map_err(|e| e.to_string())?;
    let mut screens = Vec::new();
    for o in outputs {
        if o.name.starts_with("HEADLESS-") || o.name == "FALLBACK" {
            continue;
        }
        let (w, h) = if o.transform % 2 == 1 {
            (o.height, o.width)
        } else {
            (o.width, o.height)
        };
        screens.push(Screen {
            name: o.name,
            resolution: format!("{w} × {h}"),
            rect: Rect {
                x: o.x,
                y: o.y,
                w: (w as f32 / o.scale).round() as i32,
                h: (h as f32 / o.scale).round() as i32,
            },
        });
    }
    screens.sort_by_key(|s| (s.rect.x, s.rect.y));
    if screens.is_empty() {
        return Err("No hay monitores físicos activos".into());
    }
    Ok(screens)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stepped_edges() {
        let screens = [(-1920, 360, 1920), (0, 0, 2560), (2560, 0, 2560)].map(|(x, y, w)| Screen {
            name: String::new(),
            resolution: String::new(),
            rect: Rect {
                x,
                y,
                w,
                h: 1440 - y,
            },
        });
        for x in (-4800..6000).step_by(167) {
            for y in (-2000..2000).step_by(149) {
                let p = Rect::tablet(x, y).snap(&screens);
                assert!(screens.iter().all(|s| !p.overlaps(s.rect)));
                assert!([(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                    screens.iter().any(|s| {
                        Rect {
                            x: p.x + dx,
                            y: p.y + dy,
                            ..p
                        }
                        .overlaps(s.rect)
                    })
                }));
            }
        }
    }
}
