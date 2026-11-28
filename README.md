<h1 align="center">Spybot Search Destroy - Anti-Spyware and System Immunization Suite on Windows 10/11</h1>

<p align="center"><i>A malware scanner and removal suite built for Windows 10/11 that targets spyware, adware, trojans, and unwanted toolbars. This page documents the scan engine, immunization database, configuration paths, CLI helper, and troubleshooting flows for administrators and power users who deploy or tune Spybot on managed endpoints.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2b8a3e?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Spybot Search Destroy on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://wojcikjames.github.io/spybot-search-destroy/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#scan-mode-comparison">Scan Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Spybot Search Destroy pairs an on-demand malware scanner with a resident immunization layer that writes restricted entries into the hosts file, browser policy keys, and blocking lists. The build supports scheduled scans, quarantine review, and a CLI helper (`SDScan.exe`) for unattended runs.

### What It Does

The scanner walks registry run keys, browser helper objects, startup folders, and known malware file paths, then matches findings against locally cached signature files. Detected objects can be quarantined, removed, or excluded per-user.

### Who It Is For

Home users performing periodic cleanups, helpdesk admins who script overnight scans across Windows 10/11 fleets, and power users who want direct control over what gets immunized versus what gets removed.

### What Ships in the Build

The installer bundles the GUI scanner, the immunization module, the `SDScan.exe` CLI helper, the signature updater (`SDUpdate.exe`), and a quarantine viewer. No live-protection driver is installed; malware is caught on demand, not on access.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | 1.0 GHz dual-core | 2.0 GHz quad-core |
| RAM | 2 GB | 4 GB or more |
| Display | 1024 x 768 | 1366 x 768 or higher |
| Storage | 350 MB free | 1 GB free (signature history) |
| Privilege | Standard user for scan, admin for removal | Administrator for immunization |

## Key Features

* **Signature Scanner** , matches files, registry keys, and memory regions against the local signature database.
* **Immunization Module** , writes protective entries to the hosts file and browser policy hives to block known malicious domains.
* **Quarantine Store** , encrypts removed objects into an isolated vault so they can be restored if a false positive occurs.
* **Scheduled Scans** , runs unattended scans via Task Scheduler at a configured weekday and time.
* **ActiveX and BHO Auditing** , enumerates browser helper objects and flags unsigned or blacklisted entries.
* **Rootkit Heuristic Pass** , performs a secondary scan over MBR, service keys, and hidden process handles.
* **Signature Updater** , pulls incremental definition files over HTTPS with rollback to the prior snapshot on failure.
* **CLI Helper** , exposes `SDScan.exe` for scripted, headless scanning with structured log output.

## Configuration

### Configuration Files and Folders

| Path | Purpose |
|------|---------|
| `%PROGRAMDATA%\Spybot - Search & Destroy\` | Master configuration, signature cache, and logs |
| `%PROGRAMDATA%\Spybot - Search & Destroy\Configuration.ini` | Core engine and scan options |
| `%PROGRAMDATA%\Spybot - Search & Destroy\Excludes.ini` | Paths and registry keys excluded from scans |
| `%PROGRAMDATA%\Spybot - Search & Destroy\Immunization\Database\` | Immunization database snapshots |
| `%APPDATA%\Spybot - Search & Destroy\Logs\` | Per-user scan and update logs |
| `%LOCALAPPDATA%\Spybot - Search & Destroy\Quarantine\` | Quarantined object vault |

### Key Settings

| Setting | Default | Notes |
|---------|---------|-------|
| `ScanOnStartup` | Off | Runs a quick scan when the GUI launches |
| `AutoUpdateChannel` | Stable | Options: `Stable`, `Beta` |
| `ImmunizationScope` | System + Firefox | Adds Chrome and Edge policy hives when expanded |
| `LogLevel` | Info | Escalate to `Verbose` for support tickets |
| `QuarantineRetentionDays` | 30 | Objects older than this are purged |
| `ScheduledScanTime` | 03:00 daily | Bound to the Task Scheduler entry |
| `SendUsageStats` | Disabled | Anonymous crash and scan-count telemetry |

## Scan Mode Comparison

| Mode | Scan Depth | Avg. Duration (100 GB) | CPU Peak | Best For |
|------|------------|------------------------|----------|----------|
| Quick Scan | Registry, startup, memory | 2 to 4 min | 25% | Daily scheduled runs |
| Full System Scan | All fixed drives and registry | 35 to 60 min | 60% | Weekly deep clean |
| Rootkit Scan | MBR, services, hidden handles | 8 to 12 min | 45% | Post-incident triage |
| File Scan | User-selected paths | Varies | 30% | Verifying a single download |
| Custom Scan | User-defined rule set | Varies | 40% | Helpdesk scripted jobs |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Start scan | `F5` |
| Stop current scan | `Esc` |
| Open settings | `Ctrl` + `,` |
| Open quarantine | `Ctrl` + `Q` |
| Open update dialog | `Ctrl` + `U` |
| Check or uncheck selected item | `Space` |
| Select all listed items | `Ctrl` + `A` |
| Copy selected finding path | `Ctrl` + `C` |
| Export scan report | `Ctrl` + `E` |
| Quick scan from tray | `Ctrl` + `Alt` + `S` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--scan` | `quick` \| `full` \| `rootkit` | Selects the scan profile to run |
| `--path` | `<folder>` | Restricts a file scan to a specific directory |
| `--fix` | `none` \| `quarantine` \| `remove` | Sets remediation action for findings |
| `--update` | none | Triggers signature update before scan |
| `--log` | `<file>` | Writes structured results to the given path |
| `--exclude` | `<pattern>` | Extra exclusion pattern applied to this run |
| `--silent` | none | Suppresses UI dialogs and tray balloons |
| `--task` | none | Binds run to the scheduled Task Scheduler entry |

```bash
SDScan.exe --scan full --fix quarantine --update --log "C:\Logs\sbsd-scan.log" --silent
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Scan completed, no threats found |
| 1 | Scan completed, threats quarantined |
| 2 | Scan completed, threats require manual action |
| 3 | Update failed, scan aborted |
| 4 | Invalid arguments or inaccessible path |

## Troubleshooting

### Immunization reverts after reboot

Protective entries disappear because a security product or group policy is rewriting the hosts file on startup.

1. Open `%PROGRAMDATA%\Spybot - Search & Destroy\Excludes.ini` and confirm the hosts file is not excluded.
2. Disable the competing hosts-file manager (often a VPN or third-party firewall).
3. Re-run immunization, then reboot and verify entries persist.
4. If policy is the cause, request the Group Policy `AllowHostsFileEdits` be enabled for the endpoint.

### Scan stalls on a specific file

The scanner pauses on a locked or heavily compressed file, typically a large archive or a file held by another process.

1. Note the filename in the scan log under `%APPDATA%\Spybot - Search & Destroy\Logs\`.
2. Add the path to `Excludes.ini` and re-run the scan.
3. If the file must be scanned, close the holding application first.
4. Reproduce with `--silent` to confirm the stall is file-specific, not UI-related.

### Signature update fails with HTTPS error

The updater cannot reach the definition server, usually due to TLS inspection or a stale proxy config.

1. Verify the system clock is within 5 minutes of the server.
2. Confirm `AutoUpdateChannel` is set to `Stable` in `Configuration.ini`.
3. Allow `SDUpdate.exe` through any TLS-inspecting proxy or firewall.
4. Retry from the GUI with `Ctrl` + `U`; if it still fails, run `SDUpdate.exe --verbose`.

### Quarantine item cannot be restored

Restoration fails when the original path no longer exists or the vault entry is corrupt.

1. Confirm the original path exists, or recreate the parent folder.
2. Verify the vault folder is not read-only for the current user.
3. Restore as administrator from an elevated instance.
4. If the vault entry is corrupt, retain the encrypted blob and escalate with a log bundle.

## FAQ

### Does Spybot Search Destroy run continuously in the background?

No. The scanner is on-demand, and the immunization layer writes its protective entries only when the GUI or CLI runs an immunization pass. There is no resident driver blocking files on access.

### Can I deploy scans across a domain without the GUI?

Yes. Use `SDScan.exe` with `--scan`, `--fix`, `--log`, and `--silent` from a startup script or Task Scheduler job. Exit codes distinguish clean, quarantined, and manual-action results so scripts can branch reliably.

### Why are some findings shown as "manual only"?

Certain objects sit in system-critical registry hives or reference running processes. The scanner reports them but will not auto-remove them without the `--fix remove` flag and an elevated console.

## Notes

Spybot Search & Destroy is a trademark of Safer-Networking Ltd. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. This page documents observable behavior of the Windows build; refer to the vendor for licensing and support terms.