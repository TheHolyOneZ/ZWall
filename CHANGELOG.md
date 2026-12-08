# Changelog

All notable changes to **ZWall** are listed here. Versions follow [Semantic Versioning](https://semver.org/).

Installers for every version are available on the official website:
**[zsync.eu/zwall](https://zsync.eu/zwall/)**.

---

## [0.1.5] — 2026-12-08

A user reported several problems with portrait screens on KDE Plasma and asked for a way to choose how a picture fills the screen. All of it is fixed or added in this release.

### Fixed
- **A screen turned to portrait got no wallpaper on KDE Plasma.** A user reported this with a rotated 2560 × 1440 screen. ZWall read the screen's size before rotation, so Plasma turned the wallpaper down. Rotated screens now get their wallpaper straight away.
- **Screen changes needed a restart.** Rotating a screen, changing its resolution or scale, or plugging one in or out is now picked up within a couple of seconds on every desktop, not only on Windows.
- **"Plasma didn't accept the wallpaper" with "trailing characters" on one screen.** Plasma can keep a leftover desktop for a screen that isn't connected any more, and ZWall took it for a second desktop on your real screen. Leftover desktops are now skipped.
- **Opening ZWall again did nothing while its window was minimized** on Linux with Wayland. A user reported this too. Starting ZWall from the app menu or choosing *Open* in the tray now brings the window back.
- **The engine log filled up on KDE Plasma.** Every pointer update from KWin was written to `engine.log`, which could grow to tens of megabytes in a few hours. Those lines are gone.
- **On Hyprland, following the mouse and fullscreen detection were off on a rotated screen.**

### Added
- **Size and position for photos and videos.** A user asked for this because a 16:9 video lost most of its width on a portrait screen and its top and bottom on an ultrawide. Three new sliders in the details panel: *Size* goes from the whole picture with black bars, to filling the screen (as before), to twice as close. *Position across* and *Position up / down* pick which part stays in view, or where the picture sits between the bars. Each screen can have its own through the screen picker, double-clicking a slider resets it, and the Stage shows the result. These settings stay on your PC and are not put into shared `.zwall` files.

---

## [0.1.4] — 2026-11-20

### Fixed
- **Windows: displays connected while ZWall was running were not picked up** ([#2](https://github.com/TheHolyOneZ/ZWall/issues/2)). ZWall only read your display list once at start, so a display added later (Spacedesk, GlideX, a docking station, a TV) got no wallpaper, the wallpaper on the other displays could look stretched, and the Windows wallpaper showed through. ZWall now checks the displays every couple of seconds and updates when one is added, removed, moved or resized. No restart needed.
- **Windows: a display that was disconnected stayed in ZWall's list.** It is now removed. If it comes back, it gets its previous wallpaper again.
- **A spanned wallpaper is released when one of its displays goes away**, so the remaining displays don't stay stretched across a missing screen.

---

## [0.1.3] — 2026-10-28

### Fixed
- **Opening a large video library could freeze the PC** ([#1](https://github.com/TheHolyOneZ/ZWall/issues/1)). ZWall made the thumbnails, lengths and resolutions for every video at the same time, so 100 videos meant about 300 ffmpeg or mpv processes at once. On Windows this could hang the whole system, and in one report a monitor dropped out until the work was done. Now at most two run at a time, at lower priority on Windows, while the rest wait their turn.
- **Video length and resolution were worked out again on every start.** Since 0.1.2 that meant two mpv runs per video each time the app opened, even though the thumbnails were already saved. They are now saved next to the thumbnails, so a video is only looked at once. Opening a library you've seen before starts no extra programs at all.
- **Saved thumbnails show up right away** instead of waiting behind videos that still need one.

---

## [0.1.2] — 2026-10-26

### Fixed
- **Windows: imported videos showed only a placeholder and their title instead of a thumbnail** ([#1](https://github.com/TheHolyOneZ/ZWall/issues/1)). Video previews were made with ffmpeg, which the Windows installer doesn't include, so on most PCs the preview was never created. When ffmpeg isn't there, ZWall now takes a still frame with the mpv that ships with the installer. This works for local drives, mapped drives and network paths (NAS). With ffmpeg installed you still get the moving preview.
- **Windows: imported videos had no length or resolution in their details.** These came from ffprobe, which is part of ffmpeg. They are now read through mpv when ffprobe is missing.
- **Video resolution showed as 0 × 0 with newer ffmpeg versions** (Linux too). Newer ffprobe versions add an extra separator to its output, which ZWall couldn't read.

---

## [0.1.1] — 2026-10-19

### Fixed
- **The wallpaper engine wouldn't start ("The wallpaper engine is asleep" and *Wake it* did nothing).** This affected every 0.1.0 install on Linux and Windows:
  - **Linux (.deb / .rpm):** `/usr/bin/zwall-engine` was installed without the execute permission, so the system refused to run it. The engine is now packaged as an executable.
  - **Windows:** the engine needs the Microsoft Visual C++ runtime (`vcruntime140.dll`, `msvcp140.dll`, …), which isn't on every PC and wasn't in the installer. The installer now ships it next to the engine, so nothing extra has to be installed.
- **KDE Plasma (Wayland): photo depth didn't move on the desktop.** It worked in the app's preview, but on the real desktop the 3D parallax never followed the mouse. On Plasma Wayland the engine had no way to see the pointer. It now gets the pointer position from KWin, so near things move more than far ones on the desktop too.
- **KDE Plasma: "Bring it to life" did nothing on the desktop.** The map that marks sky, water and plants was thrown away when Plasma loaded it (an image stored with transparent pixels), so the wallpaper stayed still. The map is now stored so Plasma reads it correctly; existing maps are rebuilt automatically.
- **Updates reach the desktop right away.** When an update changes ZWall's Plasma wallpaper plugin, the engine now restarts the Plasma desktop once, so the new version is used without logging out. Your panels blink once while this happens.
- **Linux packages list everything the engine needs:** the `.deb` and `.rpm` now also depend on the Wayland EGL, XCB and C++ runtime libraries the engine links against.

### Changed
- **The app starts the engine by itself** when you open it, so you no longer have to press *Wake it*.
- **No more silent failures.** If the engine can't start, *Wake it* and the tray's *Start wallpaper engine* show why, for example "it isn't executable", "a DLL it needs is missing" or the engine's last log line, plus where its log is.
- **The engine keeps a log on Linux too:** `~/.local/share/zwall/engine.log` (Windows: `%LOCALAPPDATA%\ZWall\engine.log`).

### Build
- Every build now installs the finished package and checks that the engine really starts, on both Linux and Windows. It also checks that every DLL the Windows engine needs is part of Windows or ships with it. A broken engine can't be released again.

---

## [0.1.0] — 2026-10-03

First public release.
