// The normal app stays unelevated. The helper enumerates the Monitor class
// again, rejects stale IDs, and owns the timeout even if the UI is killed.
use crate::{text, wide};
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use std::{
    ptr::{null, null_mut},
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::{
    Win32::{
        Devices::DeviceAndDriverInstallation::*,
        Foundation::*,
        System::Threading::*,
        UI::{Shell::*, WindowsAndMessaging::SW_HIDE},
    },
    core::w,
};

// A secondary recovery record survives interruption of the elevated helper.
// The UI only offers recovery for identifiers still disabled and present.
fn journal() -> std::path::PathBuf {
    crate::data().join("monitor-recovery.json")
}
pub fn pending(devices: &[Monitor]) -> Vec<String> {
    let ids: Vec<String> = std::fs::read(journal())
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    ids.into_iter()
        .filter(|id| devices.iter().any(|d| d.id == *id && !d.enabled))
        .collect()
}
pub fn clear_pending() {
    if let Err(e) = std::fs::remove_file(journal())
        && e.kind() != std::io::ErrorKind::NotFound
    {
        crate::log(&format!("monitor recovery cleanup: {e}"));
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct Monitor {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    #[serde(skip)]
    node: u32,
}

pub fn list() -> Result<Vec<Monitor>> {
    let mut result = Vec::new();
    unsafe {
        let handle =
            SetupDiGetClassDevsW(&GUID_DEVCLASS_MONITOR, null(), null_mut(), DIGCF_PRESENT);
        ensure!(handle != -1, "Could not enumerate monitors.");
        for index in 0.. {
            let mut dev = SP_DEVINFO_DATA {
                cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
                ..Default::default()
            };
            if SetupDiEnumDeviceInfo(handle, index, &mut dev) == 0 {
                break;
            }
            let mut id = [0u16; 512];
            if SetupDiGetDeviceInstanceIdW(handle, &dev, id.as_mut_ptr(), 512, null_mut()) == 0 {
                continue;
            }
            let (mut flags, mut problem) = (0, 0);
            if CM_Get_DevNode_Status(&mut flags, &mut problem, dev.DevInst, 0) != CR_SUCCESS {
                continue;
            }
            let mut name = [0u16; 512];
            for property in [SPDRP_FRIENDLYNAME, SPDRP_DEVICEDESC] {
                if SetupDiGetDeviceRegistryPropertyW(
                    handle,
                    &dev,
                    property,
                    null_mut(),
                    name.as_mut_ptr().cast(),
                    1024,
                    null_mut(),
                ) != 0
                {
                    break;
                }
            }
            result.push(Monitor {
                id: text(&id),
                name: text(&name),
                enabled: problem != CM_PROB_DISABLED,
                node: dev.DevInst,
            });
        }
        SetupDiDestroyDeviceInfoList(handle);
    }
    Ok(result)
}
fn targets(ids: &[String]) -> Result<Vec<Monitor>> {
    ensure!(!ids.is_empty() && ids.len() <= 32, "No devices selected.");
    let available = list()?;
    ids.iter()
        .map(|id| {
            available
                .iter()
                .find(|m| &m.id == id)
                .cloned()
                .context("Monitor unavailable. Refresh the list.")
        })
        .collect()
}

struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
struct Events {
    ready: Owned,
    keep: Owned,
    cancel: Owned,
}
fn events(token: u128, create: bool) -> Result<Events> {
    let event = |key: &str| -> Result<Owned> {
        let name = wide(&format!("Local\\PINKPEEK-{token}-{key}"));
        let h = unsafe {
            if create {
                CreateEventW(null(), 1, 0, name.as_ptr())
            } else {
                OpenEventW(EVENT_MODIFY_STATE | 0x100000, 0, name.as_ptr())
            }
        };
        ensure!(!h.is_null(), "Could not open the recovery timer.");
        let owned = Owned(h);
        ensure!(
            !create || unsafe { GetLastError() } != ERROR_ALREADY_EXISTS,
            "A monitor change is already in progress."
        );
        Ok(owned)
    };
    Ok(Events {
        ready: event("ready")?,
        keep: event("keep")?,
        cancel: event("cancel")?,
    })
}
pub struct Guard {
    process: Owned,
    events: Events,
}
impl Guard {
    pub fn finished(&self) -> bool {
        unsafe { WaitForSingleObject(self.process.0, 0) == WAIT_OBJECT_0 }
    }
    pub fn resolve(&self, keep: bool) -> Result<()> {
        unsafe {
            SetEvent(if keep {
                self.events.keep.0
            } else {
                self.events.cancel.0
            });
        }
        let code = exit(&self.process)?;
        clear_pending();
        ensure!(
            code == if keep { 0 } else { 2 },
            "Monitor request expired. Check device status."
        );
        Ok(())
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        unsafe {
            SetEvent(self.events.cancel.0);
        }
    }
}
fn exit(process: &Owned) -> Result<u32> {
    let mut code = 0;
    unsafe {
        ensure!(
            WaitForSingleObject(process.0, 15000) == WAIT_OBJECT_0
                && GetExitCodeProcess(process.0, &mut code) != 0,
            "Monitor change timed out. Refresh the list."
        );
    }
    ensure!(
        code == 0 || code == 2,
        "Windows could not change every device. Check Monitors."
    );
    Ok(code)
}

pub fn launch(ids: &[String], enable: bool, parent: HWND) -> Result<Option<Guard>> {
    let devices = targets(ids)?;
    ensure!(
        devices.iter().all(|m| m.enabled != enable),
        "Monitor status changed. Refresh the list."
    );
    let token = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let events = events(token, true)?;
    let exe = wide(&std::env::current_exe()?.to_string_lossy());
    // Encoded as hex so device names never participate in argument quoting.
    let encoded = serde_json::to_vec(ids)?
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let args = wide(&format!(
        "--monitor {} {token} {} {encoded}",
        std::process::id(),
        if enable { "enable" } else { "disable" }
    ));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        hwnd: parent,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: exe.as_ptr(),
        lpParameters: args.as_ptr(),
        nShow: SW_HIDE,
        ..Default::default()
    };
    if !enable {
        ensure!(
            pending(&list()?).is_empty(),
            "Resolve the previous monitor change first."
        );
        std::fs::write(journal(), serde_json::to_vec(ids)?)?;
    }
    unsafe {
        if ShellExecuteExW(&mut info) == 0 || info.hProcess.is_null() {
            if !enable {
                clear_pending();
            }
            bail!("Administrator prompt cancelled or unavailable.");
        }
        let process = Owned(info.hProcess);
        if enable {
            exit(&process)?;
            if pending(&list()?).is_empty() {
                clear_pending();
            }
            return Ok(None);
        }
        let guard = Guard { process, events };
        let handles = [guard.events.ready.0, guard.process.0];
        ensure!(
            WaitForMultipleObjects(2, handles.as_ptr(), 0, 20000) == WAIT_OBJECT_0,
            "Could not disable the monitors. Check device status."
        );
        Ok(Some(guard))
    }
}

fn enable_all(devices: &[Monitor]) -> Result<()> {
    let mut failed = false;
    for m in devices {
        if unsafe { CM_Enable_DevNode(m.node, 0) } != CR_SUCCESS {
            failed = true
        }
    }
    ensure!(!failed, "Could not enable all monitors.");
    Ok(())
}
pub fn helper(args: &[String]) -> Result<i32> {
    ensure!(
        args.len() == 4 && args[3].is_ascii() && args[3].len().is_multiple_of(2),
        "Invalid request"
    );
    let owner = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, args[0].parse()?) };
    ensure!(!owner.is_null(), "Parent exited.");
    let owner = Owned(owner);
    let events = events(args[1].parse()?, false)?;
    let bytes = (0..args[3].len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&args[3][i..i + 2], 16))
        .collect::<Result<Vec<_>, _>>()?;
    let ids: Vec<String> = serde_json::from_slice(&bytes)?;
    let devices = targets(&ids)?;
    if args[2] == "enable" {
        enable_all(&devices)?;
        return Ok(0);
    }
    ensure!(
        args[2] == "disable" && devices.iter().all(|d| d.enabled),
        "Invalid request"
    );
    for (i, d) in devices.iter().enumerate() {
        if unsafe { CM_Disable_DevNode(d.node, 0) } != CR_SUCCESS {
            enable_all(&devices[..i])?;
            bail!("Disable failed");
        }
    }
    let keep = unsafe {
        SetEvent(events.ready.0);
        let handles = [owner.0, events.cancel.0, events.keep.0];
        WaitForMultipleObjects(3, handles.as_ptr(), 0, 15000) == WAIT_OBJECT_0 + 2
    };
    if keep {
        Ok(0)
    } else {
        enable_all(&devices)?;
        Ok(2)
    }
}
