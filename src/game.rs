use crate::{display::Size, log, text};
use anyhow::{Context, Result, bail, ensure};
use std::{thread::sleep, time::Duration};
use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, System::Threading::*, UI::WindowsAndMessaging::*,
};

#[derive(Debug, PartialEq, Eq)]
struct Bounds(i32, i32, i32, i32);
fn client(hwnd: HWND) -> Option<Bounds> {
    let mut r = RECT::default();
    let mut p = POINT::default();
    unsafe {
        if GetClientRect(hwnd, &mut r) == 0 || ClientToScreen(hwnd, &mut p) == 0 {
            return None;
        }
    }
    Some(Bounds(p.x, p.y, r.right - r.left, r.bottom - r.top))
}
fn monitor(hwnd: HWND) -> Option<MONITORINFOEXW> {
    let mut m = MONITORINFOEXW::default();
    m.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    unsafe {
        let handle = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
        (GetMonitorInfoW(handle, &mut m.monitorInfo) != 0).then_some(m)
    }
}
fn pid(hwnd: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    pid
}
fn game_process(hwnd: HWND) -> bool {
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    unsafe {
        let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid(hwnd));
        if !proc.is_null() {
            let ok = QueryFullProcessImageNameW(proc, 0, path.as_mut_ptr(), &mut len);
            CloseHandle(proc);
            if ok != 0 {
                return text(&path)
                    .rsplit('\\')
                    .next()
                    .is_some_and(|s| s.eq_ignore_ascii_case("VALORANT-Win64-Shipping.exe"));
            }
        }
        // Some protected processes are inaccessible even for a name query.
        let mut class = [0u16; 80];
        let mut title = [0u16; 100];
        GetClassNameW(hwnd, class.as_mut_ptr(), 80);
        GetWindowTextW(hwnd, title.as_mut_ptr(), 100);
        text(&class) == "UnrealWindow" && text(&title).trim() == "VALORANT"
    }
}
fn borderless(hwnd: HWND) -> bool {
    unsafe {
        IsWindowVisible(hwnd) != 0
            && IsIconic(hwnd) == 0
            && (GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CAPTION) == 0
    }
}

struct Search<'a> {
    device: &'a str,
    found: Option<Window>,
}
unsafe extern "system" fn visit(hwnd: HWND, param: LPARAM) -> i32 {
    // EnumWindows calls synchronously, with the original Search pointer.
    let search = unsafe { &mut *(param as *mut Search<'_>) };
    if borderless(hwnd)
        && client(hwnd).is_some_and(|b| b.2 >= 480 && b.3 >= 320)
        && monitor(hwnd).is_some_and(|m| text(&m.szDevice) == search.device)
        && game_process(hwnd)
    {
        search.found = Some(Window {
            hwnd,
            owner: pid(hwnd),
            previous: None,
        });
        return 0;
    }
    1
}
pub fn find(device: &str) -> Option<Window> {
    let mut search = Search {
        device,
        found: None,
    };
    unsafe {
        EnumWindows(Some(visit), &mut search as *mut _ as isize);
    }
    search.found
}

pub struct Window {
    hwnd: HWND,
    owner: u32,
    previous: Option<i32>,
}
fn focused(hwnd: HWND) -> bool {
    unsafe { GetForegroundWindow() == hwnd }
}
fn focus(hwnd: HWND) -> bool {
    for step in 0..12 {
        if focused(hwnd) {
            return true;
        }
        // A minimized panel may still be restoring on its UI thread.
        if step == 0 || step == 4 {
            unsafe {
                SetForegroundWindow(hwnd);
            }
        }
        sleep(Duration::from_millis(15));
    }
    focused(hwnd)
}
impl Window {
    fn valid(&self) -> bool {
        self.owner != 0 && pid(self.hwnd) == self.owner && game_process(self.hwnd)
    }
    pub fn focus_panel(&mut self, panel: HWND) -> bool {
        if !self.valid() || !(focused(panel) || focused(self.hwnd)) {
            return false;
        }
        unsafe {
            let restore = if IsWindowVisible(panel) == 0 {
                Some(SW_HIDE)
            } else if IsIconic(panel) != 0 {
                Some(SW_SHOWMINNOACTIVE)
            } else {
                None
            };
            self.previous = restore;
            if restore.is_some() {
                ShowWindowAsync(panel, SW_RESTORE);
            }
        }
        let ok = focus(panel);
        log(&format!("focus PINKPEEK={ok}"));
        ok
    }
    pub fn return_game(&mut self, panel: HWND) -> bool {
        let ok = self.valid() && (focused(self.hwnd) || focused(panel)) && focus(self.hwnd);
        if let Some(state) = self.previous.take() {
            unsafe {
                ShowWindowAsync(panel, state);
            }
        }
        log(&format!("focus VALORANT={ok}"));
        ok
    }
    pub fn fit(&self, id: &str, [w, h]: Size) -> Result<()> {
        // Use the entire post-switch monitor rect, never its taskbar work area
        // or a DPI-scaled size. An oversized client can have the correct origin.
        if !self.valid() {
            return Ok(());
        }
        let info = monitor(self.hwnd).context("VALORANT is no longer on the selected screen.")?;
        let r = info.monitorInfo.rcMonitor;
        let expected = Bounds(r.left, r.top, w as i32, h as i32);
        ensure!(
            r.right - r.left == expected.2 && r.bottom - r.top == expected.3,
            "Display bounds are still changing."
        );
        fit_client(self.hwnd, expected, || {
            self.valid()
                && borderless(self.hwnd)
                && monitor(self.hwnd).is_some_and(|m| text(&m.szDevice) == id)
        })
    }
}

fn fit_client(hwnd: HWND, expected: Bounds, eligible: impl Fn() -> bool) -> Result<()> {
    let mut stable = 0;
    for attempt in 0..10 {
        if !eligible() {
            stable = 0;
            sleep(Duration::from_millis(100));
            continue;
        }
        let actual = client(hwnd);
        log(&format!("client {actual:?}, expected {expected:?}"));
        if actual.as_ref() == Some(&expected) {
            stable += 1;
            if stable >= 3 {
                return Ok(());
            }
        } else {
            stable = 0;
            if attempt == 1 || attempt == 4 || attempt == 6 {
                unsafe {
                    if SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        expected.0,
                        expected.1,
                        expected.2,
                        expected.3,
                        SWP_NOZORDER
                            | SWP_NOACTIVATE
                            | SWP_ASYNCWINDOWPOS
                            | SWP_NOOWNERZORDER
                            | SWP_FRAMECHANGED,
                    ) == 0
                    {
                        log(&format!(
                            "SetWindowPos failed: {}",
                            std::io::Error::last_os_error()
                        ));
                    }
                }
            }
        }
        sleep(Duration::from_millis(100));
    }
    bail!("VALORANT did not fit the screen. Check Windowed Fullscreen and Fill.")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixes_oversized_win32_client_and_late_resize() {
        use std::{
            cell::Cell,
            ptr::{null, null_mut},
        };
        use windows_sys::core::w;
        // Create our own invisible, unparented test window. No driver change,
        // focus change, game process or other application's window is involved.
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                w!("STATIC"),
                null(),
                WS_POPUP,
                40,
                0,
                1920,
                1080,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            );
            assert!(!hwnd.is_null());
            assert_eq!(client(hwnd), Some(Bounds(40, 0, 1920, 1080)));
            let attempt = Cell::new(0);
            let result = fit_client(hwnd, Bounds(0, 0, 1440, 1080), || {
                attempt.set(attempt.get() + 1);
                if attempt.get() == 4 {
                    // Reproduce a late engine resize after an initial successful fit.
                    SetWindowPos(
                        hwnd,
                        null_mut(),
                        0,
                        0,
                        1920,
                        1080,
                        SWP_NOACTIVATE | SWP_NOZORDER,
                    );
                }
                true
            });
            let actual = client(hwnd);
            assert_eq!(IsWindowVisible(hwnd), 0);
            DestroyWindow(hwnd);
            result.unwrap();
            assert_eq!(actual, Some(Bounds(0, 0, 1440, 1080)));
            assert!(attempt.get() >= 8);
        }
    }
    #[test]
    fn cropped_frame_and_offset_are_mismatches() {
        assert_ne!(Bounds(0, 0, 1920, 1080), Bounds(0, 0, 1440, 1080));
        assert_ne!(Bounds(0, 0, 1440, 1080), Bounds(-1440, 0, 1440, 1080));
    }
}
