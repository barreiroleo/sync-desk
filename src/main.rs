mod artwork;
mod controls;
mod layout;
mod session;
mod tray;
mod view;
use layout::{Rect, Screen};
use rune::{App, AppSpec};

const RATES: [(u32, &str); 3] = [(60, "60 Hz"), (90, "90 Hz"), (30, "30 Hz")];

struct State {
    screens: Vec<Screen>,
    selected: usize,
    extend: bool,
    tablet: Rect,
    drag: Option<([f32; 2], Rect)>,
    pen: bool,
    touch: bool,
    usb: bool,
    rate: usize,
    session: Option<session::Session>,
    menu: Option<usize>,
    message: String,
}

impl State {
    fn new() -> Self {
        let mut s = Self {
            screens: vec![],
            selected: 0,
            extend: false,
            tablet: Rect::tablet(0, 0),
            drag: None,
            pen: true,
            touch: true,
            usb: false,
            rate: 0,
            session: None,
            menu: None,
            message: String::new(),
        };
        s.refresh();
        s
    }
    fn refresh(&mut self) {
        match layout::detect() {
            Ok(screens) => {
                let previous = self.screens.get(self.selected).map(|s| &s.name);
                self.selected = screens
                    .iter()
                    .position(|s| Some(&s.name) == previous)
                    .unwrap_or_else(|| screens.iter().position(|s| s.name == "DP-5").unwrap_or(0));
                if self.screens.is_empty() {
                    let r = screens
                        .iter()
                        .max_by_key(|s| s.rect.x + s.rect.w)
                        .unwrap()
                        .rect;
                    self.tablet = Rect::tablet(r.x + r.w, r.y);
                }
                self.tablet = self.tablet.snap(&screens);
                self.screens = screens;
                self.message.clear();
            }
            Err(e) => {
                self.message = e;
                self.screens.clear();
            }
        }
    }

    fn toggle(&mut self) {
        self.menu = None;
        if let Some(session) = &self.session {
            session.stop();
            self.message = "Finalizando…".into();
        } else if !self.screens.is_empty() {
            self.message = "Preparando Sunshine…".into();
            self.session = Some(session::Session::launch(self));
        }
    }

    fn poll(&mut self, _: f64, tx: &mut rune::Tx) -> bool {
        let Some(session) = &mut self.session else {
            return false;
        };
        let previous = self.message.clone();
        if let Some(result) = session.poll(&mut self.message) {
            self.session = None;
            self.message = result.err().unwrap_or_default();
            return true;
        }
        tx.wake_after(std::time::Duration::from_millis(300));
        self.message != previous
    }
}
fn main() {
    let app = App::new(AppSpec {
        poll: Some(State::poll),
        ..AppSpec::new("Sync Desk", (1040., 900.), State::new, view::view)
    })
    .keep_running()
    .release_gpu_when_closed();
    let handle = app.handle();
    app.on_ready(tray::installer(handle))
        .on_close(tray::closed)
        .on_quit(|s: &mut State, _: &mut rune::Tx| drop(s.session.take()))
        .run();
}
