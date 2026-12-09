use super::{
    reg::{reg_bytes, reg_delete, reg_set},
    task,
};
use crate::domain::autostart::disabled;
use std::env;
use windows::Win32::System::Registry::{RRF_RT_REG_BINARY, RRF_RT_REG_SZ};

pub const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "RustDesktopIcons";

fn in_run() -> bool {
    reg_bytes(RUN, NAME, RRF_RT_REG_SZ).is_some()
}

fn leave_run() {
    reg_delete(RUN, NAME);
    reg_delete(APPROVED, NAME);
}

pub fn set_autostart(on: bool) -> bool {
    if cfg!(debug_assertions) {
        return true;
    }
    let exe = env::current_exe().ok();
    if !on {
        let gone = task::delete();
        leave_run();
        return gone && !in_run();
    }
    if exe.as_deref().is_some_and(task::register) {
        leave_run();
        return true;
    }
    if let Some(exe) = exe {
        reg_set(RUN, NAME, &format!("\"{}\"", exe.display()));
        reg_delete(APPROVED, NAME);
    }
    in_run()
}

pub fn sync_autostart(on: bool) -> bool {
    if cfg!(debug_assertions) {
        return on;
    }
    let off = reg_bytes(APPROVED, NAME, RRF_RT_REG_BINARY).is_some_and(|b| disabled(&b));
    if !on || off {
        set_autostart(false);
        return false;
    }
    match env::current_exe() {
        Ok(exe) if task::points_to(&exe) => leave_run(),
        _ => _ = set_autostart(true),
    }
    true
}
