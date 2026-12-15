<h1 align="center">Gamemaker Enterprise - Game Development Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-dc2626?style=flat" alt="Version 2026"></p>

<p align="center"><i>Gamemaker Enterprise - game development suite, drag and drop scene builder, multi-platform export, asset management</i></p>

<p align="center"><img src="./assets/cover.png" alt="Gamemaker Enterprise on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://yildizalexis.github.io/gamemaker-enterprise/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a scene graph inspector to the Room Editor that lists object instances, layers, and inherited properties in a single dockable panel.
* Fixed a crash when exporting to HTML5 if a sprite atlas exceeded 4096 pixels on either axis.
* Improved incremental build times by roughly 30 percent on projects with more than 200 rooms through a reworked dependency cache.
* Removed the legacy DirectX 9 export target from the Platform Settings dialog; existing projects targeting it are flagged on open.
* Updated the bundled asset pipeline to index audio files faster and to flag duplicate filenames before import.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Scene graph inspector, faster incremental builds, HTML5 export fix |
| 2026.1 | 2026-01-09 | New audio indexing, duplicate asset warnings, DirectX 9 target removal |
| 2025.4.2 | 2025-11-21 | Sprite editor snapping, particle preview fix, refreshed icon set |
| 2025.4.1 | 2025-10-30 | Crash fix on project close, faster texture packing |
| 2025.4 | 2025-10-14 | Multi-platform export profiles, asset browser search filters |

## Core features

* Build scenes with drag and drop placement of objects, tiles, and layers in the Room Editor.
* Export projects to Windows, macOS, Linux, Android, iOS, and HTML5 from the same workspace.
* Manage sprites, audio, fonts, and scripts in the built-in asset browser with search and tag filters.
* Edit object events and scripts in the integrated code editor with autocomplete and inline diagnostics.
* Preview and debug running builds with the built-in profiler and variable watcher.
* Import and pack texture atlases, with per-platform size limits enforced at export time.
* Track project changes with built-in version snapshots and per-asset history.
​
## Migration from previous versions

Version 2026.2 changes the project file layout: rooms and objects now store their properties in the `.gme` container instead of separate `.room` and `.obj` XML files. Opening a 2025.4 project triggers a one-time conversion, and the original files are copied to a `legacy_backup` folder beside the project. The legacy DirectX 9 export target has been removed, so projects that used it must switch to the DirectX 11 or Vulkan target before exporting.

To upgrade, close Gamemaker Enterprise, back up your project folders and the `%APPDATA%\GamemakerEnterprise` settings directory, then run the 2026.2 installer. On first launch, use File > Import Settings to load your previous workspace layout and export profiles from the backup. Converted projects keep their original source files in `legacy_backup` until you delete them.

## FAQ

### Can I open a project created in 2025.4 after installing 2026.2?
Yes. The first open converts the project to the new `.gme` layout and writes the original `.room` and `.obj` files to a `legacy_backup` folder beside the project.
​
### Which export targets are still supported in 2026.2?
Windows, macOS, Linux, Android, iOS, and HTML5 remain supported. The legacy DirectX 9 target was removed and projects that used it must select DirectX 11 or Vulkan.

### Where are workspace settings stored after the upgrade?
Settings remain in `%APPDATA%\GamemakerEnterprise`. Workspace layouts and export profiles can be restored through File > Import Settings from a backup taken before upgrading.
​
### Can I downgrade to 2025.4 after converting a project?
Not directly. Version 2025.4 cannot read the `.gme` container, so restore the files from the `legacy_backup` folder and reinstall 2025.4 if you need to go back.

## Notes

Gamemaker Enterprise is a commercial product of its respective vendor. Windows is a trademark of Microsoft Corporation. Other product names and export platform names mentioned here are trademarks of their respective owners. Feature availability can differ by edition and license tier.

<!-- m:80d7b24975 -->

