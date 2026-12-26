# PINKPEEK

Switch between your desktop resolution and a stretched VALORANT preset with one key. PINKPEEK is a portable Windows x64 app built in Rust. It defaults to **F6** and **1440 × 1080 (4:3)**.

**[Download PINKPEEK 1.1.0 for Windows x64](https://raw.githubusercontent.com/saekq/PINKPEEK/main/downloads/PINKPEEK-v1.1.0-windows-x64.zip)** | [Download the motion preview](https://github.com/saekq/PINKPEEK/raw/refs/heads/main/PINKPEEK-preview.mp4) | [Build from source](BUILD.md)

<p align="center">
  <img src="docs/screen.png" width="552" alt="PINKPEEK showing a 1920 × 1080 desktop and a 1440 × 1080 preset">
</p>

## Get started

1. Extract the ZIP into a folder you can write to. Run **PINKPEEK.exe**. The app requires the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
2. Open **Monitors** and select the display you play on.
3. In VALORANT, choose **Windowed Fullscreen** and set the aspect ratio method to **Fill**. Check full screen scaling in your GPU control panel.
4. Open **Hotkey → Resolution pair**. Check the native and stretched resolutions, then turn on the hotkey. The native preset initially uses your saved Windows desktop mode.
5. Try it in the practice range first. Stay at native resolution through agent selection and loading. Once in the game, press **F6** to stretch. Press **F6** again to return to native.

PINKPEEK works offline. It keeps settings, the WebView2 profile and a session log in the `data` folder next to the executable. It has no account requirement or automatic update check.

## Controls

| Where | What you can do |
| --- | --- |
| Screen | Browse presets with the arrows, select the heart to save a favorite, then click **Apply**. The curved arrow restores your saved Windows mode. |
| All presets | Click the large preset to open the list. Search by size, ratio or Hz with **Ctrl+F**. Use **+** to save a supported size or apply it once. |
| Hotkey | Choose a resolution pair and a shortcut for the selected screen. Stop the hotkey to edit its profile. |
| Monitors | Inspect available modes, open your GPU controls and check monitor device status. |
| Settings | Choose English, Magyar, 日本語 or Русский. Set motion to **Bouncy**, **Quick** or **Off**, change the theme or adjust startup and tray behavior. |

Minimizing keeps the hotkey active. Click the tray icon to reopen PINKPEEK. Use **×** or **Exit** to quit. Stopping a hotkey session or exiting restores the starting mode if PINKPEEK still controls the last resolution change. Use the curved arrow to undo a manual switch outside a session.

## Troubleshooting

### The picture is cropped after switching

Leave **Hotkey → Game focus → Refocus VALORANT** enabled. On each stretch with a detected borderless game window, PINKPEEK briefly brings itself forward, reapplies the resolution and asks Windows to return focus to VALORANT. It checks the game window against the full display in physical pixels and retries if the window is too large or misplaced. If verification fails, it attempts to restore the previous mode.

Windows can decline a focus change. If the HUD is still cropped, increase **Focus delay** from 180 ms. You can also use **Alt+Tab**, select your stretched resolution and click **Reapply**. PINKPEEK can measure the window but cannot inspect the image the game renders inside it.

### A resolution is missing

The GPU driver must list the mode. Open **Monitors → Graphics controls** and add a custom resolution in your GPU software, then refresh **Monitors**. PINKPEEK requests the highest listed progressive refresh rate and can fall back to the driver default.

### Monitor devices

Changing a monitor device is optional and requires administrator approval. **Disabling a device can blank the screen.** If the device is already disabled, leave it alone. A separate recovery process tries to reenable unconfirmed devices after 15 seconds or if PINKPEEK closes. To reverse a confirmed change, use **Monitors → Monitor devices → Enable** or Windows Device Manager.

## Development

The Rust host manages Windows display modes, hotkeys, recovery, storage and the tray. The embedded interface uses HTML, CSS, SVG and JavaScript. PINKPEEK uses Windows APIs without injecting code or editing game memory.

See [BUILD.md](BUILD.md) for build instructions, UI tests and live validation steps. The automated tests exercise window repair with a real Win32 test window. This build still needs verification in a live VALORANT session.

## Credits

[QuickRes by lxzydev](https://github.com/lxzydev/QuickRes) provided the workflow reference and the original preset and key tables. Its [MIT notice](assets/QuickRes-LICENSE.txt) is included in the portable ZIP. Please respect the original author's request to keep modifications free.

The interface uses [Nunito](assets/Nunito-LICENSE.txt) and [M PLUS Rounded 1c](assets/Rounded-JP-LICENSE.txt), with motion inspired by [yui540](https://yui540.com/motions/83).
