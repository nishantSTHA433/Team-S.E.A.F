# LCARS Console Installation Guide

Install LCARS for your Fedora account, then open it from the application menu. You do not need RustRover, Rust, Cargo or GTK development packages.

## Choose your file

Ask the project team for the build matching your computer and Fedora version. Most Intel and AMD laptops/desktops use x86_64. ARM64 Linux devices use aarch64. Your Apple Silicon UTM Fedora 38 VM uses the fedora38-aarch64 file; the AppImage runs inside Fedora, not directly on macOS.

| Fedora version | Processor | Filename ending |
|---|---|---|
| 42 or newer | Intel or AMD 64 bit | -x86_64.AppImage |
| 42 or newer | ARM64 | -aarch64.AppImage |
| 38 through 41 | Intel or AMD 64 bit | -fedora38-x86_64.AppImage |
| 38 through 41 | ARM64 | -fedora38-aarch64.AppImage |

The first two rows mean filenames without fedora38. Compatibility labels describe the build baseline, not a guarantee that every Fedora variant/device has been tested. To check a device, open Terminal and enter uname -m for its processor and cat /etc/fedora-release for its Fedora version. If unsure, send both results to the project team.

## Install and open

1. Copy the supplied .AppImage from USB or your download into your home folder. Copy it off USB before opening it.
2. Right-click the file, choose Properties, and enable Executable as Program or Allow executing file as program. Depending on your file manager, this option may be under Permissions.
3. Open the file. In LCARS Console Setup, use Install missing components if it appears and you want those features. Fedora will ask for administrator authorization; package installation also needs internet. You may continue without optional settings/audio tools.
4. Select Install and open LCARS. Setup copies the app into your account, creates its application-menu entry and opens it. The application itself does not need administrator access.
5. Next time, open Fedora Activities or the application menu, search for LCARS Console, and select it. You no longer need the downloaded copy. Keep that copy until you have confirmed the menu launch works.

LCARS starts windowed. Its fullscreen control or F11 enters fullscreen; Escape leaves fullscreen. EXIT closes the application.

## If opening the file does nothing

For a simple terminal fallback, rename your downloaded copy to LCARS.AppImage and open Terminal in its folder. Run:

```sh
chmod u+x "./LCARS.AppImage"
"./LCARS.AppImage" --appimage-extract-and-run
```

This avoids the FUSE mounting dependency during first launch. Later menu launches use this fallback automatically. It needs temporary disk space and can start more slowly. An initial executable permission step cannot be performed by a file that the operating system has not yet allowed to run.

## Updates and missing features

To update, close LCARS and open the new compatible AppImage. Choose Install and open LCARS again. It replaces the installed copy while retaining saved preferences. Unsaved activity is not carried across an update. You may delete the downloaded copy after verifying the menu entry opens the new version.

Setup offers missing GNOME settings, pactl audio tools and NetworkManager packages on regular Fedora installations with administrator authorization. It does not change network connections or switch audio services. On Fedora Atomic or another unsupported package-management setup, it explains that administrator help is needed; the application can still open. If status is unknown or sound is silent, check Fedora's own network/sound settings.

To retry setup, use the LCARS Console menu entry's Repair or update setup action if your desktop exposes application actions. Alternatively, reopen the downloaded AppImage. For help, send the AppImage filename, Fedora version, processor and exact error message to the project team. Do not send passwords or private files.
