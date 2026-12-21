# Changelog

## 1.0.0 (pre-release, v1.0.0-rc.1)

Test builds for Windows and macOS. Windows installers are unsigned. Mac disk
images contain an ad-hoc signed app without notarization. Back up your session
before upgrading. Physical device and cross-version testing remain incomplete.

- Select files and set file and torrent download priorities.
- Update serde_json to 1.0.157 and url to 2.5.9 for security fixes.
- Limit temporary maintenance exceptions for chrono and pin-utils to the
  reviewed dependency versions, sources and direct consumers.

- Shared Rust/Slint client for Windows x64 and Mac ARM64/Intel.
- Cargo workspace with the desktop package in `apps/desktop`, shared assets and tooling,
  organized documentation, and reserved website/mobile directories.
- Aggregate active-download time remaining in tray/menu-bar menus, with clock icon
  and minute precision; separate checking percentages and double-click details.
- Add torrent file or v1/hybrid magnet metadata, file/destination preview,
  download, pause/resume, seeding and saved-session recovery.
- Safe no-clobber payload storage, durable intent, protected damaged state,
  settings recovery and actionable startup/runtime/shutdown errors.
- Locked dependency checks and memory-duplication fixes.
- Local Mac `.app`/DMG packaging, target-specific notices, checksums and
  artifact manifests; exact macOS 14.0 deployment-floor verification.
- Per-user Windows test-installer implementation with native version/icon
  resources, optional default-app candidacy and data-preserving uninstall design.
- Manual test-package workflow; installer uploads require an explicit input.

Remaining acceptance checks are tracked in [the release checklist](docs/validation/release-checklist.md).
Native AppKit prototypes are separate experiments, not the Slint 1.0 frontend.
