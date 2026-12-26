# PINKPEEK

PINKPEEK is a portable Windows x64 app for switching between native and stretched resolutions in VALORANT. Press **F6** once to stretch and again to go back.

**[Download PINKPEEK 1.1.0 for Windows x64](downloads/PINKPEEK-v1.1.0-windows-x64.zip?raw=true)** | [Build from source](BUILD.md)

## True stretched setup for VALORANT

This example uses a **1920 × 1080** display and a **1440 × 1080** preset. The goal is to stretch a 4:3 image across the full panel while keeping the crosshair centered and both edges visible. If your desktop uses a different resolution, use its native size in the steps below.

[Monitor devices](#3-disable-monitor-devices-if-needed) | [Game settings](#4-set-up-valorant) | [F6 setup](#5-set-up-f6) | [Every match](#6-switch-in-the-range-and-in-matches) | [Recovery](#undo-the-changes)

### 1. Select the right display

1. Close VALORANT and save your work. Extract the whole ZIP to a writable folder and run **PINKPEEK.exe**. If the interface cannot open, check that the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) is installed.
2. Open **Hotkey**. If the status says **Listening**, click **Stop hotkey** before changing displays or devices.
3. Go to **Monitors → Display settings**. In Windows, use **Identify** if you have several screens. Note your gaming display's normal resolution and refresh rate. Start at its native resolution.
4. In PINKPEEK, choose the gaming screen under **Monitors → Active display**. Check **Screen → Current resolution**. For this example it should say **1920 × 1080**.

### 2. Configure full screen scaling

Open **Monitors → Graphics controls → Open**, or open the graphics control panel directly. Select the display you play on, note its current settings, apply the setting for its GPU and return to PINKPEEK.

| GPU | Scaling setting |
| --- | --- |
| [NVIDIA](https://www.nvidia.com/content/Control-Panel-Help/vLatest/en-us/mergedProjects/nvdsp/CS_Display_Scaling.htm) | In NVIDIA Control Panel, open **Display → Adjust desktop size and position → Scaling**. Choose **Full-screen** and select **GPU** under **Perform scaling on** if available. |
| [AMD](https://www.amd.com/en/resources/support-articles/faqs/DH3-019.html) | In AMD Software, search for **Display**, enable **GPU Scaling** and choose **Full panel** for **Scaling Mode**. |
| [Intel](https://www.intel.com/content/www/us/en/support/articles/000088182/graphics.html) | In Intel Graphics Command Center, open **Display → Scale** and choose **Stretched** if available. Some displays only offer this option at a lower resolution. Return to native before continuing. |

Click **Monitors → Refresh**. Open **Hotkey → Resolution pair** and check whether **1440 × 1080** is available under **Stretched**. Leave the desktop at native for now.

<details>
<summary>What if 1440 × 1080 is unavailable?</summary>

PINKPEEK can only switch to modes your driver exposes. Choose an available 4:3 alternative such as **1280 × 960**, or register **1440 × 1080** in your graphics software if it supports custom modes.

1. On NVIDIA, open **Change resolution → Customize → Create Custom Resolution**. On AMD, look under **Display → Custom Resolutions**. On Intel, check whether **Display** offers custom resolutions for your panel.
2. Use a refresh rate supported by your display at that resolution. Test the mode with the driver's controls. If the test fails, use a listed mode instead.
3. Return to native, then click **Monitors → Refresh** in PINKPEEK. Check the **Stretched** list again. **Screen → All presets → + → Save preset** only saves a shortcut to an existing mode.

</details>

### 3. Disable monitor devices if needed

The [QuickRes setup](https://github.com/lxzydev/QuickRes#using-it-with-valorant) uses disabled Windows monitor devices. You can try the remaining steps with devices enabled first. If your devices already show **Disabled**, skip to step 4.

> **A device change can blank the screen.** Read the recovery steps first. **Active display** selects the screen for resolution changes. **Disable all** affects every enabled monitor device in the list, including other screens. Leave **Display adapters** and GPU drivers alone.

1. With the hotkey stopped, open **Monitors → Monitor devices**. Note which entries are already disabled so you can restore only the ones you change.
2. For one screen, click **Disable** beside its entry. To follow the full QuickRes procedure across all listed monitors, choose **Disable all** only if you intend to change every enabled entry. If you cannot identify a device, leave it enabled.
3. Read **Disable monitors?**, click **Disable**, then approve the Windows administrator prompt. Cancelling leaves the devices unchanged.
4. When **Keep monitors disabled?** appears, check the picture and mouse on the screens you need. Choose **Keep disabled** within **15 seconds** only if everything is usable. Otherwise choose **Restore now**. If the screen goes black, press nothing and let the timer expire. The helper will try to reenable the devices it just disabled.
5. Click **Refresh** and verify that the intended rows say **Disabled**. Recheck **Active display** and the available resolutions. If your gaming display or preset disappeared, [undo the change](#undo-the-changes).

The timer covers this confirmation only. After **Keep disabled**, closing PINKPEEK or pressing F6 will not reenable those devices. PINKPEEK uses [Windows' temporary device disable option](https://learn.microsoft.com/en-us/windows/win32/api/cfgmgr32/nf-cfgmgr32-cm_disable_devnode), so check device status again after a restart.

### 4. Set up VALORANT

1. Launch the game while Windows is at native resolution. Open **Settings → Video → General**.
2. Select the same monitor you chose in PINKPEEK. Set **Aspect Ratio Method** to **Fill**. If the control is locked, try selecting **Fullscreen** temporarily, apply **Fill** at native resolution, then switch back to **Windowed Fullscreen**.
3. Apply **Windowed Fullscreen** and keep the game at the native desktop size during setup. PINKPEEK handles the switch to 4:3 after loading.
4. Leave the game open. Use **Alt+Tab** to open PINKPEEK and check the bottom of **Hotkey**. Look for **VALORANT** with **Borderless** underneath. If it says **Not detected**, make sure the game is visible on the selected screen, then revisit the Hotkey tab.

### 5. Set up F6

Open **Hotkey**. If necessary, click **Stop hotkey** to unlock the controls. Click the arrows to expand each section.

| Control | Example value |
| --- | --- |
| Shortcut | **F6** or another free key |
| Resolution pair → Native | **1920 × 1080** or your desktop's native size |
| Resolution pair → Stretched | **1440 × 1080** or another supported 4:3 mode |
| Game focus → Refocus VALORANT | **On** |
| Game focus → Focus delay | **180 ms** to start |

Click **Start hotkey**. The status should change to **Listening**. This saves the pair for the selected screen. Starting the hotkey leaves the current resolution alone. You can minimize PINKPEEK while playing.

### 6. Switch in the range and in matches

1. **Start in the practice range.** Stay at native resolution through agent selection and loading. Wait until you can move and see your crosshair and abilities.
2. Face a practice bot and note the shape of the bot and the positions of the HUD elements. With VALORANT focused, press **F6 once**. Wait for the switch to finish. PINKPEEK may briefly appear while it reapplies the resolution and returns focus to the game.
3. Check that the image reaches both sides, the crosshair stays centered, and the minimap and right side of the HUD are fully visible. Compare the bot and scenery from the same spot. A wider menu or HUD alone does not confirm that the game world stretched.
4. Press **F6** again to return to native. Once this works in the range, repeat the same sequence each match. Load in at native, stretch after spawning, and return to native before the next game loads.

PINKPEEK checks the size and position of the game window. VALORANT controls the scene rendered inside it. [Riot has changed 4:3 window behavior before](https://playvalorant.com/en-us/news/game-updates/valorant-patch-notes-9-09/), so the visual result can vary with game and driver versions.

## Troubleshooting

| Symptom | What to try |
| --- | --- |
| Part of the HUD is missing or the crosshair is off center | Press **Alt+Tab** to PINKPEEK. Under **Screen**, select the stretched preset again. If **Current resolution** already matches it, click **Reapply**. Otherwise click **Apply**. Use **Alt+Tab** to return if needed. |
| Cropping comes and goes | Keep **Refocus VALORANT** on. Increase **Focus delay** from **180 ms** to **300 ms** and test several switches in the range. If necessary, try a longer delay up to **600 ms**. |
| Black bars on both sides | Return to native. Check the GPU scaling setting, **Fill** and **Windowed Fullscreen**. Wait until you can move before pressing F6. |
| F6 does nothing | Check for **Listening**, confirm both modes are available and check **Active display**. If another app uses F6, stop the hotkey, choose a different shortcut and start it again. |
| The mode switches back on its own | PINKPEEK attempts to restore the prior mode when window verification fails. Check the selected display, game mode and the driver's supported resolutions. |

## Undo the changes

* **Restore the desktop.** While stretched, press F6 once to return to native, then click **Stop hotkey**. For a manual switch, use the curved **Restore desktop mode** arrow beside **Apply** on **Screen**. Check the resolution and refresh rate in Windows.
* **Restore devices.** With the hotkey stopped, open **Monitors → Monitor devices**. Click **Enable** for each device you disabled, approve the Windows prompt and click **Refresh**. If PINKPEEK shows **Monitor recovery** after an interrupted change, choose **Restore now**.
* **If PINKPEEK is unavailable**, use [Windows Device Manager](https://support.microsoft.com/en-us/windows/hardware/drivers/error-codes-in-device-manager-in-windows). Expand **Monitors**, select the affected monitor and choose **Action → Enable device**. If the screen stays blank after the timer, use another working display if available or restart Windows to clear a temporary disable made by PINKPEEK.
* **Restore scaling.** If you changed your GPU scaling mode or game settings, return them to the values you recorded before setup.

## About PINKPEEK

PINKPEEK works offline and stores preferences, its WebView2 profile and a session log in the local `data` folder. Under **Settings**, choose English, Magyar, 日本語 or Русский, adjust motion or change startup and tray behavior.

The Rust host uses Windows display and window APIs. The executable embeds its interface and assets. See [BUILD.md](BUILD.md) for building, testing and live validation.

[QuickRes by lxzydev](https://github.com/lxzydev/QuickRes) provided the workflow and the original preset and key tables. Please keep modifications free as requested by the original author. The portable ZIP includes the [QuickRes MIT notice](assets/QuickRes-LICENSE.txt) and licenses for [Nunito](assets/Nunito-LICENSE.txt) and [M PLUS Rounded 1c](assets/Rounded-JP-LICENSE.txt).
