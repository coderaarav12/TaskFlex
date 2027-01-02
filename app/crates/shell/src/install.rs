//! Per-user autostart for TaskFlex.
const APP: &str = "TaskFlex Shell"; // Dedicated registration for this standalone build.
use taskflex_platform::{task,util};
use std::path::PathBuf;
use windows::core::{w, Error, HSTRING};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::WindowsAndMessaging::*;
type Done = windows::core::Result<()>;

/// Where the entry was before there was a task, and still is where tasks are not allowed.
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switch for it.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
pub fn autostart() -> bool {
    task::on(APP) || listed()
}
fn listed() -> bool {
    let off = util::reg_bytes(HKEY_CURRENT_USER, APPROVED, APP).is_some_and(|b| b.first().is_some_and(|b| b & 1 != 0));
    !off && util::reg_text(HKEY_CURRENT_USER, RUN, APP).is_some()
}
pub fn set_autostart(on: bool) -> Done {
    if on {
        start_with_windows(&exe().to_string_lossy())
    } else {
        unlist();
        task::remove(APP)
    }
}
fn unlist() {
    util::reg_delete(HKEY_CURRENT_USER, APPROVED, APP);
    util::reg_delete(HKEY_CURRENT_USER, RUN, APP);
}
fn start_with_windows(path: &str) -> Done {
    if task::add(APP, path).is_ok() {
        unlist();
        return Ok(());
    }
    util::reg_delete(HKEY_CURRENT_USER, APPROVED, APP);
    util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &format!("\"{path}\""))
}
pub fn failed(e: &Error) {
    if std::env::var_os("TASKFLEX_TEST").is_some() {
        return eprintln!("{e}");
    }
    unsafe {
        MessageBoxW(None, &HSTRING::from(e.message()), w!("TaskFlex"), MB_OK | MB_ICONERROR);
    }
}
