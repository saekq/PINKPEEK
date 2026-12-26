use crate::{game, log, text, wide};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    ptr::{null, null_mut},
    thread::sleep,
    time::Duration,
};
use windows_sys::Win32::{Foundation::HWND, Graphics::Gdi::*};

pub type Size = [u32; 2];

#[derive(Default, Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Mode {
    pub size: Size,
    pub hz: u32,
    pub scaling: Option<u32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Screen {
    pub id: String,
    pub gpu: String,
    pub name: String,
    pub primary: bool,
    pub current: Mode,
    pub desktop: Mode,
    pub modes: Vec<Mode>,
}

fn read(id: &[u16], index: u32) -> Option<DEVMODEW> {
    let mut dm = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    (unsafe { EnumDisplaySettingsExW(id.as_ptr(), index, &mut dm, 0) } != 0).then_some(dm)
}
fn mode(dm: DEVMODEW) -> Mode {
    Mode {
        size: [dm.dmPelsWidth, dm.dmPelsHeight],
        hz: dm.dmDisplayFrequency,
        scaling: (dm.dmFields & DM_DISPLAYFIXEDOUTPUT != 0)
            .then_some(unsafe { dm.Anonymous1.Anonymous2.dmDisplayFixedOutput }),
    }
}
pub fn current(id: &str) -> Result<Mode> {
    read(&wide(id), ENUM_CURRENT_SETTINGS)
        .map(mode)
        .context("Display disconnected. Refresh monitors.")
}

fn device(parent: *const u16, i: u32) -> Option<DISPLAY_DEVICEW> {
    let mut d = DISPLAY_DEVICEW {
        cb: size_of::<DISPLAY_DEVICEW>() as u32,
        ..Default::default()
    };
    (unsafe { EnumDisplayDevicesW(parent, i, &mut d, 0) } != 0).then_some(d)
}
pub fn screens() -> Result<Vec<Screen>> {
    let mut screens = Vec::new();
    for i in 0.. {
        let Some(d) = device(null(), i) else { break };
        if d.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP == 0 {
            continue;
        }
        let id = text(&d.DeviceName);
        let Ok(current) = current(&id) else { continue };
        let desktop = read(&d.DeviceName, ENUM_REGISTRY_SETTINGS)
            .map(mode)
            .unwrap_or(current);
        let mut available = BTreeMap::new();
        for n in 0.. {
            let Some(dm) = read(&d.DeviceName, n) else {
                break;
            };
            if dm.dmBitsPerPel < 32 || unsafe { dm.Anonymous2.dmDisplayFlags } & DM_INTERLACED != 0
            {
                continue;
            }
            let m = mode(dm);
            let best = available.entry(m.size).or_insert(m);
            if m.hz > best.hz {
                *best = m
            }
        }
        available.entry(current.size).or_insert(current);
        screens.push(Screen {
            name: device(d.DeviceName.as_ptr(), 0)
                .map(|d| text(&d.DeviceString))
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| format!("Display {}", i + 1)),
            gpu: text(&d.DeviceString),
            primary: d.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != 0,
            id,
            current,
            desktop,
            modes: available.into_values().rev().collect(),
        });
    }
    screens.sort_by_key(|s| !s.primary);
    ensure!(!screens.is_empty(), "No active screen was found.");
    Ok(screens)
}

impl Screen {
    pub fn registered(&self, size: Size) -> Result<Mode> {
        self.modes
            .iter()
            .find(|m| m.size == size)
            .copied()
            .context("Unsupported resolution")
    }
}

pub fn narrower([w, h]: Size, [base_w, base_h]: Size) -> bool {
    w as u64 * (base_h as u64) < base_w as u64 * h as u64
}

fn request_mode(mut dm: DEVMODEW, target: Mode, stretch: bool) -> DEVMODEW {
    dm.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT;
    [dm.dmPelsWidth, dm.dmPelsHeight] = target.size;
    dm.dmDisplayFrequency = target.hz;
    if target.hz > 1 {
        dm.dmFields |= DM_DISPLAYFREQUENCY
    }
    let scaling = if stretch {
        Some(DMDFO_STRETCH)
    } else {
        target.scaling
    };
    if let Some(value) = scaling {
        dm.Anonymous1.Anonymous2.dmDisplayFixedOutput = value;
        dm.dmFields |= DM_DISPLAYFIXEDOUTPUT;
    }
    dm
}

pub fn driver_test(screen: &Screen, target: Mode) -> Result<i32> {
    let name = wide(&screen.id);
    let dm = request_mode(
        read(&name, ENUM_CURRENT_SETTINGS).context("Display disconnected")?,
        target,
        true,
    );
    Ok(unsafe { ChangeDisplaySettingsExW(name.as_ptr(), &dm, null_mut(), CDS_TEST, null()) })
}

// Use an explicit device, a tested mode and a *temporary* change. CDS_RESET is
// essential for a second pass even when Windows already reports the right size.
fn switch(id: &str, target: Mode, stretch: bool) -> Result<()> {
    let name = wide(id);
    let mut dm = request_mode(
        read(&name, ENUM_CURRENT_SETTINGS).context("Display disconnected")?,
        target,
        stretch,
    );
    let apply = |dm: &DEVMODEW, flags| unsafe {
        ChangeDisplaySettingsExW(name.as_ptr(), dm, null_mut(), flags, null())
    };
    let mut code = DISP_CHANGE_BADMODE;
    for remove in [0, DM_DISPLAYFIXEDOUTPUT, DM_DISPLAYFREQUENCY] {
        if remove != 0 && dm.dmFields & remove == 0 {
            continue;
        }
        dm.dmFields &= !remove;
        code = apply(&dm, CDS_TEST);
        if code == DISP_CHANGE_SUCCESSFUL {
            code = apply(&dm, CDS_RESET);
            if code == DISP_CHANGE_SUCCESSFUL {
                for _ in 0..12 {
                    if let Ok(actual) = current(id)
                        && actual.size == target.size
                    {
                        log(&format!(
                            "mode {id} {actual:?}, requested fields {:x}",
                            dm.dmFields
                        ));
                        return Ok(());
                    }
                    sleep(Duration::from_millis(45));
                }
                bail!("Windows did not settle on the requested resolution.")
            }
        }
    }
    bail!("Windows rejected this mode ({code}). Check your GPU settings.")
}

// Kept independent of the OS so ordering, recovery and same-mode reapply
// can be tested without touching a developer's real display.
trait Session {
    fn apply(&mut self) -> Result<()>;
    fn focus_panel(&mut self);
    fn return_game(&mut self);
    fn check(&mut self) -> Result<()>;
    fn rollback(&mut self) -> Result<()>;
}
fn transaction(session: &mut impl Session, reapply: bool) -> Result<()> {
    let mut run = || -> Result<()> {
        session.apply()?;
        if reapply {
            session.focus_panel();
            let second = session.apply();
            session.return_game();
            second?;
        }
        session.check()
    };
    if let Err(err) = run() {
        log(&format!("switch failed: {err}"));
        if let Err(revert) = session.rollback() {
            bail!("{err} Restore failed. {revert}")
        }
        bail!("{err} Previous mode restored.")
    }
    Ok(())
}

pub struct Change<'a> {
    pub screen: &'a Screen,
    pub target: Mode,
    pub stretch: bool,
    pub panel: HWND,
    pub refocus: bool,
    pub delay_ms: u64,
}
struct Live<'a> {
    op: Change<'a>,
    game: Option<game::Window>,
    before: Mode,
    warning: Option<String>,
}
impl Session for Live<'_> {
    fn apply(&mut self) -> Result<()> {
        switch(&self.op.screen.id, self.op.target, self.op.stretch)
    }
    fn focus_panel(&mut self) {
        if let Some(g) = self.game.as_mut() {
            sleep(Duration::from_millis(self.op.delay_ms / 2));
            if !g.focus_panel(self.op.panel) {
                self.warning = Some("Windows blocked focus. Use Alt+Tab and Reapply.".into())
            }
            sleep(Duration::from_millis(self.op.delay_ms));
        }
    }
    fn return_game(&mut self) {
        if let Some(g) = self.game.as_mut() {
            sleep(Duration::from_millis(self.op.delay_ms));
            if !g.return_game(self.op.panel) {
                self.warning = Some("Use Alt+Tab to return to VALORANT.".into())
            }
        }
    }
    fn check(&mut self) -> Result<()> {
        if let Some(g) = &self.game {
            sleep(Duration::from_millis(140));
            g.fit(&self.op.screen.id, self.op.target.size)?;
        }
        ensure!(
            current(&self.op.screen.id)?.size == self.op.target.size,
            "The display changed again."
        );
        Ok(())
    }
    fn rollback(&mut self) -> Result<()> {
        let id = &self.op.screen.id;
        if current(id)? != self.before {
            switch(id, self.before, false)?
        }
        if let Some(g) = &self.game {
            let _ = g.fit(id, self.before.size);
        }
        Ok(())
    }
}
impl Change<'_> {
    pub fn execute(self) -> Result<Option<String>> {
        let game = game::find(&self.screen.id);
        let cycle = self.stretch && self.refocus && game.is_some();
        let before = current(&self.screen.id)?;
        log(&format!(
            "switch {:?} to {:?}, game={}, refocus={cycle}",
            before,
            self.target,
            game.is_some()
        ));
        let mut live = Live {
            op: self,
            game,
            before,
            warning: None,
        };
        transaction(&mut live, cycle)?;
        Ok(live.warning)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Mock {
        events: String,
        failure: usize,
    }
    impl Session for Mock {
        fn apply(&mut self) -> Result<()> {
            self.events.push('A');
            ensure!(self.events.len() != self.failure, "driver rejection");
            Ok(())
        }
        fn focus_panel(&mut self) {
            self.events.push('P')
        }
        fn return_game(&mut self) {
            self.events.push('G')
        }
        fn check(&mut self) -> Result<()> {
            self.events.push('V');
            ensure!(self.events.len() != self.failure, "cropped");
            Ok(())
        }
        fn rollback(&mut self) -> Result<()> {
            self.events.push('R');
            Ok(())
        }
    }
    #[test]
    fn workaround_reissues_same_mode() {
        let mut m = Mock::default();
        transaction(&mut m, true).unwrap();
        assert_eq!(m.events, "APAGV");
    }
    #[test]
    fn normal_desktop_switch_doesnt_focus() {
        let mut m = Mock::default();
        transaction(&mut m, false).unwrap();
        assert_eq!(m.events, "AV");
    }
    #[test]
    fn failures_restore_and_release_focus() {
        for (failure, trace) in [(1, "AR"), (3, "APAGR"), (5, "APAGVR")] {
            let mut m = Mock {
                failure,
                ..Default::default()
            };
            assert!(transaction(&mut m, true).is_err());
            assert_eq!(m.events, trace);
        }
    }
    #[test]
    fn detects_stretch() {
        assert!(narrower([1440, 1080], [1920, 1080]));
        assert!(narrower([1280, 960], [1920, 1080]));
        assert!(!narrower([1280, 720], [1920, 1080]));
    }
}
