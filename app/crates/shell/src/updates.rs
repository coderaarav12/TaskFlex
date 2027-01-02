//! The shell owns scheduling and safe restart. Its signed-update worker runs off the UI thread.
use crate::app::{file, App, Tick};
use crate::input::Grab;
use crate::jobs::Msg;
use serde_json::{json, Value};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use taskflex_platform::util;

const SIX_HOURS: u64 = 6 * 60 * 60 * 1000;
const RETRY: u64 = 60 * 60 * 1000;
const WAIT_IDLE: u64 = 30_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Check,
    Fetch,
    Apply,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Phase {
    #[default]
    Idle,
    Checking,
    Current,
    Available,
    Downloading,
    Ready,
    Installing,
    Failed,
}
use Phase::*;

#[derive(Default)]
pub struct Updater {
    installed: bool,
    phase: Phase,
    version: String,
    checked: i64,
    error: &'static str,
}

impl Updater {
    pub fn new(trial: bool) -> Self {
        let installed = !trial
            && std::env::var_os("TASKFLEX_HOME").is_none()
            && std::env::var_os("LOCALAPPDATA").is_some_and(|dir| {
                let path = std::path::PathBuf::from(dir).join("Programs").join("TaskFlex").join("TaskFlex.exe");
                std::env::current_exe().is_ok_and(|exe| exe.to_string_lossy().eq_ignore_ascii_case(&path.to_string_lossy()))
            });
        Self { installed, ..Self::default() }
    }
    pub fn snapshot(&self) -> Value {
        json!({"installed":self.installed, "current":env!("CARGO_PKG_VERSION"), "version":self.version,
               "phase":format!("{:?}",self.phase), "checked":self.checked, "error":self.error})
    }
    fn busy(&self) -> bool {
        matches!(self.phase, Checking | Downloading | Installing)
    }
    fn next(&self, automatic: bool, idle: bool) -> Option<Job> {
        if !self.installed || !automatic || self.busy() {
            return None;
        }
        match self.phase {
            Ready if idle => Some(Job::Apply),
            Ready => None,
            Available => Some(Job::Fetch),
            _ => Some(Job::Check),
        }
    }
    fn finish(&mut self, job: Job, result: Result<String, i32>) {
        self.phase = match (job, result) {
            (Job::Check, Ok(value)) if !value.is_empty() => {
                self.checked = util::now();
                self.version.clear();
                if value == "current" {
                    Current
                } else {
                    self.version = value;
                    Available
                }
            }
            (Job::Fetch, Ok(_)) => Ready,
            (Job::Apply, Ok(_)) => Installing,
            (_, err) => {
                self.error = match err {
                    Err(3) => "The signature could not be verified. Nothing was installed.",
                    Err(4) => "The release files are incomplete or invalid. Try again later.",
                    _ if job == Job::Apply => "Setup could not start. Check for updates again.",
                    _ if job == Job::Fetch => "Download failed. Check your connection and free space.",
                    _ => "Couldn’t reach GitHub. Check your connection and try again.",
                };
                Failed
            }
        };
    }
}

fn worker(job: Job, version: &str) -> Result<String, i32> {
    let mut exe = std::env::current_exe().map_err(|_| 1)?;
    exe.set_file_name("TaskFlex.Settings.exe");
    let mut cmd = Command::new(&exe);
    cmd.current_dir(exe.parent().unwrap()).stdin(Stdio::null()).stderr(Stdio::null()).creation_flags(0x08000000);
    if job == Job::Check {
        let output = cmd.arg("--update-check").output().map_err(|_| 1)?;
        if !output.status.success() {
            return Err(output.status.code().unwrap_or(1));
        }
        return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
    }
    // Don't pipe stdout through the installer. Setup itself waits for this process to exit.
    cmd.stdout(Stdio::null());
    if job == Job::Fetch {
        cmd.args(["--update-fetch", version]);
    } else {
        cmd.args(["--update-apply", version]).arg(std::process::id().to_string());
    }
    let status = cmd.status().map_err(|_| 1)?;
    if status.success() {
        Ok(String::new())
    } else {
        Err(status.code().unwrap_or(1))
    }
}

impl App {
    pub fn schedule_updates(&mut self) {
        self.cancel(Tick::Updates);
        if !self.updater.installed || !self.st.cfg.general.automatic_updates {
            return;
        }
        // A failed installer can relaunch the old version. Never get into a restart loop.
        let last = std::fs::read_to_string(file("update-attempt.txt")).ok().and_then(|s| s.parse::<i64>().ok());
        let recent = last.is_some_and(|t| (0..3600).contains(&util::now().saturating_sub(t)));
        self.after(Tick::Updates, if recent { RETRY } else { 20_000 });
    }

    pub fn update_tick(&mut self) {
        let auto = self.st.cfg.general.automatic_updates;
        let idle = self.updater.phase == Ready
            && self.preferences.is_none()
            && self.panel().is_none()
            && self.shown.menu.is_none()
            && self.st.timer.is_none()
            && !self.game
            && self.covered.is_empty()
            && matches!(self.grab, Grab::None)
            && util::idle_seconds() >= 60;
        if let Some(job) = self.updater.next(auto, idle) {
            self.start_update(job);
        } else if auto && self.updater.phase == Ready {
            self.after(Tick::Updates, WAIT_IDLE);
        }
    }

    pub fn start_update(&mut self, job: Job) {
        if !self.updater.installed || self.updater.busy() {
            return;
        }
        if job == Job::Fetch && self.updater.phase != Available || job == Job::Apply && self.updater.phase != Ready {
            return;
        }
        self.cancel(Tick::Updates);
        if job == Job::Apply {
            self.save();
            let u = &self.unsaved;
            if u.config || u.todos || u.own || u.stash || u.screen || std::fs::write(file("update-attempt.txt"), util::now().to_string()).is_err() {
                self.updater.phase = Failed;
                self.updater.error = "Couldn’t save changes. Check your disk space and try again.";
                self.update_preferences(None);
                if self.st.cfg.general.automatic_updates {
                    self.after(Tick::Updates, RETRY);
                }
                return;
            }
        }
        self.updater.error = "";
        self.updater.phase = match job {
            Job::Check => Checking,
            Job::Fetch => Downloading,
            Job::Apply => Installing,
        };
        self.update_preferences(None);
        let link = self.link.clone();
        let version = self.updater.version.clone();
        util::thread("updates", move || link.send(Msg::Update(job, worker(job, &version))));
    }

    pub fn update_finished(&mut self, job: Job, result: Result<String, i32>) {
        self.updater.finish(job, result);
        self.update_preferences(None);
        if self.updater.phase == Installing {
            self.quit();
        } else if self.st.cfg.general.automatic_updates {
            let delay = match self.updater.phase {
                Available => 0,
                Ready => WAIT_IDLE,
                Failed => RETRY,
                _ => SIX_HOURS,
            };
            self.later(Tick::Updates, delay);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_auto_work_when_disabled_or_portable() {
        let mut u = Updater::new(true);
        assert_eq!(u.next(true, true), None);
        u.installed = true;
        for phase in [Idle, Current, Available, Ready, Failed] {
            u.phase = phase;
            assert_eq!(u.next(false, true), None);
        }
    }
    #[test]
    fn automatic_check_download_then_idle_restart() {
        let mut u = Updater { installed: true, ..Default::default() };
        assert_eq!(u.next(true, false), Some(Job::Check));
        u.finish(Job::Check, Ok("1.2.0".into()));
        assert_eq!(u.next(true, false), Some(Job::Fetch));
        u.finish(Job::Fetch, Ok(String::new()));
        assert_eq!(u.next(true, false), None);
        assert_eq!(u.next(true, true), Some(Job::Apply));
        u.finish(Job::Apply, Ok(String::new()));
        assert_eq!(u.next(true, true), None);
    }
    #[test]
    fn unverified_download_never_installs() {
        let mut u = Updater { installed: true, ..Default::default() };
        u.finish(Job::Fetch, Err(3));
        assert_eq!(u.phase, Failed);
        assert_eq!(u.next(true, true), Some(Job::Check));
        u.finish(Job::Check, Ok("current".into()));
        assert_eq!(u.phase, Current);
    }
}
