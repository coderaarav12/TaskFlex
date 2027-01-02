//! Starting with Windows through the Task Scheduler. It starts a program the moment the user signs in;
//! what stands in the registry's `Run` has to wait for Explorer, and then for its turn.
use windows::core::*;
use windows::Win32::Foundation::{VARIANT_FALSE, VARIANT_TRUE};
use windows::Win32::Security::Authentication::Identity::{GetUserNameExW, NameSamCompatible};
use windows::Win32::System::Com::*;
use windows::Win32::System::TaskScheduler::*;
use windows::Win32::System::Variant::VARIANT;

/// The user as `computer\name`.
fn user() -> Result<String> {
    let (mut b, mut n) = ([0u16; 512], 512u32);
    if !unsafe { GetUserNameExW(NameSamCompatible, Some(PWSTR(b.as_mut_ptr())), &mut n) } {
        return Err(Error::from_thread());
    }
    Ok(String::from_utf16_lossy(&b[..n as usize]))
}
/// All users share one list, so each has a task of their own.
fn title(name: &str) -> Result<BSTR> {
    let user = user()?;
    Ok(BSTR::from(format!("{name} ({})", user.rsplit('\\').next().unwrap_or(&user))))
}
fn connect() -> Result<(ITaskService, ITaskFolder)> {
    unsafe {
        // Whatever this thread already is will do.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let s: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let none = VARIANT::default();
        s.Connect(&none, &none, &none, &none)?;
        let root = s.GetFolder(&BSTR::from("\\"))?;
        Ok((s, root))
    }
}

/// Is there such a task, and is it switched on?
pub fn on(name: &str) -> bool {
    let look = || unsafe { connect()?.1.GetTask(&title(name)?)?.Enabled() };
    look().is_ok_and(|b| b.as_bool())
}
/// Start `exe` whenever this user signs in. Takes the place of an earlier task of that name.
pub fn add(name: &str, exe: &str) -> Result<()> {
    write(name, exe, None)
}
/// A task that waits to be started with `run`, and then has the rights of an administrator. Only one may write it.
pub fn add_high(name: &str, exe: &str, args: &str) -> Result<()> {
    write(name, exe, Some(args))
}
pub fn run(name: &str) -> Result<()> {
    unsafe { connect()?.1.GetTask(&title(name)?)?.Run(&VARIANT::default()).map(|_| ()) }
}
fn write(name: &str, exe: &str, high: Option<&str>) -> Result<()> {
    unsafe {
        let (service, root) = connect()?;
        let t = service.NewTask(0)?;
        let who = BSTR::from(user()?);
        let what = t.Actions()?.Create(TASK_ACTION_EXEC)?.cast::<IExecAction>()?;
        what.SetPath(&BSTR::from(exe))?;
        if let Some(args) = high {
            t.RegistrationInfo()?.SetDescription(&BSTR::from("Lets TaskFlex answer its keys while a program that runs as administrator is in front."))?;
            t.Principal()?.SetRunLevel(TASK_RUNLEVEL_HIGHEST)?;
            what.SetArguments(&BSTR::from(args))?;
        } else {
            t.RegistrationInfo()?.SetDescription(&BSTR::from(format!("Starts {name} right after signing in.")))?;
            // For this user alone: that needs no administrator.
            t.Triggers()?.Create(TASK_TRIGGER_LOGON)?.cast::<ILogonTrigger>()?.SetUserId(&who)?;
        }
        let s = t.Settings()?;
        // Unless told otherwise, a task runs with low priority, not on battery, and for three days at most.
        s.SetPriority(4)?;
        s.SetDisallowStartIfOnBatteries(VARIANT_FALSE)?;
        s.SetStopIfGoingOnBatteries(VARIANT_FALSE)?;
        s.SetExecutionTimeLimit(&BSTR::from("PT0S"))?;
        s.SetMultipleInstances(TASK_INSTANCES_PARALLEL)?;
        s.SetEnabled(VARIANT_TRUE)?;
        let none = VARIANT::default();
        root.RegisterTaskDefinition(&title(name)?, &t, TASK_CREATE_OR_UPDATE.0, &none, &none, TASK_LOGON_INTERACTIVE_TOKEN, &none)?;
        Ok(())
    }
}
pub fn remove(name: &str) -> Result<()> {
    unsafe {
        let (_, root) = connect()?;
        let title = title(name)?;
        if root.GetTask(&title).is_err() {
            return Ok(());
        }
        root.DeleteTask(&title, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_task_comes_and_goes() {
        let name = format!("TaskFlex test {}", std::process::id());
        assert!(!on(&name));
        // Never run: it is gone again before anyone signs in.
        add(&name, r"C:\Windows\System32\where.exe").unwrap();
        let there = on(&name);
        remove(&name).unwrap();
        assert!(there && !on(&name));
        remove(&name).unwrap();
    }
}
