# LCARS Console Technical Installation and Maintenance Guide

This guide covers source development, AppImage release builds, recipient installation and maintenance. The application is a Rust GTK4 program running inside Fedora's existing desktop; it does not replace GNOME, the compositor or the operating system. Client-facing steps are in the separate installation guide.

## Source and development environment

The authoritative development checkout is /home/fedora/RustroverProjects/lcars-desktop in the Fedora VM. Cargo.toml declares dependencies and Rust edition 2021; Cargo.lock pins their resolution. rust-toolchain.toml selects the project's toolchain. Use the checked-in toolchain rather than assuming RustRover supplies Rust or GTK development packages.

Read AGENTS.md and WORK_TRACKER.md before changes. Save an active checkpoint with the exact task and baseline. Preserve existing user edits. Use the configured Git identity and inspect the branch/upstream before committing. Do not replace existing preferences to make a test pass.

RustRover opens this folder as a Cargo project. Fedora needs a compiler/linker, pkg-config and GTK4 development headers. packaging/Containerfile records the build prerequisites and is the authoritative reproducible packaging environment. The application requests GTK APIs through v4_8; the original VM has GTK 4.10.5. Build dependencies are not client prerequisites.

```sh
cargo run
cargo test --locked
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo build --release --locked
```

cargo run remains ordinary development launch. Setup is opted into by AppRun supplying LCARS_APPIMAGE_SOURCE for a real AppImage. Running the raw compiled executable normally does not install a desktop entry.

## Code map

| File | Responsibility |
|---|---|
| src/main.rs | Entry point, speed-check mode, GTK activation and setup routing |
| src/setup.rs | First-run GTK window, user-local copy, menu entry, host-package prompt and tests |
| src/ui.rs | Current sidebar, pages, file actions, settings and notification wiring |
| src/services.rs | Preferences, telemetry, parsers, command helpers and drive labels |
| src/network.rs | NetworkManager events and bounded transfer test |
| src/tools.rs | Calculator, stopwatch, command tool and diagnostic UI |
| src/theme.rs and assets/lcars.gtkcss | Generated/native GTK styling |
| src/console.rs and src/overview.rs | Retained spatial console and compact drawing adapters |
| src/workspace.rs, src/layout.rs and src/attention.rs | Pure state, layout and task-priority models |
| packaging/AppRun | Packaged runtime environment and cache preparation |
| packaging/prepare.py | AppDir dependency closure, artifact generation and validation |
| packaging/build-matrix.sh and Containerfile | Fedora/architecture build environments |
| packaging/smoke.py | Isolated packaged GUI setup and ordinary-launch checks |

The approved November sidebar is the active design. Retained spatial/media helpers do not mean all historical controls are exposed. The full code/design specification describes these boundaries. Source comments link recorded requests and explicitly inferred Claude prompts to docs/REVISION_HISTORY.md; they do not establish sole line authorship.

## First launch control flow

AppImage starts AppRun. AppRun records the original APPIMAGE path in LCARS_APPIMAGE_SOURCE, configures the bundled runtime and launches lcars-desktop. main connects GTK activation to setup::present_if_needed before normal UI construction. Without an existing AppImage source, the ordinary UI opens immediately.

Setup compares the source path with the installed copy and checks for its launcher/menu entry. An installed copy skips setup unless LCARS_FORCE_SETUP is set. LCARS_PORTABLE bypasses setup for explicit portable runs and package GUI verification. It is not necessary for normal clients.

Install and open starts a worker that streams the AppImage into a temporary file beside its destination, synchronizes it, sets execution permission and renames it into place. The launcher and desktop entry are also written through temporary-file replacement. Failure is displayed and Open without installing remains available. This is atomic replacement per file, not a multi-file transaction: interruption can leave a copied application awaiting menu-entry repair. Reopening the downloaded image retries setup.

Once installation succeeds, the running process opens the normal LCARS UI. It is still the process from the source AppImage for that session; future menu launches use the installed copy. Close the running app before replacing it. Existing JSON preferences/layouts are never copied from the developer's machine or deleted by setup.

## Installed files and menu registration

| Location | Purpose |
|---|---|
| $XDG_DATA_HOME/lcars-desktop/application/LCARS.AppImage | Stable installed application copy |
| $XDG_DATA_HOME/lcars-desktop/application/launch.sh | Menu launcher using extract-and-run |
| $XDG_DATA_HOME/applications/org.lcars.Console.desktop | Searchable LCARS Console entry and Setup action |
| $XDG_CONFIG_HOME/lcars-desktop | Existing preference/layout files, retained across replacement |

If unset, data defaults to ~/.local/share and configuration normally to ~/.config. Setup accepts an absolute XDG_DATA_HOME; otherwise it uses the home default. The desktop entry uses a generic system icon and matches org.lcars.Console for application grouping. It creates no privileged /usr installation and no custom branded icon.

The desktop entry's Exec value escapes desktop field codes and special characters. The launcher shell-quotes the installed path. Control characters in install paths are rejected. The installation tests cover spaces, quotes, percent, dollar, backtick, backslash and Unicode. A source file and a desktop entry from an untrusted party remain executable software; setup is not an authenticity verifier.

Menu startup exports APPIMAGE_EXTRACT_AND_RUN=1 to avoid a FUSE dependency. The kernel/glibc, graphics driver, desktop session and audio/network services remain host-owned. Extraction uses temporary disk space at each run; runtime caches are temporary too. A wrong-architecture binary cannot run its own setup, and an older incompatible glibc cannot be repaired by the GTK prompt.

## Host dependencies and authorization

The bundle carries GTK and its dependent libraries, fonts, media helpers and explicit command dependencies. Rust/Cargo and development headers are build-time tools. The current host-component check looks for /usr/bin/gnome-control-center, /usr/bin/pactl and the NetworkManager executable in standard system locations.

If a component is missing, the setup window describes the associated features. Install missing components is enabled only for Fedora, with /usr/bin/dnf and /usr/bin/pkexec present, and without /run/ostree-booted. It invokes pkexec /usr/bin/dnf install -y with only the fixed missing-package allowlist: gnome-control-center, pulseaudio-utils and NetworkManager. The recipient clicks the button and authorizes through the system's polkit agent. LCARS never reads or stores a password.

Package installation runs on a worker so GTK remains responsive. Cancellation/nonzero exit is reported; missing files are checked again after success. Open without installing supports optional-feature deferral. If setup is closed while an authorized package operation is already running, that system operation may continue; do not interrupt a package transaction by killing dnf. Authentication failure or unavailable repositories is not reported as successful setup.

The check establishes tool availability, not service health. No connection profiles are rewritten, no service is forcibly enabled/replaced, and no TLS certificate trust is changed. Atomic desktops and other distributions require administrator-managed host integration. There is no automatic package upgrade on every application launch.

setup::host_command removes AppImage library/plugin/font overrides and supplies standard host PATH and XDG_DATA_DIRS while retaining the desktop/session authorization context. The UI's GNOME settings and pactl calls use this helper so bundled libraries are not injected into host applications. NetworkManager's bundled client and the system D-Bus service remain distinct.

## Build selection and distribution

```sh
scripts/prepare-appimage.sh --everything
scripts/prepare-appimage.sh --all
scripts/prepare-appimage.sh --legacy
scripts/prepare-appimage.sh --native
```

No option and --everything attempt four targets. --all builds the Fedora 42 pair; --legacy builds the Fedora 38 pair. --native uses the build host's own ABI and must not be relabeled as an older baseline. Containers keep separate target caches for every Fedora/architecture combination. Cross-architecture execution needs functioning QEMU/binfmt emulation; a failure must remain a failure, not a renamed native binary.

| Artifact suffix | Processor | Build baseline |
|---|---|---|
| -aarch64.AppImage without fedora38 | ARM64 | Fedora 42, glibc 2.41 |
| -x86_64.AppImage without fedora38 | Intel/AMD 64 bit | Fedora 42, glibc 2.41 |
| -fedora38-aarch64.AppImage | ARM64 | Fedora 38, glibc 2.37 |
| -fedora38-x86_64.AppImage | Intel/AMD 64 bit | Fedora 38, glibc 2.37 |

These values were read from the existing artifact receipts. Check every new adjacent .AppImage.json receipt rather than inferring a baseline from the machine running the packaging command. Its architecture, build_os, glibc_baseline, source commit/working-tree status, package inventory and SHA-256 identify what was built. A newer Fedora generally meets the older glibc baseline, but clean-target acceptance is still required. Fedora 38 is a legacy compatibility build, not an OS-support recommendation.

prepare.py closes ELF dependencies, includes plugin resources and license notices, validates helpers, packages the image with pinned tool hashes, extracts the result and runs GUI smoke checks. Same-version/architecture output is replaced only after checks succeed. Artifacts remain in dist and are excluded from source Git commits. Distribute the .AppImage plus client guide; keep receipts/checksums for release verification. Do not mix a new receipt with an older failed-build output.

Native builds can fail if the development host exposes conflicting libraries with the same SONAME. Use the clean container baseline rather than disabling the conflict check. Failed targets retain previous dist files; their existence does not prove the current source has been rebuilt.

## Validation and known limits

```sh
cargo test --locked setup::tests
G_DEBUG=fatal-criticals GTK_A11Y=none GSK_RENDERER=cairo \
  xvfb-run -a dbus-run-session -- cargo test --locked \
  gtk_setup_installs -- --ignored --test-threads=1
```

The ordinary setup tests exercise copy/replacement, profile preservation, path handling and host-environment isolation. The explicit GTK test uses a disposable account directory, clicks Install and open, validates the desktop entry and confirms an installed launch bypasses setup. It does not install system packages. Packaged smoke runs distinguish the setup window from the ordinary app and check preserved preferences on launch.

Before client rollout, additionally exercise the polkit prompt on a disposable supported Fedora machine: successful install, declined authorization, missing network, unavailable package repositories, package already installed and inactive service. Repeat on each architecture. Do not modify a real client's network service to simulate an error. Build/smoke success is not complete physical touchscreen or full desktop integration certification.

The previously recorded Files lifecycle test still targets a removed metadata adapter. That known failure and the media fixture requirement are separate from setup. Yesterday's two Preferences initializer repairs fix compilation of the tests; they do not make the lifecycle assertion pass. Keep these qualifications in the release record.

## Maintenance update and removal

For application updates, ask users to close LCARS and open the new matching AppImage. It installs to the same user-local path and leaves saved settings intact. The Setup desktop action opens maintenance setup for the installed copy; reopening a download also offers install again. This is manual replacement, not an online auto-updater.

To uninstall manually, close LCARS, remove only its org.lcars.Console.desktop entry and lcars-desktop/application directory under the user's data home. Preferences remain unless the user explicitly chooses to remove the lcars-desktop configuration directory. Do not delete shared system packages merely because LCARS is removed.

When changing setup, update the client guide, this technical guide, tests and WORK_TRACKER together. Review the source diff before committing. Keep separate commits for unrelated test repairs and installation work. Push without force; if upstream moved, reconcile the remote changes before publication. Preserve release logs and source hashes, and publish only artifacts whose validation completed.

## Artifact installation acceptance

The packaged smoke harness exercises six phases on each actual artifact: first-run setup with real install-button activation, installed menu launch, default launch, retained-preference launch, replacement of the installed image, and updated menu launch. It compares installed AppImage bytes, checks execution permission, validates the desktop entry and compares saved preference/layout fixtures byte for byte. XTest input is confined to an isolated Xvfb display and disposable HOME; the optional host-package button is skipped. desktop-file-utils is a builder validation dependency, not a client requirement.

See docs/PACKAGING_FAILURE_2026-11-29.md for the initial legacy launch failure, enhanced diagnostics, test-harness corrections and final verification evidence. Passing these checks does not certify untested physical touch/audio hardware, external network availability or successful administrator authorization on every client system. The design document is named LCARS Software Design Description (SDD).
