use crate::{
    app::{self, Request},
    config::{Config, LANGUAGES, STRINGS, translated},
    data, log, wide,
};
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use raw_window_handle::{
    HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
};
use serde_json::Value;
use std::{
    num::NonZeroIsize,
    ptr::{null, null_mut},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        mpsc::{self, Sender},
    },
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};
use wry::{WebContext, WebViewBuilder, WebViewBuilderExtWindows};

static TX: OnceLock<Sender<Request>> = OnceLock::new();
static REPLIES: Mutex<Vec<Value>> = Mutex::new(Vec::new());
static MIN_TRAY: AtomicBool = AtomicBool::new(false);
static TRAY_OK: AtomicBool = AtomicBool::new(false);
static LANGUAGE: AtomicU32 = AtomicU32::new(0);
static BUSY: AtomicBool = AtomicBool::new(false);
static CLOSING: AtomicBool = AtomicBool::new(false);
static SMOKE_OK: AtomicBool = AtomicBool::new(false);
static TASKBAR: AtomicU32 = AtomicU32::new(u32::MAX);
const UPDATE: u32 = WM_APP + 12;
const TRAY: u32 = WM_APP + 13;
const SHOW: u32 = WM_APP + 14;
const HOTKEY: u32 = WM_APP + 15;
const FINISH: u32 = WM_APP + 16;
const FIT: u32 = WM_APP + 17;
const DRAG: u32 = WM_APP + 18;
const CLASS: *const u16 = w!("PINKPEEK.App.1");

struct Panel(HWND);
impl HasWindowHandle for Panel {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let handle = Win32WindowHandle::new(NonZeroIsize::new(self.0 as isize).unwrap());
        // The window outlives the WebView on the owning UI thread.
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(handle)) })
    }
}
pub fn alert(message: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(message).as_ptr(),
            w!("PINKPEEK"),
            MB_OK | MB_ICONERROR,
        );
    }
}
pub fn tray_prefs(c: &Config) {
    MIN_TRAY.store(c.minimize, Relaxed);
    LANGUAGE.store(
        LANGUAGES
            .iter()
            .position(|&lang| lang == c.language)
            .unwrap_or(0) as u32,
        Relaxed,
    );
}
fn post(hwnd: HWND, msg: u32) {
    unsafe {
        PostMessageW(hwnd, msg, 0, 0);
    }
}
pub fn reply(hwnd: HWND, v: Value) {
    REPLIES.lock().unwrap().push(v);
    post(hwnd, UPDATE);
}
pub fn show(hwnd: HWND) {
    post(hwnd, SHOW)
}
pub fn finish(hwnd: HWND) {
    post(hwnd, FINISH)
}
pub fn shortcut(hwnd: HWND, vk: u32) -> Result<()> {
    ensure!(
        unsafe { SendMessageW(hwnd, HOTKEY, vk as usize, 0) } != 0,
        "Shortcut unavailable. Choose another key."
    );
    Ok(())
}
fn send(r: Request) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(r);
    }
}
fn open(path: &str, args: Option<&str>) -> Result<()> {
    let params = args.map(wide);
    let status = unsafe {
        ShellExecuteW(
            null_mut(),
            w!("open"),
            wide(path).as_ptr(),
            params.as_ref().map_or(null(), |s| s.as_ptr()),
            null(),
            SW_SHOWNORMAL,
        )
    };
    ensure!((status as isize) > 32, "Could not open graphics settings.");
    Ok(())
}
pub fn display_settings() -> Result<()> {
    open("ms-settings:display", None)
}
pub fn graphics(gpu: &str) -> Result<()> {
    let name = gpu.to_lowercase();
    if name.contains("nvidia") {
        let path = r"C:\Program Files\NVIDIA Corporation\Control Panel Client\nvcplui.exe";
        if std::path::Path::new(path).exists() {
            return open(path, None);
        }
        return open(
            "explorer.exe",
            Some(
                r"shell:AppsFolder\NVIDIACorp.NVIDIAControlPanel_56jybvy8sckqj!NVIDIACorp.NVIDIAControlPanel",
            ),
        );
    }
    if name.contains("amd") || name.contains("radeon") {
        let path = r"C:\Program Files\AMD\CNext\CNext\RadeonSoftware.exe";
        if std::path::Path::new(path).exists() {
            return open(path, None);
        }
    }
    if name.contains("intel") {
        return open(
            "explorer.exe",
            Some(r"shell:AppsFolder\AppUp.IntelGraphicsExperience_8j3eq9eme6ctt!App"),
        );
    }
    display_settings()
}
// MAKEINTRESOURCEW(1) selects the icon embedded by build.rs.
fn icon() -> HICON {
    unsafe { LoadIconW(GetModuleHandleW(null()), std::ptr::without_provenance(1)) }
}
fn tray(hwnd: HWND, op: u32) {
    let mut entry = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
        uCallbackMessage: TRAY,
        hIcon: icon(),
        ..Default::default()
    };
    let tip = wide("PINKPEEK");
    entry.szTip[..tip.len()].copy_from_slice(&tip);
    TRAY_OK.store(
        unsafe { Shell_NotifyIconW(op, &entry) } != 0 && op == NIM_ADD,
        Relaxed,
    );
}
fn menu(hwnd: HWND) {
    unsafe {
        let lang = LANGUAGES[LANGUAGE.load(Relaxed) as usize];
        let popup = CreatePopupMenu();
        AppendMenuW(
            popup,
            MF_STRING,
            1,
            wide(translated("trayOpen", lang)).as_ptr(),
        );
        AppendMenuW(popup, MF_STRING, 2, wide(translated("exit", lang)).as_ptr());
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        SetForegroundWindow(hwnd);
        let choice = TrackPopupMenu(
            popup,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(popup);
        if choice == 1 {
            show(hwnd)
        } else if choice == 2 {
            post(hwnd, WM_CLOSE)
        }
    }
}
fn fit(hwnd: HWND, first: bool) {
    unsafe {
        if IsIconic(hwnd) != 0 {
            return;
        }
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return;
        }
        let area = info.rcWork;
        let mut r = RECT::default();
        GetWindowRect(hwnd, &mut r);
        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let w = (552 * dpi / 96).min(area.right - area.left);
        let h = (562 * dpi / 96).min(area.bottom - area.top);
        let x = if first {
            (area.left + area.right - w) / 2
        } else {
            r.left.clamp(area.left, area.right - w)
        };
        let y = if first {
            (area.top + area.bottom - h) / 2
        } else {
            r.top.clamp(area.top, area.bottom - h)
        };
        SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOACTIVATE | SWP_NOZORDER);
    }
}
unsafe extern "system" fn window(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CLOSE => {
                if !CLOSING.swap(true, Relaxed) {
                    send(Request::new("exit"));
                }
            }
            WM_DESTROY | FINISH => PostQuitMessage(0),
            WM_TIMER if wp == 0x50cc => {
                KillTimer(hwnd, wp);
                post(hwnd, WM_CLOSE);
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED => post(hwnd, FIT),
            FIT => fit(hwnd, false),
            DRAG => {
                ReleaseCapture();
                SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
            }
            SHOW => {
                ShowWindow(hwnd, SW_RESTORE);
                fit(hwnd, false);
                SetForegroundWindow(hwnd);
            }
            WM_SYSCOMMAND
                if wp as u32 & 0xfff0 == SC_MINIMIZE
                    && MIN_TRAY.load(Relaxed)
                    && TRAY_OK.load(Relaxed) =>
            {
                ShowWindow(hwnd, SW_HIDE);
            }
            HOTKEY => {
                return if wp == 0 {
                    UnregisterHotKey(hwnd, 1) as isize
                } else {
                    RegisterHotKey(hwnd, 1, MOD_NOREPEAT, wp as u32) as isize
                };
            }
            WM_HOTKEY if wp == 1 => {
                if !BUSY.swap(true, Relaxed) {
                    send(Request::new("toggle"));
                }
            }
            TRAY => match lp as u32 {
                WM_LBUTTONUP => show(hwnd),
                WM_RBUTTONUP => menu(hwnd),
                _ => {}
            },
            other if other == TASKBAR.load(Relaxed) => tray(hwnd, NIM_ADD),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
    0
}

fn document() -> String {
    include_str!("../ui/index.html")
        .replace("/*STYLES*/", include_str!("../ui/style.css"))
        .replace("/*SCRIPT*/", include_str!("../ui/app.js"))
        .replace("PINKPEEK_TRANSLATIONS", STRINGS)
        .replace(
            "../assets/Nunito.woff2",
            &format!(
                "data:font/woff2;base64,{}",
                STANDARD.encode(include_bytes!("../assets/Nunito.woff2"))
            ),
        )
        .replace(
            "../assets/Rounded-JP.woff2",
            &format!(
                "data:font/woff2;base64,{}",
                STANDARD.encode(include_bytes!("../assets/Rounded-JP.woff2"))
            ),
        )
        .replace(
            "../ui design stuff/newlogo.png",
            &format!(
                "data:image/png;base64,{}",
                STANDARD.encode(include_bytes!("../ui design stuff/newlogo.png"))
            ),
        )
}
pub fn run(smoke: bool) -> Result<()> {
    if smoke {
        log("smoke: startup");
    }
    let cfg = if smoke {
        Config::default()
    } else {
        Config::load()
    };
    tray_prefs(&cfg);
    let hwnd = unsafe {
        if !smoke {
            let mutex = CreateMutexW(null(), 0, w!("Local\\PINKPEEK.App.1"));
            ensure!(!mutex.is_null(), "Cannot open the application lock.");
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let existing = FindWindowW(CLASS, null());
                if !existing.is_null() {
                    show(existing);
                }
                CloseHandle(mutex);
                return Ok(());
            }
        }
        let module = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window),
            hInstance: module,
            lpszClassName: CLASS,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: icon(),
            style: CS_DROPSHADOW,
            ..Default::default()
        };
        ensure!(
            RegisterClassW(&wc) != 0,
            "Could not register the app window."
        );
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            CLASS,
            w!("PINKPEEK"),
            WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU | WS_CLIPCHILDREN,
            0,
            0,
            552,
            562,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        ensure!(!hwnd.is_null(), "Could not create the app window.");
        let corners = DWMWCP_ROUND;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&corners as *const i32).cast(),
            4,
        );
        fit(hwnd, true);
        hwnd
    };
    let panel = Panel(hwnd);
    let handle = hwnd as isize;
    let (tx, rx) = mpsc::channel();
    TX.set(tx).ok().context("Worker initialization failed.")?;
    let start_hidden = cfg.tray;
    let worker = std::thread::spawn(move || app::worker(handle, cfg, rx));
    let mut context = WebContext::new(Some(data().join("WebView")));
    let initial = std::cell::Cell::new(true);
    let view=WebViewBuilder::new_with_web_context(&mut context)
        .with_html(document()).with_devtools(false).with_hotkeys_zoom(false)
        .with_browser_accelerator_keys(false).with_default_context_menus(false)
        .with_navigation_handler(move|url|initial.replace(false) && (url=="about:blank" || url.starts_with("data:text/html;")))
        .with_initialization_script(if smoke{r#"window.addEventListener('error', e=>window.chrome.webview.postMessage(JSON.stringify({op:'smoke',id:'ERROR '+e.message+' '+e.lineno})))"#}else{""})
        .with_ipc_handler(move|req|{
            let hwnd=handle as HWND;
            let Ok(r)=serde_json::from_str::<Request>(req.body())else{return};
            if smoke && !matches!(r.op.as_str(),"init"|"smoke"|"close"){return}
            match r.op.as_str(){
                "drag"=>post(hwnd,DRAG),
                "min"=>unsafe{PostMessageW(hwnd,WM_SYSCOMMAND,SC_MINIMIZE as usize,0);},
                "close"=>post(hwnd,WM_CLOSE),
                "smoke" if smoke=>{
                    log(&format!("smoke {}",r.id));
                    SMOKE_OK.store(r.id.starts_with("OK "),Relaxed);
                    post(hwnd,WM_CLOSE);
                }
                "exit"|"toggle"|"timeout"=>{}
                _=>{if !BUSY.swap(true,Relaxed){send(r)}}
            }
        })
        .build(&panel).context("PINKPEEK needs the Microsoft Edge WebView2 Runtime.")?;
    unsafe {
        if smoke {
            SetTimer(hwnd, 0x50cc, 12000, None);
        } else {
            TASKBAR.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
            tray(hwnd, NIM_ADD);
            if !start_hidden || !TRAY_OK.load(Relaxed) {
                ShowWindow(hwnd, SW_SHOW);
            }
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == UPDATE && msg.hwnd == hwnd {
                let list = std::mem::take(&mut *REPLIES.lock().unwrap());
                for value in list {
                    BUSY.store(false, Relaxed);
                    view.evaluate_script(&format!("window.receive({value})"))?;
                    if smoke {
                        view.evaluate_script("window.runSmoke()")?;
                    }
                }
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if !smoke {
            tray(hwnd, NIM_DELETE);
        }
        drop(view);
        DestroyWindow(hwnd);
    }
    let _ = worker.join();
    ensure!(
        !smoke || SMOKE_OK.load(Relaxed),
        "WebView smoke test failed"
    );
    Ok(())
}
