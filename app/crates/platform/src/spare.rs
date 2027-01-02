//! Ends what Windows keeps in the background only to be there faster: its search page, its widgets, helpers of closed apps.
//! Everything in the list comes back by itself when somebody asks for it. Nothing with a window is touched.
use std::collections::HashSet;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Parts of Windows. They have a window of their own, which is only seen while they are in front.
const PARTS: [&str; 6] = ["searchhost.exe", "widgets.exe", "widgetboard.exe", "widgetservice.exe", "gamebar.exe", "gamebarftserver.exe"];
/// Apps that stay behind after they were closed. One with a window is in use, and so are all of its name.
const LEFT: [&str; 6] = ["msedge.exe", "snippingtool.exe", "photos.exe", "microsoft.photos.exe", "photosservice.exe", "cortana.exe"];
/// What the parts show their pages with. It belongs to other programs too, so only the children of one that goes go.
const PAGES: &str = "msedgewebview2.exe";

#[derive(Clone, Debug)]
struct Proc {
    pid: u32,
    parent: u32,
    name: String,
}

/// Which of them can go, when the programs in `used` have a window.
fn spare(all: &[Proc], used: &HashSet<u32>, front: u32) -> Vec<u32> {
    let busy: HashSet<&str> = all.iter().filter(|p| used.contains(&p.pid)).map(|p| p.name.as_str()).collect();
    let mut go: Vec<u32> = all
        .iter()
        .filter(|p| p.pid != front && (PARTS.contains(&p.name.as_str()) || LEFT.contains(&p.name.as_str()) && !busy.contains(p.name.as_str())))
        .map(|p| p.pid)
        .collect();
    let mut i = 0;
    while i < go.len() {
        let parent = go[i];
        go.extend(all.iter().filter(|p| p.parent == parent && p.name == PAGES && !go.contains(&p.pid)).map(|p| p.pid).collect::<Vec<_>>());
        i += 1;
    }
    go
}

fn processes() -> Vec<Proc> {
    let mut out = vec![];
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more {
            out.push(Proc { pid: e.th32ProcessID, parent: e.th32ParentProcessID, name: crate::util::text(&e.szExeFile).to_lowercase() });
            more = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    out
}

unsafe extern "system" fn with_window(h: HWND, out: LPARAM) -> BOOL {
    let out = &mut *(out.0 as *mut HashSet<u32>);
    // Minimised, or on another desktop: still somebody's.
    if IsWindowVisible(h).as_bool() && GetWindowTextLengthW(h) > 0 {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        out.insert(pid);
    }
    true.into()
}

/// Ends them, and says how much memory they had.
pub fn clear() -> u64 {
    let mut used = HashSet::new();
    let mut front = 0;
    unsafe {
        let _ = EnumWindows(Some(with_window), LPARAM(&mut used as *mut _ as isize));
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut front));
    }
    let mut freed = 0;
    for pid in spare(&processes(), &used, front) {
        unsafe {
            let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE, false, pid) else { continue };
            let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
            let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
            if TerminateProcess(p, 0).is_ok() {
                freed += c.PrivateUsage as u64;
            }
            let _ = CloseHandle(p);
        }
    }
    freed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_what_nobody_uses_goes() {
        let p = |pid, parent, name: &str| Proc { pid, parent, name: name.into() };
        let all = [
            p(1, 0, "explorer.exe"),
            p(2, 1, "searchhost.exe"),
            p(3, 2, PAGES),
            p(4, 3, PAGES),
            p(5, 1, "discord.exe"),
            p(6, 5, PAGES),
            p(7, 1, "msedge.exe"),
            p(8, 7, "msedge.exe"),
            p(9, 1, "snippingtool.exe"),
        ];
        let used = |v: &[u32]| v.iter().copied().collect::<HashSet<_>>();
        assert_eq!(spare(&all, &used(&[1, 2, 5]), 1), [2, 7, 8, 9, 3, 4]);
        assert_eq!(spare(&all, &used(&[1, 7]), 2), [9]); // the search is open, and so is the browser
    }
}
