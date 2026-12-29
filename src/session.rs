use crate::{Rect, State};
use serde_json::Value;
use std::{
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
    time::Duration,
};

type Result<T> = std::result::Result<T, String>;
const OUTPUT: &str = "HEADLESS-91";
const PEN: &str = "libvirtualhid-pen-tablet";

pub struct Session {
    stop: Sender<()>,
    events: Receiver<String>,
    worker: Option<JoinHandle<Result<()>>>,
}

struct Plan {
    name: String,
    rect: Rect,
    hz: u32,
    pen: bool,
    touch: bool,
}

impl Session {
    pub fn launch(s: &State) -> Self {
        let screen = &s.screens[s.selected];
        let plan = Plan {
            name: if s.extend {
                OUTPUT.into()
            } else {
                screen.name.clone()
            },
            rect: if s.extend { s.tablet } else { screen.rect },
            hz: crate::RATES[s.rate].0,
            pen: s.pen,
            touch: s.touch,
        };
        let (stop, rx) = mpsc::channel();
        let (tx, events) = mpsc::channel();
        let worker = thread::spawn(move || plan.run(rx, tx));
        Self {
            stop,
            events,
            worker: Some(worker),
        }
    }
    pub fn stop(&self) {
        let _ = self.stop.send(());
    }
    pub fn poll(&mut self, message: &mut String) -> Option<Result<()>> {
        for event in self.events.try_iter() {
            *message = event;
        }
        if !self.worker.as_ref()?.is_finished() {
            return None;
        }
        Some(
            self.worker
                .take()?
                .join()
                .unwrap_or_else(|_| Err("Falló el proceso de sesión".into())),
        )
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn ctl(args: &[&str]) -> Result<String> {
    let out = Command::new("hyprctl")
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    let reply = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if !out.status.success() || (args[0] != "-j" && reply != "ok") {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "Hyprland rechazó {}. {reply} {}",
            args[0],
            stderr.trim()
        ));
    }
    Ok(reply)
}

fn output(name: &str) -> Result<Option<Value>> {
    let list: Vec<Value> =
        serde_json::from_str(&ctl(&["-j", "monitors", "all"])?).map_err(|e| e.to_string())?;
    Ok(list.into_iter().find(|m| m["name"] == name))
}

fn pen_rule(name: &str, ratio: f64) -> Result<()> {
    // El perfil de libvirtualhid expone 19200 × 10800 unidades a 28 unidades/mm.
    let (w, h) = if name.is_empty() {
        (0., 0.)
    } else {
        (
            19200. / 28. * (ratio / 1.6).min(1.),
            10800. / 28. * (1.6 / ratio).min(1.),
        )
    };
    ctl(&[
        "eval",
        &format!(
            "hl.device({{name=\"{PEN}\",output=\"{name}\",relative_input=false,active_area_size={{{w:.6},{h:.6}}}}})"
        ),
    ])?;
    Ok(())
}

fn finish(result: Result<()>, cleanup: Result<()>) -> Result<()> {
    match (result, cleanup) {
        (Err(primary), Err(other)) => Err(format!("{primary} · Limpieza: {other}")),
        (result, Ok(())) | (Ok(()), result) => result,
    }
}

fn create_output() -> Result<i64> {
    if output(OUTPUT)?.is_some() {
        return Err(format!("{OUTPUT} ya está en uso"));
    }
    ctl(&["output", "create", "headless", OUTPUT])?;
    // The compositor may acknowledge creation before publishing the output.
    let mut reason = String::new();
    for _ in 0..10 {
        match output(OUTPUT) {
            Ok(Some(m)) => {
                if let Some(id) = m["id"].as_i64() {
                    return Ok(id);
                } else {
                    reason = format!("Falta el identificador de {OUTPUT}")
                }
            }
            Ok(_) => reason = format!("No se pudo identificar {OUTPUT}"),
            Err(e) => reason = e,
        }
        thread::sleep(Duration::from_millis(50));
    }
    Err(format!("{reason}. Comprueba {OUTPUT} antes de retirarla."))
}

fn remove_output(id: i64) -> Result<()> {
    if output(OUTPUT)?.is_some_and(|m| m["id"] == id) {
        ctl(&["output", "remove", OUTPUT])?;
    }
    Ok(())
}

impl Plan {
    fn run(&self, stop: Receiver<()>, events: Sender<String>) -> Result<()> {
        if !self
            .name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
        {
            return Err("Nombre de salida no admitido".into());
        }
        let status = Command::new("pgrep")
            .args(["-x", "sunshine"])
            .stdout(Stdio::null())
            .status()
            .map_err(|e| format!("No se pudo ejecutar pgrep. {e}"))?;
        match status.code() {
            Some(1) => {}
            Some(0) => {
                return Err(
                    "Sunshine ya está activo. Ciérralo antes de iniciar otra sesión.".into(),
                );
            }
            _ => return Err(format!("No se pudo comprobar Sunshine. pgrep: {status}")),
        }
        if self.name != OUTPUT {
            return self.prepare(&stop, &events, None);
        }
        let id = create_output()?;
        let result = self.prepare(&stop, &events, Some(id));
        finish(result, remove_output(id))
    }
    fn prepare(
        &self,
        stop: &Receiver<()>,
        events: &Sender<String>,
        owned: Option<i64>,
    ) -> Result<()> {
        if let Some(id) = owned {
            // DMS aplica su perfil al conectar una pantalla.
            if stop.recv_timeout(Duration::from_secs(2)).is_ok() {
                return Ok(());
            }
            if !output(OUTPUT)?.is_some_and(|m| m["id"] == id) {
                return Err("La pantalla virtual cambió durante el inicio".into());
            }
            let r = self.rect;
            let rule = format!(
                "hl.monitor({{output=\"{OUTPUT}\",mode=\"{}x{}@{}\",position=\"{}x{}\",scale=1}})",
                r.w, r.h, self.hz, r.x, r.y
            );
            ctl(&["eval", &rule])?;
            if stop.recv_timeout(Duration::from_millis(850)).is_ok() {
                return Ok(());
            }
        }
        let id = self.verify()?;
        if owned.is_some_and(|expected| expected != id) {
            return Err("La pantalla virtual fue reemplazada".into());
        }
        if self.pen {
            pen_rule(&self.name, self.rect.w as f64 / self.rect.h as f64)?;
        }
        let result = self.serve(stop, events, id);
        if self.pen {
            return finish(result, pen_rule("", 1.6));
        }
        result
    }
    fn serve(&self, stop: &Receiver<()>, events: &Sender<String>, id: i64) -> Result<()> {
        let mut child = Command::new("sunshine")
            .args(["capture=wlr", "encoder=software", "sw_preset=ultrafast"])
            .arg(format!("output_name={}", self.name))
            .arg(format!(
                "native_pen_touch={}",
                if self.pen { "enabled" } else { "disabled" }
            ))
            .arg(format!(
                "mouse={}",
                if self.touch { "enabled" } else { "disabled" }
            ))
            .spawn()
            .map_err(|e| format!("Sunshine. {e}"))?;
        let result = (|| {
            let mut ready = false;
            while stop.recv_timeout(Duration::from_millis(750)).is_err() {
                if child.try_wait().map_err(|e| e.to_string())?.is_some() {
                    return Err("Sunshine se cerró. Revisa el registro de Sunshine.".into());
                }
                if self.verify()? != id {
                    return Err("La salida cambió durante la sesión".into());
                }
                if !ready
                    && std::net::TcpStream::connect_timeout(
                        &([127, 0, 0, 1], 47989).into(),
                        Duration::from_millis(100),
                    )
                    .is_ok()
                {
                    ready = true;
                    let _ = events.send(format!("{} · Abre Desktop en Moonlight", self.name));
                }
            }
            Ok(())
        })();
        if let Err(e) = child.kill() {
            eprintln!("Sunshine: {e}")
        }
        finish(
            result,
            child
                .wait()
                .map(|_| ())
                .map_err(|e| format!("Sunshine. {e}")),
        )
    }
    fn verify(&self) -> Result<i64> {
        let m = output(&self.name)?.ok_or("La pantalla se desconectó")?;
        let scale = m["scale"].as_f64().ok_or("Escala desconocida")?;
        let mut w = m["width"].as_f64().unwrap_or(0.) / scale;
        let mut h = m["height"].as_f64().unwrap_or(0.) / scale;
        if m["transform"].as_i64().unwrap_or(0) % 2 == 1 {
            std::mem::swap(&mut w, &mut h);
        }
        let r = self.rect;
        if m["disabled"] == true
            || m["x"] != r.x
            || m["y"] != r.y
            || w.round() as i32 != r.w
            || h.round() as i32 != r.h
            || (self.name == OUTPUT
                && (m["refreshRate"].as_f64().unwrap_or(0.) - self.hz as f64).abs() > 1.)
        {
            return Err("Cambió la geometría. Actualiza los monitores.".into());
        }
        m["id"].as_i64().ok_or("Salida sin identificador".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleanup_preserves_primary_error() {
        let error = finish(Err("captura".into()), Err("salida".into())).unwrap_err();
        assert!(error.contains("captura") && error.contains("salida"));
    }
    #[test]
    #[ignore = "Starts Sunshine and creates a temporary Hyprland output"]
    fn lifecycle() {
        let mut s = State::new();
        assert!(!s.screens.is_empty());
        for extend in [true, false] {
            s.extend = extend;
            let mut session = Session::launch(&s);
            let ready = session.events.recv_timeout(Duration::from_secs(12));
            session.stop();
            session.worker.take().unwrap().join().unwrap().unwrap();
            println!("{}", ready.unwrap());
            assert!(output(OUTPUT).unwrap().is_none());
        }
    }
}
