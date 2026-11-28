<h1 align="center">Sony Imaging Edge Desktop 2026 - Tethering, RAW Processing and Remote Capture on Windows 10/11</h1>

<p align="center"><i>Sony Imaging Edge Desktop 2026 connects Sony Alpha and RX bodies to a Windows workstation over USB or Wi-Fi for live remote shooting, tethered capture review, RAW development and export. This page documents the operating requirements, configuration paths, capture modes, shortcuts and command-line switches that photographers, studio operators and retouchers rely on during a shoot.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Sony Imaging Edge Desktop 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://blessingsite1419.github.io/sony-imaging-edge-desktop-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Imaging Edge Desktop bundles three cooperating applications, Remote, Viewer and Edit, behind a single launcher, and adds a Windows service that brokers camera connections. The sections below cover what each component does and how to configure it.

### What It Does

Remote controls a tether camera's exposure, focus and drive settings from the desktop and streams a live view preview. Viewer indexes captured files into a session catalog for culling and star ratings, and Edit applies Sony's RAW development engine for color, lens correction and tone adjustments before JPEG or TIFF export.

### Who It Is For

Studio and event photographers use it for client-facing tethered capture, while retouchers and archivists use Viewer and Edit for batch RAW development. IT administrators deploying it across a shared workstation pool typically care about the configuration paths and command-line switches documented here.

### What Ships in the Build

The 2026 installer deploys the launcher, Remote, Viewer, Edit, a USB driver package for supported bodies, and the `IEDDesktop.exe` helper used for scripted session control. HEIF and 10-bit output support requires the HEIF extension package on Windows 10.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | Intel Core i5-6xxx / AMD Ryzen 5 1600 | Intel Core i7-10xxx / AMD Ryzen 7 3700X |
| RAM | 8 GB | 16 GB or more for RAW batches |
| GPU / display | DirectX 11 GPU, 1280x800 | Discrete GPU, 1920x1080 calibrated panel |
| Storage | 4 GB free for install, plus session scratch | SSD with 50 GB+ free for RAW session caches |
| Camera link | USB 2.0 with supplied cable | USB 3.0 direct port, or 5 GHz Wi-Fi for wireless tether |

## Key Features

* **Live Remote Shooting** , adjusts shutter, aperture, ISO and white balance from the desktop while streaming the camera's live view at up to 60 fps.
* **Tethered Capture Review** , writes each frame to disk and refreshes the Viewer thumbnail grid within roughly one second of shutter release.
* **Session Cataloging** , groups captures by shoot folder and stores star ratings, color labels and pick flags in the session database.
* **RAW Development** , applies Sony's demosaic engine with lens correction, creative look and dynamic range optimizer profiles.
* **Batch Export** , renders selected RAW files to JPEG, TIFF or HEIF at user-defined size and quality presets.
* **Wireless Tether** , pairs supported bodies over 5 GHz Wi-Fi for cable-free remote shooting at reduced preview rate.
* **Focus and Drive Control** , exposes AF area selection, focus magnifier and continuous drive limits from the Remote panel.
* **Transfer and Backup Rules** , copies originals to a second destination folder immediately after capture for on-set redundancy.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\Sony\ImagingEdgeDesktop\` | Per-user application data, window layout and preview cache |
| `%APPDATA%\Sony\ImagingEdgeDesktop\` | User preferences, Remote panel layout, Viewer catalog index |
| `%PROGRAMDATA%\Sony\ImagingEdgeDesktop\` | Machine-wide camera profiles and shared USB driver configuration |
| `%LOCALAPPDATA%\Sony\ImagingEdgeDesktop\Logs\` | Runtime and connection logs for Remote and Viewer |
| `%USERPROFILE%\Pictures\ImagingEdge\` | Default capture destination and session folder root |
| `%PROGRAMDATA%\Sony\ImagingEdgeDesktop\Sessions\` | Shared session database used by multi-user workstations |

| Setting | Default | Notes |
| --- | --- | --- |
| Update channel | Stable | Switch to Early Access under Help > Update Settings to receive pre-release builds |
| Start with Windows | Off | Registers a tray launcher; useful on dedicated tether workstations |
| Capture destination | `%USERPROFILE%\Pictures\ImagingEdge\` | Change per session to point at a fast scratch SSD |
| Simultaneous backup copy | Off | Enables a second write path for on-set redundancy |
| Log level | Info | Set to Debug when diagnosing USB or Wi-Fi connection drops |
| Live view frame rate | 30 fps | Lower to 15 fps on USB 2.0 links to reduce bandwidth pressure |
| Telemetry and usage data | Off | Toggle under Preferences > Privacy; disabling does not affect camera features |

## Mode Comparison

| Capture Mode | Link | Live View Rate | Typical Latency | When to Pick |
| --- | --- | --- | --- | --- |
| USB Tether (Remote) | USB 3.0 | Up to 60 fps | 80-120 ms | Studio work needing the fastest preview and full drive control |
| USB Tether (Remote) | USB 2.0 | 15-30 fps | 150-250 ms | Legacy bodies or long cable runs through a powered hub |
| Wi-Fi Tether | 5 GHz | 10-30 fps | 200-400 ms | Cable-free staging, overhead or gimbal-mounted bodies |
| Wi-Fi Tether | 2.4 GHz | 5-15 fps | 400-800 ms | Only when 5 GHz is congested; expect dropped frames |
| Card Import (Viewer) | None | N/A | N/A | Post-shoot ingest and culling when no live link is needed |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Trigger shutter in Remote | `Space` |
| Toggle live view on or off | `L` |
| Start or stop video recording | `Ctrl+R` |
| Cycle AF area mode | `F` |
| Focus magnifier toggle | `M` |
| Apply star rating 1 to 5 in Viewer | `1` through `5` |
| Clear rating on selected files | `0` |
| Flag selected files as picked | `P` |
| Open selected RAW in Edit | `Ctrl+E` |
| Export selected files | `Ctrl+Shift+E` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--session` | `<path>` | Opens or creates a session folder at the given path |
| `--app` | `remote\|viewer\|edit` | Launches a specific component instead of the launcher |
| `--capture` | `<count>` | Triggers the given number of frames from a connected body |
| `--import` | `<folder>` | Ingests a card or folder into the current Viewer catalog |
| `--export` | `<preset>` | Runs batch export with a saved output preset |
| `--nolog` | none | Suppresses log file creation for the session |
| `--loglevel` | `info\|debug\|trace` | Overrides the configured log level at startup |
| `--minimized` | none | Starts the launcher minimized to the system tray |

```bash
IEDDesktop.exe --app remote --session "D:\Shoots\2026-03-14_Studio" --capture 1 --loglevel debug
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Command completed successfully |
| `2` | Camera not connected or link lost during operation |
| `4` | Session path invalid or not writable |
| `5` | Export preset missing or corrupt |
| `9` | Unhandled application error, see session log |

## Troubleshooting

### Remote Shows "Camera Not Connected" Over USB

The body appears in Windows Device Manager but Remote refuses to open a session.

1. Confirm the camera's USB connection mode is set to PC Remote, not Mass Storage, in the camera menu.
2. Open Device Manager, expand Portable Devices, and verify the Sony camera entry has no warning icon.
3. Run the driver installer from `%PROGRAMDATA%\Sony\ImagingEdgeDesktop\` as administrator to refresh the USB driver.
4. Move the cable to a direct rear-panel USB 3.0 port instead of an unpowered hub.
5. Restart the Imaging Edge Desktop launcher so the connection service re-enumerates the body.

### Live View Freezes After Several Minutes

The preview stream stalls while capture still works, usually on USB 2.0 or congested Wi-Fi.

1. Lower the live view frame rate to 15 fps in Remote preferences.
2. Disable simultaneous backup copy temporarily to rule out disk write stalls.
3. For Wi-Fi tether, switch the body and PC to a 5 GHz network and confirm channel width.
4. Close other applications that hold the camera's DirectShow stream, including conferencing tools.
5. Restart Remote and re-establish the session.

### Viewer Catalog Missing Recent Captures

New frames land on disk but do not appear in the Viewer thumbnail grid.

1. Confirm the capture destination in Remote matches the folder Viewer is watching.
2. Run a manual folder rescan from Viewer's File menu.
3. Check that the session database under `%PROGRAMDATA%\Sony\ImagingEdgeDesktop\Sessions\` is writable by the current user.
4. If the catalog is corrupt, archive it and let Viewer rebuild from the session folder.
5. Verify log level Debug to capture indexer errors on the next ingest.

### Batch Export Fails With Preset Error

Export exits immediately with code 5 after a preset was edited or copied between machines.

1. Recreate the export preset in Edit on the current machine.
2. Confirm the output folder has write permission and free space above the estimated batch size.
3. Check that the selected files are not locked by Viewer or another editor.
4. Re-run the export from the command line with `--loglevel debug` to capture the failing step.

## FAQ

### Can I run two camera bodies in Remote at the same time?

Remote supports one active tether session per instance, but a second instance with `--app remote` can target a different body on a separate USB controller. Wireless bodies each require their own paired session.

### Does Edit write changes back to the original ARW file?

No. Edit stores adjustments in the session catalog and applies them non-destructively at export. Original ARW files remain untouched unless you explicitly overwrite during export.

### Can I migrate a Viewer session to another workstation?

Yes. Copy the session folder and the matching entry from the shared session database, then open it with `--session` on the target machine. Ratings and pick flags travel with the database entry, so copy both together.

## Notes

Sony, Alpha, RX and Imaging Edge are trademarks of Sony Group Corporation. Windows is a trademark of Microsoft Corporation. This page documents configuration and behavior of the 2026 Windows release and is not affiliated with or endorsed by Sony.