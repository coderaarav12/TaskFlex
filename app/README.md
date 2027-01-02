# TaskFlex 1.1.1

[Build and test](#build-and-verify) · [Architecture](docs/DESIGN.md) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

Existing users see **What’s new** once after updating. Open **Settings → About TaskFlex** to revisit the changes or run the welcome guide.

This Windows build includes a Rust shell for the taskbar, Start, search, widgets, Home, Focus, and Quick Settings. The original WPF TaskFlex Settings window controls the shell and its saved preferences.

## Run TaskFlex

On first launch, choose widgets, theme, taskbar effect, placement and shortcuts in **Welcome to TaskFlex**. To repeat the guide, open **Settings → About TaskFlex → Welcome to TaskFlex**. Choosing **Floating** sets **Automatically hide TaskFlex** to **Always**. Move the pointer to the screen edge to show it. You can change the hide setting while floating. Switching back to **Docked** restores the previous docked choice.

Open `out\TaskFlex.exe`. Windows hides its taskbar until TaskFlex exits. Double-click the executable again to open Settings, or choose the Settings gear in Start. Keep TaskFlex.exe, TaskFlex.Settings.exe and the widgets folder together.

- Right-click an app in Start and choose **Pin to taskbar** to keep it visible when closed, even with **Collapse apps** on. If the bar runs out of space, additional apps appear in **More apps**.
- In **Appearance**, choose Glass, Transparent, Brushed metal or Solid. Expand **Customize** for the background, tint, transparency, accent and motion controls. Windows high contrast and disabled transparency use an opaque background.
- Use **AI token usage → Plan limits** to scroll through connected Codex accounts and check allowances and local reset times.
- Click the clock or press **Win + N** for notifications when enabled. You can assign this shortcut to a touchpad gesture in Windows. **Startup and alerts → Hide duplicate Windows banners** tries to hide matching pop-ups while keeping the history. Direct shell gestures and pop-ups depend on Windows exposing a recognized notification window. Focus quiets TaskFlex alerts while the timer runs.

- The blue four-pane Start button responds to hover, press, opening, and closing. Windows reduced motion is respected. In **Appearance**, adjust motion speed, background, tint and glossy highlights, or open the wallpaper gallery. Live glass blurs content behind the shell. The gallery sets still backgrounds.
- The **Hardware** filter includes GPU load, VRAM, temperature, power, CPU temperature and fan speed. Readings are requested when a widget is pinned or opened. NVIDIA readings come from the installed nvidia-smi tool. CPU and fan data depend on access to supported Lenovo or hardware monitor WMI providers. System temperature is a separate Windows thermal zone. A dash indicates that no reading is available.
- Use **Widget library** to pin TaskFlex widgets. The **Taskbar items** filter lists native bar items. **Layout** also has switches for those items.
- Drop a widget on the center of another widget to stack them. Drop between widgets to reorder. Scroll through a stack or hover to pause rotation. In **Layout → Widget stacks**, choose **Stack** on a widget and **Add** on another. Choose **Separate** to undo the grouping.
- Choose **Dock**, **Split**, **Tiles**, **Stack**, or **Matte** in **Layout**. Split keeps the curved greeting centered. In the other layouts, it matches the height and corners of adjacent items.
- Use **Home panel** to set Focus duration. The separate Pomodoro widget shares Home's timer. **Start menu** switches between a grid and list, changes size and placement, and controls shortcuts and recent files.
- Open **AI token usage** for today or the last seven local days. It aggregates recorded input and output from Codex, Claude Code, and Pi JSONL sessions, including cached input. It does not measure billing or account-wide usage. Unrecorded and unavailable sessions cannot be counted. The example screenshots use synthetic data.
- Configure service connections in **Accounts**. Set up calendars, weather, and GitHub in **Weather and feeds**. Meeting pause and low Codex allowance alerts are opt-in.
- To close this copy, use **Quit** on the bar or run `out\TaskFlex.exe --quit`.

## Live wallpapers

Open **Settings → Live wallpapers**. Select **Get Lively** to visit the [Lively Wallpaper releases page](https://github.com/lively-community/lively/releases/latest). TaskFlex checks the usual desktop installation folders. For a custom installation, select **Locate** and choose your installed Lively.exe or the official command utility livelycu.exe for this Settings session.

1. Select **Browse** to choose a local MP4, WebM, MKV or MOV file. Choose **Primary display** or a monitor number from Lively’s control panel.
2. Select **Apply** to send the file to Lively for import. Check playback in Lively, which handles codecs, battery behavior, full-screen rules and playback after TaskFlex closes.
3. **Pause** and **Resume** affect all Lively wallpapers. To close one wallpaper, choose a numbered monitor and select **Remove**. This leaves the video file intact.

On Windows 11, choose **Appearance → Background → Live** and enable **Keep glass in motion** to keep the bar’s blur live over moving content. Windows transparency must be enabled. This option is off by default to reduce GPU use. Solid and Wallpaper backgrounds keep their existing behavior.

TaskFlex uses [Lively’s command interface](https://github.com/lively-community/lively/wiki/Command-Line-Controls). Lively is optional and installed separately. TaskFlex does not install a service, save your video path or request playback on startup.

## What stays separate

TaskFlex uses its own local profile and startup registration. On a normal launch with no current configuration, it imports supported layout preferences from TaskFlex 1.0.1. When there is no current connections vault, the widget provider imports available previous connections under the same Windows account. For an existing profile, use **About TaskFlex → Restore previous layout** and **Accounts → Import previous accounts**. These options appear when the previous files are present. Layout import saves the original configuration in `before-layout-import.toml`. Existing connections take priority, and the previous files stay in place. Some services may require signing in again. Disposable test and portable profiles skip import.

Local token counters read session logs when the widget is visible or pinned. Only aggregate counts are passed to the UI. Provider fields use Windows DPAPI. Separate Codex profiles use their own local CLI sign-in files. The shell stores other settings, including calendar URLs, in the local TOML file. Keep that folder private. Optional online features contact their providers. For Google OAuth, supply a desktop-client configuration as `out\widgets\google-desktop.json`.

Use `--try` to test the shell alongside Windows without changing global shortcuts or hiding the Windows taskbar. Quit the test copy before starting normally. `--replace` is equivalent to normal launch. Windows File Explorer and Task Manager are unchanged.

The Windows installer includes the shell, Settings and widget runtime. In **Settings → About TaskFlex**, automatic updates are on by default. The installed app checks stable GitHub releases at startup and every six hours. It verifies the publisher signature before installing and restarting TaskFlex when idle. If your copy of 1.1.0 or 1.1.1 has no update switch, quit TaskFlex and run the revised 1.1.1 installer once.

## Build and verify

Use Windows 11 x64, PowerShell 7, the .NET Framework 4.x WPF compiler, Rust 1.90 or newer with a Windows linker, and 64-bit Python 3.12 with pip. Run these commands from the directory containing `Cargo.toml`. In a Git checkout that directory is `app`. In the source ZIP it is the extracted project folder.

The build script detects the stable GNU Rust toolchain and MSYS2 UCRT64 under `C:\msys64`. To use that toolchain for both builds and tests, install GCC and binutils in UCRT64 and run the following in your PowerShell session.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-gnu'
$env:Path = "C:\msys64\ucrt64\bin;$env:Path"
```

Build the shell and Settings, then run the Rust and Python tests.

```powershell
.\build.ps1
cargo test --locked --profile fast --workspace
python -B -m unittest discover -s widgets -v
```

For local development the widgets can use Python on PATH. Install `requests`, `pywin32` and `google-auth-oauthlib` in that interpreter for the corresponding integrations. The other widget libraries are in `widgets/packages`. To bundle the pinned Python runtime, choose a new output directory and run the following once per clean build.

```powershell
python -B runtime/runtime.py output/setup-runtime
.\build.ps1 -RuntimePath .\output\setup-runtime
```

### Optional desktop checks

Run these on an interactive Windows desktop. Close any other TaskFlex sessions before running live tests.

```powershell
.\build.ps1 -SkipRust -Destination target\settings-test
python -B verify-settings.py
.\verify-live-wallpaper.ps1
.\verify-live.ps1
.\verify-live.ps1 -Motion
.\verify-live.ps1 -Guide
```

The tests save screenshots locally in `evidence`. To render a sample widget, run `out\TaskFlex.exe --render widget-tokens sample.png`. The live verification script uses a fresh profile in `target`, captures a small section of the bar, checks changes made through a test build of Settings, and verifies saved state across a restart. It compares Windows taskbar state before and after the session. Keep local test directories private.

## Test Windows Setup

With Inno Setup 6 and the embedded runtime ready, build a test installer. Adjust the compiler path for your installation.

```powershell
.\installer\pack.ps1 -Compiler "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" -RuntimePath .\output\setup-runtime -Sandbox
```

The script compiles the widget modules, verifies the provider, and creates a test installer with a temporary signature under `target`. The standard build needs only the public verification key in `installer/update-public.xml`. The private TaskFlex release key stays with the publisher.

To test the update path in a separate PowerShell process, run installer/verify-upgrade.ps1 with -Work pointing to that sandbox installer directory and -Previous pointing to a local copy of the TaskFlex 1.0.1 development files. The old client verifies the test signature and passes control to Setup. The new shell restarts in fixture mode. Legacy preferences and account files remain in place without migration.

Omitting -Sandbox builds a standard installer that targets the current Windows account. Use --preview on the installer to capture the setup screens without installing. By default the installer has no detached release signature. Packaging and signing do not publish files.

## Licensing

TaskFlex 1.1.1 is free software under the [GNU General Public License, version 3 only](LICENSE). You may use, study, modify and redistribute the program under those terms. TaskFlex comes without warranty to the extent permitted by law.

Copyright © 2026 TaskFlex contributors for the TaskFlex additions and modifications. [Credits and modification dates](NOTICE.txt) identify the original authors and the changes in this version. The bundled libraries retain their respective licenses. See [Rust dependency notices](licenses/RUST-LICENSES.txt), [widget notices](widgets/THIRD-PARTY-NOTICES.txt) and [runtime licenses](licenses/RUNTIME-LICENSES.txt).
