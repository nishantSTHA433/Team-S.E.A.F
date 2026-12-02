# December 2 test-report repair record

Input: Adam Carlow, Team_SEAF_LCARS_Test_Document.docx v1.1, November 30, 2026, Cycle 1 against source build 3962d28. Original SHA256: 5b1b35a580ac567940fa941f9fd067ccefb4674a1f2950e869457b1e65c4c5aa. Original report and its results are preserved; this is a developer repair record, not the Testing Lead's Cycle 2 sign-off.

Source baseline: d908ad1. Repair commit: 12aca5b. User scope: fix applicable failures; known SDD limitations do not count. December 2 clarification: touchscreen tests passed according to Vontrell; official test-document changes belong to the Testing Lead. Do not infer final client acceptance or invent device evidence.

| Ticket | Report cases | Repair/disposition |
| --- | --- | --- |
| D-01 | Found during TC-11/TC-13 | Fixed. services::system_architecture reads uname -m, trims output and falls back to compiled architecture on unavailable/empty output. Home and Settings use it; no ARM64 literal remains in Home. |
| D-02 | Found during TC-07 | Fixed. Delete dialog has a custom LCARS header and explicit CLOSE. CLOSE and CANCEL preserve the file; only DELETE accepts permanent removal. Native GNOME WindowControls are absent from this header. |
| D-06 | TC-31/TC-34 | Fixed. files_page retains VolumeMonitor until the page is destroyed, connects mount-added/removed/changed, and disconnects handlers on destruction. Existing focus clearing, navigation and stable alias persistence are preserved. |
| D-03 | TC-25 | Excluded: SDD read-only diagnostic limitation; no repair/instructions added in this round. |
| D-04 | TC-30 | Excluded: SDD root shortcut SYSTEM / rather than C:; no relabeling in this round. |
| D-05 | TC-36 | Excluded: SDD disconnected selection metadata/preview inspector; no restoration in this round. |

## Reproduction and verification

The new gtk_files_retains_volume_monitor regression first reproduced D-06: a weak reference could not upgrade after files_page returned and its local reference was dropped. GIO's shared monitor is a weak singleton, so connecting signals alone does not keep it alive. Retaining it in the Files page destruction callback repairs the lifetime; signal IDs are held in an Option and taken/disconnected once, releasing captured state. The page stays alive while another Stack child is visible, so hidden-page updates continue.

Initial test-harness issue: creating a GTK ApplicationWindow before registering its Application triggered GTK's startup assertion. Registering the test app corrected the harness and exposed the genuine lost-monitor assertion before the product fix. Another early real-mount test tried to focus a stale button after mount-changed regenerated it; the corrected test focuses the currently displayed drive. These are test corrections, not additional claimed product defects.

Final developer checks on Fedora 38 aarch64, GTK 4.10.5:

- cargo fmt --check and cargo clippy --locked --all-targets -- -D warnings: pass.
- cargo test --locked: 43 pass (18 library, 25 binary), 7 ignored GTK/media tests; ignored does not mean passed.
- GTK stylesheet parsing and gtk_files_retains_volume_monitor explicitly executed under Xvfb/private D-Bus with G_DEBUG=fatal-criticals: pass.
- gtk_report_architecture_and_delete_controls: real Home/Settings labels match uname -m; CLOSE/CANCEL preserve fixture, DELETE removes fixture; no native WindowControls in the custom dialog header. Pass.
- gtk_files_live_mount_add_remove: real disposable 24 MiB ext4 loop-mounted filesystem; visible Files add 0.097 s/remove 0.042 s; hidden Files add 0.033 s/remove 0.100 s. Current drive focused before each unmount; navigation opens correct mount; same alias on remount. Pass. These are observations, not guaranteed deadlines on all devices.
- Temporary mount unmounted. The final regressions use private configuration; the initial monitor-only probe rewrote the default drive-alias file with the existing shared-folder mapping (no loop disk mapping). No personal data was a Delete fixture. Test-only follow-up b9cda5d adds private XDG_CONFIG_HOME to the lifetime test; it changes no packaged runtime code. Fixture cleanup guard also attempts unmount on assertion failure.

Evidence: docs/evidence/test-cycle-2-2026-12-02. The historical metadata-dependent workflow_continuity failure remains documented and excluded; it is not relabeled passed. No full 43-case system retest or privileged dependency transaction is claimed. Official touchscreen/client status and system-test results are owned by the Testing Lead/client.

## Repeating targeted regressions

Run each display test in a separate process/private D-Bus session with a disposable XDG_CONFIG_HOME (especially the monitor-only test, whose Files constructor loads a directory and drive aliases). For example:

```bash
dbus-run-session -- xvfb-run -a env GSK_RENDERER=cairo G_DEBUG=fatal-criticals cargo test --locked gtk_report_architecture_and_delete_controls -- --ignored --nocapture --test-threads=1
```

For the actual mount test, create a disposable ext4 image and an empty mount directory, set absolute LCARS_TEST_MOUNT_IMAGE and LCARS_TEST_MOUNT_POINT, and run gtk_files_live_mount_add_remove with the same test flags. The ignored test requires already-authorized sudo -n mount/umount; never point it at a real user filesystem. It rejects an already-mounted target. The host needs mkfs.ext4/loop support. It performs two mount/unmount cycles and cleans up on failure.

## Documentation consistency

SDD 1.4 corrects Programming Lead to Vontrell Jefferson and GitHub Lead to Nishant Shrestha, matching the explicit user correction and the test report's Programming Lead field. Nishant remains the confirmed implementer of the approved November changes. The same role correction is applied to REVISION_HISTORY.md. SDD source anchors and source hashes are regenerated for the repaired snapshot, and Section 10.2 now distinguishes the previously broken mount ownership from the repaired implementation. Its Section 18.9 maps the Testing Lead's TC identifiers separately from the SDD's pre-existing maintainer TC01–TC05 scenarios.

## Distribution

Rebuild all four AppImages from repair commit 12aca5b with scripts/prepare-appimage.sh --everything. Exact build outcomes/hashes are retained in the new release record; do not infer them from build-script existence. The Fedora 42 and Fedora 38 baseline pairs preserve architecture-specific filenames. x86_64 uses QEMU on this ARM64 build host. AppImages carry no personal configuration; installed settings persist outside the image.
