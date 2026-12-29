<p align="center"><img src="images/taskflex.png" alt="TaskFlex logo" width="88"></p>

<h1 align="center">TaskFlex</h1>

<p align="center">A customizable taskbar for Windows 11 that puts your apps, live widgets and quick controls in one place.</p>

<p align="center"><a href="https://taskflex.pages.dev/">TaskFlex website</a> · <a href="https://github.com/coderaarav12/TaskFlex/releases/latest">Download for Windows</a> · <a href="https://coderaarav12.github.io/TaskFlex/">GitHub Pages mirror</a> · <a href="#getting-started">Getting started</a> · <a href="#license-for-taskflex-101">License</a></p>

[![TaskFlex 1.1.0 browser preview with a floating bar and a sample token chart](images/preview/social.png)](https://taskflex.pages.dev/)

## Preview TaskFlex 1.1.0

[Explore the preview](https://taskflex.pages.dev/#features) or [view the Settings gallery](https://taskflex.pages.dev/#screenshots). Try the floating taskbar, switch between sample accounts under **Plan limits**, and scroll through Start, Home and the welcome guide. The preview uses example data in your browser and leaves Windows untouched.

**1.0.1 remains the current public release.** The 1.1.0 build is private. The installer, update channel and instructions below apply to 1.0.1.

## What you can do in 1.0.1

- **Dock or float.** Reserve space along the top or bottom of your screen, or float the bar over your desktop with optional auto-hide.
- **Stack widgets.** Drag one widget onto another to rotate them vertically in a single slot. Hover to pause.
- **Switch windows.** Hover over an app for window previews, pin frequent apps and launch a new instance when the app supports it.
- **Watch live data.** Keep an eye on battery, memory, network traffic and media. Some widgets require a connected service or a supported device.
- **Compare account limits.** The ChatGPT Usage widget shows remaining Codex limits and reset times for multiple signed-in accounts. Choose a compact summary or an account strip.
- **Set the finish.** Choose a light or dark theme and adjust the taskbar material and transparency separately from flyouts.

## Screenshots of 1.0.1

Select an image below to see it at full size. These captures use a demonstration layout. The accounts and media are examples.

![Floating TaskFlex taskbar with app shortcuts, sample account meters and live widgets](images/taskbar.png)

| Appearance | Widget library |
| --- | --- |
| [![Taskbar finishes and sliders](images/appearance.png)](images/appearance.png) | [![Battery widget search](images/library.png)](images/library.png) |
| **Stack layout** | **Taskbar position** |
| [![Widget stacks on both sides of the taskbar](images/layout.png)](images/layout.png) | [![Taskbar placement settings](images/placement.png)](images/placement.png) |

[Start menu](images/start.png) · [Quick controls](images/quick.png) · [Media](images/media.png) · [Account limits](images/accounts.png) · [Processor](images/cpu.png)

## Getting started

TaskFlex targets Windows 11 on x64 PCs. Download the `TaskFlexSetup-<version>.exe` file from the [latest release](https://github.com/coderaarav12/TaskFlex/releases/latest). The matching `.sig` file is used by the in-app updater.

![TaskFlex setup](images/setup.png)

Run TaskFlex Setup and select **Install TaskFlex**. Open the app from the final screen or the Windows Start menu.

| To do this | Go here |
| --- | --- |
| Open settings | Right-click empty space on the taskbar |
| Add or remove widgets | **Widget library** |
| Rearrange a stack | **Layout** |
| Change size or placement | **Taskbar** |
| Manage connected services | **Accounts** |
| Start at sign-in | **Startup and alerts** |

To go back to the Windows taskbar, choose **Startup and alerts → Quit TaskFlex**. To remove TaskFlex, quit it first and then select **Windows Settings → Apps → Installed apps → TaskFlex → Uninstall**.

## Updates

Open **About TaskFlex** to check for updates. When automatic checks are enabled, TaskFlex checks this repository’s public releases once a day. Select **Install and restart** to have TaskFlex download the update, verify its signature and reopen after installation. You can turn off automatic checks on the same page.

![About TaskFlex showing update controls and license information](images/about.png)

## Privacy

Settings are saved locally. Account and widget integrations depend on the providers you choose. Online widgets contact their providers, and update checks contact GitHub. Disconnect private accounts before sharing your Windows profile. Keep account emails, tokens, personal files and unredacted screenshots out of public issues.

## License for TaskFlex 1.0.1

Copyright © 2026 TaskFlex contributors. All rights reserved.

TaskFlex is proprietary software licensed for personal, noncommercial use. See the [license terms](LICENSE.txt) for limits on copying, modification and redistribution. Separate terms apply to [third-party components](THIRD-PARTY-NOTICES.txt) and the [bundled Python runtime and dependencies](RUNTIME-LICENSES.txt). Product names and trademarks belong to their respective owners.

The website uses [Inter](fonts/inter-license.txt) and [Instrument Serif](fonts/instrument-serif-license.txt) under the SIL Open Font License.
