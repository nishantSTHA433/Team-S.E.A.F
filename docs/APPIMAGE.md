# Build and distribute LCARS AppImages

This is a separate release operation. `cargo run`, RustRover Run, `launch.sh`,
`install.sh` and normal development launch remain separate. AppImages opt into the first-run setup in `src/setup.rs`.

## One command four targets

From the project directory on a Linux builder:

```sh
./scripts/prepare-appimage.sh
# Equivalent: ./scripts/prepare-appimage.sh --everything
```

The default matrix builds Fedora 42 and Fedora 38 containers for both **aarch64 (ARM64)** and **x86_64 (Intel/AMD 64-bit)**. Use `--all` for only the Fedora 42 pair. It compiles the current working source,
including uncommitted source changes, with `cargo build --release --locked` and
this repository's pinned Rust toolchain. This is not a renamed ARM executable
pretending to be an Intel executable. The non-native architecture runs through
QEMU/binfmt. Both builds must pass before the command reports matrix completion.

QEMU's binfmt registration only claims an ELF whose padding bytes 8-15 are zero,
while every AppImage stores its type marker `AI\x02` there. Plain foreign helpers
therefore run under emulation but foreign AppImages (appimagetool, and the image
being validated) are refused with `Exec format error`. `prepare.py` always tries
the real file first; only on that error does it run a private copy with the three
marker bytes cleared, printing a `NOTE:` line when it does. The runtime does not
read the marker, and the published image is never modified.

Builder prerequisites: Linux, Podman, working network access for the Fedora image,
RPMs, Rust/Cargo downloads and AppImage tools, and registered QEMU user-mode binfmt
handlers for the other architecture. This project's UTM Fedora VM already has
Podman and the x86-64 handler. The script does not silently install host packages,
modify binfmt registrations, or require privileged containers. Allow substantial
disk space and time: emulated compilation is slower. Builds run sequentially with
two Cargo jobs to fit the VM. `target/appimage-matrix/ARCH` caches each architecture
independently of normal `target/debug` and `target/release` development outputs.
Rust toolchains and registry downloads are cached in `target/appimage-toolchains`
and `target/appimage-registry`. The containers mount only the project and these
caches. SELinux container labeling is disabled for these specific builder
containers to avoid relabeling existing project/backup files; host SELinux policy
is not disabled or changed.

To deliberately refresh cached Fedora runtime libraries, use:

```sh
LCARS_REFRESH_BUILDER=1 ./scripts/prepare-appimage.sh
```

Normal rebuilds reuse the cached builder; dependencies do not update themselves
inside an already distributed image. Publish a rebuilt file to deliver updates.

The build-only container packages are declared in `packaging/Containerfile`.
They include compilers, GTK development headers, Python, Xvfb, a private test D-Bus daemon, and runtime packages.
Recipients do **not** need those development tools or RustRover.

Output (version comes from `Cargo.toml`):

```text
dist/LCARS-Console-0.1.0-aarch64.AppImage
dist/LCARS-Console-0.1.0-aarch64.AppImage.json
dist/LCARS-Console-0.1.0-x86_64.AppImage
dist/LCARS-Console-0.1.0-x86_64.AppImage.json
```

Distribute the matching `.AppImage`; the adjacent JSON is a build receipt and
checksum/dependency inventory, not required at launch. The filename contains the
version and CPU architecture. A future version produces a separate file. These
are Linux builds; neither runs as a native macOS/Windows application. ARM32,
32-bit x86, RISC-V and other architectures are outside this desktop matrix.

## Older Fedora systems (Fedora 38 baseline)

```sh
./scripts/prepare-appimage.sh --legacy      # Fedora 38 pair only
./scripts/prepare-appimage.sh --everything  # Fedora 42 pair, then Fedora 38 pair
```

`--legacy` runs the same matrix on Fedora 38 containers and produces:

```text
dist/LCARS-Console-0.1.0-fedora38-aarch64.AppImage
dist/LCARS-Console-0.1.0-fedora38-x86_64.AppImage
```

plus matching `.json` receipts. A Fedora 38 build links against glibc 2.37 and
GTK 4.10, so it runs on **Fedora 38 or newer**, including systems the Fedora 42
images reject. It bundles older GTK, GStreamer and TLS libraries than the default
images. Prefer the default images where the recipient runs Fedora 42+, and use
these only when they don't.

Fedora 38 is end-of-life. The builder uses the normal mirror network while it
still serves Fedora 38 and switches to `archives.fedoraproject.org` when it does
not; those archived packages no longer receive security updates. Each baseline
keeps its own Cargo target under `target/appimage-matrix/`, so a binary linked
against a newer glibc is never reused. Releases older than 38 are untested: the
application is developed against GTK 4.10.

## Compatibility and recipient launch

The matrix targets **Fedora Workstation 42 or newer**, on the matching architecture,
with a normal graphical desktop. Fedora 42's glibc baseline is recorded in each
receipt. An ARM64 image does not run on an Intel/AMD Fedora machine, or vice versa,
without separate system emulation. There is no reason to create an identical
AppImage for each Fedora release: each architecture file covers the declared
baseline and later compatible releases. Compatibility on every future release is
not guaranteed merely by building successfully; test each release you advertise.

Copy the file to the recipient's desired application folder, allow execution in
Files → Properties → Permissions, and open it. Or:

```sh
chmod +x LCARS-Console-0.1.0-x86_64.AppImage
./LCARS-Console-0.1.0-x86_64.AppImage
```

If mounting the AppImage is unavailable, the runtime supports:

```sh
./LCARS-Console-0.1.0-x86_64.AppImage --appimage-extract-and-run
```

First launch shows LCARS Console Setup. Choose **Install and open LCARS** to copy
it into the current user's data directory and create a searchable **LCARS Console**
application-menu entry. Existing preferences are preserved. **Open without
installing** runs the current copy. SDKs and GTK development packages are not needed.

If host GNOME settings, pactl or NetworkManager tools are absent, setup offers an
explicit **Install missing components** action on regular Fedora. The recipient
authorizes the fixed package list through polkit; LCARS does not collect passwords.
Unsupported package-management environments receive guidance and may continue.
This check does not configure connections or replace audio/network services.

Installed menu launches use extract-and-run automatically. The initial downloaded
image may still require the extraction fallback above if mounting is unavailable.
Setup cannot run before the OS permits execution or repair an incompatible CPU/glibc.
The menu entry uses a generic icon, with no custom LCARS branding or autostart.

See [client instructions](CLIENT_INSTALLATION.md) and the separate
[technical maintenance guide](TECHNICAL_INSTALLATION.md) for paths, updates, tests,
known limitations and host authorization behavior.

## What travels in the image

- Optimized LCARS executable. Rust crates and the Rust standard-library code used
  by this build are linked into it; there is no separate Rust interpreter or SDK
  to install on the recipient's system.
- GTK4 and its ELF dependency closure, GLib/GIO, graphics/text libraries and TLS
  modules; embedded application stylesheet is already in the Rust executable.
- GTK GStreamer media backend, installed GStreamer runtime plugins and scanner,
  GdkPixbuf image loaders, Oswald font, Adwaita generic icons, sound theme, and
  libcanberra sound backends. Codec availability is the Fedora runtime plugin set,
  not a promise to play every proprietary/unsupported format.
- `curl`, `nmcli`, `ip`, `df`, `ps`, `lsblk`, `timeout`, audio helper and their
  libraries, plus small runtime inspection/cache tools.
- RPM and available Rust crate/toolchain license notices, plus package/version/license inventory under
  `usr/share/lcars/runtime-packages.txt`. Review the project's own licensing and
  third-party redistribution obligations before public distribution. The script
  does not invent a license for the application or relicense dependencies.

Host-owned requirements remain: Linux kernel, glibc/ELF loader at the baseline or
newer, a display server, desktop session/system D-Bus, NetworkManager for live
network state, audio service, system CA trust, filesystem/mounts and native apps.
The bundle neither ships a second OS nor starts/reconfigures those host services.
Network settings opens the host's GNOME Control Center, and native app shortcuts
launch whatever is actually installed there. Those applications are not bundled.
No certificate/trust-store modification is made. Connectivity, sound, external-app
integration and hardware graphics must also be checked on the recipient desktop;
the build's isolated smoke test cannot certify those services.

## Clean first launch and retained settings on replacement

Packaging uses an explicit runtime-file allowlist. It never copies the builder's
HOME, `.config`, saved layouts, drive labels, event logs, media or histories into
the image. In a fresh user account the existing code therefore chooses its default
preferences/layout and starts windowed. It does not erase settings on every launch.

On an account already using LCARS, the existing settings are intentionally reused:

```text
${XDG_CONFIG_HOME:-$HOME/.config}/lcars-desktop/preferences.json
${XDG_CONFIG_HOME:-$HOME/.config}/lcars-desktop/console-layout-v2.json
${XDG_CONFIG_HOME:-$HOME/.config}/lcars-desktop/drive-labels.json
```

Other existing user data/log paths continue to belong to the user, outside the
read-only package. Panel positions/sizes, hidden panels and automatic/manual layout choices are saved
by the existing Arrange **Done** action; **Cancel** intentionally discards previews.
The package does not change that interaction. Playback/jobs and every transient
page field are not saved by the current app.

Versions currently share this application configuration name;
existing schema validation/fallback behavior still applies. No incompatible future
schema migration is promised. A fresh test can set temporary HOME/XDG directories
without deleting the real user's configuration.

Running the builder again replaces the **same version and architecture file in
`dist/` automatically**, after packaging and validation succeed. It stages a new
file on the same filesystem and renames it atomically, so a failed build leaves
the previous AppImage intact. The JSON receipt is then replaced; checksum readers
should verify it against the image (the two files are not one atomic transaction).
An already running instance can finish using the old mounted inode; close and
reopen to use the new build. Configuration is never part of that replacement.

If someone previously copied the image to another directory or computer, replace
that copy with the newly built matching file. The builder does not search disks or
overwrite arbitrary copies. Different versions/architectures coexist. Use the
same app configuration paths to retain that recipient's preferences. An interrupted
matrix may have updated one architecture while retaining the previous other one;
only distribute both after the matrix reports success and check the receipts.

## Native-only build and implementation

```sh
./scripts/prepare-appimage.sh --native
```

This uses the current Linux machine's toolchain/runtime packages and therefore
its glibc baseline. It is useful for development or an independently provisioned
builder; it does **not** cross-compile. The primary distribution workflow is the
Fedora 42 matrix, which makes both architectures with the same baseline.

- `scripts/prepare-appimage.sh`: public explicit command, default matrix.
- `packaging/build-matrix.sh`: per-architecture containers/caches and sequencing.
- `packaging/Containerfile`: reproducible builder recipe (Fedora updates may change
  package versions; the receipt records what actually shipped).
- `packaging/prepare.py`: build, allowlisted AppDir, recursive ELF closure including
  dynamically loaded modules, license inventory, validation, package/atomic publish.
- `packaging/AppRun`: relocatable library/resource paths and per-launch temporary
  plugin/font caches, cleaned on exit. Leaves HOME/XDG settings paths unchanged.
- `packaging/tools.json`: verified SHA-256 pins for both official AppImage builder
  and runtime architectures. Upstream continuous assets can change: a mismatch
  stops the build. Review official releases and update pins deliberately; never
  bypass checksum checking. Cached verified tools live under `target`.
- `packaging/smoke.py`: isolated Xvfb launch, visible window dimensions, clean
  defaults, retained preference/layout fixtures, fatal GTK criticals, no personal session.

The builder checks every packaged ELF dependency against the bundle plus explicit
host glibc exceptions; unresolved/unbundled libraries fail. It extracts the actual
AppImage, runs media/helper checks and launches the actual AppImage using its extract-and-run mode, testing a clean
profile and a saved-settings profile before publishing. This verifies FUSE-free
payload execution; real FUSE mounting and desktop integration need host testing.
No speed test or changes to network configuration are run by packaging checks.

For packaging background, see [AppImage's native-binary guide](https://docs.appimage.org/packaging-guide/from-source/native-binaries.html)
and the official [appimagetool](https://github.com/AppImage/appimagetool) and
[type-2 runtime](https://github.com/AppImage/type2-runtime) projects.
