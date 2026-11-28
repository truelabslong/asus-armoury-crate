<h1 align="center">Asus Armoury Crate - System Control Utility on Windows 10/11</h1>

<p align="center"><i>Asus Armoury Crate is the unified control center for Asus laptops and desktops on Windows 10/11. This page covers the control surfaces it exposes: fan curves, Aura lighting, performance modes, update channels, CLI flags, and the folders where its settings live. Written for admins and power users who tune, script, or troubleshoot the tool rather than just click through it.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ffa500?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Asus Armoury Crate on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://truelabslong.github.io/asus-armoury-crate/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Armoury Crate sits between the Asus ACPI/firmware layer and the user, translating profile selections into WMI and EC calls that the embedded controller acts on. Everything below assumes the current release channel of the app plus the ASUS System Control Interface driver stack.

### What It Does

It centralizes four previously separate control planes: thermal/fan management, Aura Sync lighting, performance operating modes, and driver/firmware update delivery. Each plane writes to a different subsystem but shares one profile model, so switching a mode changes fan behavior, power limits, and occasionally lighting in one action.

### Who It Is For

Laptop owners adjusting fan curves under sustained load, desktop builders syncing Aura devices across a motherboard and peripherals, and IT staff who need a repeatable way to pin a performance mode and update channel across fleets of Asus machines.

### What Ships in the Build

The main app, a background service (`ArmouryCrate.Service`), the Aura lighting service, a user-mode device helper, and a set of sensor/update plugins fetched on first run from Asus servers. Plugin versions are tracked independently of the shell app.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or newer |
| CPU | Intel 6th-gen / AMD Ryzen 2000 | Intel 12th-gen / AMD Ryzen 5000 or newer |
| RAM | 4 GB | 8 GB or more |
| Display | 1280x720 | 1920x1080 |
| Storage | 2 GB free | 4 GB free on system drive |
| Firmware | ASUS System Control Interface v2 | ASUS System Control Interface v3 with latest BIOS |

## Key Features

* **Fan curve editor** , draws per-fan curves across up to eight temperature/percentage points and applies them without a reboot.
* **Aura Sync** , binds lighting effects across motherboard, keyboard, and supported peripherals from a single profile.
* **Performance modes** , switches between Silent, Balanced, Turbo, and Manual profiles that rewrite power and thermal limits.
* **Update center** , enumerates pending driver, BIOS, and app updates with per-item install and rollback.
* **Scenario profiles** , associates a mode and lighting scheme with a launched executable.
* **Sensor dashboard** , polls CPU/GPU temperature, fan RPM, and utilization at a configurable interval.
* **Profile export/import** , serializes device and fan settings to a portable file for other machines of the same model.
* **Resource monitor overlay** , injects a lightweight OSD into running games showing clock, temp, and fan state.

## Configuration

| Path | Purpose |
|---|---|
| `%PROGRAMDATA%\ASUS\ArmouryCrate` | Core service config, device database, plugin manifests |
| `%PROGRAMDATA%\ASUS\AURA` | Aura lighting effect definitions and device bindings |
| `%LOCALAPPDATA%\ASUS\ArmouryCrate` | Per-user cache, sensor history, UI state |
| `%APPDATA%\ASUS\ArmouryCrate` | User profile exports and scenario associations |
| `%PROGRAMDATA%\ASUS\UpdateCenter` | Downloaded update packages and staging area |
| `%PROGRAMDATA%\ASUS\ArmouryCrate\Logs` | Service and plugin log files |

| Setting | Default | Notes |
|---|---|---|
| Startup behavior | Launch at sign-in | Toggle in Settings, General; affects service autostart |
| Update channel | Stable | Switchable to Beta under Update Center, hidden behind advanced toggle |
| Sensor poll interval | 1500 ms | Range 500 to 5000 ms; lower values increase CPU overhead |
| Log level | Info | Set to Debug or Trace for support cases; restart service after |
| Scenario auto-switch | Off | Enables per-app mode changes when profiles are defined |
| OSD overlay | On | Game-time resource monitor; disable to reduce overlay conflicts |
| Telemetry | On | Anonymous usage stats; can be disabled without breaking updates |

## Mode Comparison

| Mode | Fan Behavior | Power Limit | Noise (approx.) | When to Pick |
|---|---|---|---|---|
| Silent | Caps fan RPM near 60% max | Reduced | 32-36 dBA | Office work, battery priority |
| Balanced | Adaptive curve, moderate ramp | Default | 38-42 dBA | Everyday mixed workload |
| Turbo | Aggressive ramp to 100% | Raised | 45-52 dBA | Sustained gaming or rendering |
| Manual | User curve, per-fan | User-defined | Varies | Tuning noise/thermal tradeoff |
| Windows | OS-managed, Crate inactive | OS default | Varies | Troubleshooting profile conflicts |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Toggle Armoury Crate window | `Fn` + `F5` (model dependent) |
| Cycle performance mode | `Fn` + `F6` (model dependent) |
| Toggle Aura lighting on/off | `Fn` + `F4` (model dependent) |
| Open Crate from tray | `Ctrl` + `Alt` + `A` |
| Switch to next profile | `Ctrl` + `Alt` + `Right` |
| Switch to previous profile | `Ctrl` + `Alt` + `Left` |
| Take sensor snapshot to clipboard | `Ctrl` + `Shift` + `S` in dashboard |
| Open log folder | `Ctrl` + `Shift` + `L` in Settings |
| Open update center | `Ctrl` + `U` |
| Reload current profile | `F5` in profile editor |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--mode` | `silent\|balanced\|turbo\|manual` | Applies a performance mode without opening the UI |
| `--fan-curve` | `<file.json>` | Loads a saved fan curve definition |
| `--aura` | `on\|off\|<effect>` | Sets or toggles Aura lighting state |
| `--profile` | `<name>` | Activates a named scenario profile |
| `--update` | `check\|install` | Triggers update check or installs staged packages |
| `--export` | `<path>` | Exports current configuration to a file |
| `--import` | `<path>` | Imports a previously exported configuration |
| `--silent` | none | Runs command without UI prompts (batch/script mode) |

```bash
ArmouryCrate.exe --mode turbo --aura off --update check --silent
```

| Exit Code | Meaning |
|---|---|
| 0 | Command completed successfully |
| 1 | Invalid argument or malformed curve file |
| 2 | Service not running or device unavailable |
| 3 | Update check failed (network or server) |
| 4 | Insufficient privilege for requested mode |

## Troubleshooting

### Fans stuck at a fixed speed after switching modes

The embedded controller retains the last mode written; if the service died mid-write, the EC can latch a stale value.

1. Switch to Windows mode in the app to release EC control.
2. Open Services and restart `ArmouryCrate.Service`.
3. Apply Balanced, let fans settle for 30 seconds, then re-apply the intended mode.
4. If it persists, flash the latest BIOS, which resets EC defaults on reboot.

### Aura lighting does not respond to effects

Aura typically fails when the lighting service loses the USB HID handle after sleep or a driver update.

1. Disable USB selective suspend for the affected hub in Power Options.
2. Restart the Aura service (`ASUS Aura Service`) from Services.
3. Re-detect devices in the Aura tab (Settings, Rescan Devices).
4. Update the lighting plugin from the Update Center plugin list.

### Update Center shows an update but install fails

Staged packages in `%PROGRAMDATA%\ASUS\UpdateCenter` can be corrupted if a prior download was interrupted.

1. Close Armoury Crate and stop its service.
2. Delete the contents of the `UpdateCenter` staging folder.
3. Relaunch and re-trigger the check so packages download fresh.
4. If a BIOS update still fails, disable antivirus real-time scan during install.

### App takes a long time to open or hangs on splash

Plugin loading stalls when a device manifest references a plugin that failed to fetch.

1. Check the log in `%PROGRAMDATA%\ASUS\ArmouryCrate\Logs` for plugin fetch errors.
2. Confirm outbound access to Asus update endpoints (no proxy blocking).
3. Run `--update install` from an elevated prompt to force plugin refresh.
4. As a last resort, reset the app via Settings, General, Reset to Defaults.

## FAQ

### Why does switching to Turbo mode not change my fan speed?

Turbo only raises limits if the power adapter is connected and the thermal policy allows it. On battery, the EC silently clamps Turbo to Balanced thresholds, so the fan curve appears unchanged. Confirm AC power and check the current mode is reported as applied in the dashboard.

### Can I move a fan curve or profile to another Asus machine?

Yes, use `--export` to write a file and `--import` on the target. The curve imports only if the target machine exposes the same fan count and device identifiers; mixed models will reject incompatible curves with exit code 1.

### What is the difference between the Aura plugin and the main app updates?

The main app and Aura lighting are versioned and updated separately. Aura effects and device bindings ship as a plugin under the Aura service, so a failing effect often traces to a stale plugin rather than the app shell. Check both lists in the Update Center.

## Notes

Asus, Armoury Crate, Aura Sync, and Republic of Gamers are trademarks of ASUSTeK Computer Inc. This page documents observed behavior of the Windows build and is not affiliated with or endorsed by Asus. Feature availability, plugin versions, and shortcut bindings vary by model and firmware revision.