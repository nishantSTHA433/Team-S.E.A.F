// REQUEST HISTORY 2026-11-29: Q02 Q03 Q17. Assigned review: Agent 3 Sneha; Agent 4 Nishant.
// Request: custom diagnostics and useful tools, including speed-test progress/cancellation. Codex baseline and user-attributed Claude continuation coexist; do not assign all retained utility code to the November redesign.
// Recorded requests and explicitly inferred prompts: docs/REVISION_HISTORY.md.
// Mixed provenance: Codex tools baseline; Claude AI continuation (user-attributed)
// added structured findings and cancellation-result refinements. See docs/WORK_PROVENANCE.md.
use gtk::{glib, prelude::*};
use lcars_desktop::attention::Task;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc,
};
use std::time::{Duration, Instant};
use std::{cell::RefCell, rc::Rc};

fn label(s: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(s));
    l.set_xalign(0.0);
    l.set_wrap(true);
    l
}
fn button(s: &str) -> gtk::Button {
    let b = gtk::Button::with_label(s);
    b.set_height_request(44);
    b
}

fn section(title: &str) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 4);
    b.add_css_class("card");
    let t = label(title);
    t.add_css_class("instrument-title");
    b.append(&t);
    b
}
fn cell(text: &str, class: &str, width: i32) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.set_xalign(0.0);
    l.add_css_class(class);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    if width > 0 {
        l.set_width_request(width);
    }
    l
}
/// Readable findings replace the terminal dump Step 10 forbids.
fn render_findings(
    into: &gtk::Box,
    kernel: &str,
    storage: &[crate::services::StorageRow],
    procs: &[crate::services::ProcessRow],
) {
    crate::ui::clear_focus_within(into);
    while let Some(c) = into.first_child() {
        into.remove(&c);
    }
    let k = section("KERNEL");
    k.append(&cell(kernel.trim(), "file-row", 0));
    into.append(&k);

    let st = section("STORAGE / MOUNTED VOLUMES");
    for row in storage.iter().take(10) {
        let r = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        r.append(&cell(&row.mount, "file-row", 150));
        r.append(&cell(&row.fstype, "muted", 70));
        r.append(&cell(
            &format!("{} / {} free", row.size, row.avail),
            "muted",
            150,
        ));
        let bar = gtk::ProgressBar::new();
        bar.set_fraction(f64::from(row.use_pct) / 100.0);
        bar.set_hexpand(true);
        bar.set_valign(gtk::Align::Center);
        r.append(&bar);
        r.append(&cell(&format!("{}%", row.use_pct), "status", 50));
        st.append(&r);
    }
    if storage.is_empty() {
        st.append(&cell("No volumes reported.", "muted", 0));
    }
    into.append(&st);

    let pr = section("TOP PROCESSES / BY PROCESSOR SHARE");
    let head = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    head.add_css_class("file-headings");
    head.append(&cell("PID", "table-heading", 70));
    head.append(&cell("COMMAND", "table-heading", 200));
    head.append(&cell("CPU", "table-heading", 70));
    head.append(&cell("MEMORY", "table-heading", 70));
    pr.append(&head);
    for row in procs.iter().take(12) {
        let r = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        r.append(&cell(&row.pid.to_string(), "muted", 70));
        r.append(&cell(&row.command, "file-row", 200));
        r.append(&cell(&format!("{:.1}%", row.cpu), "status", 70));
        r.append(&cell(&format!("{:.1}%", row.mem), "muted", 70));
        pr.append(&r);
    }
    if procs.is_empty() {
        pr.append(&cell("No process data available.", "muted", 0));
    }
    into.append(&pr);
}
pub fn speed_panel(demand: crate::ui::TaskDemand) -> (gtk::Box, gtk::Label) {
    let p = gtk::Box::new(gtk::Orientation::Vertical, 10);
    p.add_css_class("modern-panel");
    p.add_css_class("card");
    p.append(&label("SUBSPACE TRANSFER / SPEED TEST"));
    p.append(&label("Cloudflare HTTPS endpoint • downloads 10 MB + uploads 2 MB of generated data. Your IP is visible to Cloudflare. No user files are sent. Single-connection sample; latency includes TLS/HTTP setup."));
    let controls = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let start = button("START 12 MB TEST");
    let stop = button("CANCEL");
    stop.set_sensitive(false);
    controls.append(&start);
    controls.append(&stop);
    p.append(&controls);
    crate::ui::adaptive_row(&controls, p.upcast_ref(), 380);
    let result = label("READY / no test has run");
    result.set_selectable(true);
    p.append(&result);
    let cancel = Arc::new(AtomicBool::new(false));
    let c = cancel.clone();
    stop.connect_clicked(move |_| {
        c.store(true, Ordering::Relaxed);
    });
    let summary = result.clone();
    start.connect_clicked(move |b| {
        demand.borrow_mut().set(Task::Transfer, true);
        b.set_sensitive(false);
        stop.set_sensitive(true);
        cancel.store(false, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel();
        let c = cancel.clone();
        std::thread::spawn(move || {
            let out = crate::network::speed_test(c, tx.clone());
            let _ = tx.send(format!(
                "DONE {}",
                out.unwrap_or_else(|e| format!("TEST FAILED / {e}"))
            ));
        });
        let b = b.clone();
        let stop = stop.clone();
        let result = result.clone();
        let demand = demand.clone();
        let cancelled = cancel.clone();
        glib::timeout_add_local(Duration::from_millis(100), move || {
            while let Ok(message) = rx.try_recv() {
                if let Some(done) = message.strip_prefix("DONE ") {
                    demand.borrow_mut().set(Task::Transfer, false);
                    // A cancelled run must not leave a partial latency reading on
                    // screen, which would read as a completed measurement.
                    if cancelled.load(Ordering::Relaxed) {
                        result.set_text("TEST CANCELLED / no throughput recorded");
                    } else {
                        result.set_text(done);
                    }
                    b.set_sensitive(true);
                    stop.set_sensitive(false);
                    return glib::ControlFlow::Break;
                }
                if !cancelled.load(Ordering::Relaxed) {
                    result.set_text(&message);
                }
            }
            glib::ControlFlow::Continue
        });
    });
    (p, summary)
}

fn stopwatch_panel() -> gtk::Box {
    let panel = section("CHRONOMETER / STOPWATCH");
    let display = label("00:00:00.00");
    display.add_css_class("metric");
    panel.append(&display);

    let controls = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let start_pause = button("START");
    let reset = button("RESET");
    controls.append(&start_pause);
    controls.append(&reset);
    panel.append(&controls);

    // Accumulated time is retained across pauses; the timer only updates the display.
    let state = Rc::new(RefCell::new((Duration::ZERO, None::<Instant>)));
    let timer_state = state.clone();
    let timer_display = display.clone();
    glib::timeout_add_local(Duration::from_millis(40), move || {
        let state = timer_state.borrow();
        let elapsed = state.0 + state.1.map(|started| started.elapsed()).unwrap_or_default();
        let centis = elapsed.as_millis() / 10;
        let hours = centis / 360_000;
        let minutes = (centis / 6_000) % 60;
        let seconds = (centis / 100) % 60;
        let hundredths = centis % 100;
        timer_display.set_text(&format!(
            "{hours:02}:{minutes:02}:{seconds:02}.{hundredths:02}"
        ));
        glib::ControlFlow::Continue
    });

    let button_state = state.clone();
    let button_label = start_pause.clone();
    start_pause.connect_clicked(move |_| {
        let mut state = button_state.borrow_mut();
        if let Some(started) = state.1.take() {
            state.0 += started.elapsed();
            button_label.set_label("RESUME");
        } else {
            state.1 = Some(Instant::now());
            button_label.set_label("PAUSE");
        }
    });
    let reset_state = state.clone();
    let reset_button = start_pause.clone();
    reset.connect_clicked(move |_| {
        *reset_state.borrow_mut() = (Duration::ZERO, None);
        reset_button.set_label("START");
    });
    panel
}

fn terminal_panel() -> gtk::Box {
    let panel = section("LOCAL TERMINAL / READ-ONLY COMMANDS");
    panel.append(&label("Run a limited set of safe system-inspection commands. Commands are launched directly; shell scripts and modifying commands are not supported."));
    let controls = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let input = gtk::Entry::new();
    input.set_hexpand(true);
    input.set_placeholder_text(Some(
        "help, pwd, ls, uname, uptime, df -h, free -h, ip addr, ...",
    ));
    let run = button("RUN");
    controls.append(&input);
    controls.append(&run);
    panel.append(&controls);

    let output = gtk::TextView::new();
    output.set_editable(false);
    output.set_cursor_visible(false);
    output.set_monospace(true);
    output.set_wrap_mode(gtk::WrapMode::WordChar);
    output
        .buffer()
        .set_text("LCARS LOCAL TERMINAL READY\nType 'help' for available commands.\n");
    let scroll = gtk::ScrolledWindow::builder()
        .min_content_height(150)
        .max_content_height(240)
        .child(&output)
        .build();
    panel.append(&scroll);

    let execute: Rc<dyn Fn()> = {
        let input = input.clone();
        let output = output.clone();
        Rc::new(move || {
            let raw = input.text().to_string();
            let command_line = raw.trim();
            if command_line.is_empty() {
                return;
            }
            let buffer = output.buffer();
            let mut end = buffer.end_iter();
            buffer.insert(&mut end, &format!("\n> {command_line}\n"));
            if command_line == "clear" {
                buffer.set_text("LCARS LOCAL TERMINAL READY\n");
                input.set_text("");
                return;
            }
            if command_line == "help" {
                let help = "Available: pwd | ls [path] | whoami | hostname | date | uptime | uname [-a] | df [-h] | free [-h] | ip addr | ip route | ps\nOnly read-only inspection commands are enabled. No shell, scripts, sudo, or system changes.\n";
                let mut end = buffer.end_iter();
                buffer.insert(&mut end, help);
                input.set_text("");
                return;
            }
            let parts: Vec<&str> = command_line.split_whitespace().collect();
            let allowed = matches!(
                parts.as_slice(),
                ["pwd"]
                    | ["whoami"]
                    | ["hostname"]
                    | ["date"]
                    | ["uptime"]
                    | ["ls"]
                    | ["ls", _]
                    | ["uname"]
                    | ["uname", "-a"]
                    | ["df"]
                    | ["df", "-h"]
                    | ["free"]
                    | ["free", "-h"]
                    | ["ip", "addr"]
                    | ["ip", "route"]
                    | ["ps"]
            );
            if !allowed {
                let mut end = buffer.end_iter();
                buffer.insert(
                    &mut end,
                    "COMMAND BLOCKED / not in the read-only allowlist. Type 'help'.\n",
                );
                input.set_text("");
                return;
            }
            let program = parts[0].to_string();
            let args: Vec<String> = parts.iter().skip(1).map(|s| (*s).to_string()).collect();
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
                let result = crate::services::command(&program, &arg_refs)
                    .unwrap_or_else(|e| format!("COMMAND FAILED / {e}"));
                let _ = tx.send(result);
            });
            let output_view = output.clone();
            let input_entry = input.clone();
            glib::timeout_add_local(Duration::from_millis(60), move || match rx.try_recv() {
                Ok(result) => {
                    let buffer = output_view.buffer();
                    let mut end = buffer.end_iter();
                    buffer.insert(&mut end, &format!("{result}\n"));
                    input_entry.set_text("");
                    glib::ControlFlow::Break
                }
                Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
            });
        })
    };
    let run_execute = execute.clone();
    run.connect_clicked(move |_| run_execute());
    input.connect_activate(move |_| execute());
    panel
}

pub fn page(demand: crate::ui::TaskDemand) -> (gtk::Box, gtk::Label, gtk::TextBuffer) {
    let p = gtk::Box::new(gtk::Orientation::Vertical, 14);
    p.add_css_class("modern-section-page");
    p.set_margin_start(24);
    p.set_margin_end(24);
    p.set_margin_top(20);
    p.set_margin_bottom(20);
    let title = label("COMPUTER UTILITIES / 047");
    title.add_css_class("page-title");
    p.append(&title);
    let calc = gtk::Box::new(gtk::Orientation::Vertical, 8);
    calc.add_css_class("card");
    calc.append(&label("LCARS CALCULATOR / TWO-OPERAND ARITHMETIC"));
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let a = gtk::Entry::new();
    a.set_placeholder_text(Some("First number"));
    let b = gtk::Entry::new();
    b.set_placeholder_text(Some("Second number"));
    row.append(&a);
    row.append(&b);
    calc.append(&row);
    crate::ui::adaptive_row(&row, p.upcast_ref(), 520);
    let out = label("0");
    out.add_css_class("metric");
    out.set_selectable(true);
    calc.append(&out);
    let ops = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    for op in ["+", "−", "×", "÷"] {
        let bt = button(op);
        let a = a.clone();
        let b = b.clone();
        let out = out.clone();
        bt.connect_clicked(move |_| {
            out.set_text(&match (a.text().parse::<f64>(), b.text().parse::<f64>()) {
                (Ok(x), Ok(y)) if x.is_finite() && y.is_finite() => match op {
                    "+" => format!("{}", x + y),
                    "−" => format!("{}", x - y),
                    "×" => format!("{}", x * y),
                    _ if y == 0.0 => "Cannot divide by zero".into(),
                    _ => format!("{}", x / y),
                },
                _ => "Enter two finite numbers".into(),
            });
        });
        ops.append(&bt);
    }
    calc.append(&ops);
    p.append(&calc);
    p.append(&stopwatch_panel());
    p.append(&terminal_panel());
    let refresh = button("SCAN SYSTEM / PROCESS DIAGNOSTICS");
    p.append(&refresh);
    let idle = "Read-only scan: kernel, storage, and top processes. No process is terminated.";
    let status = label(idle);
    status.add_css_class("muted");
    p.append(&status);
    let findings = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&findings)
        .min_content_height(220)
        .vexpand(true)
        .build();
    p.append(&scroll);
    // The buffer stays the machine-readable record the overview summary reads.
    let output = gtk::TextView::new();
    output.set_editable(false);
    output.buffer().set_text(idle);
    let summary = output.buffer();
    refresh.connect_clicked(move |b| {
        demand.borrow_mut().set(Task::Diagnostics, true);
        b.set_sensitive(false);
        status.set_text("SCANNING / reading kernel, storage and processes…");
        let (tx, rx) = mpsc::channel::<Result<(String, String, String), String>>();
        std::thread::spawn(move || {
            let kernel = crate::services::command("uname", &["-srmo"]);
            let storage = crate::services::command("df", &["-hT"]);
            let procs =
                crate::services::command("ps", &["-eo", "pid,comm,pcpu,pmem", "--sort=-pcpu"]);
            let _ = tx.send(match (kernel, storage, procs) {
                (Ok(k), Ok(s), Ok(p)) => Ok((k, s, p)),
                (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => Err(e),
            });
        });
        let b = b.clone();
        let output = output.clone();
        let demand = demand.clone();
        let findings = findings.clone();
        let status = status.clone();
        glib::timeout_add_local(Duration::from_millis(150), move || match rx.try_recv() {
            Ok(Ok((kernel, storage_raw, procs_raw))) => {
                demand.borrow_mut().set(Task::Diagnostics, false);
                let storage = crate::services::parse_storage(&storage_raw);
                let procs = crate::services::parse_processes(&procs_raw);
                render_findings(&findings, &kernel, &storage, &procs);
                status.set_text(&format!(
                    "SCAN COMPLETE / {} volumes, {} processes / read-only, nothing terminated",
                    storage.len(),
                    procs.len()
                ));
                output.buffer().set_text(&format!(
                    "KERNEL\n{kernel}\nSTORAGE\n{storage_raw}\nPROCESSES\n{procs_raw}"
                ));
                b.set_sensitive(true);
                glib::ControlFlow::Break
            }
            Ok(Err(e)) => {
                demand.borrow_mut().set(Task::Diagnostics, false);
                status.set_text(&format!("SCAN FAILED / {e}"));
                output.buffer().set_text(&format!("SCAN FAILED / {e}"));
                b.set_sensitive(true);
                glib::ControlFlow::Break
            }
            Err(_) => glib::ControlFlow::Continue,
        });
    });
    (p, out, summary)
}
