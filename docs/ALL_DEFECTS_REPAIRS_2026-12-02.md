# LCARS: completion of reported defects D-01 through D-06

Date: December 2, 2026. Runtime source commit: `c6ec0b0`.

The Programming Lead expanded the earlier repair scope to include all six tickets, with D-04 mandatory. This record supersedes the D-03/D-04/D-05 exclusions in the initial December 2 repair record; that record remains historical evidence. The Testing Lead's original Word report is unchanged.

| Ticket | Repair | Developer verification |
| --- | --- | --- |
| D-01 | Home and Settings share the running system's architecture query instead of a hardcoded ARM64 label. | Architecture labels checked against uname; earlier x86_64 QEMU evidence retained. Existing GTK regression rerun successfully. |
| D-02 | Delete confirmation uses LCARS title controls and an explicit CLOSE button. | CLOSE/CANCEL preserve a disposable file; DELETE removes the fixture. Existing GTK regression rerun successfully with fatal criticals. |
| D-03 / TC-25 | Diagnostics now includes actionable physical/VM/network reconnection instructions and the existing Fedora settings action. No automatic configuration changes. | Controlled unavailable-adapter input verifies no-active-connection heading and recovery instructions; no live adapter disconnected during this check. |
| D-04 / TC-30 | Root shortcut reads C: and explains Linux / in its tooltip. | Actual C: button activation opens / and populates directory entries. |
| D-05 / TC-36, TC-37 | Files shows wrapped, selectable selection properties: type, byte size, octal permissions, local modified timestamp and full path. Selection clearing resets the inspector. | Disposable zero-byte file, mode 640, path/type/timestamp checked against filesystem metadata. Formerly failing full Files/panel lifecycle regression now passes without weakening its assertions. |
| D-06 / TC-31, TC-34 | Retain VolumeMonitor for the Files page's lifetime; refresh on mount add/remove/change and disconnect on destruction. | Monitor lifetime regression and real disposable ext4 loop mount/unmount pass, including hidden-page refresh, focused removal and stable aliases. Latest observed event delays: visible add 0.117 s/remove 0.067 s; hidden add 0.038 s/remove 0.051 s. These are observations, not deadlines. |

## Source checks

- `scripts/verify.sh`: formatting, locked build, strict all-target Clippy, 43 ordinary tests, GTK stylesheet and full focused Files/panel lifecycle regression pass.
- Final ordinary rerun: 18 library and 25 binary tests pass; eight display/media-dependent tests are ignored by the ordinary command. Relevant GTK regressions were explicitly run separately.
- New `gtk_remaining_report_defects` passes; existing architecture/dialog, monitor lifetime and live mount regressions pass under fatal GTK criticals with private configuration and disposable fixtures.
- Evidence: `docs/evidence/all-defects-2026-12-02/`.

## Four replacement AppImages

`scripts/prepare-appimage.sh --everything` completed four of four targets from c6ec0b0: Fedora 42 and Fedora 38 baselines, each for aarch64 and x86_64. Each passed six packaged GUI phases, two installation/update copy checks, six normal shutdowns and runtime dependency checks. Mac export hashes match the receipts.

Mac distribution folder: `/Users/Vontrell/Documents/LCARS-Packages-2026-12-02-All-Defects`. It contains the four images, SHA256SUMS, selection instructions and BuildRecords. The updated SDD is exported separately, outside the build folder, to `/Users/Vontrell/Documents/LCARS-Updated-Documentation-2026-12-02/LCARS Software Design Description.docx`.

SDD version 1.5 documents the repairs, historical failures, current source anchors and verification scope. All 38 final rendered pages were visually reviewed.

## Boundaries

All six reported software tickets have fixes and developer regression evidence. This does not claim an independent rerun of all system-test cases or client acceptance. Touchscreen success is user-reported; the Testing Lead owns official result updates. x86_64 package execution used QEMU on ARM64. Privileged host-package authorization/install was not exercised by the artifact smoke tests. The separate retained media-stream scenario remains unexecuted because no seekable video fixture was supplied and media playback previews remain disconnected from the active UI; this is outside D-01 through D-06. Notification preference switches remain a separately documented limitation. Personal preferences were not bundled or reset, and system certificate trust remains unchanged.
