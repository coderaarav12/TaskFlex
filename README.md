<p align="center"><img src="images/taskflex.png" alt="TaskFlex logo" width="80"></p>

<h1 align="center">TaskFlex</h1>

<p align="center">A floating taskbar for Windows 11 with a new Start menu, stackable widgets and a place for your open apps.</p>

<p align="center"><a href="https://github.com/coderaarav12/TaskFlex/releases/download/v1.1.1/TaskFlexSetup-1.1.1.exe"><strong>Download 1.1.1 for Windows x64</strong></a> · <a href="https://taskflex.pages.dev/">Interactive tour</a> · <a href="SCREENSHOTS.md">24 screenshots</a> · <a href="https://github.com/coderaarav12/TaskFlex/releases/tag/v1.1.1">Release notes</a> · <a href="#source-code">Source code</a></p>

[![TaskFlex 1.1.0 with a floating taskbar and the AI usage widget](images/preview/social.png)](https://taskflex.pages.dev/)

## Getting started

**Already using 1.1.0 or the original 1.1.1?** If **Settings → About TaskFlex** has no **Automatic updates** switch, quit TaskFlex and run the revised 1.1.1 installer once. Your current settings and accounts stay in place. Upgrading from 1.1.0 shows **What’s new** once.

If you still have files from 1.0.1, choose **Settings → Accounts → Import previous accounts** to add missing connections. Use **About TaskFlex → Restore previous layout** to recover a previous layout. Some services may require signing in again.

1. Quit TaskFlex if it’s running. Download and run **TaskFlexSetup-1.1.1.exe**. TaskFlex uses the companion `.sig` file to verify automatic updates.
2. Choose **Install TaskFlex** and open the app. New users see the setup guide. You can reopen the guide and the changelog from **Settings → About TaskFlex**.
3. Right-click the bar to open Settings. Adjust your layout, icon size, glass finish and keyboard shortcuts. Click the greeting for Focus and background apps.

Choose **Quit** on the bar to restore the Windows taskbar. To try TaskFlex alongside the Windows taskbar, launch it with `--try`. Turn off **Start with Windows** under **Startup and alerts** to disable automatic startup.

### Automatic updates

TaskFlex checks [GitHub Releases](https://github.com/coderaarav12/TaskFlex/releases) at startup and every six hours. Automatic updates are on by default. TaskFlex downloads and verifies signed releases, then installs and restarts when you’re idle with Settings closed. Your PC stays on.

Open **Settings → About TaskFlex** to see your version and last check, turn automatic updates on or off, or select **Check for updates**. When a download is ready, **Install and restart** lets you update immediately.

## Make the bar yours

| Feature | What to try |
| --- | --- |
| Start and apps | Right-click a Start icon and choose **Pin to taskbar** to keep the app visible when closed. |
| Widgets | Drop one widget onto another to stack them. Drop between widgets to reorder. Separate stacks and adjust rotation in **Layout**. |
| Appearance | Pick Glass, Transparent, Brushed metal or Solid. Expand **Customize** to adjust transparency and tint. |
| Floating | Floating turns on automatic hiding. Move the pointer to the screen edge to show the bar. |
| Notifications | Press **Win + N** or click the clock. TaskFlex can hide matching Windows banners when notification access is allowed. |
| AI usage | View local activity for today and the past week. Scroll through connected accounts and reset times in **Plan limits**. |
| Live wallpapers | Install [Lively Wallpaper](https://github.com/lively-community/lively/releases/latest) separately. Choose a video and monitor in **Settings → Live wallpapers**. Pause and resume affect all displays. |

![TaskFlex Settings showing appearance controls](images/preview/glass.png)

## Source code

TaskFlex is independently maintained. The [app directory](app/) contains the [Rust desktop shell](app/crates/), [WPF Settings](app/settings/), [Python widgets](app/widgets/) and [Windows installer](app/installer/).

**[Download the 1.1.1 source ZIP](https://github.com/coderaarav12/TaskFlex/releases/download/v1.1.1/TaskFlex-1.1.1-source.zip)** · [SHA-256 checksum](https://github.com/coderaarav12/TaskFlex/releases/download/v1.1.1/TaskFlex-1.1.1-source.zip.sha256) · [Build and test](app/README.md#build-and-verify) · [Contribute](app/CONTRIBUTING.md)

To build from a checkout, install the [Windows prerequisites](app/README.md#build-and-verify) and run these commands in PowerShell 7.

```powershell
git clone https://github.com/coderaarav12/TaskFlex.git
Set-Location TaskFlex\app
.\build.ps1
```

The build writes to `app\out`. Run `.\out\TaskFlex.exe --try` to preview it alongside the Windows taskbar.

## Privacy and support

Read the [TaskFlex privacy policy](https://taskflex.pages.dev/privacy/) for details on local storage, online services and how to delete your data. For private requests, email [admin@edutechsrm.in](mailto:admin@edutechsrm.in).

The usage widget reads local Codex, Claude Code and Pi session logs. Totals reflect recorded activity on this PC and can differ from provider billing. Optional online features contact their providers. Keep account details, calendar URLs, logs and personal files out of [public bug reports](https://github.com/coderaarav12/TaskFlex/issues). Include your Windows build, TaskFlex version, display scale and steps to reproduce the issue.

## License and credits

TaskFlex 1.1.1 is licensed under the [GNU General Public License, version 3 only](LICENSE.txt). See [credits and modification history](app/NOTICE.txt) and [third-party notices](notices/TaskFlex-1.1.1.txt) for component licenses.

For earlier releases, see the [1.1.0 notices](notices/TaskFlex-1.1.0.txt) or the 1.0.1 [license](notices/TaskFlex-1.0.1-license.txt), [runtime licenses](notices/TaskFlex-1.0.1-runtime-licenses.txt) and [third-party notices](notices/TaskFlex-1.0.1-third-party-notices.txt).

The website uses [Inter](fonts/inter-license.txt) and [Instrument Serif](fonts/instrument-serif-license.txt). Screenshots show 1.1.0 with sample data.
