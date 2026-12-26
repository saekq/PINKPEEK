use crate::{
    config::{self, Config, Profile},
    display::{self, Change, Mode, Screen, Size},
    game, log, monitors, shell,
};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::Duration,
};
use windows_sys::Win32::Foundation::HWND;

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Request {
    pub op: String,
    pub id: String,
    pub size: Size,
    pub profile: Profile,
    pub config: Config,
    pub ids: Vec<String>,
    pub enable: bool,
    pub keep: bool,
}
impl Request {
    pub fn new(op: &str) -> Self {
        Self {
            op: op.into(),
            ..Default::default()
        }
    }
}
struct Listener {
    entry: Mode,
    last: Option<Mode>,
    profile: Profile,
}
impl Listener {
    fn restore(&self, current: Mode) -> Option<Mode> {
        (self.last == Some(current) && current != self.entry).then_some(self.entry)
    }
}
struct App {
    hwnd: HWND,
    config: Config,
    listener: Option<Listener>,
    guard: Option<monitors::Guard>,
    started: bool,
}
fn chosen(screens: &[Screen], id: &str) -> Result<Screen> {
    screens
        .iter()
        .find(|s| s.id == id)
        .cloned()
        .context("Display disconnected. Refresh monitors.")
}
fn profile(cfg: &Config, screen: &Screen) -> Profile {
    cfg.profiles
        .get(&screen.id)
        .cloned()
        .unwrap_or_else(|| Profile {
            native: screen.desktop.size,
            ..Default::default()
        })
}
fn snapshot(cfg: &Config, screens: Vec<Screen>, running: bool, guarded: bool) -> Value {
    let screen = screens
        .iter()
        .find(|s| s.id == cfg.display)
        .unwrap_or(&screens[0]);
    let devices = monitors::list().unwrap_or_else(|e| {
        log(&e.to_string());
        vec![]
    });
    json!({"config":cfg,"screens":screens,"screen":screen.id,"profile":profile(cfg,screen),
        "devices":devices,"presets":config::presets(),"keys":config::keys(),"running":running,
        "guarded":guarded,"pending":if guarded {Vec::new()}else{monitors::pending(&devices)},
        "game":game::find(&screen.id).is_some(),"version":env!("CARGO_PKG_VERSION")})
}
pub fn diagnostics() -> Result<Value> {
    let screens = display::screens()?;
    let mut report = snapshot(&Config::default(), screens.clone(), false, false);
    if let Ok(mode) = screens[0].registered([1440, 1080]) {
        report["driverTest"] =
            json!({"target":mode,"result":display::driver_test(&screens[0],mode)?});
    }
    Ok(report)
}
impl App {
    fn screen(&self) -> Result<Screen> {
        chosen(&display::screens()?, &self.config.display)
    }
    fn save(&mut self, update: impl FnOnce(&mut Config)) -> Result<()> {
        let mut next = self.config.clone();
        update(&mut next);
        next.save()?;
        self.config = next;
        Ok(())
    }
    fn perform(&mut self, s: &Screen, target: Mode, stretch: bool) -> Result<String> {
        let warning = Change {
            screen: s,
            target,
            stretch,
            panel: self.hwnd,
            refocus: self.config.refocus,
            delay_ms: self.config.delay.clamp(80, 600),
        }
        .execute()?;
        if let Some(listener) = self.listener.as_mut() {
            listener.last = Some(display::current(&s.id)?)
        }
        Ok(warning.unwrap_or_else(|| "applied".into()))
    }
    fn start(&mut self, p: Profile) -> Result<()> {
        ensure!(self.listener.is_none(), "Stop the hotkey first.");
        let s = self.screen()?;
        ensure!(p.native != p.stretch, "Choose two different resolutions.");
        s.registered(p.native)?;
        s.registered(p.stretch)?;
        let vk = *config::keys().get(&p.key).context("Unknown shortcut")?;
        shell::shortcut(self.hwnd, vk)?;
        if let Err(e) = self.save(|c| {
            c.profiles.insert(s.id.clone(), p.clone());
        }) {
            let _ = shell::shortcut(self.hwnd, 0);
            return Err(e);
        }
        self.listener = Some(Listener {
            entry: s.current,
            last: None,
            profile: p,
        });
        Ok(())
    }
    fn stop(&mut self) -> Result<()> {
        if let Some(listener) = &self.listener {
            // Don't overwrite a mode the user or another program has since chosen.
            if let Ok(screen) = self.screen()
                && let Some(target) = listener.restore(screen.current)
            {
                self.perform(&screen, target, false)?;
            }
            shell::shortcut(self.hwnd, 0)?;
            self.listener = None;
        }
        Ok(())
    }
    fn command(&mut self, r: Request) -> Result<String> {
        if self.guard.is_some() && !matches!(r.op.as_str(), "resolve" | "refresh" | "timeout") {
            bail!("Confirm or revert the monitor change first.");
        }
        match r.op.as_str() {
            "init" if !self.started => {
                self.started = true;
                let screens = display::screens()?;
                if !screens.iter().any(|s| s.id == self.config.display) {
                    let missing = !self.config.display.is_empty();
                    self.config.display = screens[0].id.clone();
                    if missing && self.config.auto {
                        bail!("Saved display disconnected. Hotkey paused.")
                    }
                }
                if !monitors::pending(&monitors::list().unwrap_or_default()).is_empty() {
                    shell::show(self.hwnd);
                } else if self.config.auto {
                    self.start(profile(&self.config, &self.screen()?))?;
                }
            }
            "init" | "refresh" => {}
            "preferences" => {
                self.config.preferences(r.config)?;
                shell::tray_prefs(&self.config);
            }
            "screen" => {
                ensure!(self.listener.is_none(), "Stop the hotkey first.");
                chosen(&display::screens()?, &r.id)?;
                self.save(|c| c.display = r.id)?;
            }
            "save" => {
                self.screen()?.registered(r.size)?;
                ensure!(
                    !self.config.custom.contains(&r.size) && !config::presets().contains(&r.size),
                    "Preset already exists."
                );
                ensure!(
                    self.config.custom.len() < 100,
                    "Remove a custom preset first."
                );
                self.save(|c| c.custom.insert(0, r.size))?;
                return Ok("saved".into());
            }
            "delete" => {
                if let Some(l) = &self.listener {
                    ensure!(
                        r.size != l.profile.stretch && r.size != l.profile.native,
                        "Stop the hotkey first."
                    );
                }
                self.save(|c| {
                    c.custom.retain(|&s| s != r.size);
                    c.favorites.retain(|&s| s != r.size)
                })?;
                return Ok("deleted".into());
            }
            "favorite" => {
                self.save(|c| {
                    if c.favorites.contains(&r.size) {
                        c.favorites.retain(|&s| s != r.size)
                    } else if c.favorites.len() < 120 {
                        c.favorites.push(r.size)
                    }
                })?;
            }
            "start" => self.start(r.profile)?,
            "stop" => self.stop()?,
            "toggle" | "apply" | "restore" => {
                let screen = self.screen()?;
                let p = profile(&self.config, &screen);
                let (target, stretch) = match r.op.as_str() {
                    "toggle" => {
                        let Some(listener) = &self.listener else {
                            return Ok(String::new());
                        };
                        let p = &listener.profile;
                        let stretch = screen.current.size != p.stretch;
                        let size = if stretch { p.stretch } else { p.native };
                        (screen.registered(size)?, stretch)
                    }
                    "restore" => (screen.desktop, false),
                    _ => {
                        let stretch = r.size != p.native
                            && (r.size == p.stretch || display::narrower(r.size, p.native));
                        (screen.registered(r.size)?, stretch)
                    }
                };
                return self.perform(&screen, target, stretch);
            }
            "devices" => {
                ensure!(self.listener.is_none(), "Stop the hotkey first.");
                self.guard = monitors::launch(&r.ids, r.enable, self.hwnd)?;
                if r.enable {
                    return Ok("enabled".into());
                }
            }
            "acknowledge" => monitors::clear_pending(),
            "resolve" | "timeout" => {
                if let Some(guard) = self.guard.take() {
                    guard.resolve(r.keep)?;
                    return Ok(if r.keep { "kept" } else { "reverted" }.into());
                }
            }
            "graphics" => shell::graphics(&self.screen()?.gpu)?,
            "settings" => shell::display_settings()?,
            _ => bail!("Unknown command"),
        }
        Ok(String::new())
    }
    fn respond(&mut self, r: Request) {
        let op = r.op.clone();
        let result = self.command(r);
        let mut reply = json!({"op":op,"language":self.config.language});
        match result {
            Ok(msg) => reply["message"] = json!(msg),
            Err(err) => {
                log(&format!("{op} failed: {err:#}"));
                reply["error"] = json!(err.to_string());
                if op == "init" || op == "toggle" {
                    shell::show(self.hwnd)
                }
            }
        }
        match display::screens() {
            Ok(screens) => {
                if !screens.iter().any(|s| s.id == self.config.display) {
                    if self.listener.is_some() {
                        let _ = shell::shortcut(self.hwnd, 0);
                        self.listener = None;
                        reply["error"] = json!("Display disconnected. Hotkey stopped.");
                    }
                    self.config.display = screens[0].id.clone()
                }
                reply["state"] = snapshot(
                    &self.config,
                    screens,
                    self.listener.is_some(),
                    self.guard.is_some(),
                )
            }
            Err(err) => reply["error"] = json!(err.to_string()),
        }
        shell::reply(self.hwnd, reply)
    }
}

pub fn worker(hwnd: isize, cfg: Config, rx: Receiver<Request>) {
    let mut app = App {
        hwnd: hwnd as HWND,
        config: cfg,
        listener: None,
        guard: None,
        started: false,
    };
    loop {
        let request = if let Some(guard) = &app.guard {
            if guard.finished() {
                Request::new("timeout")
            } else {
                match rx.recv_timeout(Duration::from_millis(150)) {
                    Ok(r) => r,
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(_) => break,
                }
            }
        } else {
            match rx.recv() {
                Ok(r) => r,
                Err(_) => break,
            }
        };
        if request.op == "exit" {
            if let Some(g) = app.guard.take() {
                let _ = g.resolve(false);
            }
            if let Err(e) = app.stop() {
                log(&format!("restore on exit failed {e}"));
                shell::alert(config::translated("restoreError", &app.config.language));
            }
            shell::finish(app.hwnd);
            break;
        }
        app.respond(request);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stop_only_restores_own_changes() {
        let a = Mode {
            size: [1920, 1080],
            hz: 180,
            scaling: None,
        };
        let b = Mode {
            size: [1440, 1080],
            ..a
        };
        let l = Listener {
            entry: a,
            last: Some(b),
            profile: Profile::default(),
        };
        assert_eq!(l.restore(b), Some(a));
        assert_eq!(l.restore(Mode { hz: 120, ..b }), None);
        assert_eq!(l.restore(a), None);
    }
}
