# 1 Purpose and document control
LCARS is the S.E.A.F team's Fedora application that presents system information, files, native application access and network tools through an LCARS-inspired interface. This specification explains the program that exists in the inspected source, how its components cooperate, and how that implementation relates to the live business requirements. It is intended for maintainers, the programming and quality assurance leads, the documentation specialist, and the client reviewing delivery.
The current program is a native Rust and GTK4 application running within Fedora. It does not replace the Linux kernel, GNOME compositor, or the desktop session. Its visible navigation now uses an approved permanent sidebar. An older spatial console implementation remains in the source, but its presence must not be confused with a currently exposed user workflow. The code builds and its ordinary tests pass in the recorded run; separate GTK integration and physical-touch acceptance remain qualified in Section 18.
| Control | Value |
| Project | LCARS |
| Team and course | S.E.A.F · COSC 4336 Software Development |
| Specification | Software Design Description (SDD) · version 1.5 · December 2, 2026 |
| Business baseline | Business Requirement Doc.docx · BRD version 1.2 · November 19, 2026 |
| Confirmed delivery date | December 3, 2026, confirmed by Vontrell Jefferson |
| Source baseline | Branch update/latest-batch-2026-11-28, upstream origin/LCARSS |
| Published installer baseline | 3962d288dd43546ba4a32a101059ef025bf9e002, following test commit 704e85f |
| Current source snapshot | Version 1.5 remaining-defect source snapshot following published 48a1b37; exact source hashes accompany this SDD. Repair commit and final AppImage outcomes are recorded in the release evidence. |
| Document purpose | Technical description and verification reference; not a signed release acceptance |
## 1.1 Authority and evidence
The live BRD controls the business requirement IDs and priorities. Vontrell Jefferson's November 28 clarification establishes the December 3 deadline and confirms that Nishant Shrestha performed the November changes with team and client approval. The change from a bottom taskbar/spatial home to a sidebar is explicitly confirmed as an official approved redesign. The BRD's older November 22 and December 2 dates are therefore not used as the delivery deadline here.
Executable behavior is described from the inspected source rather than inferred from requirement wording. The source snapshot is preserved in the companion evidence directory. Function anchors refer to the accompanying December 2 snapshot, not to a future GitHub revision. Historical November 28 test results remain explicitly dated. A line number is a navigation aid; the function name is the durable identifier. Local changes mean the upstream commit alone is insufficient to reproduce this exact working tree.
Verification statements refer to named recorded checks. A test that was skipped is not a pass, a startup smoke test is not a full interaction test, and a requirement marked finished in the BRD is not automatically verified by code inspection. Undocumented intermediate fixes are deliberately excluded from the historical account, as requested by Vontrell.
## 1.2 Stakeholders
| Person | Confirmed project role | Relevance to this specification |
| Daniel Morris | Project Sponsor and Client | Approves aesthetic and functional deliverables |
| Samantha Robinette | Team Lead | Reviews the submission and coordinates team delivery |
| Ben Batzner | Business Analyst | Maintains requirements and scope |
| Vontrell Jefferson | Programming Lead | Technical implementation oversight; reviewed November work and reported test repairs |
| Adam Carlow | Quality Assurance Lead | Functional verification and acceptance evidence |
| Sneha Kattel | Documentation Specialist | Organization, consistency, style and grammar |
| Nishant Shrestha | GitHub Lead | Repository coordination; confirmed implementer of the November changes |
The project roles above follow Vontrell Jefferson's explicit December 2 correction. Earlier SDD versions reversed the Programming Lead and GitHub Lead. Role ownership does not change the confirmed attribution of Nishant's November implementation work. Adam Carlow's test report identifies him as Testing Engineer and Vontrell as Programming Lead.
## 1.3 Reading guide
Sections 2 through 5 establish scope, Rust concepts, architecture and startup. Sections 6 through 15 explain the UI, services, persistence, retained spatial design and rendering. Section 16 explains building and distribution. Sections 17 and 18 provide requirements traceability and test evidence. Sections 19 through 21 cover recorded history, remaining review decisions and a source navigation index. The document describes current behavior first and labels retained or proposed behavior explicitly.
# 2 Scope and design constraints
## 2.1 Business purpose
The live BRD requests a unified touch-optimized interface styled after Michael Okuda's LCARS design, excluding Deep Space 9 and the Abrams films. Required business functions include a persistent network indicator and a custom file explorer with familiar drive labels. Additional priorities cover telemetry, native application discovery, offline alerts, diagnostics, selected-file metadata and Open/Delete actions. Speed testing and custom graphics are lower-priority BRD items, although implemented components exist for both.
The product runs on Fedora. The Mac and UTM are development infrastructure: the Mac hosts the VM, and Fedora runs the Linux executable. A Linux AppImage is not a macOS application. Likewise, an ARM64 AppImage does not become an x86_64 application by renaming it. Architecture-specific builds and host compatibility remain real distribution constraints.
## 2.2 Application boundary
LCARS owns its window, widget tree, local settings and application-level workflows. Fedora supplies display composition, input devices, filesystem permissions, native application associations, NetworkManager, D-Bus, audio services and system utilities. Native applications launched by LCARS remain independent programs; LCARS does not embed arbitrary external windows into its panels.
The BRD's phrase “desktop environment” describes the intended experience. The implementation is an ordinary GTK application with desktop registration. It does not implement a window manager, login session, compositor or privileged system service. Opening Fedora settings delegates configuration to that external utility rather than implementing network repair or monitor management inside LCARS.
## 2.3 Persistence and planned schedule terminology
The current code uses JSON configuration files. There is no SQL schema, database server, ORM or database migration framework in the inspected implementation. The BRD schedule's “Database Build” phase must not be read as evidence of a database deliverable. The concrete persistence design is described in Section 12.
The BRD records August 31, 2026 as the project start. Its phase dates are planning records, not proof that each activity occurred on those dates. The confirmed delivery date is December 3, 2026. This specification does not infer individual work hours, completion dates, or unrecorded changes from the planned schedule.
## 2.4 Implementation status vocabulary
“Active” means reachable through the current normal UI or entry point. “Retained” means code exists but is not necessarily exposed through the current shell. “Recorded pass” means a named check passed in the available run. “Acceptance pending” means a business or hardware criterion still requires an explicit demonstration or decision. These distinctions prevent reusable code, successful compilation and client acceptance from being treated as interchangeable.
# 3 Rust concepts for a C plus plus or Python reader
## 3.1 From source to running application
Rust source files end in .rs. The Rust compiler translates them into native machine code, much like compiling C++. Cargo is the project's dependency manager and build driver: it reads Cargo.toml, resolves exact versions through Cargo.lock, invokes the compiler and runs tests. RustRover is the editor and development environment; it is not the application's runtime.
The main binary entry point is src/main.rs. A library entry point, src/lib.rs, exposes reusable model modules for separate compilation and testing. A Rust module resembles a C++ namespace combined with source organization. The mod declaration includes a module in compilation; use brings names into scope. Unlike copying a Python script to another machine, distributing the compiled Linux binary requires compatible machine architecture and native shared libraries.
## 3.2 Data types and method organization
A struct groups fields, like a C++ struct. An impl block attaches methods to a type; it serves a similar purpose to member-function definitions outside a C++ class body. An enum can carry data in each variant, making it closer to a tagged union or std::variant than a list of integer constants. workspace::Event uses this capability to distinguish actions such as Activate(PanelId), Viewport(Size), and Keyboard(Option<Keyboard>).
Option<T> represents either Some(value) or None, much like std::optional. Result<T, E> represents Ok(value) or Err(error). These types make absence and failure explicit. Calling unwrap() on None or Err panics; it is not an ordinary error-return path. The historical GTK lifecycle test failed at such an unwrap after the metadata widget was removed. Restoring the selection-properties source in version 1.5 resolves that assertion; the full focus/workflow regression now passes.
Vec<T> is a growable sequence comparable to std::vector or a typed Python list. String owns UTF-8 text; &str borrows text without owning it. PathBuf owns a filesystem path and avoids assuming that every path is a plain application label. The code often converts paths to display text using lossy conversion, while retaining the path object for filesystem operations.
## 3.3 Ownership and shared state
Rust ownership determines which value is responsible for releasing a resource. Borrowing with &T or &mut T allows access without transferring ownership. The compiler checks many lifetime and aliasing rules before the program runs. This reduces classes of dangling-reference errors, but it does not automatically prove GTK focus handling, external library behavior or business correctness.
Rc<T> is reference-counted shared ownership on one thread. RefCell<T> permits checked mutable borrowing at runtime. Together, Rc<RefCell<Preferences>> lets several GTK callbacks share editable preferences. A conflicting borrow can still panic, so callbacks should keep borrows short and release them before calling code that may re-enter application logic.
Arc<T> provides reference counting usable across threads. AtomicBool is a small thread-safe flag. The speed test shares Arc<AtomicBool> so the UI can request cancellation while a worker supervises curl. This is analogous to sharing a C++ atomic cancellation flag through shared ownership.
## 3.4 Callbacks and threads
A closure is an anonymous function that can capture surrounding values, comparable to a C++ lambda or a Python nested function. connect_clicked registers a closure for later execution. move transfers captured values into that closure; it does not mean the operation runs on another thread.
GTK widgets stay on the GTK main thread. Slow work is often moved to std::thread::spawn, and an mpsc channel carries plain results back. A glib timeout callback polls the receiving side and changes labels or lists on the main thread. This pattern separates data collection from rendering, but several settings callbacks still invoke synchronous commands and can temporarily block the UI.
# 4 Architecture and module boundaries
## 4.1 Runtime structure
The running process has one primary GTK event loop and several task-specific worker threads. The event loop receives clicks, keyboard events, resize notifications, D-Bus updates and timer callbacks. Workers collect telemetry, enumerate directories, run diagnostics or execute transfer tests. Results return through channels; callbacks update existing widgets.
The main architectural path is main.rs → ui::build → pages and shared services. network.rs supplies connectivity subscription and speed testing. services.rs supplies preferences, system sampling, command execution and report parsing. tools.rs constructs calculator, stopwatch, restricted command input and process diagnostics. theme.rs and assets/lcars.gtkcss supply GTK styling; Cairo drawing functions render custom instruments and graphics.
The retained spatial path adds ui::console, overview, layout, attention and workspace. These components are related but not one fully unified state machine. In particular, console::Surface maintains actual GTK-facing state, while workspace::Workspace is a pure model with tests. A maintainer must not assume that every Workspace event is dispatched by the visible sidebar UI.
| Layer | Main source | Responsibility |
| Entry and identity | src/main.rs | CLI branch, GTK application creation and event loop |
| Shell and pages | src/ui.rs | Window, routes, Files, Applications, Network and Settings |
| System services | src/services.rs | Preferences, telemetry, subprocesses and parsers |
| Connectivity | src/network.rs | NetworkManager state and bounded transfer test |
| Utility widgets | src/tools.rs | Calculator, stopwatch, command input and diagnostics |
| Spatial runtime | src/console.rs and src/overview.rs | Retained panel placement, focus, overview drawing and interaction |
| Pure policies | src/workspace.rs, src/layout.rs, src/attention.rs | State transitions, geometry and task demand |
| Visual resources | src/theme.rs and assets/lcars.gtkcss | Shared palette, font, generated and static GTK CSS |
| Distribution | install.sh, launch.sh, packaging and scripts | User install and explicit AppImage build workflow |
| Recipient setup | src/setup.rs | AppImage-only dependency prompt, user-local install, desktop registration and setup-to-console transition |
![Runtime relationships](evidence/architecture.png)
## 4.2 Control flow and data flow
Control flow answers “what action happens next”: a button selects a route, requests a scan or changes a preference. Data flow answers “what information is displayed”: a Snapshot carries CPU and memory values, a directory worker returns FileItem values, and a network callback reports a classified state. The design generally keeps slow data acquisition outside rendering functions.
GTK objects are reference-counted objects behind Rust wrappers. Cloning a widget handle usually obtains another reference to the same widget; it does not duplicate the visible control. This is why closures can update a label created elsewhere. Conversely, reparenting an existing page between containers moves the same widget tree, which is useful for state continuity but requires careful focus handling.
## 4.3 External contracts
/proc files provide Linux guest telemetry. GIO provides application enumeration, default application launch, volumes and desktop notifications. NetworkManager publishes connection state on the system D-Bus. curl performs HTTPS transfer measurements. Fedora utilities provide diagnostics and settings. Missing helpers or services must be handled as feature-specific failures rather than proof that the entire machine is offline or unusable.
No database or remote application backend is required for normal local navigation. Network requests occur for the explicit transfer test and through external services/applications; the online indicator itself consumes NetworkManager's assessment. A Wi-Fi-shaped footer icon is a presentation choice and does not prove that the active network adapter is wireless.
# 5 Startup and Fedora integration
## 5.1 Main entry point
Source anchor: src/main.rs, main. A --speed-check argument takes a headless diagnostic path, runs the transfer test and prints its result or error. Normal startup sets GSK_RENDERER to cairo only when the environment has not already selected a renderer. It constructs gtk::Application with application ID org.lcars.Console and enters app.run(). On activation, setup::present_if_needed first checks whether AppRun supplied a real AppImage source path. If no setup is required, ui::build opens the normal application. Ordinary cargo run does not opt into installation.
The Cairo default is a graphics compatibility choice, especially relevant to the UTM guest. It is not a proof that every cursor or rendering defect has been eliminated. The UI also reasserts the default cursor when the pointer enters the window. Both measures must be tested against the actual compositor and virtual display device when investigating the previously reported cursor corruption.
## 5.2 Window construction
Source anchor: src/ui.rs, build. The builder loads preferences, sets up styling, creates an undecorated application window with a default size of 1080 by 700, constructs the six pages, and connects navigation, telemetry and connectivity. The startup code explicitly resets workspace_mode to false in memory. Thus the saved preference does not currently restore the spatial console on launch.
The application starts windowed and can be made fullscreen. F11 toggles fullscreen; Escape exits fullscreen. The window's EXIT action calls Application::quit to end the application. Fullscreen changes how the application occupies the display; it does not replace the Fedora session or change the screen resolution.
## 5.3 Desktop registration
install.sh builds an optimized release executable and copies it to $HOME/.local/bin/lcars-desktop unless PREFIX changes the install prefix. It writes org.lcars.Console.desktop into the prefix's share/applications directory. The entry names the application “LCARS Console,” launches it with the Cairo renderer and uses the generic utilities-system-monitor icon.
GNOME discovers the desktop entry and associates the application identity with the running window. This is why LCARS can appear as its own application in Activities. The desktop entry is a launcher and metadata file, not the executable itself. Removing it removes convenient discovery; deleting or breaking the executable prevents launch. RustRover is not needed after a compatible binary has been built and installed.
## 5.4 AppImage setup and transition
The AppImage route creates a decorated GTK setup window before the LCARS interface. Setup detects missing host helpers, offers an explicitly authorized package operation on supported Fedora, and provides Install and open LCARS or Open without installing. The detailed installation contracts are in Section 16.
open_console holds the GTK application alive, destroys the setup window, and schedules ui::build on the next main-loop idle before releasing the hold. Both successful installation and portable opening use this transition. The packaged GTK sizing failure was ultimately traced to the console masthead, not setup chrome: its labels inherited wrapping from the general label helper. The brand and decorative masthead labels now explicitly disable wrapping, keeping the draggable header single-line. Setup teardown alone did not fix that failure.
## 5.5 Shutdown and resource lifetimes
Closing the window ends the ordinary application session. Worker channels and callbacks are tied to their owning objects or process lifetime, but the implementation is not a general job scheduler with durable queued jobs. External applications launched through GIO or Command continue under Fedora's normal process rules. Saved preferences are separate from the executable and survive replacing the binary.
# 6 Current user interface and navigation
## 6.1 Approved shell design
The current shell has a permanent left navigation rail with HOME, FILES, NETWORK, APPS, TOOLS and SETTINGS. The rail requests 232 pixels of width and the main navigation buttons request 54 pixels of height. The active route receives a visual marker and arrow. A fullscreen control is also placed in this rail. The footer contains a connectivity icon/button, status text and clock.
This differs from the October reference screenshots, which show a bottom LCARS START strip and multiple compact panels surrounding an emblem. The sidebar redesign is officially approved according to Vontrell's clarification. The earlier screenshots remain historical design evidence, not a literal picture of the inspected November shell.
## 6.2 Page selection
The six logical routes are dashboard, files, network, apps, tools and settings. A GTK Stack controls which page is visible in Desktop mode. Sidebar buttons call a shared navigation closure. Alt plus digits 1 through 6 provides keyboard shortcuts. The footer network button explicitly returns to Desktop mode if necessary and opens the Network page.
The source retains a start_menu constructor and hidden console control logic. The current shell does not append the old Start menu or expose the workspace toggle in Settings. Special arrange and auto-fit routes remain in supporting logic, but the normal visible controls do not provide the earlier arrangement workflow. This is a reachability distinction, not a claim that the underlying functions were deleted.
## 6.3 Responsive behavior
adaptive_row at src/ui.rs changes a container's orientation as its owner's width crosses a threshold. The Home metric layout also changes between columns and rows, with separate thresholds to reduce rapid switching. The hero area responds to a wider breakpoint. These mechanisms reflow content rather than merely scaling a screenshot.
The fixed sidebar consumes useful width on small displays. Scrolled containers provide overflow handling, so the current UI does not guarantee that every value is simultaneously visible without scrolling. The BRD's full touch-operability requirement needs tests on real touch hardware, including text entry and the on-screen keyboard; large buttons alone do not establish it.
## 6.4 Touch interaction contracts
In the current Files page, one click selects a row. Open, Delete and Run are explicit actions in the action rail. The list disables activation on a single click; this does not require a double click for the explicit Open action. The broader earlier requirement that every interaction be single-touch should be checked against all dialogs, entry fields and native application handoffs.
The current page navigation and the retained spatial activation model are different. Event::Activate toggles a focused panel back to Home when repeated. That pure-model behavior must not be attributed to every current sidebar route without an end-to-end test of the actual callbacks.
# 7 Telemetry and system information
## 7.1 Snapshot contract
Source anchors: src/services.rs, Snapshot and monitor; src/ui.rs, build telemetry consumer. Snapshot groups CPU load, memory used and total, uptime, received/transmitted traffic rates, network text, storage text and an error field. It is plain data transferred from the monitoring worker to the GTK thread. console::InstrumentData maintains values and recent history for overview drawing.
CPU, memory and uptime describe the Fedora guest. In UTM, they do not directly report the Mac host's total resources, battery, fans or sensors. A guest provisioned with four gigabytes of memory cannot report the Mac's entire memory as its own capacity. Home and Settings now share services::system_architecture, which reads uname -m and trims its output. Home displays that value in uppercase; Settings preserves the command output spelling. If uname fails or returns no text, the compiled Rust target architecture is used as a fallback. This corrects D-01: Home no longer hardcodes ARM64 on x86_64 systems.
## 7.2 CPU calculation
The worker reads cumulative counters from /proc/stat and compares successive samples. It uses the first eight CPU fields and treats idle plus I/O wait as idle time. Guest counters are not added again. Both counter differences use saturating subtraction. If total tick change is zero, cpu_percent returns 0.0; otherwise it returns 100 × saturating(total change − idle change) / total change, clamped to 0–100. This avoids division by zero and negative busy time when counters reset or are inconsistent.
The first usable reading depends on having a previous sample. A short spike between samples may be missed. The chart is recent sampled history, not a profiler and not a per-process CPU attribution. InstrumentData retains a bounded history of 60 CPU samples rather than an unlimited time series.
## 7.3 Memory uptime storage and traffic
Memory use is MemTotal minus MemAvailable from /proc/meminfo, converted from the reported kilobyte units to bytes. This estimates unavailable memory rather than summing process resident sizes. Uptime comes from /proc/uptime. Storage text is obtained from df. These values have different collection intervals and should not be interpreted as an atomic system-wide snapshot.
Network traffic is calculated from byte-counter differences in /proc/net/dev over elapsed time. Loopback is excluded. Summing all remaining interfaces can double-count traffic traversing bridges or other virtual interfaces. The rates describe sampled local traffic, whereas the speed test actively transfers a bounded payload to a remote endpoint.
## 7.4 Scheduling and stale data
The worker sleeps approximately one second between iterations, but commands add execution time. Network text is refreshed every five iterations and storage every fifteen. The UI polls queued snapshots on a 250 millisecond timer. Consequently, the design is periodic monitoring, not a guaranteed one-second real-time deadline.
The UI tracks sample age and reports stale telemetry after a twenty-second threshold. A stale value should not silently be presented as current. Error fields and displayed failure text provide diagnostic feedback, but a complete operational logging and historical telemetry database is outside the current implementation.
# 8 Connectivity and notification behavior
## 8.1 Event subscription
Source anchor: src/network.rs, subscribe. The function creates an asynchronous system-bus proxy for NetworkManager. It reads cached State and Connectivity properties, reacts to property changes, and watches service-owner changes. The callback receives a human-readable classification. Failure to obtain a proxy or loss of the service owner produces UNKNOWN.
The periodic lifetime callback retains the proxy; it is not an independent Internet probe. NetworkManager's configuration determines how it judges Internet connectivity. Therefore ONLINE means the service reports full connectivity, not that LCARS independently contacted every destination the user may need.
| Input condition | Displayed classification | Meaning |
| State 0 | UNKNOWN | State unavailable or unknown |
| State 10, 20 or 30 | OFFLINE | Disconnection state overrides stale connectivity information |
| Connectivity 4 after state overrides | ONLINE | NetworkManager reports full connectivity |
| Connectivity 2 after state overrides | CAPTIVE PORTAL | NetworkManager reports a portal |
| Connectivity 3 after state overrides | LIMITED | Connectivity is limited |
| Other combinations | LOCAL / UNVERIFIED | Local connection without confirmed full Internet access |
## 8.2 Notification sequence
In ui::build, the network callback updates the footer text and symbol, Network page status and degraded-state banner. It compares the new classification with the previous one before sending a notification. An initial ONLINE reading is suppressed as a notification; an initial degraded state can notify. Repeated identical states do not repeatedly alert.
Desktop notifications use the same application notification ID, lcars-network. Degraded states use urgent priority and recovery uses normal priority. Reusing an ID allows the desktop notification service to replace a previous notification, subject to its own policies. Fedora notification settings, session availability and user suppression affect whether a banner appears outside the LCARS window.
A connection-change sound is requested through canberra-gtk-play using the dialog-warning event. This happens through a worker and the shared command helper. The sound depends on the helper, sound theme, audio service and output volume. The code's sound preference is consulted; the newer notifications and warning_sounds fields are saved by Settings but are not consulted by this handler.
## 8.3 Event record and limitations
The handler appends network events to $HOME/.local/state/lcars-desktop/network-events.log with a local timestamp. This path does not honor a custom XDG_STATE_HOME. Write errors are ignored, so absence of a log line is not conclusive proof that no event occurred. There is no demonstrated rotation policy in this path.
BR-08 asks for an immediate auditory and visual response when offline. The implementation is event-driven and supplies both mechanisms, but it does not establish a hard latency bound. Sound delivery and real disconnect/reconnect behavior need acceptance evidence on the target Fedora session. Disabling a saved notification preference currently does not suppress these notifications, which should be disclosed or corrected before presenting that setting as functional.
# 9 Diagnostics and speed testing
## 9.1 Local network diagnostics
The Network page offers read-only diagnostics, explicit reconnection instructions and a launcher for Fedora network settings (D-03). No active non-loopback adapter produces a NO ACTIVE CONNECTION / RECOVERY heading. The recovery text explains cable/Wi-Fi checks, enabling a VM network adapter, using FEDORA NETWORK SETTINGS to enable/reconnect networking, and rerunning diagnostics. It also offers guidance for connected-without-Internet cases. These are user-directed recovery steps; LCARS does not silently change network configuration. services::diagnostics obtains adapters, addresses, routes and name-resolution information from system utilities. ui::render_network_findings converts parsed results into display rows. Blocking collection runs in a worker for the primary scan workflow.
This is diagnosis plus delegation. LCARS does not automatically repair DNS, restart an adapter, change routes or modify NetworkManager profiles. BR-09 includes both diagnose and resolve; opening the Fedora settings utility provides a manual resolution route but is not equivalent to an implemented automatic repair engine.
## 9.2 Transfer test contract
Source anchor: src/network.rs, speed_test(cancel, tx). The function returns Result<String, String> and sends progress messages through a channel. It runs latency, download and upload phases against Cloudflare HTTPS endpoints. The download requests 10,000,000 bytes and the upload sends 2,000,000 generated zero bytes. User files are not used as the upload body.
The displayed throughput converts curl's byte-per-second rate into decimal megabits per second by multiplying by eight and dividing by one million. Latency is derived from time_starttransfer and includes connection/TLS/HTTP effects; it is not an ICMP ping measurement. A single bounded connection is a sample of the path at that moment, not certification of maximum ISP capacity.
## 9.3 Cancellation and time bounds
curl receives a five-second connection timeout and a twenty-five-second maximum time. The supervising code checks cancellation while polling, with an additional approximately thirty-second phase bound. Cancellation kills and waits for the child and removes the upload payload in the normal cancellation path. The payload is created with restrictive permissions and a process-specific temporary filename.
Cleanup is not expressed as a complete resource guard around every early failure. A write or spawn failure can therefore require review for temporary-file cleanup. This is a code-review risk, not a recorded leak in the available run. The test should include failure and cancellation cases rather than only a successful transfer.
## 9.4 UI orchestration
tools::speed_panel at src/tools.rs disables Start during a run, exposes Cancel, sets Transfer task demand and launches a worker. A roughly 100 millisecond GTK timer consumes messages and updates progress/result labels. Completion clears the active demand and makes the control available again. The same underlying function supports the --speed-check CLI path.
Cloudflare sees the connection's public IP address. The visible UI describes the payload and endpoint before starting. Packaging must retain a working TLS implementation and the host's legitimate trust configuration; the earlier request to leave Fedora's system trust store unchanged remains outside any packaging workaround.
# 10 File explorer and media code
## 10.1 Directory model and asynchronous listing
Source anchors: src/ui.rs, FileItem, load_directory and files_page. FileItem holds the path, display name, directory flag and supporting details/size fields. load_directory scans in a worker, uses filesystem metadata, caps the loaded set at 2,000 entries and sorts directories before files with case-insensitive name ordering.
A generation token identifies the current directory request. If a user navigates again before an earlier worker finishes, the stale result is discarded instead of replacing the newer directory view. The GTK thread polls the result and rebuilds the list. clear_focus_within clears focus owned by a subtree before its children are removed, reducing invalid-focus references during replacement.
The search field filters the loaded list, not the entire filesystem and not entries beyond the cap. Large-directory pagination or a full search index is not implemented. Home, Up, Back, path entry and explicit Go provide navigation. EXCHANGE is a fixed /mnt/macos shortcut; it is not a portable guarantee that a shared Mac folder is mounted there.
## 10.2 Mounted drive labels
GIO VolumeMonitor supplies mounted volumes. Each volume is identified by UUID when available, otherwise by its root URI. services::drive_labels and assign_drive_labels preserve assignments in JSON and allocate D: through Z:, then VOL-style labels. The Files page retains the monitor throughout its own lifetime, including when hidden by the sidebar stack. Mount-added, mount-removed and mount-changed signals rebuild the buttons, clearing focus before removing the old widgets. Page destruction disconnects all three signal handlers. No polling deadline is promised: refresh follows delivery of the GIO events.
The November 30 test report found that live mount refresh did not work in build 3962d28 (D-06, TC-31 and TC-34). A December 2 regression reproduced destruction of the monitor immediately after files_page returned: GIO retains only a weak singleton reference. The explicit page-lifetime ownership corrects that defect. Automated tests of a disposable loop-mounted ext4 filesystem verified addition, navigation, removal while focused, hidden-page refresh and stable labels on remount in the Fedora 38 development VM. This is developer regression evidence, not a rewritten Cycle 2 result in the Testing Lead's report.
These labels are UI aliases, not Windows drive devices. They do not change Linux mount points or permission checks. The root shortcut is now labelled C: and opens Linux / (D-04). Its tooltip explains that mapping. Extra mounted filesystems retain their D: through Z: aliases and persistence. Drive letters are presentation aliases; the underlying filesystem paths remain Linux paths.
## 10.3 Selection Open Delete and Run
Selecting a row stores the chosen path and updates action availability. Open navigates into a selected folder or asks GIO to launch the default application for a file. Fedora controls file associations and launch permissions. A failed association or inaccessible file is a normal operation error, not a reason to alter file permissions automatically.
The list also connects row activation to opening a folder or launching a file. This permits the usual double-click/keyboard activation route in addition to selection followed by Open; double-click is not required to use the explicit action. The activated-row handler clones its FileItem inside a short RefCell borrow before calling load_directory. The Open handler similarly copies the selected path before navigation. Ending those immutable borrows first permits the directory loader to mutate the shared state without a re-entrant borrow panic. This describes the present implementation, not an attribution or date for an undocumented repair.
Delete opens a confirmation dialog with a custom LCARS title strip and a labelled CLOSE control, replacing the standard GNOME window-close control (D-02). CLOSE and CANCEL both return the Cancel response and leave the selected item unchanged. Only DELETE returns Accept. On acceptance, the current code calls std::fs::remove_file or std::fs::remove_dir. This is permanent deletion, not recoverable Trash. remove_dir only removes an empty directory; there is no recursive deletion fallback. Older project notes describing Trash are stale for this snapshot. The operation executes in the response callback and can block the main thread on slow storage.
Run checks executable permission bits and spawns the selected path directly. It does not pass a command string through a shell. It also does not sandbox the selected executable: the child runs with the user's permissions. Run is an additional function beyond BR-13's Open/Delete requirement and should not be mistaken for merely previewing a file.
## 10.4 Metadata and media preview status
The current files_page assigns overview sources for the path, list, status and file_details. A wrapped, selectable, full-width SELECTED ITEM / PROPERTIES inspector displays the worker-collected FileItem.details for the selected row: type, byte size, Unix permissions, local modified timestamp and path. Clearing selection or replacing directory rows resets it to the selection prompt. A zero-byte file correctly displays 0 bytes. This restores BR-12 and fixes D-05 without enabling media playback. A retained media_preview function at src/ui.rs constructs image/video preview controls, expansion behavior and shared video-stream handling. Its existence does not make previews available from current file selection.
Selection metadata is active and the historical file_details unwrap failure is resolved; its assertion remains in the test and now passes. Image/video playback previews remain disconnected. Restoring metadata does not claim restoration or verification of those separate retained media features.
The media test additionally requires a seekable video fixture. Without that fixture and an exercised preview route, video continuity, decoding and enlarged-view behavior cannot be reported as accepted in the current product.
# 11 Native applications utilities and settings
## 11.1 Native application discovery
Source anchor: src/ui.rs, applications_page. GIO application information is used to enumerate visible native applications, filter them and construct launch controls. Launching delegates to the application's registered desktop information. The list depends on the target Fedora installation; a count shown in an October screenshot is not a fixed product constant.
This meets the architectural intent of mapping native programs to LCARS controls. It does not restyle the native program's interior or embed its window into LCARS. Missing applications must remain missing or be installed through a separate deployment decision; discovery is not automatic installation.
## 11.2 Calculator and stopwatch
tools::page builds a two-operand calculator using numeric entry fields and add, subtract, multiply and divide actions. Inputs must parse as finite f64 values. Division by zero produces a message. This is floating-point arithmetic, not arbitrary-precision accounting or a general expression parser. Finite inputs can still overflow to an infinite result in extreme calculations because output finiteness is not separately constrained.
stopwatch_panel uses Instant for elapsed duration and a forty-millisecond display timer. Start/Pause and Reset change local state. It is a session utility, not a persisted timer service; reopening the application does not restore an ongoing stopwatch from JSON.
## 11.3 Restricted command input
terminal_panel at src/tools.rs is a small allowlisted command interface, not a full terminal emulator. It recognizes selected forms of pwd, whoami, hostname, date, uptime, ls, uname, df, free, ip and ps, with local help and clear handling. It splits on whitespace and does not implement shell quoting, pipes, redirection or interactive terminal sessions.
Allowed commands run through services::command in a worker. That helper runs timeout with argument 12, followed by the program and separate arguments, under LC_ALL=C. It does not invoke a shell. Successful exit yields trimmed stdout decoded with UTF-8 replacement; failure yields trimmed stderr or a fallback status message. A process-launch error becomes an error string. The 12-second timeout requests termination; it is not a hard wall-clock guarantee for an unresponsive process because no kill-after escalation is supplied. Output is appended to a text buffer. The current design does not provide a general job cancellation interface, a pseudoterminal or a demonstrated output-size cap. Multiple commands can be started, so it should not be described as a single serialized command session.
## 11.4 Process and storage diagnostics
The Utilities scan requests uname, df and ps output. services parsers turn storage and process rows into typed values, and render_findings builds the visible report. The scan is read-only: it does not terminate processes. The UI disables the scan button while waiting and reports either a complete result or an error. The retained overview reads a text buffer containing the diagnostic record.
## 11.5 Settings integration and blocking paths
settings_page at src/ui.rs exposes preferences and launches gnome-control-center panels for display, appearance, audio, network, notifications and accessibility. The volume slider and mute toggle invoke pactl against the default audio sink. Those actions affect the Fedora session's default output, not only LCARS notification sounds. The gnome-control-center and pactl invocations now use setup::host_command with explicit host executable paths. That helper removes AppImage library/plugin/font overrides so Fedora programs load their host runtime, while preserving the desktop session and authorization context.
Several settings operations call Command::output or services::command synchronously on the GTK thread. Network refresh performs several bounded commands in sequence; volume commands do not use the shared timeout helper. These paths can produce visible pauses and should not be described as fully asynchronous. Saving the selected volume does not prove the external command succeeded; the UI separately reports command and save errors.
Large text, larger buttons and high-contrast preferences add CSS classes to the Settings page itself. They are not application-wide accessibility modes in this snapshot. Their labels explicitly identify that scope. A comprehensive accessibility acceptance test must cover the other five pages independently.
# 12 Configuration and durable state
## 12.1 Preferences schema
Source anchor: src/services.rs, Preferences, config_path, load and save. Configuration is stored beneath $XDG_CONFIG_HOME/lcars-desktop when set, otherwise $HOME/.config/lcars-desktop. serde derives serialization/deserialization for the Rust struct. serde_json reads and writes JSON, avoiding a database dependency.
| Field | Rust type | Default | Current effect |
| sound | bool | true | Connection-change sound handler consults it |
| reduced_motion | bool | true | Retained console motion can complete immediately |
| workspace_mode | bool | false | Saved field exists, but startup forces false |
| notifications | bool | true | Saved by Settings; network notification handler does not consult it |
| warning_sounds | bool | true | Saved by Settings; network handler uses sound instead |
| large_text | bool | false | Settings-page text CSS class |
| large_buttons | bool | false | Settings-page target-size CSS class |
| high_contrast | bool | false | Settings-page contrast CSS class |
| muted | bool | false | UI preference; toggling invokes pactl |
| volume | u8 | 60 | UI preference; changing invokes pactl |
Missing newer fields have serde defaults to support older preference files. Missing required older fields, malformed JSON or read failures cause the load routine to use the default struct. That fallback favors startup but can make invalid settings appear silently reset. It is not a schema migration history with per-field recovery and audit records.
save serializes to a temporary sibling file and renames it into place. This reduces partial-file replacement during ordinary writes. Without explicit synchronization of both file and directory, it should not be described as guaranteed durable through sudden power failure. Concurrent processes writing the same temporary filename are also outside the demonstrated single-session behavior.
## 12.2 Layout and drive-label files
console-layout-v2.json stores regions, hidden-panel flags and the automatic-layout flag. Read failure, malformed JSON, or a regions/hidden count different from the six panels selects the whole default layout, with all panels visible and automatic=true. With valid counts, each region is repaired by Region::bounded rather than rejected: normalized width is clamped to 0.22–1.0, height to 0.25–1.0, and x/y to the remaining canvas extent. The helper substitutes finite defaults for nonfinite inputs. A missing automatic field in an otherwise valid saved object deserializes to false, unlike the whole-file fallback which uses true. The retained console writes this file through a temporary-file replacement pattern. console-layout.json is an older artifact; retaining it does not prove the current code reads or migrates it.
The pure Workspace model's DurableState currently stores minimized flags. It is not identical to the console's saved geometry schema. ContentState includes location, selection, query, scroll row, playback position and result text in the model, but these fields are not proof that every corresponding widget persists those values across application restarts.
Drive labels use a separate JSON mapping. Stable UUID/URI keys keep a returning volume's label when possible. Invalid mapping data returns an error rather than silently discarding the whole map. A device whose identity changes can receive a new assignment.
## 12.3 Upgrades and user profiles
The executable and AppImage do not contain the user's live preference files. Replacing a same-version artifact therefore does not itself erase settings. The packaging allowlist deliberately excludes personal HOME and configuration. A new user obtains default preferences; an existing user retains files in the same configuration directory.
Preservation is limited by the reader's compatibility with the saved schema and by explicit startup behavior. The present forced Desktop startup is an example: the JSON file can survive while a saved mode is not honored. A release checklist must verify both file preservation and semantic restoration of positions, visibility, sizes and preferences.
# 13 Retained workspace and interaction model
## 13.1 Panel identity and content contracts
workspace.rs defines six PanelId values for System, Files, Network, Applications, Utilities and Preferences. Each has a content contract describing minimum size, preferred size and shape preference. These contracts let a geometry solver allocate space according to the panel's needs rather than shrinking text indiscriminately.
| Panel | Minimum content size | Preferred content size |
| System | 240 × 220 | 360 × 460 |
| Files | 280 × 240 | 640 × 480 |
| Network | 260 × 240 | 440 × 440 |
| Applications | 240 × 200 | 440 × 360 |
| Utilities | 280 × 240 | 560 × 440 |
| Preferences | 260 × 220 | 440 × 380 |
These are logical layout contracts. They do not mean the current sidebar pages always receive those exact dimensions. The solver also accounts for panel chrome, while GTK content can introduce its own requisitions and scrolling.
## 13.2 Pure state transitions
Workspace::apply at src/workspace.rs accepts an Event and returns Effects containing changed, reflow and durable_changed flags. Activate restores a minimized panel and toggles its focus; Maximize focuses it; Minimize hides it; Home clears focus. ReplaceContent changes a panel's logical content state without requiring a geometry change for every value update.
The model tracks arrangement mode, active contacts, keyboard occlusion and pending reflow. BeginArrange enters Basic mode; AdvancedArrange changes the editing mode. Geometry changes can be deferred during active touches or arrangement. Keyboard occlusion reduces usable height, and the model can queue avoidance work until interaction permits it.
This is a deterministic model suitable for unit tests. It does not directly draw widgets or call NetworkManager. Keeping that boundary makes transition rules easier to reason about, but the actual console adapter must faithfully apply its effects before those model guarantees become UI guarantees.
## 13.3 GTK console state and focus
console::Surface owns the retained runtime's regions, hidden/focused state, automatic/manual mode and GTK relationships. It is separate from Workspace's pure data. The console can move existing full pages into focused panels and use drawn summaries in overview mode. Weak widget references help preserve focus without retaining destroyed widgets indefinitely.
Focus must be cleared before removing a focused subtree. The shared clear_focus_within helper addresses this risk for directory rows and mounts. The previously observed gtk_widget_is_ancestor critical cannot be declared universally fixed from compilation alone; the lifecycle test and a real navigation session are the appropriate evidence.
## 13.4 Arrangement and attention
The retained interaction design distinguishes Basic swapping from Advanced movement/resizing and includes Done/Cancel controls. Its intent is to keep manual rearrangement confined to an explicit mode. The current visible shell does not expose this workflow, so it is documented as retained functionality rather than a current primary navigation promise.
attention::Demand records active Preview, Transfer and Diagnostics tasks. preferred chooses the most recently active eligible visible panel. It does not reopen hidden panels merely to give them space. Contacts tracks both touch keys and pointer state so reflow can wait until all contacts end. console::update_attention also avoids disturbing a focused panel, arrangement or text entry.
# 14 Layout solver motion and overview rendering
## 14.1 Geometry request and output
layout::Request contains the viewport, participating panels, optional focused panel and optional attention target. solve at src/layout.rs returns a Solution with panel rectangles, emblem rectangle, canvas size, overflow flag, topology and score. The solver is pure: it calculates geometry without creating GTK widgets.
When a valid panel is focused, it receives the available viewport subject to its minimum size plus chrome. Other panels and the emblem are omitted from that solution. If the viewport is smaller than the minimum, the canvas can overflow rather than violate the contract. With no visible panels, the emblem receives the viewport.
## 14.2 Automatic overview placement
For an overview, the solver creates items for the visible panels and a separate emblem item. Normal panels have weight 1.0, the attention target has weight 2.2, and the emblem has weight 0.6 with an 80 by 80 minimum. It enumerates emblem insertion positions and row partitions, evaluates candidate layouts and chooses the lowest score among allowed candidates.
A previous solution can retain its topology if it still fits the same canvas and its score is close enough to the best candidate. The implementation uses best.score × 1.08 + 0.08 as that retention allowance. This hysteresis reduces unnecessary rearrangement around near-ties; it does not involve machine learning or an actual AI model.
The desired “intelligent” feeling comes from explicit constraints, priority rules and stable transitions. Equal weighting encourages balanced area, but minimum dimensions, aspect preferences, attention and the emblem mean exact equality is not guaranteed. Manual layout uses separate normalized regions and logo-placement logic rather than blindly applying every automatic-solver assumption.
## 14.3 Motion
motion_progress in console.rs maps elapsed time to a clamped progress value over approximately 0.30 seconds. Reduced motion completes the transition immediately. Region interpolation produces intermediate geometry between starting and target positions. This creates a zoom/rearrangement effect without launching another OS window for every internal panel.
Animations must preserve input and state as pages move. A visually smooth transition is not sufficient if it resets a directory selection, steals keyboard focus or loses media playback position. The retained GTK adapter tests target this continuity, but their current run status is qualified in Section 18.
## 14.4 Compact overview content
overview.rs draws system, network, tools, file and application summaries with Cairo. It measures and truncates text, wraps words, and chooses row/column capacity based on the available area. build also maintains an accessible textual summary on a timer. These summaries provide a compact representation of live data rather than a scaled bitmap of the full page.
Sources contains optional widget references from full pages. A missing source must be treated as unavailable content, not fabricated data. The historical removal and version 1.5 restoration of the Files detail source illustrate why UI changes need corresponding overview/test maintenance. The current metadata source is present and the retained continuity assertions pass.
# 15 Theme assets and rendering contracts
## 15.1 Shared palette and stylesheet
theme.rs defines the palette and Oswald font used by widgets and Cairo instruments. The primary values include amber #FF9900, coral #CD6667, lilac #9C99FF, rose #CB99CE, black #000000 and muted #9999CC. ACCENTS assigns one accent per panel. rgb converts packed integer colors into floating-point channels for Cairo.
stylesheet first emits GTK @define-color entries, then includes assets/lcars.gtkcss at compile time and appends additional generated rules. The current function also appends dashboard gradients, sidebar rules and modern Files styling. Consequently, changing only the asset file may not change the final computed appearance: later generated rules can override it.
## 15.2 GTK CSS versus web CSS
GTK uses a CSS-like styling language for GTK widget nodes. Selectors such as window, headerbar, entry, trough and popover refer to GTK nodes, not HTML elements. GTK-specific color variables and pseudo-states can be incorrectly flagged by a web CSS inspection tool. The earlier RustRover errors therefore require validation with GTK's parser, not automatic conversion into browser CSS.
The current asset extension is .gtkcss and theme::stylesheet supplies the complete generated stylesheet. The ignored GTK stylesheet test captures parsing errors from a CssProvider. A clean parser result verifies accepted syntax; it does not prove the styling matches the client's aesthetic or that every selector reaches an existing widget.
## 15.3 Custom drawing and accessibility
draw_emblem in ui.rs uses Cairo to construct the emblem. File/folder graphics and compact instruments also use custom drawing. Custom graphics provide consistent visual language, but they do not automatically provide accessible names, keyboard semantics or discoverable actions. Real buttons should own interactions, with meaningful labels and focus behavior.
The November design includes navy surfaces, rounded panels and gradients that differ from the earlier flat black reference. The sidebar redesign is approved. Detailed visual acceptance should evaluate the actual current pages rather than treat the old screenshots or shared color constants as proof of final visual fidelity.
# 16 Build installation and AppImage distribution
## 16.1 Source build
Cargo.toml declares package lcars-desktop version 0.1.0, Rust edition 2021, gtk4 through the gtk dependency name with the v4_8 feature, serde with derive support and serde_json. Cargo.lock pins resolved dependency versions. rust-toolchain.toml selects the recorded Rust toolchain with formatting and Clippy components. The inspected Fedora verification used Rust 1.98.1 and GTK 4.10.5 on aarch64.
A source build needs the Rust toolchain, Cargo, a native linker/compiler toolchain, pkg-config and GTK4 development libraries on Linux. RustRover does not eliminate those native prerequisites. The recipient of a compatible packaged executable does not need Rust source, Cargo or RustRover merely to run it, but native runtime dependencies still matter.
The ordinary developer workflow is cargo build --locked, cargo test --locked and cargo run. install.sh performs a separate optimized build and user-prefix installation. AppImage preparation is an explicit distribution workflow and is not invoked by cargo run.
## 16.2 Packaging architecture
scripts/prepare-appimage.sh dispatches the build matrix. With no option, it attempts Fedora 42 and Fedora 38 baselines, each for aarch64 and x86_64. --all requests the Fedora 42 pair; --legacy requests the Fedora 38 pair; --native builds only in the current Linux environment. The scripts continue past a failed target and report a combined result; overall success requires all requested targets to succeed.
packaging/build-matrix.sh builds separate Podman builder images and target caches. Cross-architecture execution requires appropriate emulation support. It does not label one native binary as several architectures. Limited parallel build jobs help bound VM memory use. A target skipped by preflight is reported as skipped, not distributed as a successful image.
## 16.3 AppDir contents and dependency closure
packaging/prepare.py builds the release binary, copies an explicit allowlist of runtime commands, collects GTK/GIO/GStreamer modules and fonts, and follows ELF dependencies with ldd. Missing dependencies abort the build before publishing. Tool downloads are checked against pinned hashes in packaging/tools.json. RPM and Rust dependency license information is collected for redistribution notices.
The allowlist includes curl, timeout, nmcli, ip, df, ps, lsblk, canberra-gtk-play and gst-inspect-1.0. Host-integrated programs and services remain distinct: pactl, gnome-control-center and NetworkManager are detected by setup, which offers installation of their packages when missing. This supplies client-facing dependency handling without bundling or replacing the operating system itself.
Core glibc/loader libraries remain host-owned. The Fedora baseline therefore matters: a build linked against a newer glibc is not generally suitable for an older host. Fedora 42 and Fedora 38 target names indicate build baselines, not a universal compatibility guarantee for every installation or future release.
## 16.4 AppRun and first launch
AppRun records the original APPIMAGE path as LCARS_APPIMAGE_SOURCE, sets library/resource paths within the mounted AppDir, and creates temporary relocatable image-loader, font and GStreamer caches. It launches usr/bin/lcars-desktop and removes its caches on wrapper exit. It never copies the developer's profile or installs Rust/Cargo on the client.
setup::present_if_needed bypasses setup when there is no real AppImage source, when LCARS_PORTABLE is explicitly set, or when the running source is already the installed copy and its launcher and desktop entry exist. LCARS_FORCE_SETUP requests the repair/update setup action. The installed-path comparison uses canonical paths, allowing symlink aliases to the same installed file.
The default application data root is ~/.local/share. An absolute XDG_DATA_HOME overrides it. Setup writes lcars-desktop/application/LCARS.AppImage, lcars-desktop/application/launch.sh and applications/org.lcars.Console.desktop beneath that root. The desktop entry exposes LCARS Console with a generic system icon, not a custom branded icon. Future menu launches use the stable installed copy and APPIMAGE_EXTRACT_AND_RUN=1, avoiding a FUSE mounting dependency.
The first downloaded file must still be executable before Linux will run it. The client guide explains the file-permission step and a --appimage-extract-and-run fallback. The GTK prompt cannot repair a wrong CPU architecture, an incompatible host glibc, or the absence of a graphical session before its executable can start.
## 16.5 Dependency prompt and authority boundary
Setup checks /usr/bin/gnome-control-center, /usr/bin/pactl and the standard NetworkManager executable locations. Missing components produce an explanation and an Install missing components button. Automatic package handling is supported only for ID=fedora with /usr/bin/dnf and /usr/bin/pkexec, excluding /run/ostree-booted systems. Fedora Atomic or unsupported package-management environments receive explanatory guidance and may still open LCARS.
The fixed package allowlist is gnome-control-center, pulseaudio-utils and NetworkManager. After the recipient clicks the button, a worker invokes pkexec /usr/bin/dnf install -y with only the missing allowlisted packages. Fedora's polkit agent owns authorization. LCARS never reads, stores or receives the administrator password. Failure, declined authorization or unavailable repositories are reported as failure; availability is rechecked after successful exit.
The check verifies executable availability, not service health. LCARS does not rewrite network connections, switch audio services, directly enable daemons, or change certificate trust. Authorized package transactions may perform their distribution-defined package scripts. Closing setup does not forcibly interrupt a transaction already authorized and running. Working networking and repositories are required to download missing packages.
setup::host_command removes AppImage loader, GTK/GIO/GStreamer and font overrides, uses standard host PATH and XDG_DATA_DIRS, and retains the session/polkit context. This keeps host package management and settings utilities from loading bundled application libraries.
## 16.6 Installation replacement and persistence
Install and open streams the actual AppImage to a temporary file beside its destination, synchronizes the file, assigns executable permission and renames it into place. The shell launcher and desktop entry are written through separate temporary-file replacements. Paths with control characters or invalid UTF-8 are rejected before installation text is written; shell paths and desktop Exec field codes are escaped separately.
Replacement is atomic per file, not a transaction over all three files. An interrupted install can leave the image copied but menu registration incomplete; reopening setup repairs the entries. The same installed source can refresh its launcher/entry without copying over itself. The currently running source AppImage opens LCARS after setup succeeds; subsequent menu launches use the installed copy.
Preference and layout files remain under the existing configuration root. Installation never exports the developer's personal state and never deletes the recipient's preferences. Reopening a new compatible AppImage replaces the stable installed image while preserving those files. Preservation does not change application-level semantics such as the approved forced sidebar/Desktop startup; a retained layout file does not make retired spatial controls visible.
Artifact filenames are LCARS-Console-VERSION[-fedora38]-ARCH.AppImage. Build output is atomically replaced only after validation succeeds. This is manual release replacement, not an online self-updater. Failed builds leave prior dist files intact, so file existence alone does not prove the latest source was built.
## 16.7 Release matrix and installation evidence
| Processor | Fedora build baseline | Artifact |
| ARM64 aarch64 | Fedora 42 and glibc 2.41 | LCARS-Console-0.1.0-aarch64.AppImage |
| Intel or AMD x86_64 | Fedora 42 and glibc 2.41 | LCARS-Console-0.1.0-x86_64.AppImage |
| ARM64 aarch64 | Fedora 38 and glibc 2.37 | LCARS-Console-0.1.0-fedora38-aarch64.AppImage |
| Intel or AMD x86_64 | Fedora 38 and glibc 2.37 | LCARS-Console-0.1.0-fedora38-x86_64.AppImage |
Select the CPU architecture inside Fedora, including inside a VM. The legacy pair targets Fedora 38–41 compatibility; the default pair targets Fedora 42 or newer. These are build-baseline targets, not certification of every future release, hardware driver or Fedora variant. The current Apple Silicon UTM Fedora 38 guest uses fedora38-aarch64.
The adjacent JSON receipt records source commit/working-tree state, executable and artifact hashes, baseline, dependency inventory and per-file hashes. Under x86_64 emulation on ARM, the packager may clear the AppImage marker in a private test copy so QEMU binfmt can execute it; the distributed file remains unchanged. Such runs verify the x86 payload under emulation, not native x86 hardware.
The final smoke harness tests the actual image through setup installation, installed-menu launch, default launch, retained-profile launch, replacement, and updated-menu launch. It validates exact copied bytes, execution permission, desktop-entry syntax, unchanged preference/layout fixtures and normal window-close exit. Profiles, X displays and per-phase D-Bus sessions are isolated. The optional privileged package button is skipped in these artifact tests; no real user profile is altered.
The investigation record documents initial failures, enhanced stderr/exit reporting, the X11 inspection race, builder-validator prerequisites, launch isolation, forced-cleanup artifacts and the masthead wrapping correction. Final artifact hashes and outcomes are supplied in the accompanying release evidence. Full administrator authorization/package-transaction scenarios and physical-device behavior are separate from these automated checks.
# 17 Business requirements traceability
The IDs, types and priorities below follow the live BRD version 1.2. The implementation assessment is specific to the inspected source and recorded evidence. It does not overwrite the BRD's own objective status or imply a new client acceptance signature. Verification actions are the next evidence needed where current proof is incomplete.
| ID and priority | Requirement | Current implementation and verification |
| BR-01 · NF MUST | Michael Okuda LCARS graphical interface | theme, custom drawing and approved sidebar shell. Client visual approval is the controlling aesthetic evidence; review current screens for full scope. |
| BR-02 · NF SHOULD | Exclude DS9 and Abrams design elements | Design constraint; source palette alone cannot prove visual provenance. Verify complete current visual inventory. |
| BR-03 · NF MUST | Fully touch-operable | Large controls and explicit actions exist. Vontrell reports touch tests passed December 2; the Testing Lead records official evidence. |
| BR-04 · NF COULD | Highest possible visual quality | Styling and responsive controls implemented. Quality remains a client judgment, not a compile-time property. |
| BR-05 · F SHOULD | Useful dynamic PC information | services::monitor and Home metrics. Guest telemetry verified at code level; physical sensors are not supplied. |
| BR-06 · F SHOULD | Discover Fedora apps and create LCARS access buttons | applications_page uses GIO discovery and launch. Validate installed target apps and missing-app behavior. |
| BR-07 · F MUST | Persistent Network Online indicator | Footer and NetworkManager subscription implemented. Includes offline, limited, portal and unknown states. |
| BR-08 · F SHOULD | Immediate offline sound and visual alert | Event callback, banner, desktop notification and sound command exist. New notification toggles are not enforced by handler. |
| BR-09 · F SHOULD | Diagnose and resolve connectivity problems | Read-only diagnostics, actionable recovery instructions and Fedora settings launcher. D-03 repaired through guided user reconnection, not automatic configuration changes. |
| BR-10 · F COULD | Dedicated speed test | Bounded Cloudflare test with progress/cancel and CLI path. Not a maximum-capacity benchmark. |
| BR-11 · F MUST | Custom explorer with C D E drive mapping | C: opens Linux /. Stable extra-volume aliases and live add/remove refresh verified; D-04 and D-06 repaired. |
| BR-12 · F SHOULD | Selection displays metadata | Selection inspector shows type, size, permissions, full fixture path and modified time; zero-byte and selection-clear cases verified (D-05). |
| BR-13 · F SHOULD | Clear Open and Delete actions | Explicit actions and confirmation exist. Delete is currently permanent, unlike older Trash documentation. |
| BR-14 · NF COULD | Custom LCARS file and folder graphics | Custom graphics exist. Broader file-format coverage and client visual review remain relevant. |
## 17.1 Additional requests and approved changes
Earlier requests added media preview, spatial zoom, automatic arrangement, a movable background emblem, Basic/Advanced arrangement, persistence and portable distribution. These are tracked here as design history and supplementary scope, not silently assigned new BRD IDs. The approved sidebar redesign supersedes the earlier taskbar placement as a current shell decision.
The code retains much of the spatial machinery but does not expose it through the normal shell. Media playback previews remain disconnected; selection properties are restored in version 1.5. AppImage tooling now includes recipient setup and dependency prompts, with per-artifact installation verification; physical-target qualification remains distinct. Any release claim covering these supplementary functions must identify whether the function is active, intentionally retired, or scheduled for restoration.
## 17.2 Resolving contradictions
The source takes precedence when explaining what the program actually does. The BRD takes precedence when stating what the requirement asks for. When they differ, both facts are recorded. For example, BR-12 metadata was absent in version 1.4; version 1.5 restores it and records the corresponding regression pass rather than erasing the historical failure.
The client and team can revise scope, accept a documented deviation, or restore an implementation. Tests should then follow that explicit decision. Removing an old failing test without replacing its relevant requirement coverage would hide the discrepancy rather than resolve it.
# 18 Verification specification and recorded results
## 18.1 Historical November 28 environment and results
The available November 28 run used Fedora 38 aarch64 with GTK 4.10.5. Logs are named /tmp/lcars-update-20261128-*.log in the Fedora VM. These records apply to the inspected working state; they do not establish the outcome of undocumented additional fixes. The source hashes for ui.rs and services.rs were rechecked against the VM during documentation and matched the preserved snapshot.
| Check | Recorded result | Scope and limitation |
| cargo build --locked | Pass | Current Rust code compiles in the recorded environment |
| cargo test --locked | 40 pass, 3 ignored | 18 library tests and 22 binary tests; ignored GTK tests excluded |
| Clippy all targets with warnings denied | Pass | Static lint check, not functional acceptance |
| Formatting and diff checks | Pass after formatting | Initial formatting differences were corrected |
| git fsck | Completed integrity check | Repository object integrity, not feature correctness |
| GTK stylesheet parser | Pass | Generated stylesheet accepted by GTK |
| GTK focus and panel lifecycle test | Fail | None unwrapped at ui.rs:2723 in the recorded run |
| GTK media continuity test | Not run in recorded follow-up | Seekable video fixture unavailable |
| Release installation | Pass | Installed executable and launcher updated |
| Isolated startup smoke | No critical output during 10 seconds | Xvfb, temporary config, fatal GTK criticals; timed out intentionally |
## 18.2 Historical lifecycle failure and current scope
The historically failing test is ui::gtk_adapter_tests::gtk_focused_file_navigation_and_panel_lifecycle. In the November 28 snapshot it reached workflow_continuity and assumed sources.file_details contained a widget. That Files page left the option empty, causing Option::unwrap to panic. Version 1.5 supplies the widget and this regression passes. Earlier directory-focus iterations completed before this point, but the rest of the scenario did not run to completion.
This historical failure is a test/application-contract mismatch following removal of the detailed inspector. The user has approved the November design changes and explicitly limited the November 29 polished-build work to installation and distribution; internal-system retesting is outside this round. It is not evidence that every normal navigation click crashes the app, and it is not a harmless compiler warning. Version 1.5 restores the detail source and the unchanged full focus/workflow regression passes, including metadata, navigation, saved selection, scrolling, focus, motion and background diagnostics. The November failure remains historical evidence.
Two earlier test compilation errors involved Preferences initializers missing newly added fields. Filling remaining fields from Preferences::default resolves struct construction. That repair permits tests to compile; it does not itself resolve the later lifecycle assertion. Vontrell reports reviewing and repairing tests on November 28; undocumented additional changes are not reconstructed here.
## 18.3 November 30 installation verification
The updated source passes 43 ordinary tests (18 library and 25 binary), with four display/media-dependent tests excluded from the ordinary command. Strict Clippy and formatting pass. The explicit GTK setup installation/menu-entry/bypass regression passes under fatal GTK criticals after the masthead wrapping correction. These checks concern the installer change; they do not silently turn the dated legacy lifecycle failure or unrun media scenario into a pass.
The final per-artifact record covers installation, launch, preservation, replacement and clean shutdown only. The user states the existing internal systems are functional and does not request further internal-system testing for this release. The following TC cases remain a broader reference specification; they are not a claim that each was executed in this round.
## 18.4 Test case TC01 Startup and identity
Preconditions: clean disposable configuration directory, Fedora graphical session, installed current binary. Start from the desktop entry without sudo. Verify the LCARS window opens windowed, the application identity is visible, all six routes are reachable and EXIT closes it. Toggle fullscreen with F11 and return with Escape. Expected result: no startup panic or GTK critical, and the personal configuration outside the test directory is unchanged.
This test validates the installed artifact rather than merely cargo run. Repeat with an existing compatible profile to verify upgrade behavior. Capture executable hash, Fedora release, architecture, GTK version and stderr with the result.
## 18.5 Test case TC02 Network transitions and preferences
Use a disposable VM network session. Establish online state, disconnect, reconnect, and where practical simulate unavailable NetworkManager and limited connectivity. Verify the footer, page status, persistent visual banner, desktop notification and sound behavior. Repeated identical state must not generate repeated alerts. Record measured transition delay rather than assuming “immediate.”
Repeat with sound disabled. Separately test notifications and warning_sounds settings against their advertised behavior; current code is expected to reveal that those two fields do not control the network handler. Do not modify system trust to bypass a TLS failure. Distinguish service state from actual reachability to a chosen endpoint.
## 18.6 Test case TC03 Files and lifecycle
Create a disposable directory with text, image, executable and empty-folder fixtures, plus a nonempty folder and an unreadable target. Navigate rapidly while workers are active and confirm stale results never replace the current directory. Select a row, invoke Open, cancel Delete, and accept Delete only on disposable data. Verify nonempty directory deletion fails safely and no recursive fallback occurs.
Check metadata according to the approved requirement, not an obsolete screenshot. Refresh mounts while a button has focus and navigate away from a focused row. Run under G_DEBUG=fatal-criticals in a test session to expose lifecycle problems. Confirm permanent deletion behavior explicitly; do not attempt a Trash recovery test against the current remove_file implementation.
## 18.7 Test case TC04 Transfer and diagnostic workflows
Run a normal transfer, cancel during each active phase, begin with cancellation already requested, and test a failed endpoint or unavailable helper. Verify progress changes, the UI remains usable, Start becomes available after completion, and temporary payloads are cleaned up. Record measured payloads and units. Expected failures should be displayed as errors, not converted into zero-speed success.
Run network and process diagnostics with normal helpers, then with a controlled missing-helper condition. Confirm read-only behavior, correctly parsed rows and clear error text. Exercise Settings network refresh separately because it uses a synchronous path and may have different responsiveness.
## 18.8 Test case TC05 Touch layout and distribution
On actual target touch hardware, use every primary route, dialog and entry without a mouse. Verify target size, focus, keyboard visibility, scrolling and fullscreen exit. If retained spatial mode is restored, test Basic swaps, Advanced movement/resizing, Cancel restoration, minimize/maximize, content continuity and reflow deferral during multi-touch.
For each release AppImage, test a clean Fedora host of the intended architecture and minimum baseline. Verify startup, network status, TLS transfer, media support if active, audio controls and settings delegation. Rebuild the same artifact and confirm preferences survive. No architecture should be marked qualified merely because another architecture passed under emulation.
## 18.9 Initial December 2 test-report repairs (version 1.4)
The input is Adam Carlow's Team_SEAF_LCARS_Test_Document.docx, version 1.1, dated November 30, 2026, reporting build 3962d28 compiled from source on his Fedora x86_64 VM. Its Cycle 1 outcomes remain his historical record: 34 Pass, 5 Fail and 4 Blocked. The original report has not been edited. The Programming Lead requested repair of applicable failures, excluding known limitations already recorded in this SDD, and confirmed that the Testing Lead owns official result updates.
| Ticket and report cases | December 2 disposition | Developer verification |
| D-01, noticed during TC-11/TC-13 | Fixed: shared running-system architecture query replaces Home's ARM64 literal | Real Home and Settings labels match uname -m on the ARM64 development VM and Fedora 42 x86_64 release-test container under QEMU |
| D-02, noticed during TC-07 | Fixed: LCARS title strip and explicit CLOSE; no native window-controls widget in dialog header | CLOSE and CANCEL preserve a disposable file; DELETE removes it; fatal GTK criticals enabled |
| D-06, TC-31 and TC-34 | Fixed: retain VolumeMonitor until Files page destruction; refresh on add/remove/change | Lifetime test fails before repair and passes after; real ext4 loop mount/unmount events while Files visible/hidden, focused-drive removal, stable alias and navigation |
| D-03, TC-25 | Excluded from the initial version 1.4 round; subsequently fixed in version 1.5: read-only diagnostics without repair instructions | Existing design limitation in Sections 9 and 17; see Section 18.10 for the subsequent fix and pass |
| D-04, TC-30 | Excluded from the initial version 1.4 round; subsequently fixed in version 1.5: SYSTEM / root label rather than C: | Existing design limitation in Section 10.2; see Section 18.10 for the subsequent fix and pass |
| D-05, TC-36 | Excluded from the initial version 1.4 round; subsequently fixed in version 1.5: detailed selection inspector disconnected | Existing design limitation in Section 10.4; see Section 18.10 for the subsequent fix and pass |
The developer checks run on Fedora 38 aarch64 with GTK 4.10.5. The ordinary suite remains 43 passes (18 library, 25 binary); seven display/media tests are excluded from the ordinary command, including the three new focused regressions. The new monitor lifetime, live mount-event and architecture/dialog regressions are explicitly executed separately under Xvfb and a private D-Bus session with G_DEBUG=fatal-criticals. Strict Clippy, formatting and GTK stylesheet checks pass. Mount events reached the UI in 0.033 to 0.100 seconds in the recorded two-cycle fixture test; these measurements are observations, not universal timing guarantees. The final regression runs use private configuration and disposable filesystem fixtures. The initial monitor-only probe used the default drive-alias file and rewrote the existing shared-folder mapping; the disposable loop disk was not present in that file. No personal data was a Delete fixture.
The first lifetime test attempt stopped at an incorrectly unregistered test application; registering it exposed the genuine pre-fix lifetime assertion. An early mount test held a stale button after a mount-changed event, so its focus assertion was corrected to select the current widget. These test-harness corrections are distinguished from the product repair. The final actual mount test passed with no fatal GTK critical. The architecture/dialog regression also passed against the x86_64 release-test build in the Fedora 42 container under QEMU, reporting x86_64 and verifying all three dialog exits. A test-only follow-up, b9cda5d, sets a private XDG_CONFIG_HOME for the monitor-lifetime test; the packaged runtime is identical to repair commit 12aca5b. Evidence is preserved in docs/evidence/test-cycle-2-2026-12-02 and docs/TEST_REPORT_REPAIRS_2026-12-02.md.
On December 2 Vontrell reported that touchscreen testing passed. This is a user-reported update, not an independent hardware run by this developer; the Testing Lead will update TC-08 through TC-10 and the official result totals. Client visual acceptance TC-04 is not fabricated here. The design scenarios named TC01 through TC05 elsewhere in Section 18 are maintainer scenarios, distinct from the Testing Lead's TC-01 through TC-43 identifiers.
All four December 2 AppImages built successfully from runtime repair commit 12aca5b for Fedora 42 and Fedora 38 baselines, each on aarch64 and x86_64. Each passed six packaged launch/installation/update phases, six normal shutdowns and two installation-copy checks. All four Mac-export hashes match their receipts. Exact hashes and logs are retained with docs/evidence/release-2026-12-02 and the separate Mac package folder. x86_64 uses QEMU emulation on the ARM64 builder. No claim is made that all 43 system cases were rerun, that the excluded deviations were repaired, or that client sign-off has been obtained.
## 18.10 Remaining report defects repaired in version 1.5
The Programming Lead expanded the scope to all six reported tickets, superseding the earlier D-03/D-04/D-05 exclusions. D-04 was explicitly mandatory. All six software defects now have repairs and developer regression evidence; the original Testing Lead report is preserved for his official retest update.
| Ticket and report case | Added behavior | Verification |
| D-03, TC-25 | No-active-connection heading plus explicit physical/VM/reconnect instructions and existing Fedora settings action | Controlled unavailable-adapter input verifies the recovery text; no live adapter was disconnected during this developer check |
| D-04, TC-30 | C: root shortcut with Linux / tooltip | Actual C: button click opens / and populates directory entries |
| D-05, TC-36 and zero-byte TC-37 | Full-width selection-properties inspector, shared file_details source and reset when selection clears | Disposable 0-byte file, permission mode 640, path, type and modified timestamp checked against filesystem metadata; clearing selection resets prompt |
The full scripts/verify.sh run passes: formatting, locked build, strict all-target Clippy, 43 ordinary tests, explicit GTK stylesheet parsing and the formerly failing focused Files/panel lifecycle regression. Eight display/media tests are ignored by ordinary cargo test after adding the new report-case regression; named GTK tests are executed explicitly. Existing D-01/D-02/D-06 regressions are rerun, including actual disposable ext4 loop mount/unmount. Tests use private configuration and disposable files. The architecture/dialog regression also has earlier x86_64 QEMU evidence, retained with its date.
The separate media-stream scenario remains unexecuted because no seekable video fixture was supplied and media playback is not connected to the active UI. This is a retained media-feature validation limit, not an unresolved ticket among D-01 through D-06. Touchscreen success is user-reported and official result changes remain with the Testing Lead. Developer tests do not constitute client sign-off or an independent rerun of every system-test case.
All four replacement AppImages built successfully from repair commit c6ec0b0 for Fedora 38 and Fedora 42 baselines, each on ARM64 and x86_64. Each passed six GUI phases, two install/update copy checks and six normal shutdowns. Exact hashes are recorded with the version 1.5 release evidence. Existing preferences remain outside the images.
# 19 Recorded project history
## 19.1 Planning baseline
The live BRD records an initial draft on September 8, 2026, a same-date revision adding stakeholders and the planned timeline, and version 1.2 on November 19 adding progress updates. Its project start is August 31. These are document and planning milestones, distinct from source-code commit dates.
The earlier work tracker reconstructs setup, initial implementation and later refinements. Such entries are useful historical records but do not provide exact working hours or independent proof of every acceptance result. The earliest inspected commit date is October 1; that does not establish that no planning or setup occurred before it.
## 19.2 Supported milestones
| Period | Recorded milestone | Evidence interpretation |
| August 31, 2026 | Project start in live BRD | Planned project start |
| September 8, 2026 | BRD 1.0 and 1.1 | Revision-history dates |
| October 1 onward | Initial Rust/GTK application foundation and early functions | Repository and reconstructed tracker history |
| Early October | Network, transfer, media and spatial refinement work | Tracker history; not all functions remain active |
| October 7 onward | Structured work-tracker refinement sequence | Historical tracker organization |
| October 24 to 27 | Focus/CSS work, code documentation and packaging preparation | Local history and supplemental files |
| November 19, 2026 | BRD 1.2 progress update | Current live BRD version |
| November changes | Approved redesign and implementation by Nishant Shrestha | Confirmed by Vontrell Jefferson |
| November 26, 2026 | Current upstream commit dated 18:38:01 −06:00 | Git metadata; upload commit message does not describe every change |
| November 28, 2026 | Vontrell reviewed November work and reported test repairs | User-confirmed attribution; recorded checks described separately |
| December 3, 2026 | Delivery deadline | Explicit current user clarification |
## 19.3 Provenance boundaries
Historical comments attribute some continuation work to Claude AI based on the user's earlier attribution. Those comments are not a substitute for the human team roles in the live BRD. The six-agent work division created earlier was a planning decomposition, not evidence that six autonomous agents or six named people each completed those exact tasks.
No authorship is assigned to undocumented intermediate fixes. No elapsed effort is inferred from a commit timestamp. A commit labelled “Add files via upload” establishes a repository event, not the time at which all included code was designed, reviewed or accepted.
## 19.4 Verified November comparison and local repairs
The inspected comparison is c58de9087ada3226d9556d0ce110d383e655517b (November 2, 2026, 00:15:24 −06:00) to 00a9dcf9714e35713c960c7b135f66285756d4a4 (November 26, 2026, 18:38:01 −06:00). The first snapshot already contains a sidebar. Consequently this comparison describes later November refinement, not the original replacement of the bottom taskbar. User confirmation supplies the approval and Nishant Shrestha attribution for November work; Git establishes the compared file contents and timestamps.
| Area | Before and after in the inspected comparison | Interpretation |
| Changed files | assets/lcars.gtkcss, src/services.rs and src/ui.rs; 798 inserted and 150 deleted lines in total | Diff size measures textual change, not effort, functionality count or acceptance |
| Navigation rail | Collapsible 280-pixel sidebar becomes a permanent 232-pixel LCARS elbow rail, with active marker/arrow synchronized to the stack | A refinement of an existing sidebar; collapse handler removed |
| Workspace controls | Visible workspace toggle and Home/Arrange/Auto Fit controls in Settings are removed from presentation | Internal mode and navigation machinery remain; retained code is not an exposed feature |
| Settings and storage | Settings expands into display, sound, network, alerts, system information and accessibility; Preferences gains seven fields and their defaults | Some settings delegate to host tools; saved alert switches are not all consumed by the notification handler |
| Visual treatment | GTK CSS additions, Tools styling and dashboard adaptive-row threshold change from 820 to 900 | Visual and responsive changes, not evidence of touch-device acceptance |
| Local November 28 repairs | Two GTK test Preferences initializers add ..Preferences::default(); other inspected Rust differences from HEAD are formatting | These two repairs address struct initialization, not the separately recorded lifecycle assertion failure |
The upload history includes temporary Delete src/... commits followed by replacement uploads. A temporary deletion in that sequence must not be presented as a feature removed from the final application. The snapshot comparison is the relevant evidence for the delivered tree. At the November 28 snapshot, packaging supplements and the reconstructed tracker were local materials. They were subsequently committed with the installer documentation on November 29; that publication does not retroactively establish a historical release acceptance.
## 19.5 Second-pass verification record
On November 28, the documentation audit compared the live Fedora Rust-file SHA-256 values with the preserved source snapshot, re-read the relevant implementation contracts, and inspected the November baseline diff and local Rust diff. The documentation was corrected for region repair versus fallback, zero-delta CPU handling, row activation and short-lived RefCell borrows, and command-helper termination/error behavior. No application source was changed by this audit.
This is a documentation/source consistency check. The build, ordinary test, GTK style and smoke results remain the recorded checks in Section 18, not new execution results from this audit. At that historical audit, the lifecycle failure, unexecuted media-fixture test and unqualified distribution targets were limitations. Version 1.5 resolves the lifecycle failure; media and physical-device qualification remain separately recorded. Undocumented intermediate repairs are excluded in accordance with the user's instruction.
## 19.6 November 29 installer and documentation revision
Commit 704e85f contains only the two Preferences initializer test repairs. Commit 3962d28 adds the recipient setup workflow, host dependency prompt, packaging and client/technical documentation together with the previously prepared provenance commentary. Both were pushed to origin/LCARSS after Git CLI authentication was established separately from RustRover's account session.
Subsequent installation checks exposed harness issues and a GTK masthead sizing defect. Synchronous setup teardown, deferred teardown, and native-titlebar experiments failed to resolve it. A widget trace located the failing GtkWindowHandle around the console masthead. Disabling wrapping on its brand and decorative labels passed the Fedora 38 ARM artifact checks. Commit 2539ed6 contains the final code and harness corrections; the release evidence records all four rebuilt artifacts. No undocumented human work or guessed prompt is presented as established history.
The earlier BRD project label was replaced at Vontrell Jefferson’s request. The authoritative document title is LCARS Software Design Description (SDD); the earlier BRD label is superseded for this specification by the explicit naming instruction.
## 19.7 December 2 report-driven repair
Commit 12aca5b fixes D-01, D-02 and D-06; b9cda5d isolates the monitor regression configuration without changing runtime code. Version 1.4 corrects Vontrell to Programming Lead and Nishant to GitHub Lead. Section 18.9 records the evidence and explicit exclusions. The original Testing Lead report is preserved, and client acceptance is not inferred from these repairs.
# 20 Review decisions and delivery criteria
The source is buildable in the recorded Fedora environment, but a precise delivery statement needs more than a successful compiler run. The quality assurance lead should identify which checks establish business acceptance and which cover only a technical layer. The client and team should review current visuals against the approved November design, not the retired taskbar arrangement.
BR-12 selection metadata and the BR-11 C: root label are now implemented and verified. Remaining review topics include notification preference switches and the supported media-preview feature set; they are outside the six reported defect tickets. The current permanent Delete action should be documented accurately in user-facing material. If recoverable Trash remains desired, that is an implementation change rather than a wording correction.
The November 30 polished-build scope verified installation and distribution. The December 2 scope additionally repairs D-01, D-02 and D-06 from the Testing Lead's report; the subsequent version 1.5 round explicitly includes and repairs D-03, D-04 and D-05 at the Programming Lead’s request. Host-integrated helpers have explicit dependency prompts; core host ABI, session and services remain prerequisites. Rebuild and verify each intended artifact and retain the distinction between automated installation evidence and physical target acceptance. Preserve exact artifact hashes and runtime baselines. A retained script is not equivalent to a verified release artifact.
For touch acceptance, record the device, display size/scaling, input method and tested workflows. If hardware remains unavailable, state that limitation in the acceptance record rather than treating theoretical control sizes as full hardware validation. The BRD itself identifies limited touch-hardware access as a constraint.
Vontrell reports touchscreen checks passed on December 2; the Testing Lead owns the hardware details and official report update. Approval of the design changes has been confirmed by Vontrell. This document does not fabricate signatures or a new final product acceptance. Any remaining requirement deviation should receive an explicit disposition from the appropriate stakeholder and be reflected in tests and user documentation.
# 21 Source navigation and maintenance
All current source anchors use the preserved December 2 snapshot accompanying version 1.5. Dated November 28 results remain historical evidence. The live Fedora project is /home/fedora/RustroverProjects/lcars-desktop. The companion Mac evidence directory preserves the inspected files and their SHA-256 inventory. Future changes should update this specification's baseline, affected function contracts and verification record together.
The following index is generated from actual function declarations. It is deliberately selective for navigation; the preceding sections explain the contracts, side effects and limitations rather than merely listing names.

## 21.1 main.rs source anchors

| Function | Location |
| --- | --- |
| main | src/main.rs:15 |

## 21.2 setup.rs source anchors

| Function | Location |
| --- | --- |
| shell_quote | src/setup.rs:35 |
| desktop_quote | src/setup.rs:38 |
| atomic_write | src/setup.rs:64 |
| install | src/setup.rs:89 |
| host_command | src/setup.rs:126 |
| missing_packages | src/setup.rs:155 |
| supported_package_install | src/setup.rs:170 |
| install_packages | src/setup.rs:179 |
| open_console | src/setup.rs:211 |
| present_if_needed | src/setup.rs:223 |

## 21.3 services.rs source anchors

| Function | Location |
| --- | --- |
| system_architecture | src/services.rs:75 |
| config_path | src/services.rs:89 |
| load | src/services.rs:97 |
| save | src/services.rs:103 |
| command | src/services.rs:117 |
| network_state | src/services.rs:137 |
| monitor | src/services.rs:202 |
| diagnostics | src/services.rs:269 |
| parse_devices | src/services.rs:320 |
| parse_addresses | src/services.rs:341 |
| parse_storage | src/services.rs:364 |
| parse_processes | src/services.rs:392 |
| drive_labels | src/services.rs:409 |
| assign_drive_labels | src/services.rs:427 |

## 21.4 network.rs source anchors

| Function | Location |
| --- | --- |
| subscribe | src/network.rs:12 |
| speed_test | src/network.rs:60 |
| classify | src/network.rs:149 |

## 21.5 ui.rs source anchors

| Function | Location |
| --- | --- |
| adaptive_row | src/ui.rs:88 |
| start_menu | src/ui.rs:181 |
| build | src/ui.rs:302 |
| settings_page | src/ui.rs:956 |
| network_page | src/ui.rs:1330 |
| applications_page | src/ui.rs:1433 |
| clear_focus_within | src/ui.rs:1517 |
| load_directory | src/ui.rs:1528 |
| media_preview | src/ui.rs:1765 |
| files_page | src/ui.rs:1981 |
| gtk_remaining_report_defects | src/ui.rs:2706 |
| gtk_report_architecture_and_delete_controls | src/ui.rs:2792 |
| gtk_files_live_mount_add_remove | src/ui.rs:2883 |
| gtk_files_retains_volume_monitor | src/ui.rs:2993 |
| gtk_focused_file_navigation_and_panel_lifecycle | src/ui.rs:3019 |

## 21.6 tools.rs source anchors

| Function | Location |
| --- | --- |
| speed_panel | src/tools.rs:104 |
| stopwatch_panel | src/tools.rs:171 |
| terminal_panel | src/tools.rs:223 |
| page | src/tools.rs:335 |

## 21.7 workspace.rs source anchors

| Function | Location |
| --- | --- |
| restore | src/workspace.rs:250 |
| usable_size | src/workspace.rs:282 |
| apply | src/workspace.rs:293 |

## 21.8 layout.rs source anchors

| Function | Location |
| --- | --- |
| solve | src/layout.rs:227 |

## 21.9 attention.rs source anchors

| Function | Location |
| --- | --- |
| set | src/attention.rs:30 |
| preferred | src/attention.rs:40 |
| active | src/attention.rs:106 |

## 21.10 console.rs source anchors

| Function | Location |
| --- | --- |
| load | src/console.rs:228 |
| save | src/console.rs:244 |
| motion_progress | src/console.rs:267 |
| update_attention | src/console.rs:326 |
| build | src/console.rs:766 |

## 21.11 overview.rs source anchors

| Function | Location |
| --- | --- |
| draw_system | src/overview.rs:263 |
| draw_network | src/overview.rs:374 |
| draw_tools | src/overview.rs:465 |
| accessible_summary | src/overview.rs:530 |
| build | src/overview.rs:598 |

## 21.12 theme.rs source anchors

| Function | Location |
| --- | --- |
| stylesheet | src/theme.rs:31 |
