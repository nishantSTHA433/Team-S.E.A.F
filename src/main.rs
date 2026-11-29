// REQUEST HISTORY 2026-11-29: Q01 Q04 Q15. Assigned review: Agent 1 Samantha.
// Codex foundation: create the GTK entry point and use Cairo for the reported UTM cursor/rendering issue. Renderer choice is a mitigation, not proof that the hardware bug is solved.
// Recorded requests and explicitly inferred prompts: docs/REVISION_HISTORY.md.
// Work provenance: Codex baseline through Step 06 (460218f) and Step 07a palette integration.
// Later work is credited to Claude AI per user instruction; see docs/WORK_PROVENANCE.md.
mod network;
mod services;
mod setup;
mod theme;
mod tools;
mod ui;

use gtk::prelude::*;

fn main() -> gtk::glib::ExitCode {
    if std::env::args().any(|s| s == "--speed-check") {
        let (tx, _rx) = std::sync::mpsc::channel();
        return match network::speed_test(
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            tx,
        ) {
            Ok(result) => {
                println!("{result}");
                gtk::glib::ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                gtk::glib::ExitCode::FAILURE
            }
        };
    }
    // CPU rendering avoids the virtual GPU corruption seen in UTM. Override explicitly to opt out.
    if std::env::var_os("GSK_RENDERER").is_none() {
        std::env::set_var("GSK_RENDERER", "cairo");
    }
    let app = gtk::Application::builder()
        .application_id("org.lcars.Console")
        .build();
    app.connect_activate(|app| {
        if !setup::present_if_needed(app) {
            ui::build(app);
        }
    });
    app.run()
}
