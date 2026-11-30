# AppImage packaging failure investigation November 29 2026

## Scope and initial result

The first-launch installer release matrix builds Fedora 42 and Fedora 38 for ARM64 and Intel/AMD 64-bit. Both Fedora 42 artifacts passed their bundled-runtime check and all three GUI checks. The first Fedora 38 ARM64 attempt passed the bundled-runtime check, first-run setup window check and default application launch check, but failed the retained-preferences check. No failed artifact was exported as a validated client build. The packager retains the previous artifact until all checks pass.

Initial evidence: target/appimage-logs/fedora38-aarch64.log from the first matrix run on November 29, 2026; the complete matrix log is /tmp/lcars-setup-matrix.log on the development VM. The latter is temporary, not permanent project evidence.

The original failure was:

```text
PACKAGED_GUI_OK first-run-setup: windowed, running, settings preserved
PACKAGED_GUI_OK defaults: windowed, running, settings preserved
AssertionError: Application exited after mapping
```

This occurred in packaging/smoke.py after an application window was found and the test waited two seconds. The process had exited. This alone does not establish a preference corruption, GTK bug, packaging defect, or test synchronization defect. The test used an isolated HOME, X display and D-Bus session, with fatal GTK criticals; no real preferences were changed.

## Diagnostic improvement

The previous assertion discarded the captured application log when this particular late-exit check failed. It has been replaced with an exception that reports the test mode, process return code and captured stdout/stderr. Existing launch/window/persistence assertions and fatal-critical checks remain enabled. A passing rerun alone will not establish a root cause or prove a fix.

The targeted reproduction uses the same Fedora 38 ARM64 builder, cached release binary and packaging procedure. Its output is captured in /tmp/lcars-f38-arm-recheck.log. The improved test failure format is:

```text
retained-preferences: application exited after mapping (<return code>)
<captured application stdout and stderr>
```

This is the diagnostic format, not fabricated observed output.

## Investigation status

The first targeted reproduction passed all three original GUI phases without changing application code. At that point no runtime cause or application fix had been confirmed; the original exit remains distinct from the later diagnosed masthead sizing failure. Record actual enhanced output, any narrowly scoped correction, and subsequent verification here before closing the investigation. Distribution gates remain open for the affected target.

## Expanded installation verification

The subsequent smoke harness now activates the real setup window with XTest keyboard input, checks that the installed image matches its source bytes and is executable, validates its desktop entry, and launches its installed menu wrapper. These checks use a disposable user profile. They do not authorize a host package transaction.

Two harness issues were found while adding this coverage:

1. An initial guard assumed pkexec was absent from the builder. It failed with `AssertionError: Use the non-privileged packaging builder`. Correction: detect whether the optional dependency button is enabled and tab past it to the application installer. The optional package button is never activated by this test.
2. The application copy and executable checks succeeded, but desktop validation failed with `FileNotFoundError: [Errno 2] No such file or directory: desktop-file-validate`. Correction: add desktop-file-utils to packaging/Containerfile. The validator is a builder/test prerequisite, not a new client dependency. The disposable in-progress test containers receive this same prerequisite; the user VM is not modified.

The initial failure log is preserved separately from successful reruns. Expanded final results remain pending and will be recorded after all actual artifact checks finish.

## Confirmed X11 inspection race and correction

The first expanded Fedora 42 ARM64 run passed the real installation and installed-menu phases, then its Python/Xlib test process terminated with:

```text
X Error of failed request: BadDrawable (invalid Pixmap or Window parameter)
Major opcode of failed request: 14 (X_GetGeometry)
Resource id in failed request: 0x400002
```

This output identifies an enumeration race in the test harness: a window listed by XQueryTree may disappear before its title or geometry is queried. It is distinct from the initial application-exit assertion. The harness now handles only BadWindow and BadDrawable while enumerating, skips failed geometry reads, synchronizes X errors, and fails on other errors. Application fatal-critical checking remains enabled. A corrected rerun passed installation, menu launch, default launch and retained-profile launch. The final harness also covers replacing the installed copy and launching it again with byte-identical saved preference/layout fixtures.

These changes improve the test harness; no application crash fix is claimed for the original non-reproduced exit.

## Repeated launch diagnostic and isolation improvement

A subsequent six-phase Fedora 42 ARM64 run passed initial installation, installed-menu, default and retained-profile phases, then exited before mapping the update setup. Captured output included `Fontconfig error: Cannot load default config file: No such file: (null)` and libEGL DRI3 warnings. The output is preserved in evidence/packaging-2026-11-29/repeated-arm42-exit.log. Warnings alone are not proof of a root cause.

Inspection showed all phases shared a single D-Bus application-registration namespace, while cleanup waited only for the outer AppImage runtime. The harness now creates a new session bus for every phase, waits for its owned process group to drain, and kills only lingering members of that owned group. This prevents a previous GTK instance from receiving a later launch and reduces extraction/cache cleanup overlap. Early-exit diagnostics now also include mode and return code. This is a test-isolation improvement; its relationship to the original failure remains a hypothesis until supported by repeatable evidence.


## Normal shutdown and confirmed setup transition defect

The expanded harness originally terminated process groups during cleanup. QEMU produced crash-dump artifacts during those forced terminations; those files were moved into ignored target/qa-crash-evidence rather than treated as application release files. The harness now sends WM_DELETE_WINDOW, requires a normal exit status of zero, and uses forced termination only to clean up an already failed check. Each successful phase emits PACKAGED_SHUTDOWN_OK.

The later Fedora 38 ARM64 installation transition produced a specific fatal GTK critical:

```text
GtkWindowHandle ... minimum height of 44, but minimum height for width of 1048576 is 47.
```

The initial hypothesis was that setup remained alive during display-wide stylesheet installation. The first attempted correction introduced setup::open_console: hold the GTK application alive, destroy the decorated setup window, build the console, then release the hold. Both successful installation and Open without installing use this transition. This attempt passed a host source test but failed the actual Fedora 38 artifact test on November 30. It is not the confirmed repair.

After this correction, cargo test --locked passed 43 ordinary tests with four display/media tests ignored; strict all-target Clippy passed. The explicit gtk_setup_installs regression passed under G_DEBUG=fatal-criticals with Xvfb and a private D-Bus session. All four AppImages must be rebuilt after this source change. Final release outcomes and hashes are recorded in the accompanying release validation evidence, not inferred from older artifacts.


## November 30 diagnosis and verified repair

After restarting the stopped VM, the persistent Fedora 42 logs showed successful six-phase installation checks, but the legacy pair had not completed. Rebuilding Fedora 38 reproduced the critical on both architectures. Destroying setup synchronously, deferring console construction to an idle callback, and changing native titlebar construction did not remove the error. The native-titlebar experiments were reverted. The deferred setup transition remains as a clear lifecycle boundary, not as the claimed root-cause repair.

A temporary widget-tree trace identified the actual failing GtkWindowHandle around the console masthead. The brand and decorative labels inherited wrapping from the general page-label helper. ui::build now explicitly disables wrapping for those two single-line masthead labels. No page layout, navigation, data model or feature workflow changed. Temporary tree logging was removed. GTK fatal-critical checking remains enabled.

The Fedora 38 ARM artifact then passed bundled-runtime validation, first installation, installed-menu launch, default launch, retained-profile launch, replacement, updated-menu launch and all six normal shutdowns. Exact installed-image bytes, desktop syntax, executable permissions and preference/layout preservation passed. Source tests, strict Clippy and the GTK setup regression passed again. Code and harness correction: commit 2539ed6. Final cross-target outcomes and hashes are recorded in release-validation.json after the complete matrix finishes.

The original unexplained exit is not retroactively assigned this root cause. All later failed attempts are retained as investigation evidence. Actual privileged host package transactions and physical x86 hardware remain outside these isolated tests.

## Final release result

November 30: four of four artifacts built and passed all six phases and normal shutdowns. See evidence/release-2026-11-30/release-validation.json and logs. The confirmed correction is masthead wrapping, not the earlier setup-titlebar hypothesis.
