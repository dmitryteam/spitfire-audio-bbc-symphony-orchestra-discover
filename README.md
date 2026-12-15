<h1 align="center">Spitfire Audio BBC Symphony Orchestra Discover - Orchestral Sample Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Spitfire Audio BBC Symphony Orchestra Discover - orchestral sample library, VST3 plugin, MIDI composing tool, Windows audio software</i></p>

<p align="center"><img src="./assets/cover.png" alt="Spitfire Audio BBC Symphony Orchestra Discover on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ One-Click Setup</h2>
​
<p align="center">
  <a href="https://dmitryteam.github.io/spitfire-audio-bbc-symphony-orchestra-discover/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added an articulation search field to the plugin interface so players can filter staccato, legato, and pizzicato patches without scrolling the full list.
* Fixed a crash that occurred when loading multis with more than 32 simultaneous articulations in the standalone player.
* Improved sample streaming so that first-note latency on cold start dropped noticeably on mechanical drives.
* Removed the legacy 32-bit VST2 wrapper from the installer package; the VST3 build is the only plugin format shipped now.
* Updated the bundled Spitfire Audio app dependency to 3.4.12, which corrects library rescan behavior after drive letter changes.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Articulation search field, cold-start latency fix, VST2 wrapper removed |
| 2025.6 | 2025-06-24 | Multis over 32 articulations fixed, rescan detection, installer cleanup |
| 2025.1 | 2025-01-15 | Disk streaming rewrite, mixer preset recall, memory use reduced |
| 2024.8 | 2024-08-30 | Round-robin sample fix, expression curve editor, plugin scan repair |
| 2024.3 | 2024-03-05 | First Discover build, 34 instruments, VST3 support, mic mix presets |
​
## Core features

* Loads as a VST3 instrument in any Windows DAW that supports VST3, plus a standalone player.
* Samples 34 orchestral instruments across strings, brass, woodwinds, and percussion.
* Provides articulations such as staccato, spiccato, legato, pizzicato, and tremolo per instrument.
* Includes built-in mic mix presets and expression controls for sketching arrangements quickly.
* Offers a unified articulation list with keyboard switching and per-articulation volume trim.
* Ships with a library manager that installs, locates, and repairs sample content on Windows 10 and 11.
* Supports MIDI input from hardware controllers and DAW piano rolls for note entry.

## Migration from previous versions

The 2026.2 major release retires the 32-bit VST2 wrapper, so any project referencing that plugin ID will report a missing plugin until it is reassigned to the VST3 build. The sample content format is unchanged and existing library folders do not need to be re-downloaded. Installer paths for the standalone player moved under the Spitfire Audio program folder, and the old settings file is no longer read at launch.

Keep a backup of your `%APPDATA%\Spitfire Audio\BBCSO Discover` folder before upgrading so articulation favorites and mixer state can be restored. Run the new installer, allow it to rescan your existing library location, then open each affected project and point it at the VST3 version of the plugin. If the library manager does not find your content automatically, use the repair path in the app to reassign the folder.
​
## FAQ

### Can I run the VST3 plugin and the standalone player at the same time?

Yes. They load separate instances of the sample engine, so both can stay open, though each will hold its own memory for loaded articulations.

### Why does the plugin list show a missing entry after upgrading to 2026.2?

Projects saved before 2026.2 point at the retired VST2 wrapper. Reassign those tracks to the VST3 entry in your DAW and save the project.

### Does the library manager need to run after every update?

Only when sample content changes. Point releases such as 2026.2 leave sample content untouched, so the manager can be skipped unless it reports a repair is needed.

### Can I move the sample library to another drive without reinstalling?

Yes. Copy the library folder to the new drive, then use the locate option in the Spitfire Audio app to point at the new path before launching the plugin.

## Notes

BBC Symphony Orchestra Discover is a product of Spitfire Audio Holdings Ltd. VST3 is a trademark of Steinberg Media Technologies GmbH. Windows is a trademark of Microsoft Corporation. Sample content, installer, and licensing are handled by Spitfire Audio and its distribution partners.

<!-- m:3b7f48993a -->

