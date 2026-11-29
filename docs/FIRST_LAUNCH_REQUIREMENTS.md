# Implementation update November 29 2026

First-run installation and optional host-package prompts are now implemented in src/setup.rs and packaging/AppRun. The following text is the earlier design checklist, retained as historical context; its statements that setup is not implemented are superseded. Current behavior and remaining validation limits are in TECHNICAL_INSTALLATION.md.

# First launch packaging follow-up

Reviewed November 29, 2026. Current AppRun prepares caches and launches LCARS; it does not install host software or present dependency prompts. The user-facing guide describes that current behavior.

1. Keep Rust/Cargo/development headers out of end-user prerequisites. Bundle GTK and dependent user-space libraries through the existing explicit dependency closure.
2. Audit all current helpers, not only the original allowlist. In particular, pactl and gnome-control-center are referenced by November settings code but absent from the copied command list. Prefer bundling a compatible pactl client; retain the host audio service. GNOME settings should remain a host application launched with a host-safe environment rather than injected bundled library paths.
3. Detect missing host capabilities before the affected feature is used. Explain the feature and exact packages needed. Offer Install and Continue without this feature. Do not block offline launch for optional settings tools.
4. On a supported mutable Fedora installation, use the system package authorization mechanism for explicit installation. Never ask the application to collect passwords or silently replace network/audio services. Unsupported package managers and Atomic desktops need an actionable help path, not an untested dnf command.
5. Check again after installation; do not record success on a cancelled/failed authorization. Avoid repeated prompts after dismissal while allowing retry. Keep preferences outside the bundle.
6. An AppRun prompt cannot repair an AppImage that fails before mounting. Provide extract-and-run guidance or a separately qualified compatible runtime. Likewise, wrong CPU architecture and an older glibc need another build, not a package-install prompt.
7. Before release, test fresh supported Fedora hosts with missing/present tools, no internet, declined authorization, cancelled install, corrupt download, unavailable service, update replacement and paths containing spaces. Test both target architectures independently. No new AppImage was rebuilt or certified during this guide review.

The desired automatic prompt is a packaging change, not a documentation correction. Do not describe it as implemented until code and clean-host checks exist.
