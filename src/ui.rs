// REQUEST HISTORY 2026-11-29: Q02 Q05 Q07 Q09 Q12 Q17. Assigned review: Agents 2 Ben, 3 Sneha, 4 Nishant, 5 Adam and 6 Vontrell.
// Mixed UI history: Codex foundation and focus-warning repairs; Claude continuation by user instruction; Nishant confirmed November redesign. Current sidebar supersedes the requested historical bottom taskbar. Retained media code is not connected to current Files selection.
// Recorded requests and explicitly inferred prompts: docs/REVISION_HISTORY.md.
// Mixed provenance: Codex baseline; Claude AI continuation (user-attributed): emblem,
// Files detail pane, structured network findings and app-return refinements.
// See docs/WORK_PROVENANCE.md for boundaries and verification qualifications.
pub(crate) type TaskDemand = Rc<RefCell<lcars_desktop::attention::Demand>>;
fn draw_emblem(_: &gtk::DrawingArea, cr: &gtk::cairo::Context, w: i32, h: i32) {
    let cx = w as f64 / 2.0;
    let cy = h as f64 / 2.0;
    cr.set_source_rgb(0.03, 0.03, 0.15);
    cr.arc(cx, cy, 52.0, 0.0, std::f64::consts::TAU);
    let _ = cr.fill();
    let (r, g, b) = crate::theme::rgb(crate::theme::LILAC);
    cr.set_source_rgb(r, g, b);
    cr.set_line_width(2.0);
    cr.arc(cx, cy, 54.0, 0.0, std::f64::consts::TAU);
    let _ = cr.stroke();
    for i in 0..36 {
        let angle = i as f64 * 2.39996;
        let radius = 8.0 + (i as f64 * 7.0) % 43.0;
        cr.arc(
            cx + angle.cos() * radius,
            cy + angle.sin() * radius,
            if i % 5 == 0 { 1.6 } else { 0.7 },
            0.0,
            std::f64::consts::TAU,
        );
        let _ = cr.fill();
    }
    // Paired leaf silhouettes frame the star field without raster scaling artifacts.
    let (r, g, b) = crate::theme::rgb(crate::theme::MUTED);
    cr.set_source_rgb(r, g, b);
    for side in [-1.0, 1.0] {
        for i in 0..9 {
            let a = -1.05 + i as f64 * 0.24;
            let x = cx + side * 65.0 * a.cos();
            let y = cy + 66.0 * a.sin();
            cr.move_to(x, y + 9.0);
            cr.curve_to(
                x + side * 13.0,
                y + 3.0,
                x + side * 10.0,
                y - 10.0,
                x + side * 8.0,
                y - 15.0,
            );
            cr.curve_to(x + side * 2.0, y - 6.0, x - side * 4.0, y - 2.0, x, y + 9.0);
            let _ = cr.fill();
        }
    }
    cr.move_to(cx, cy - 22.0);
    cr.line_to(cx + 5.0, cy - 4.0);
    cr.line_to(cx + 22.0, cy);
    cr.line_to(cx + 5.0, cy + 4.0);
    cr.line_to(cx, cy + 22.0);
    cr.line_to(cx - 5.0, cy + 4.0);
    cr.line_to(cx - 22.0, cy);
    cr.line_to(cx - 5.0, cy - 4.0);
    cr.close_path();
    let _ = cr.fill();
}

use crate::services::{self, Preferences};
use gtk::{gio, glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

fn label(text: &str, class: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.set_xalign(0.0);
    l.add_css_class(class);
    l.set_wrap(true);
    l
}

fn column(spacing: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Vertical, spacing)
}
fn row(spacing: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Horizontal, spacing)
}

/// Reflow existing children without rebuilding their values or signal connections.
pub(crate) fn adaptive_row(container: &gtk::Box, owner: &gtk::Widget, breakpoint: i32) {
    let weak = container.downgrade();
    let owner = owner.downgrade();
    let vertical = Cell::new(false);
    container.add_tick_callback(move |_, _| {
        let (Some(row), Some(owner)) = (weak.upgrade(), owner.upgrade()) else {
            return glib::ControlFlow::Break;
        };
        let width = owner.width();
        if width > 0 {
            let next = if vertical.get() {
                width < breakpoint + 24
            } else {
                width < breakpoint
            };
            if next != vertical.get() {
                vertical.set(next);
                row.set_orientation(if next {
                    gtk::Orientation::Vertical
                } else {
                    gtk::Orientation::Horizontal
                });
            }
        }
        glib::ControlFlow::Continue
    });
}

fn button(text: &str, class: &str) -> gtk::Button {
    let b = gtk::Button::with_label(text);
    b.add_css_class(class);
    b.set_height_request(48);
    b
}

fn page(title: &str, subtitle: &str) -> gtk::Box {
    let p = column(10);
    p.add_css_class("modern-section-page");
    p.set_margin_top(10);
    p.set_margin_bottom(10);
    p.set_margin_start(24);
    p.set_margin_end(24);
    let titlebar = row(3);
    let heading = label(title, "page-title");
    heading.set_hexpand(true);
    titlebar.append(&heading);
    for class in [
        "title-segment-coral",
        "title-segment-lilac",
        "title-segment-amber",
    ] {
        let segment = column(0);
        segment.add_css_class(class);
        segment.set_width_request(20);
        titlebar.append(&segment);
    }
    p.append(&titlebar);
    p.append(&label(subtitle, "muted"));
    p
}

fn scrolled(widget: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(widget)
        .hexpand(true)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build()
}

fn card(title: &str) -> (gtk::Box, gtk::Label, gtk::ProgressBar) {
    let c = column(12);
    c.add_css_class("card");
    c.set_hexpand(true);
    c.add_css_class("telemetry-panel");
    c.append(&label(title, "instrument-title"));
    let value = label("—", "metric");
    let bar = gtk::ProgressBar::new();
    c.append(&value);
    c.append(&bar);
    (c, value, bar)
}

type Navigate = Rc<dyn Fn(&str)>;
type SetMode = Rc<dyn Fn(bool)>;
const PANELS: [(&str, &str); 6] = lcars_desktop::workspace::PANEL_CATALOG;

#[path = "console.rs"]
mod console;

/// Retained for an optional future Start menu.
#[allow(dead_code)]
// REQUEST LINK: Q09: user requested a bottom LCARS Start menu after removing left navigation. Historical helper retained; approved November sidebar supersedes this normal navigation route.
fn start_menu(navigate: Navigate) -> gtk::MenuButton {
    let start = gtk::MenuButton::new();
    start.set_label("LCARS / START");
    start.set_direction(gtk::ArrowType::Up);
    start.set_height_request(48);
    start.add_css_class("start-button");
    let popup = gtk::Popover::new();
    popup.set_position(gtk::PositionType::Top);
    popup.set_has_arrow(false);
    popup.add_css_class("lcars-start-menu");
    let panel = column(10);
    panel.set_width_request(560);
    panel.append(&label("LCARS / SYSTEM ACCESS 047", "page-title"));
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("SEARCH INSTALLED APPLICATIONS"));
    search.set_height_request(48);
    panel.append(&search);
    let content = row(12);
    let applications = column(6);
    applications.set_hexpand(true);
    applications.append(&label("FEDORA APPLICATIONS", "instrument-title"));
    let list = gtk::ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::None);
    list.add_css_class("directory");
    let report = label("Select a system or application.", "muted");
    let mut apps = gio::AppInfo::all();
    apps.retain(|app| app.should_show());
    apps.sort_by_key(|app| app.display_name().to_lowercase());
    let rows: Rc<Vec<(String, gtk::ListBoxRow)>> = Rc::new(
        apps.into_iter()
            .map(|app| {
                let name = app.display_name().to_string();
                let entry = button(&name, "start-app");
                entry.set_hexpand(true);
                entry.set_tooltip_text(app.description().as_deref());
                if let Some(label) = entry.child().and_then(|w| w.downcast::<gtk::Label>().ok()) {
                    label.set_xalign(0.0);
                    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
                }
                let weak_popup = popup.downgrade();
                let report = report.clone();
                entry.connect_clicked(move |_| {
                    match app.launch(&[], None::<&gio::AppLaunchContext>) {
                        Ok(()) => {
                            report.set_text("Application launched.");
                            if let Some(p) = weak_popup.upgrade() {
                                p.popdown();
                            }
                        }
                        Err(e) => report.set_text(&format!("Launch failed: {e}")),
                    }
                });
                let r = gtk::ListBoxRow::new();
                r.set_child(Some(&entry));
                list.append(&r);
                (name.to_lowercase(), r)
            })
            .collect(),
    );
    let app_scroll = scrolled(&list);
    app_scroll.set_min_content_height(220);
    app_scroll.set_max_content_height(260);
    applications.append(&app_scroll);
    let no_results = label("No matching applications.", "muted");
    no_results.set_visible(rows.is_empty());
    applications.append(&no_results);
    search.connect_search_changed(move |search| {
        let query = search.text().to_lowercase();
        let mut matches = 0;
        for (name, row) in rows.iter() {
            let visible = name.contains(&query);
            row.set_visible(visible);
            if visible {
                matches += 1;
            }
        }
        no_results.set_visible(matches == 0);
    });
    content.append(&applications);
    let systems = column(5);
    systems.set_width_request(170);
    systems.append(&label("CONSOLE SYSTEMS", "instrument-title"));
    for (target, title) in PANELS {
        let entry = button(title, "start-system");
        let go = navigate.clone();
        let weak_popup = popup.downgrade();
        entry.connect_clicked(move |_| {
            if let Some(p) = weak_popup.upgrade() {
                p.popdown();
            }
            go(target);
        });
        systems.append(&entry);
    }
    content.append(&systems);
    panel.append(&content);
    let layout_controls = row(6);
    for (target, title) in [
        ("__home", "HOME"),
        ("__arrange", "ARRANGE"),
        ("__auto", "AUTO FIT"),
    ] {
        let entry = button(title, "start-system");
        entry.set_hexpand(true);
        let go = navigate.clone();
        let weak_popup = popup.downgrade();
        entry.connect_clicked(move |_| {
            if let Some(p) = weak_popup.upgrade() {
                p.popdown();
            }
            go(target);
        });
        layout_controls.append(&entry);
    }
    panel.append(&layout_controls);
    panel.append(&report);
    popup.set_child(Some(&panel));
    start.set_popover(Some(&popup));
    start
}

pub fn build(app: &gtk::Application) {
    let css = gtk::CssProvider::new();
    css.load_from_data(&crate::theme::stylesheet());
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().expect("Display required"),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("LCARS • Fedora Operations")
        .decorated(false)
        .default_width(1080)
        .default_height(700)
        .build();
    // Start in Desktop Mode every time; Console Mode remains available in Settings.
    let mut startup_preferences = Preferences::load();
    startup_preferences.workspace_mode = false;
    let preferences = Rc::new(RefCell::new(startup_preferences));
    let console_data = Rc::new(RefCell::new(console::InstrumentData::default()));
    let root = column(0);
    let header = row(5);
    header.add_css_class("masthead");
    let brand = label("LCARS 40282", "brand");
    // The draggable masthead is a single-line control, not wrapping page text.
    brand.set_wrap(false);
    let cap = column(0);
    cap.add_css_class("header-cap");
    cap.set_width_request(18);
    header.append(&cap);
    header.append(&brand);
    let badge = gtk::DrawingArea::new();
    badge.set_content_width(32);
    badge.set_content_height(32);
    badge.set_draw_func(|area, cr, w, h| {
        let _ = cr.save();
        cr.scale(w as f64 / 160.0, h as f64 / 160.0);
        draw_emblem(area, cr, 160, 160);
        let _ = cr.restore();
    });
    header.append(&badge);
    let sub = label("", "masthead-sub");
    sub.set_wrap(false);
    sub.set_hexpand(true);
    header.append(&sub);
    let full = button("FULLSCREEN", "compact");
    let weak_window = window.downgrade();
    full.connect_clicked(move |_| {
        if let Some(w) = weak_window.upgrade() {
            if w.is_fullscreen() {
                w.unfullscreen();
            } else {
                w.fullscreen();
            }
        }
    });

    let quit = button("EXIT", "header-exit");
    quit.set_height_request(32);
    let weak_app = app.downgrade();
    quit.connect_clicked(move |_| {
        if let Some(a) = weak_app.upgrade() {
            a.quit();
        }
    });

    header.append(&quit);
    root.append(&gtk::WindowHandle::builder().child(&header).build());
    let body = row(0);
    body.set_vexpand(true);
    let stack = gtk::Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    stack.set_transition_type(gtk::StackTransitionType::None);
    let dashboard = page(
        "SYSTEM OVERVIEW",
        &format!(
            "FEDORA / {}     •     LIVE GUEST TELEMETRY",
            services::system_architecture().to_uppercase()
        ),
    );
    dashboard.set_vexpand(true);
    dashboard.set_hexpand(true);
    dashboard.add_css_class("home-dashboard");
    let hero = row(12);
    hero.set_hexpand(true);
    hero.set_vexpand(true);
    let hero_text = column(12);
    hero_text.set_vexpand(true);
    hero_text.set_valign(gtk::Align::Center);
    hero_text.set_hexpand(true);
    hero_text.set_size_request(140, -1);
    hero_text.append(&label("SYSTEM AVAILABLE", "hero"));
    hero_text.append(&label("STATION ID 1440–900  /  OPERATIONS ONLINE", "muted"));
    hero_text.append(&label("LOCAL SYSTEM TIME", "instrument-title"));
    let home_time = label(
        &glib::DateTime::now_local()
            .and_then(|t| t.format("%I:%M:%S %p"))
            .map(|s| s.to_string())
            .unwrap_or_else(|_| "--:--:--".to_string()),
        "hero",
    );
    home_time.set_selectable(true);
    hero_text.append(&home_time);
    let emblem = gtk::DrawingArea::new();
    emblem.set_content_width(190);
    emblem.set_content_height(190);
    emblem.set_hexpand(true);
    emblem.set_vexpand(true);
    emblem.set_draw_func(draw_emblem);
    hero.append(&emblem);

    // Compact live resource meters use the open space beside the station emblem.
    let resource_panel = column(12);
    resource_panel.add_css_class("history-panel");
    resource_panel.set_width_request(220);
    resource_panel.set_hexpand(true);
    resource_panel.set_vexpand(true);
    resource_panel.append(&label("RESOURCE LOAD", "instrument-title"));
    let cpu_mini_value = label("CPU  /  —", "graph-scale");
    cpu_mini_value.add_css_class("cpu-meter-label");
    let cpu_mini_bar = gtk::ProgressBar::new();
    cpu_mini_bar.add_css_class("cpu-meter");
    cpu_mini_bar.set_show_text(false);
    cpu_mini_bar.set_height_request(24);
    resource_panel.append(&cpu_mini_value);
    resource_panel.append(&cpu_mini_bar);
    let ram_mini_value = label("RAM  /  —", "graph-scale");
    ram_mini_value.add_css_class("ram-meter-label");
    let ram_mini_bar = gtk::ProgressBar::new();
    ram_mini_bar.add_css_class("ram-meter");
    ram_mini_bar.set_show_text(false);
    ram_mini_bar.set_height_request(24);
    resource_panel.append(&ram_mini_value);
    resource_panel.append(&ram_mini_bar);
    let storage_mini_value = label("STORAGE  /  —", "graph-scale");
    storage_mini_value.add_css_class("storage-meter-label");
    let storage_mini_bar = gtk::ProgressBar::new();
    storage_mini_bar.add_css_class("storage-meter");
    storage_mini_bar.set_show_text(false);
    storage_mini_bar.set_height_request(24);
    resource_panel.append(&storage_mini_value);
    resource_panel.append(&storage_mini_bar);
    hero.append(&resource_panel);
    hero.append(&hero_text);
    let history = Rc::new(RefCell::new(VecDeque::<f64>::with_capacity(60)));
    let history_panel = column(12);
    history_panel.add_css_class("history-panel");
    history_panel.set_width_request(220);
    history_panel.set_hexpand(true);
    history_panel.set_vexpand(true);
    history_panel.append(&label("CPU / RECENT HISTORY", "instrument-title"));
    let plot = gtk::DrawingArea::new();
    plot.set_content_width(200);
    plot.set_content_height(140);
    plot.set_hexpand(true);
    plot.set_vexpand(true);
    plot.set_tooltip_text(Some(
        "CPU utilization: 0–100%. Up to 60 recent telemetry samples; newest at right.",
    ));
    let samples = history.clone();
    plot.set_draw_func(move |_, cr, w, h| {
        let width = (w - 2).max(1) as f64;
        let height = (h - 2).max(1) as f64;
        cr.set_source_rgb(0.20, 0.16, 0.28);
        cr.set_line_width(1.0);
        for i in 0..=4 {
            let y = 1.0 + height * i as f64 / 4.0;
            cr.move_to(1.0, y);
            cr.line_to(width + 1.0, y);
        }
        for i in 0..=10 {
            let x = 1.0 + width * i as f64 / 10.0;
            cr.move_to(x, 1.0);
            cr.line_to(x, height + 1.0);
        }
        let _ = cr.stroke();
        cr.set_source_rgb(1.0, 0.76, 0.31);
        cr.set_line_width(1.5);
        let values = samples.borrow();
        for (i, value) in values.iter().enumerate() {
            let x = 1.0 + width * (60 - values.len() + i) as f64 / 59.0;
            let y = 1.0 + height * (1.0 - value / 100.0);
            if i == 0 {
                cr.move_to(x, y);
            } else {
                cr.line_to(x, y);
            }
        }
        let _ = cr.stroke();
    });
    history_panel.append(&plot);
    history_panel.append(&label("0–100% / LIVE SAMPLES", "graph-scale"));
    hero.append(&history_panel);
    dashboard.append(&hero);
    adaptive_row(&hero, dashboard.upcast_ref(), 900);
    let metrics = gtk::Grid::builder()
        .column_spacing(14)
        .row_spacing(14)
        .column_homogeneous(true)
        .build();
    metrics.set_vexpand(true);
    metrics.set_hexpand(true);
    let (cpu_card, cpu_value, cpu_bar) = card("01 / PROCESSOR LOAD");
    let (mem_card, mem_value, mem_bar) = card("02 / MEMORY UTILIZATION");
    let (net_card, net_value, net_bar) = card("03 / NETWORK RECEIVE");
    net_bar.set_visible(false);
    let (time_card, time_value, time_bar) = card("04 / SYSTEM UPTIME");
    for metric_card in [&cpu_card, &mem_card, &net_card, &time_card] {
        metric_card.set_vexpand(true);
    }
    time_bar.set_visible(false);
    metrics.attach(&cpu_card, 0, 0, 1, 1);
    metrics.attach(&mem_card, 1, 0, 1, 1);
    metrics.attach(&net_card, 0, 1, 1, 1);
    metrics.attach(&time_card, 1, 1, 1, 1);
    dashboard.append(&metrics);
    let weak_metrics = metrics.downgrade();
    let weak_dashboard = dashboard.downgrade();
    let metric_cards = [
        cpu_card.clone(),
        mem_card.clone(),
        net_card.clone(),
        time_card.clone(),
    ];
    let one_column = Cell::new(false);
    dashboard.add_tick_callback(move |_, _| {
        let (Some(grid), Some(page)) = (weak_metrics.upgrade(), weak_dashboard.upgrade()) else {
            return glib::ControlFlow::Break;
        };
        let narrow = if one_column.get() {
            page.width() < 584
        } else {
            page.width() < 560
        };
        if narrow != one_column.get() && page.width() > 0 {
            one_column.set(narrow);
            for card in &metric_cards {
                grid.remove(card);
            }
            for (i, card) in metric_cards.iter().enumerate() {
                grid.attach(
                    card,
                    if narrow { 0 } else { (i % 2) as i32 },
                    if narrow { i as i32 } else { (i / 2) as i32 },
                    1,
                    1,
                );
            }
        }
        glib::ControlFlow::Continue
    });
    stack.add_named(&scrolled(&dashboard), Some("dashboard"));
    stack.add_named(
        &scrolled(&files_page(&window, &console_data)),
        Some("files"),
    );
    let (network_page, network_status) = network_page(&console_data);
    stack.add_named(&scrolled(&network_page), Some("network"));
    stack.add_named(&scrolled(&applications_page(&console_data)), Some("apps"));
    let (tools_page, calculator, diagnostics) =
        crate::tools::page(console_data.borrow().demand.clone());
    tools_page.add_css_class("modern-files-page");
    console_data.borrow_mut().sources.calculator = Some(calculator);
    console_data.borrow_mut().sources.diagnostics = Some(diagnostics);
    stack.add_named(&scrolled(&tools_page), Some("tools"));
    let settings = settings_page(&preferences);
    // Internal mode state is retained for existing workspace/navigation behavior.
    // It is intentionally not added to the Settings page.
    let workspace_toggle = gtk::CheckButton::new();
    workspace_toggle.set_active(preferences.borrow().workspace_mode);
    stack.add_named(&scrolled(&settings), Some("settings"));
    stack.set_visible_child_name("dashboard");
    let (page_host, navigate_panel, set_mode) =
        console::build(&stack, &preferences, console_data.clone());
    let cfg = preferences.clone();
    let apply_mode = set_mode.clone();
    workspace_toggle.connect_toggled(move |toggle| {
        apply_mode(toggle.is_active());
        cfg.borrow_mut().workspace_mode = toggle.is_active();
        let _ = cfg.borrow().save();
    });
    set_mode(preferences.borrow().workspace_mode);
    let navigate_panel: Navigate = {
        let go = navigate_panel.clone();
        let toggle = workspace_toggle.clone();
        Rc::new(move |name| {
            // In Desktop Mode, HOME in the Start menu means the dashboard;
            // it must not unexpectedly switch the whole application to Console Mode.
            if name == "__home" && !toggle.is_active() {
                go("dashboard");
                return;
            }
            // Arrange and Auto Fit are Console Mode commands, so entering that
            // mode is intentional only when one of those commands is selected.
            if (name == "__arrange" || name == "__auto") && !toggle.is_active() {
                toggle.set_active(true);
            }
            go(name);
        })
    };
    // Console layout commands are not presented inside Settings.
    // Permanent LCARS elbow navigation rail: it remains visible at all times.
    let sidebar = column(8);
    sidebar.add_css_class("history-panel");
    sidebar.add_css_class("lcars-elbow-sidebar");
    sidebar.set_width_request(232);
    sidebar.set_hexpand(false);
    sidebar.set_halign(gtk::Align::Start);
    sidebar.set_homogeneous(false);
    sidebar.set_valign(gtk::Align::Fill);
    sidebar.set_margin_top(12);
    sidebar.set_margin_bottom(12);
    sidebar.set_margin_start(10);
    sidebar.set_margin_end(8);

    let sidebar_header = row(4);
    sidebar_header.add_css_class("lcars-elbow-header");
    let sidebar_title = label("LCARS / ACCESS", "instrument-title");
    sidebar_title.set_hexpand(true);
    sidebar_header.append(&sidebar_title);
    sidebar.append(&sidebar_header);

    let mut sidebar_buttons: Vec<(String, gtk::Button, gtk::Label)> = Vec::new();
    for (title, target) in [
        ("HOME", "dashboard"),
        ("FILES", "files"),
        ("NETWORK", "network"),
        ("APPS", "apps"),
        ("TOOLS", "tools"),
        ("SETTINGS", "settings"),
    ] {
        let entry = gtk::Button::new();
        entry.add_css_class("dock-button");
        entry.add_css_class("sidebar-nav-button");
        entry.add_css_class("lcars-elbow-item");
        entry.set_size_request(-1, 54);
        entry.set_height_request(54);
        entry.set_vexpand(false);
        entry.set_valign(gtk::Align::Start);
        entry.set_hexpand(true);
        entry.set_halign(gtk::Align::Fill);
        entry.set_tooltip_text(Some(title));

        let contents = row(8);
        contents.add_css_class("sidebar-nav-content");
        let marker = column(0);
        marker.add_css_class("sidebar-active-marker");
        marker.set_size_request(9, 34);
        let name = label(title, "sidebar-nav-label");
        name.set_hexpand(true);
        name.set_halign(gtk::Align::Start);
        let arrow = label("›", "sidebar-active-arrow");
        arrow.set_visible(false);
        contents.append(&marker);
        contents.append(&name);
        contents.append(&arrow);
        entry.set_child(Some(&contents));

        let navigate = navigate_panel.clone();
        entry.connect_clicked(move |_| navigate(target));
        sidebar.append(&entry);
        sidebar_buttons.push((target.to_string(), entry, arrow));
    }

    // HOME is the initial page, so its LCARS marker and arrow are visible at startup.
    if let Some((_, home_button, home_arrow)) = sidebar_buttons
        .iter()
        .find(|(target, _, _)| target == "dashboard")
    {
        home_button.add_css_class("current-section");
        home_arrow.set_visible(true);
    }
    let section_buttons = sidebar_buttons.clone();
    stack.connect_visible_child_name_notify(move |visible_stack| {
        let current = visible_stack.visible_child_name();
        for (target, nav_button, arrow) in &section_buttons {
            let is_current = current.as_deref() == Some(target.as_str());
            if is_current {
                nav_button.add_css_class("current-section");
            } else {
                nav_button.remove_css_class("current-section");
            }
            arrow.set_visible(is_current);
        }
    });

    full.add_css_class("sidebar-nav-button");
    full.add_css_class("lcars-elbow-item");
    full.set_size_request(-1, 54);
    full.set_height_request(54);
    full.set_vexpand(false);
    full.set_valign(gtk::Align::Start);
    full.set_hexpand(true);
    full.set_halign(gtk::Align::Fill);
    full.set_tooltip_text(Some("Toggle fullscreen"));
    sidebar.append(&full);

    page_host.set_hexpand(true);
    page_host.set_halign(gtk::Align::Fill);
    body.append(&sidebar);
    body.append(&page_host);
    root.append(&body);
    let footer = row(12);
    footer.add_css_class("footer");
    let indicator = label("CHECKING NETWORK", "status");
    indicator.set_ellipsize(gtk::pango::EllipsizeMode::End);
    indicator.set_max_width_chars(22);
    indicator.set_width_chars(22);

    // Compact Wi-Fi status control replaces the old LCARS / START menu.
    // Clicking it opens the Network page; its symbol follows NetworkManager state.
    let wifi_image = gtk::Image::from_icon_name("network-wireless-acquiring-symbolic");
    wifi_image.set_pixel_size(24);
    let wifi_button = gtk::Button::new();
    wifi_button.set_child(Some(&wifi_image));
    wifi_button.add_css_class("wifi-status-button");
    wifi_button.set_tooltip_text(Some("Network status: checking"));
    // The Wi-Fi status button is a desktop navigation shortcut only.
    // If Console Mode is active, explicitly return to Desktop Mode first,
    // then open the Network page. Repeated clicks must never toggle modes.
    let open_network = navigate_panel.clone();
    let desktop_mode_toggle = workspace_toggle.clone();
    wifi_button.connect_clicked(move |_| {
        if desktop_mode_toggle.is_active() {
            desktop_mode_toggle.set_active(false);
        }
        open_network("network");
    });

    let clock = label("", "console-clock");
    footer.append(&wifi_button);
    footer.append(&indicator);
    footer.append(&clock);
    root.append(&footer);
    let alert = label("", "alert-banner");
    alert.set_visible(false);
    root.prepend(&alert);
    window.set_child(Some(&root));
    window.set_cursor_from_name(Some("default"));
    let motion = gtk::EventControllerMotion::new();
    let weak_cursor = window.downgrade();
    motion.connect_enter(move |_, _, _| {
        if let Some(w) = weak_cursor.upgrade() {
            w.set_cursor_from_name(Some("default"));
        }
    });
    window.add_controller(motion);
    let notification_app = app.clone();
    let network_indicator = indicator.clone();
    let network_icon = wifi_image.clone();
    let network_button = wifi_button.clone();
    let ns = network_status.clone();
    let prefs = preferences.clone();
    let last_state = Rc::new(RefCell::new(String::new()));
    crate::network::subscribe(move |state| {
        let (icon_name, status_text) = match state.as_str() {
            "ONLINE" => ("network-wireless-signal-excellent-symbolic", "Connected"),
            "LOCAL / UNVERIFIED" => ("network-wireless-signal-good-symbolic", "Local connection"),
            "LIMITED" => (
                "network-wireless-signal-weak-symbolic",
                "Limited connection",
            ),
            "CAPTIVE PORTAL" => ("network-wireless-signal-weak-symbolic", "Sign-in required"),
            "OFFLINE" => ("network-wireless-offline-symbolic", "Offline"),
            _ => ("network-wireless-acquiring-symbolic", "Status unknown"),
        };
        network_icon.set_icon_name(Some(icon_name));
        if state == "OFFLINE" {
            network_button.add_css_class("network-offline");
        } else {
            network_button.remove_css_class("network-offline");
        }
        network_button.set_tooltip_text(Some(&format!("Network: {status_text}")));
        network_indicator.set_text(&format!("NETWORK {state}"));
        ns.set_text(&format!("{state} / NetworkManager live events"));
        let degraded = state != "ONLINE";
        alert.set_visible(degraded);
        alert.set_text(&format!("COMMUNICATIONS ALERT / {state}"));
        if degraded {
            network_indicator.add_css_class("warning");
        } else {
            network_indicator.remove_css_class("warning");
        }
        let mut previous = last_state.borrow_mut();
        if *previous != state {
            if !previous.is_empty() || degraded {
                let notification = gio::Notification::new(if degraded {
                    "LCARS: connection unavailable"
                } else {
                    "LCARS: connection restored"
                });
                notification.set_body(Some(&format!("Network state: {state}")));
                notification.set_priority(if degraded {
                    gio::NotificationPriority::Urgent
                } else {
                    gio::NotificationPriority::Normal
                });
                notification_app.send_notification(Some("lcars-network"), &notification);
                if prefs.borrow().sound {
                    std::thread::spawn(|| {
                        let _ = services::command("canberra-gtk-play", &["-i", "dialog-warning"]);
                    });
                }
            }
            let log_dir = services::home().join(".local/state/lcars-desktop");
            let _ = std::fs::create_dir_all(&log_dir);
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(log_dir.join("network-events.log"))
            {
                let _ = writeln!(
                    f,
                    "{} {state}",
                    glib::DateTime::now_local()
                        .and_then(|d| d.format("%Y-%m-%d %H:%M:%S"))
                        .map(|v| v.to_string())
                        .unwrap_or_default()
                );
            }
            *previous = state;
        }
    });
    let keys = gtk::EventControllerKey::new();
    let weak = window.downgrade();
    let shortcut_navigation = navigate_panel.clone();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        if modifiers.contains(gtk::gdk::ModifierType::ALT_MASK) {
            let target = match key {
                gtk::gdk::Key::_1 => Some("dashboard"),
                gtk::gdk::Key::_2 => Some("files"),
                gtk::gdk::Key::_3 => Some("network"),
                gtk::gdk::Key::_4 => Some("apps"),
                gtk::gdk::Key::_5 => Some("tools"),
                gtk::gdk::Key::_6 => Some("settings"),
                _ => None,
            };
            if let Some(target) = target {
                shortcut_navigation(target);
                return glib::Propagation::Stop;
            }
        }
        if let Some(w) = weak.upgrade() {
            if key == gtk::gdk::Key::Escape {
                w.unfullscreen();
                return glib::Propagation::Stop;
            }
            if key == gtk::gdk::Key::F11 {
                if w.is_fullscreen() {
                    w.unfullscreen();
                } else {
                    w.fullscreen();
                }
                return glib::Propagation::Stop;
            }
        }
        glib::Propagation::Proceed
    });
    window.add_controller(keys);
    let adaptive_prefs = preferences.clone();
    let compact_hero = hero.clone();
    let dashboard_for_layout = dashboard.clone();
    let rx = services::monitor();
    let mut last_update = std::time::Instant::now();
    let weak = window.downgrade();
    glib::timeout_add_local(Duration::from_millis(250), move || {
        if weak.upgrade().is_none() {
            return glib::ControlFlow::Break;
        }
        let available_height = dashboard_for_layout
            .ancestor(gtk::ScrolledWindow::static_type())
            .map(|w| w.height())
            .unwrap_or(700);
        compact_hero
            .set_visible(!adaptive_prefs.borrow().workspace_mode || available_height >= 440);
        while let Ok(s) = rx.try_recv() {
            console_data.borrow_mut().update(&s);
            last_update = std::time::Instant::now();
            {
                let mut samples = history.borrow_mut();
                if samples.len() == 60 {
                    samples.pop_front();
                }
                samples.push_back(s.cpu.clamp(0.0, 100.0));
            }
            plot.queue_draw();
            cpu_value.set_text(&format!("{:.0}%", s.cpu));
            cpu_bar.set_fraction(s.cpu / 100.0);
            cpu_mini_value.set_text(&format!("CPU  /  {:.0}%", s.cpu));
            cpu_mini_bar.set_fraction((s.cpu / 100.0).clamp(0.0, 1.0));
            let memory_fraction = if s.memory_total > 0 {
                s.memory_used as f64 / s.memory_total as f64
            } else {
                0.0
            };
            ram_mini_value.set_text(&format!("RAM  /  {:.0}%", memory_fraction * 100.0));
            ram_mini_bar.set_fraction(memory_fraction.clamp(0.0, 1.0));
            mem_value.set_text(&format!(
                "{:.1} / {:.1} GiB",
                s.memory_used as f64 / 1073741824.0,
                s.memory_total as f64 / 1073741824.0
            ));
            mem_bar.set_fraction(if s.memory_total > 0 {
                s.memory_used as f64 / s.memory_total as f64
            } else {
                0.0
            });
            net_value.set_text(&format!("{:.0} KiB/s", s.received as f64 / 1024.0));
            time_value.set_text(&format!(
                "{:02}h {:02}m",
                s.uptime / 3600,
                (s.uptime % 3600) / 60
            ));
            let storage_fields: Vec<&str> = s.storage.split_whitespace().collect();
            if let Some(percent) = storage_fields
                .get(3)
                .and_then(|v| v.trim_end_matches('%').parse::<f64>().ok())
            {
                storage_mini_value.set_text(&format!("STORAGE  /  {:.0}%", percent));
                storage_mini_bar.set_fraction((percent / 100.0).clamp(0.0, 1.0));
            } else {
                storage_mini_value.set_text("STORAGE  /  N/A");
                storage_mini_bar.set_fraction(0.0);
            }
            if !s.error.is_empty() {
                indicator.set_tooltip_text(Some(&s.error));
            }
        }
        home_time.set_text(
            &glib::DateTime::now_local()
                .and_then(|t| t.format("%I:%M:%S %p"))
                .map(|s| s.to_string())
                .unwrap_or_else(|_| "--:--:--".to_string()),
        );
        clock.set_text(&format!(
            "{}  /  {}",
            glib::DateTime::now_local()
                .and_then(|t| t.format("%I:%M:%S %p"))
                .map(|s| s.to_string())
                .unwrap_or_default(),
            if last_update.elapsed().as_secs() > 20 {
                "DATA STALE"
            } else {
                "LIVE"
            }
        ));
        glib::ControlFlow::Continue
    });
    window.present();
}

// REQUEST LINK: Q17: Nishant November settings work is user-confirmed. Agent 6 is the assigned shell owner, not a claim of implementation authorship.
fn settings_page(prefs: &Rc<RefCell<Preferences>>) -> gtk::Box {
    let p = page(
        "SYSTEM PREFERENCES",
        "Display, sound, connectivity, alerts, accessibility and station details.",
    );
    p.add_css_class("modern-files-page");

    let result = label("", "muted");
    let save_status = result.clone();

    let section = |host: &gtk::Box, title: &str, description: &str| {
        host.append(&label(title, "eyebrow"));
        host.append(&label(description, "muted"));
    };
    // DISPLAY & APPEARANCE
    section(
        &p,
        "DISPLAY & APPEARANCE",
        "Brightness and monitor configuration are managed by Fedora.",
    );
    let display_button = button("OPEN DISPLAY SETTINGS", "secondary");
    p.append(&display_button);
    let display_status = label(
        "Use Fedora Display Settings for brightness, resolution and monitor arrangement.",
        "muted",
    );
    p.append(&display_status);
    display_button.connect_clicked(move |_| {
        match crate::setup::host_command("/usr/bin/gnome-control-center")
            .arg("display")
            .spawn()
        {
            Ok(_) => display_status.set_text("Fedora Display Settings opened."),
            Err(e) => display_status.set_text(&format!("Could not open Display Settings: {e}")),
        }
    });
    let appearance_button = button("OPEN APPEARANCE SETTINGS", "secondary");
    p.append(&appearance_button);
    appearance_button.connect_clicked(move |_| {
        let _ = crate::setup::host_command("/usr/bin/gnome-control-center")
            .arg("appearance")
            .spawn();
    });
    p.append(&label(
        "Theme, display scaling, resolution and system font controls are provided by Fedora so changes affect the whole desktop.",
        "muted",
    ));

    // SOUND & AUDIO
    section(&p, "SOUND & AUDIO", "Adjust the default audio output using PulseAudio or PipeWire's pactl compatibility interface.");
    let volume_row = row(12);
    volume_row.append(&label("MASTER VOLUME", "strip"));
    let volume = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    volume.set_hexpand(true);
    volume.set_draw_value(true);
    volume.set_value(prefs.borrow().volume as f64);
    volume_row.append(&volume);
    p.append(&volume_row);
    let volume_status = label("", "muted");
    p.append(&volume_status);
    let volume_cfg = prefs.clone();
    let volume_feedback = volume_status.clone();
    volume.connect_value_changed(move |scale| {
        let value = scale.value().round().clamp(0.0, 100.0) as u8;
        let mut cfg = volume_cfg.borrow_mut();
        cfg.volume = value;
        let saved = cfg.save();
        drop(cfg);
        let command = crate::setup::host_command("/usr/bin/pactl")
            .args(["set-sink-volume", "@DEFAULT_SINK@", &format!("{value}%")])
            .output();
        volume_feedback.set_text(&match command {
            Ok(o) if o.status.success() => {
                if let Err(e) = saved {
                    format!("Volume changed; preference save failed: {e}")
                } else {
                    format!("Volume set to {value}%")
                }
            }
            Ok(o) => format!(
                "Could not change volume: {}",
                String::from_utf8_lossy(&o.stderr).trim()
            ),
            Err(e) => format!("Audio control unavailable (install/use pactl): {e}"),
        });
    });

    let mute = gtk::CheckButton::with_label("Mute default audio output");
    mute.set_active(prefs.borrow().muted);
    mute.set_height_request(48);
    let mute_cfg = prefs.clone();
    let mute_feedback = volume_status.clone();
    mute.connect_toggled(move |toggle| {
        let muted = toggle.is_active();
        let mut cfg = mute_cfg.borrow_mut();
        cfg.muted = muted;
        let saved = cfg.save();
        drop(cfg);
        let value = if muted { "1" } else { "0" };
        let result = crate::setup::host_command("/usr/bin/pactl")
            .args(["set-sink-mute", "@DEFAULT_SINK@", value])
            .output();
        mute_feedback.set_text(&match result {
            Ok(o) if o.status.success() => saved
                .map(|_| {
                    if muted {
                        "Audio muted".into()
                    } else {
                        "Audio unmuted".into()
                    }
                })
                .unwrap_or_else(|e| format!("Audio changed, but could not save preference: {e}")),
            Ok(o) => format!(
                "Could not change mute state: {}",
                String::from_utf8_lossy(&o.stderr).trim()
            ),
            Err(e) => format!("Audio control unavailable: {e}"),
        });
    });
    p.append(&mute);
    let sound = gtk::CheckButton::with_label("Play connection-change sounds");
    sound.set_active(prefs.borrow().sound);
    sound.set_height_request(48);
    let sound_cfg = prefs.clone();
    let sound_feedback = save_status.clone();
    sound.connect_toggled(move |b| {
        let mut cfg = sound_cfg.borrow_mut();
        cfg.sound = b.is_active();
        sound_feedback.set_text(
            &cfg.save()
                .map(|_| "Sound preference saved".to_string())
                .unwrap_or_else(|e| format!("Could not save: {e}")),
        );
    });
    p.append(&sound);
    let audio_button = button("OPEN AUDIO DEVICE SETTINGS", "secondary");
    p.append(&audio_button);
    audio_button.connect_clicked(move |_| {
        let _ = crate::setup::host_command("/usr/bin/gnome-control-center")
            .arg("sound")
            .spawn();
    });

    // NETWORK
    section(
        &p,
        "NETWORK",
        "Live connection information from NetworkManager.",
    );
    let network_info = label("NETWORK STATUS  /  Checking…", "strip");
    network_info.set_selectable(true);
    p.append(&network_info);
    let network_refresh = button("REFRESH NETWORK STATUS", "secondary");
    p.append(&network_refresh);
    let network_value = network_info.clone();
    network_refresh.connect_clicked(move |_| {
        let status = services::command("nmcli", &["-t", "-f", "STATE,CONNECTIVITY", "general"])
            .unwrap_or_else(|e| format!("Unavailable: {e}"));
        let connection = services::command(
            "nmcli",
            &["-t", "-f", "NAME,DEVICE", "connection", "show", "--active"],
        )
        .unwrap_or_else(|e| format!("Unavailable: {e}"));
        let ip = services::command("hostname", &["-I"]).unwrap_or_else(|_| "Unavailable".into());
        network_value.set_text(&format!(
            "STATUS  /  {}\nACTIVE CONNECTIONS  /  {}\nIP ADDRESS  /  {}",
            services::network_state(&status),
            connection.replace('\n', "  |  "),
            ip
        ));
    });
    let network_button = button("OPEN NETWORK SETTINGS", "secondary");
    p.append(&network_button);
    network_button.connect_clicked(move |_| {
        let _ = crate::setup::host_command("/usr/bin/gnome-control-center")
            .arg("wifi")
            .spawn();
    });

    // NOTIFICATIONS
    section(
        &p,
        "NOTIFICATIONS",
        "Choose which LCARS alerts are enabled.",
    );
    let notifications = gtk::CheckButton::with_label("Enable in-app notification preference");
    notifications.set_active(prefs.borrow().notifications);
    notifications.set_height_request(48);
    let notify_cfg = prefs.clone();
    let notify_feedback = save_status.clone();
    notifications.connect_toggled(move |b| {
        let mut cfg = notify_cfg.borrow_mut();
        cfg.notifications = b.is_active();
        notify_feedback.set_text(
            &cfg.save()
                .map(|_| "Notification preference saved".to_string())
                .unwrap_or_else(|e| format!("Could not save: {e}")),
        );
    });
    p.append(&notifications);
    let warnings = gtk::CheckButton::with_label("Enable warning and alert sound preference");
    warnings.set_active(prefs.borrow().warning_sounds);
    warnings.set_height_request(48);
    let warning_cfg = prefs.clone();
    let warning_feedback = save_status.clone();
    warnings.connect_toggled(move |b| {
        let mut cfg = warning_cfg.borrow_mut();
        cfg.warning_sounds = b.is_active();
        warning_feedback.set_text(
            &cfg.save()
                .map(|_| "Alert preference saved".to_string())
                .unwrap_or_else(|e| format!("Could not save: {e}")),
        );
    });
    p.append(&warnings);
    let notification_button = button("OPEN FEDORA NOTIFICATION SETTINGS", "secondary");
    p.append(&notification_button);
    notification_button.connect_clicked(move |_| {
        let _ = crate::setup::host_command("/usr/bin/gnome-control-center")
            .arg("notifications")
            .spawn();
    });

    // SYSTEM INFORMATION
    section(
        &p,
        "SYSTEM INFORMATION",
        "Read-only information reported by this Fedora station.",
    );
    let os = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let os_name = os
        .lines()
        .find(|l| l.starts_with("PRETTY_NAME="))
        .map(|l| {
            l.trim_start_matches("PRETTY_NAME=")
                .trim_matches('"')
                .to_string()
        })
        .unwrap_or_else(|| "Fedora Linux (version unavailable)".into());
    let kernel = services::command("uname", &["-r"]).unwrap_or_else(|_| "Unavailable".into());
    let architecture = services::system_architecture();
    let hostname = services::command("hostname", &[]).unwrap_or_else(|_| "Unavailable".into());
    let memory = std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|m| {
            m.lines()
                .find(|l| l.starts_with("MemTotal:"))
                .map(str::to_string)
        })
        .unwrap_or_else(|| "Unavailable".into());
    let storage = services::command("df", &["-h", "--output=size,used,avail,pcent", "/"])
        .ok()
        .and_then(|s| s.lines().nth(1).map(str::trim).map(str::to_string))
        .unwrap_or_else(|| "Unavailable".into());
    let info = label(&format!(
        "DEVICE  /  {hostname}\nOPERATING SYSTEM  /  {os_name}\nKERNEL  /  {kernel}\nARCHITECTURE  /  {architecture}\nMEMORY  /  {memory}\nROOT STORAGE  /  {storage}\nAPPLICATION  /  LCARS Desktop 0.1.0"
    ), "strip");
    info.set_selectable(true);
    info.set_wrap(true);
    p.append(&info);

    // ACCESSIBILITY
    section(
        &p,
        "ACCESSIBILITY",
        "Touch-friendly options for this LCARS interface.",
    );
    let reduced = gtk::CheckButton::with_label("Reduce motion");
    reduced.set_active(prefs.borrow().reduced_motion);
    reduced.set_height_request(48);
    let reduced_cfg = prefs.clone();
    let reduced_feedback = save_status.clone();
    reduced.connect_toggled(move |b| {
        let mut cfg = reduced_cfg.borrow_mut();
        cfg.reduced_motion = b.is_active();
        reduced_feedback.set_text(
            &cfg.save()
                .map(|_| "Motion preference saved".to_string())
                .unwrap_or_else(|e| format!("Could not save: {e}")),
        );
    });
    p.append(&reduced);

    let large_text = gtk::CheckButton::with_label("Use larger text in Settings");
    large_text.set_active(prefs.borrow().large_text);
    large_text.set_height_request(48);
    let large_text_cfg = prefs.clone();
    let large_text_page = p.clone();
    let large_text_feedback = save_status.clone();
    large_text.connect_toggled(move |b| {
        if b.is_active() {
            large_text_page.add_css_class("settings-large-text");
        } else {
            large_text_page.remove_css_class("settings-large-text");
        }
        let mut cfg = large_text_cfg.borrow_mut();
        cfg.large_text = b.is_active();
        large_text_feedback.set_text(
            &cfg.save()
                .map(|_| "Text-size preference saved".to_string())
                .unwrap_or_else(|e| format!("Could not save: {e}")),
        );
    });
    if prefs.borrow().large_text {
        p.add_css_class("settings-large-text");
    }
    p.append(&large_text);

    let large_buttons = gtk::CheckButton::with_label("Use larger touch targets in Settings");
    large_buttons.set_active(prefs.borrow().large_buttons);
    large_buttons.set_height_request(48);
    let large_buttons_cfg = prefs.clone();
    let large_buttons_page = p.clone();
    let large_buttons_feedback = save_status.clone();
    large_buttons.connect_toggled(move |b| {
        if b.is_active() {
            large_buttons_page.add_css_class("settings-large-buttons");
        } else {
            large_buttons_page.remove_css_class("settings-large-buttons");
        }
        let mut cfg = large_buttons_cfg.borrow_mut();
        cfg.large_buttons = b.is_active();
        large_buttons_feedback.set_text(
            &cfg.save()
                .map(|_| "Touch-target preference saved".to_string())
                .unwrap_or_else(|e| format!("Could not save: {e}")),
        );
    });
    if prefs.borrow().large_buttons {
        p.add_css_class("settings-large-buttons");
    }
    p.append(&large_buttons);

    let high_contrast = gtk::CheckButton::with_label("High contrast (Settings page)");
    high_contrast.set_active(prefs.borrow().high_contrast);
    high_contrast.set_height_request(48);
    let contrast_cfg = prefs.clone();
    let contrast_page = p.clone();
    let contrast_feedback = save_status.clone();
    high_contrast.connect_toggled(move |b| {
        if b.is_active() {
            contrast_page.add_css_class("settings-high-contrast");
        } else {
            contrast_page.remove_css_class("settings-high-contrast");
        }
        let mut cfg = contrast_cfg.borrow_mut();
        cfg.high_contrast = b.is_active();
        contrast_feedback.set_text(
            &cfg.save()
                .map(|_| "Contrast preference saved".to_string())
                .unwrap_or_else(|e| format!("Could not save: {e}")),
        );
    });
    if prefs.borrow().high_contrast {
        p.add_css_class("settings-high-contrast");
    }
    p.append(&high_contrast);
    let accessibility_button = button("OPEN FEDORA ACCESSIBILITY SETTINGS", "secondary");
    p.append(&accessibility_button);
    accessibility_button.connect_clicked(move |_| {
        let _ = crate::setup::host_command("/usr/bin/gnome-control-center")
            .arg("universal-access")
            .spawn();
    });

    p.append(&label("PREFERENCES", "eyebrow"));
    p.append(&result);
    p.append(&label(
        "Hardware-level display, network, sound-device and desktop accessibility settings are delegated to Fedora. LCARS preferences are saved in your user configuration.",
        "muted",
    ));
    p
}

fn network_page(data: &Rc<RefCell<console::InstrumentData>>) -> (gtk::Box, gtk::Label) {
    let p = page(
        "NETWORK OPERATIONS",
        "Connection awareness and local diagnostics",
    );
    p.add_css_class("modern-files-page");
    let status = label("CHECKING", "strip");
    data.borrow_mut().sources.network_status = Some(status.clone());
    p.append(&status);
    let controls = row(12);
    let diagnose = button("RUN LOCAL DIAGNOSTICS", "primary");
    let settings = button("FEDORA NETWORK SETTINGS", "secondary");
    controls.append(&diagnose);
    controls.append(&settings);
    p.append(&controls);
    adaptive_row(&controls, p.upcast_ref(), 560);
    let output = gtk::TextView::new();
    output.set_editable(false);
    output.set_monospace(true);
    output.set_wrap_mode(gtk::WrapMode::WordChar);
    data.borrow_mut().sources.network_report = Some(output.buffer());
    output.buffer().set_text("Run diagnostics to inspect adapters, addresses, routes, and DNS configuration.\nNo connection will be changed.");
    p.append(&label(
        "ADAPTERS / ROUTES / NAME RESOLUTION",
        "instrument-title",
    ));
    let findings = column(10);
    let report_scroll = scrolled(&findings);
    report_scroll.set_min_content_height(140);
    p.append(&report_scroll);
    let idle = label(
        "Run diagnostics to inspect adapters, addresses, routes and DNS. No connection will be changed.",
        "muted",
    );
    findings.append(&idle);
    diagnose.connect_clicked(move |b| {
        b.set_sensitive(false);
        output.buffer().set_text("Collecting diagnostics…");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(services::diagnostics());
        });
        let out = output.clone();
        let b = b.clone();
        let findings = findings.clone();
        glib::timeout_add_local(Duration::from_millis(150), move || match rx.try_recv() {
            Ok(text) => {
                out.buffer().set_text(&text);
                let devices = services::parse_devices(
                    &services::command(
                        "nmcli",
                        &[
                            "-t",
                            "-f",
                            "DEVICE,TYPE,STATE,CONNECTION",
                            "device",
                            "status",
                        ],
                    )
                    .unwrap_or_default(),
                );
                let addrs = services::parse_addresses(
                    &services::command("ip", &["-brief", "address"]).unwrap_or_default(),
                );
                let routes = services::command("ip", &["route"]).unwrap_or_default();
                let dns = services::command("nmcli", &["-g", "IP4.DNS,IP6.DNS", "device", "show"])
                    .unwrap_or_default();
                render_network_findings(&findings, &devices, &addrs, &routes, &dns);
                b.set_sensitive(true);
                glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                out.buffer()
                    .set_text("Diagnostics worker stopped unexpectedly.");
                b.set_sensitive(true);
                glib::ControlFlow::Break
            }
            Err(_) => glib::ControlFlow::Continue,
        });
    });
    let launch_message = label("", "muted");
    let message = launch_message.clone();
    settings.connect_clicked(move |_| {
        match crate::setup::host_command("/usr/bin/gnome-control-center")
            .arg("network")
            .spawn()
        {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                message.set_text("Network settings opened as a Fedora window.");
            }
            Err(e) => message.set_text(&format!("Could not open settings: {e}")),
        }
    });
    p.append(&launch_message);
    let (speed_panel, speed_result) = crate::tools::speed_panel(data.borrow().demand.clone());
    data.borrow_mut().sources.speed_result = Some(speed_result);
    p.append(&speed_panel);
    (p, status)
}

fn applications_page(data: &Rc<RefCell<console::InstrumentData>>) -> gtk::Box {
    let p = page(
        "APPLICATION DIRECTORY",
        "Native Fedora applications • Launches in standard desktop windows",
    );
    p.add_css_class("modern-apps-page");
    let search = gtk::SearchEntry::new();
    search.add_css_class("apps-search");
    search.set_placeholder_text(Some("Search applications"));
    search.set_height_request(48);
    p.append(&search);
    let message = label("Select an application to launch it.", "muted");
    data.borrow_mut().sources.apps_status = Some(message.clone());
    message.add_css_class("apps-status");
    p.append(&message);
    // 15b: native apps own their own windows, so the supported integration is an
    // explicit record of what was started and a reliable way back to the console.
    let running = label("No applications started from this console yet.", "muted");
    let back = button("RETURN TO CONSOLE", "primary");
    back.connect_clicked(|b| {
        if let Some(w) = b.root().and_then(|r| r.downcast::<gtk::Window>().ok()) {
            w.present();
        }
    });
    let launch_bar = row(10);
    launch_bar.add_css_class("apps-launch-bar");
    launch_bar.append(&back);
    launch_bar.append(&running);
    p.append(&launch_bar);
    let list = gtk::ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::None);
    list.add_css_class("directory");
    list.add_css_class("apps-directory");
    let mut apps = gio::AppInfo::all();
    apps.retain(|a| a.should_show());
    apps.sort_by_key(|a| a.display_name().to_lowercase());
    data.borrow_mut().sources.apps_list = Some(list.clone());
    let rows: Rc<Vec<(String, gtk::ListBoxRow)>> = Rc::new(
        apps.into_iter()
            .map(|a| {
                let name = a.display_name().to_string();
                let b = button(&name, "app-tile");
                b.set_tooltip_text(a.description().as_deref());
                let msg = message.clone();
                let started = running.clone();
                let started_name = name.clone();
                b.connect_clicked(
                    move |_| match a.launch(&[], None::<&gio::AppLaunchContext>) {
                        Ok(()) => {
                            msg.set_text("Application launched in its own Fedora window.");
                            started.set_text(&format!("LAST STARTED / {started_name}"));
                        }
                        Err(e) => msg.set_text(&format!("Launch failed: {e}")),
                    },
                );
                let r = gtk::ListBoxRow::new();
                r.set_child(Some(&b));
                list.append(&r);
                (name.to_lowercase(), r)
            })
            .collect(),
    );
    search.connect_search_changed(move |s| {
        let query = s.text().to_lowercase();
        for (name, r) in rows.iter() {
            r.set_visible(name.contains(&query));
        }
    });
    p.append(&list);
    p
}

#[derive(Clone)]
struct FileItem {
    path: PathBuf,
    name: String,
    directory: bool,
    details: String,
    size: u64,
}

/// Detach focus before destroying a focused subtree. GTK 4.10's label focus
/// traversal can otherwise retain a pointer to a row that was just removed.
// REQUEST LINK: Q12: address the reported GTK ancestor/focus warning before removing dynamic widget subtrees; this does not by itself repair the later stale-test assertion.
pub(crate) fn clear_focus_within(widget: &impl IsA<gtk::Widget>) {
    let widget = widget.as_ref();
    if let Some(root) = widget.root() {
        if let Some(focus) = gtk::prelude::RootExt::focus(&root) {
            if focus == *widget || focus.is_ancestor(widget) {
                gtk::prelude::RootExt::set_focus(&root, None::<&gtk::Widget>);
            }
        }
    }
}

fn load_directory(
    path: PathBuf,
    list: gtk::ListBox,
    entries: Rc<RefCell<Vec<FileItem>>>,
    status: gtk::Label,
    generation: Rc<Cell<u64>>,
) {
    let request = generation.get().wrapping_add(1);
    generation.set(request);
    clear_focus_within(&list);
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    entries.borrow_mut().clear();
    status.set_text("Reading directory…");
    list.set_sensitive(false);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| -> Result<Vec<FileItem>, String> {
            let mut items = Vec::new();
            for item in std::fs::read_dir(&path).map_err(|e| e.to_string())? {
                let item = item.map_err(|e| e.to_string())?;
                let meta = std::fs::symlink_metadata(item.path()).map_err(|e| e.to_string())?;
                let directory = item.path().is_dir();
                use std::os::unix::fs::PermissionsExt;
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|s| s.as_secs())
                    .unwrap_or(0);
                let modified = glib::DateTime::from_unix_local(modified as i64)
                    .and_then(|d| d.format("%Y-%m-%d %H:%M:%S"))
                    .map(|s| s.to_string())
                    .unwrap_or_else(|_| "Unavailable".into());
                let kind = if meta.file_type().is_symlink() {
                    "Symbolic link"
                } else if directory {
                    "Folder"
                } else {
                    "File"
                };
                items.push(FileItem {
                    path: item.path(),
                    name: item.file_name().to_string_lossy().to_string(),
                    directory,
                    size: meta.len(),
                    details: format!(
                        "{kind}\n{} bytes\nPermissions {:o}\nModified: {modified}\n{}",
                        meta.len(),
                        meta.permissions().mode() & 0o777,
                        item.path().display()
                    ),
                });
                if items.len() >= 2000 {
                    break;
                }
            }
            items.sort_by(|a, b| {
                b.directory
                    .cmp(&a.directory)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
            Ok(items)
        })();
        let _ = tx.send(result);
    });
    glib::timeout_add_local(Duration::from_millis(100), move || {
        if generation.get() != request {
            return glib::ControlFlow::Break;
        }
        match rx.try_recv() {
            Ok(result) => {
                list.set_sensitive(true);
                match result {
                    Ok(items) => {
                        for item in &items {
                            let r = row(12);
                            r.add_css_class("file-row");
                            r.set_height_request(44);
                            let icon = gtk::DrawingArea::new();
                            icon.set_content_width(30);
                            icon.set_content_height(24);
                            let directory = item.directory;
                            icon.set_draw_func(move |_, c, _, _| {
                                let (ir, ig, ib) = crate::theme::rgb(crate::theme::AMBER);
                                c.set_source_rgb(ir, ig, ib);
                                c.rectangle(2.0, 7.0, 25.0, 14.0);
                                if directory {
                                    c.rectangle(2.0, 3.0, 11.0, 5.0);
                                }
                                let _ = c.fill();
                                c.set_source_rgb(0.0, 0.0, 0.0);
                                c.rectangle(7.0, 11.0, 17.0, 2.0);
                                c.rectangle(7.0, 16.0, 12.0, 2.0);
                                let _ = c.fill();
                            });
                            r.append(&icon);
                            let name = label(&item.name, "file-name");
                            name.set_hexpand(true);
                            name.set_wrap(false);
                            name.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
                            r.append(&name);
                            let size = label(
                                &if item.directory {
                                    "DIRECTORY".into()
                                } else {
                                    format!("{} B", item.size)
                                },
                                "muted",
                            );
                            size.set_width_request(90);
                            r.append(&size);
                            list.append(&r);
                        }
                        status.set_text(&format!(
                            "{} entries{} • select to view metadata",
                            items.len(),
                            if items.len() == 2000 {
                                " (display limited to 2,000)"
                            } else {
                                ""
                            }
                        ));
                        *entries.borrow_mut() = items;
                    }
                    Err(e) => status.set_text(&format!("Could not read folder: {e}")),
                }
                glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                list.set_sensitive(true);
                status.set_text("Directory worker stopped unexpectedly.");
                glib::ControlFlow::Break
            }
            Err(_) => glib::ControlFlow::Continue,
        }
    });
}

#[allow(dead_code)] // Reserved for the optional media-preview panel.
type PreviewUpdate = Rc<dyn Fn(Option<PathBuf>)>;
fn net_cell(text: &str, class: &str, width: i32) -> gtk::Label {
    let l = label(text, class);
    l.set_xalign(0.0);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    if width > 0 {
        l.set_width_request(width);
    }
    l
}
/// 11d wants structured adapter, route and name-resolution findings, not a dump.
fn render_network_findings(
    into: &gtk::Box,
    devices: &[services::NetDevice],
    addrs: &[(String, String, String)],
    routes: &str,
    dns: &str,
) {
    clear_focus_within(into);
    while let Some(c) = into.first_child() {
        into.remove(&c);
    }
    // D-03: offer actionable recovery steps without silently changing the
    // user's network. The existing Fedora Network Settings button is the
    // explicit route to reconnect/configure an adapter.
    let connected = devices
        .iter()
        .any(|d| d.kind != "loopback" && d.state.starts_with("connected"));
    into.append(&label(
        if connected {
            "CONNECTION RECOVERY"
        } else {
            "NO ACTIVE CONNECTION / RECOVERY"
        },
        "instrument-title",
    ));
    into.append(&label(
        "1. Check the cable or Wi-Fi connection. In a VM, enable Connect Network Adapter in the VM settings.\n2. Tap FEDORA NETWORK SETTINGS above. Turn networking on, disable airplane mode if needed, then select and reconnect your wired or Wi-Fi connection.\n3. Run local diagnostics again. If connected without Internet, check the router or contact your network administrator.",
        "muted"));
    let adapters = column(4);
    adapters.add_css_class("card");
    adapters.append(&label("ADAPTERS", "instrument-title"));
    let head = row(10);
    head.add_css_class("file-headings");
    for (t, w) in [
        ("DEVICE", 120),
        ("TYPE", 110),
        ("STATE", 190),
        ("CONNECTION", 200),
    ] {
        head.append(&net_cell(t, "table-heading", w));
    }
    adapters.append(&head);
    for d in devices {
        let r = row(10);
        r.append(&net_cell(&d.device, "file-row", 120));
        r.append(&net_cell(&d.kind, "muted", 110));
        r.append(&net_cell(&d.state, "status", 190));
        r.append(&net_cell(&d.connection, "muted", 200));
        adapters.append(&r);
    }
    if devices.is_empty() {
        adapters.append(&net_cell("No adapters reported.", "muted", 0));
    }
    into.append(&adapters);

    let address = column(4);
    address.add_css_class("card");
    address.append(&label("ADDRESSES", "instrument-title"));
    for (iface, state, list) in addrs {
        let r = row(10);
        r.append(&net_cell(iface, "file-row", 120));
        r.append(&net_cell(state, "status", 110));
        r.append(&net_cell(list, "muted", 0));
        address.append(&r);
    }
    into.append(&address);

    for (title, body) in [("ROUTES", routes), ("NAME RESOLUTION", dns)] {
        let sec = column(4);
        sec.add_css_class("card");
        sec.append(&label(title, "instrument-title"));
        let text = body.trim();
        sec.append(&label(
            if text.is_empty() {
                "Not reported."
            } else {
                text
            },
            "muted",
        ));
        into.append(&sec);
    }
}
// REQUEST LINK: Q05: user requested image/video side previews, properties and expansion. This retained helper is not called by the current Files page.
#[allow(dead_code)] // Retained for the optional media-preview panel.
fn media_preview(window: &gtk::ApplicationWindow, demand: TaskDemand) -> (gtk::Box, PreviewUpdate) {
    let panel = column(8);
    panel.add_css_class("preview-panel");
    panel.append(&label("MEDIA PREVIEW", "instrument-title"));
    let picture = gtk::Picture::new();
    picture.set_can_shrink(true);
    picture.set_content_fit(gtk::ContentFit::Contain);
    picture.set_height_request(180);
    picture.set_visible(false);
    let video = gtk::Video::new();
    video.set_autoplay(false);
    video.set_height_request(180);
    video.set_visible(false);
    video.connect_unmap(|v| {
        if let Some(s) = v.media_stream() {
            s.pause();
        }
    });
    let info = label("Select an image or video.", "muted");
    let view = button("EXPAND PREVIEW", "secondary");
    view.set_sensitive(false);
    panel.append(&picture);
    panel.append(&video);
    panel.append(&info);
    panel.append(&view);
    let current = Rc::new(RefCell::new(None::<(PathBuf, bool)>));
    let generation = Rc::new(Cell::new(0u64));
    let weak = window.downgrade();
    let selected = current.clone();
    let thumbnail = picture.clone();
    let inline_video = video.clone();
    view.connect_clicked(move |_| {
        let Some(parent) = weak.upgrade() else { return };
        let Some((path, is_video)) = selected.borrow().clone() else {
            return;
        };
        let stream = inline_video.media_stream();
        let viewer = gtk::Window::builder()
            .transient_for(&parent)
            .title("LCARS / MEDIA VIEWER")
            .default_width(720)
            .default_height(540)
            .build();
        let body = column(8);
        body.set_margin_start(12);
        body.set_margin_end(12);
        body.set_margin_top(12);
        body.set_margin_bottom(12);
        body.append(&label(
            &path.file_name().unwrap_or_default().to_string_lossy(),
            "page-title",
        ));
        if is_video {
            let player = gtk::Video::new();
            player.set_media_stream(stream.as_ref());
            player.set_autoplay(false);
            player.set_hexpand(true);
            player.set_vexpand(true);
            player.connect_unmap(|v| {
                if let Some(s) = v.media_stream() {
                    s.pause();
                }
            });
            body.append(&player);
        } else {
            let full = gtk::Picture::for_paintable(&thumbnail.paintable().expect("Loaded preview"));
            full.set_content_fit(gtk::ContentFit::Contain);
            full.set_can_shrink(true);
            full.set_hexpand(true);
            full.set_vexpand(true);
            body.append(&full);
        }
        let close = button("CLOSE PREVIEW", "primary");
        let weak_viewer = viewer.downgrade();
        close.connect_clicked(move |_| {
            if let Some(w) = weak_viewer.upgrade() {
                w.close();
            }
        });
        body.append(&close);
        viewer.set_child(Some(&body));
        viewer.present();
    });
    let click = gtk::GestureClick::new();
    let view_button = view.clone();
    click.connect_released(move |_, _, _, _| {
        view_button.emit_clicked();
    });
    picture.add_controller(click);
    let update = Rc::new(move |path: Option<PathBuf>| {
        demand
            .borrow_mut()
            .set(lcars_desktop::attention::Task::Preview, false);
        let request = generation.get().wrapping_add(1);
        generation.set(request);
        picture.set_paintable(None::<&gtk::gdk::Paintable>);
        picture.set_visible(false);
        if let Some(s) = video.media_stream() {
            s.pause();
        }
        video.set_file(None::<&gio::File>);
        video.set_visible(false);
        view.set_sensitive(false);
        *current.borrow_mut() = None;
        info.set_text("Select an image or video.");
        let Some(path) = path else { return };
        let (content_type, _) = gio::content_type_guess(Some(&path), &[]);
        let mime = gio::content_type_get_mime_type(&content_type).unwrap_or_default();
        demand.borrow_mut().set(
            lcars_desktop::attention::Task::Preview,
            mime.starts_with("video/") || mime.starts_with("image/"),
        );
        if mime.starts_with("video/") {
            video.set_file(Some(&gio::File::for_path(&path)));
            video.set_visible(true);
            info.set_text("VIDEO / preparing preview…");
            *current.borrow_mut() = Some((path, true));
            if let Some(stream) = video.media_stream() {
                let info = info.clone();
                let view = view.clone();
                let generation = generation.clone();
                let started = std::time::Instant::now();
                glib::timeout_add_local(Duration::from_millis(200), move || {
                    if generation.get() != request {
                        return glib::ControlFlow::Break;
                    }
                    if let Some(error) = stream.error() {
                        info.set_text(&format!(
                            "Preview unavailable: {error}. Use OPEN for an external player."
                        ));
                        return glib::ControlFlow::Break;
                    }
                    if started.elapsed() > Duration::from_secs(20) {
                        info.set_text(
                            "Video preparation timed out. Use OPEN for an external player.",
                        );
                        return glib::ControlFlow::Break;
                    }
                    if stream.is_prepared() {
                        info.set_text(&format!("VIDEO / {} × {} / {:.1} s\nPress Play on the image, or expand preview.", stream.intrinsic_width(), stream.intrinsic_height(), stream.duration() as f64 / 1_000_000.0));
                        view.set_sensitive(true);
                        return glib::ControlFlow::Break;
                    }
                    glib::ControlFlow::Continue
                });
            }
        } else if mime.starts_with("image/") {
            info.set_text("IMAGE / loading preview…");
            let (tx, rx) = std::sync::mpsc::channel();
            let source = path.clone();
            std::thread::spawn(move || {
                let result = (|| -> Result<(Vec<u8>, i32, i32), String> {
                    let size = std::fs::metadata(&source).map_err(|e| e.to_string())?.len();
                    if size > 32 * 1024 * 1024 {
                        return Err("Image exceeds the 32 MB preview limit; use OPEN".into());
                    }
                    let (_, width, height) = gtk::gdk_pixbuf::Pixbuf::file_info(&source)
                        .ok_or("Unsupported image format")?;
                    if i64::from(width) * i64::from(height) > 80_000_000 {
                        return Err("Image exceeds the 80-megapixel preview limit; use OPEN".into());
                    }
                    let pixbuf =
                        gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(&source, 1280, 900, true)
                            .map_err(|e| e.to_string())?;
                    Ok((
                        pixbuf
                            .save_to_bufferv("png", &[])
                            .map_err(|e| e.to_string())?,
                        width,
                        height,
                    ))
                })();
                let _ = tx.send(result);
            });
            let picture = picture.clone();
            let info = info.clone();
            let view = view.clone();
            let current = current.clone();
            let generation = generation.clone();
            glib::timeout_add_local(Duration::from_millis(100), move || {
                if generation.get() != request {
                    return glib::ControlFlow::Break;
                }
                match rx.try_recv() {
                    Ok(Ok((bytes, w, h))) => {
                        match gtk::gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes)) {
                            Ok(texture) => {
                                picture.set_paintable(Some(&texture));
                                picture.set_visible(true);
                                info.set_text(&format!("IMAGE / {w} × {h} pixels\nTap image to expand. Preview fits without cropping."));
                                *current.borrow_mut() = Some((path.clone(), false));
                                view.set_sensitive(true);
                            }
                            Err(e) => info.set_text(&format!("Preview unavailable: {e}")),
                        }
                        glib::ControlFlow::Break
                    }
                    Ok(Err(e)) => {
                        info.set_text(&format!("Preview unavailable: {e}"));
                        glib::ControlFlow::Break
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        info.set_text("Preview worker stopped.");
                        glib::ControlFlow::Break
                    }
                    Err(_) => glib::ControlFlow::Continue,
                }
            });
        } else {
            info.set_text("No media preview for this item. Properties are shown below.");
        }
    });
    (panel, update)
}

// REQUEST LINK: Q02/Q05/Q12: Files and Diagnostics were explicitly requested. Current Files has Open/Delete/Run and selection metadata; optional media preview remains disconnected.
fn files_page(
    _window: &gtk::ApplicationWindow,
    data: &Rc<RefCell<console::InstrumentData>>,
) -> gtk::Box {
    let p = page(
        "FILE ACCESS",
        "Browse Fedora files • Linux paths are shown explicitly",
    );
    p.add_css_class("modern-files-page");

    // Modern LCARS file-browser introduction; all existing navigation and
    // directory operations remain below this visual header.
    let intro = column(3);
    intro.add_css_class("files-hero");
    intro.append(&label("LCARS / DATA MANAGEMENT", "files-eyebrow"));
    let hero_title = label("FILE EXPLORER", "files-hero-title");
    hero_title.set_xalign(0.0);
    intro.append(&hero_title);
    let hero_subtitle = label(
        "Browse, locate and open files across this system.",
        "files-hero-subtitle",
    );
    hero_subtitle.set_xalign(0.0);
    intro.append(&hero_subtitle);
    p.append(&intro);

    let controls = row(10);
    controls.add_css_class("files-toolbar");
    let back = button("←", "secondary");
    back.set_tooltip_text(Some("Back to the previous folder"));
    let home = button("HOME", "secondary");
    let up = button("UP", "secondary");
    let path = gtk::Entry::new();
    path.set_hexpand(true);
    path.set_text(&services::home().to_string_lossy());
    let go = button("GO / REFRESH", "primary");
    controls.append(&back);
    controls.append(&home);
    controls.append(&up);
    controls.append(&path);
    controls.append(&go);
    p.append(&controls);
    adaptive_row(&controls, p.upcast_ref(), 660);
    let volumes = gio::VolumeMonitor::get();
    let drives = row(8);
    drives.add_css_class("files-shortcuts");
    let root = button("C:", "secondary");
    root.set_tooltip_text(Some("Linux system root (/)"));
    drives.append(&root);
    p.append(&drives);
    let mounted = row(8);
    mounted.add_css_class("files-mounted-volumes");
    p.append(&mounted);
    adaptive_row(&mounted, p.upcast_ref(), 640);
    let status = label("", "muted");
    status.add_css_class("files-status-line");
    p.append(&status);
    let entries: Rc<RefCell<Vec<FileItem>>> = Rc::new(RefCell::new(Vec::new()));
    let generation = Rc::new(Cell::new(0u64));
    let content = column(10);
    content.add_css_class("files-list-card");
    content.set_vexpand(true);
    let list = gtk::ListBox::new();
    list.add_css_class("directory");
    list.set_selection_mode(gtk::SelectionMode::Single);
    let list_scroll = scrolled(&list);
    list_scroll.set_vexpand(true);
    list_scroll.set_hexpand(true);
    list_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    data.borrow_mut().sources.files_path = Some(path.clone());
    data.borrow_mut().sources.files_list = Some(list.clone());
    data.borrow_mut().sources.files_status = Some(status.clone());
    list_scroll.set_min_content_height(250);
    let headings = row(12);
    headings.add_css_class("file-headings");
    headings.add_css_class("files-list-heading");
    let name_heading = label("NAME", "table-heading");
    name_heading.set_hexpand(true);
    headings.append(&name_heading);
    let size_heading = label("SIZE / TYPE", "table-heading");
    size_heading.set_width_request(90);
    headings.append(&size_heading);
    content.append(&headings);
    content.append(&list_scroll);

    let file_workspace = row(10);
    file_workspace.set_hexpand(true);
    file_workspace.set_vexpand(true);
    file_workspace.append(&content);

    let action_menu = column(8);
    action_menu.add_css_class("files-action-menu");
    action_menu.set_width_request(142);
    action_menu.set_valign(gtk::Align::Fill);
    action_menu.append(&label("ACTIONS", "instrument-title"));
    let open_action = button("OPEN", "primary");
    let delete_action = button("DELETE", "secondary");
    let run_action = button("RUN", "secondary");
    for action in [&open_action, &delete_action, &run_action] {
        action.set_height_request(48);
        action.set_sensitive(false);
        action_menu.append(action);
    }
    let selected_path: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));
    let history: Rc<RefCell<Vec<PathBuf>>> = Rc::new(RefCell::new(Vec::new()));
    let action_status = status.clone();

    let selected_for_row = selected_path.clone();
    let open_for_row = open_action.clone();
    let delete_for_row = delete_action.clone();
    let run_for_row = run_action.clone();
    // D-05: reuse the asynchronously collected, symlink-aware properties.
    // Keep the inspector full-width and wrapped so paths remain readable.
    let details = label("Select an item to view its properties.", "muted");
    details.add_css_class("file-properties");
    details.set_selectable(true);
    data.borrow_mut().sources.file_details = Some(details.clone());
    let row_entries = entries.clone();
    let selected_details = details.clone();
    list.connect_row_selected(move |_, selected| {
        let item = selected.and_then(|r| row_entries.borrow().get(r.index() as usize).cloned());
        *selected_for_row.borrow_mut() = item.as_ref().map(|v| v.path.clone());
        selected_details.set_text(
            item.as_ref()
                .map(|v| v.details.as_str())
                .unwrap_or("Select an item to view its properties."),
        );
        let enabled = item.is_some();
        open_for_row.set_sensitive(enabled);
        delete_for_row.set_sensitive(enabled);
        run_for_row.set_sensitive(item.as_ref().map(|v| !v.directory).unwrap_or(false));
    });

    // A single click selects and highlights. Only GTK's row-activated signal
    // (double-click or keyboard activation) opens a file or enters a folder.
    let activated_entries = entries.clone();
    let activated_path = path.clone();
    let activated_list = list.clone();
    let activated_status = status.clone();
    let activated_generation = generation.clone();
    let activated_history = history.clone();
    list.connect_row_activated(move |_, activated_row| {
        // End the RefCell borrow before navigating. load_directory() clears
        // and repopulates this same entries vector; retaining the borrow while
        // doing that would panic and close the GTK application.
        let item = {
            let current_entries = activated_entries.borrow();
            current_entries.get(activated_row.index() as usize).cloned()
        };

        if let Some(item) = item {
            if item.directory {
                let current = PathBuf::from(activated_path.text().as_str());
                if current != item.path {
                    activated_history.borrow_mut().push(current);
                }
                activated_path.set_text(&item.path.to_string_lossy());
                load_directory(
                    item.path,
                    activated_list.clone(),
                    activated_entries.clone(),
                    activated_status.clone(),
                    activated_generation.clone(),
                );
            } else {
                let uri = gio::File::for_path(&item.path).uri();
                if let Err(error) =
                    gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>)
                {
                    activated_status.set_text(&format!("Open failed: {error}"));
                }
            }
        }
    });

    let open_path = selected_path.clone();
    let open_status = action_status.clone();
    let open_list = list.clone();
    let open_entries = entries.clone();
    let open_generation = generation.clone();
    let open_current_path = path.clone();
    let open_history = history.clone();
    open_action.connect_clicked(move |_| {
        // Clone the selection in its own scope so its RefCell borrow is
        // released before load_directory() clears the entries vector.
        let target = { open_path.borrow().clone() };
        if let Some(target) = target {
            if target.is_dir() {
                let current = PathBuf::from(open_current_path.text().as_str());
                if current != target {
                    open_history.borrow_mut().push(current);
                }
                open_current_path.set_text(&target.to_string_lossy());
                load_directory(
                    target,
                    open_list.clone(),
                    open_entries.clone(),
                    open_status.clone(),
                    open_generation.clone(),
                );
            } else {
                let uri = gio::File::for_path(&target).uri();
                if let Err(e) =
                    gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>)
                {
                    open_status.set_text(&format!("Open failed: {e}"));
                }
            }
        }
    });

    let delete_path = selected_path.clone();
    let delete_status = action_status.clone();
    let delete_list = list.clone();
    let delete_entries = entries.clone();
    let delete_generation = generation.clone();
    let delete_current_path = path.clone();
    let delete_window = _window.clone();
    delete_action.connect_clicked(move |_| {
        if let Some(target) = delete_path.borrow().clone() {
            // A purpose-built GTK dialog gives the destructive action room to
            // breathe and keeps the full path readable on a touchscreen.
            let dialog = gtk::Dialog::builder()
                .title("LCARS / FILE OPERATIONS")
                .modal(true)
                .resizable(false)
                .default_width(560)
                .default_height(280)
                .build();
            dialog.set_transient_for(Some(&delete_window));
            dialog.add_css_class("lcars-delete-dialog");
            // D-02 / test-report request: replace the native GNOME close control
            // with a single-touch LCARS header. Close has the same safe result
            // as CANCEL; only an explicit DELETE response removes an item.
            let header = row(12);
            header.add_css_class("lcars-delete-header");
            let title = label("LCARS / FILE OPERATIONS", "instrument-title");
            title.set_wrap(false);
            title.set_hexpand(true);
            header.append(&title);
            let close = button("CLOSE", "lcars-delete-close");
            let weak_dialog = dialog.downgrade();
            close.connect_clicked(move |_| {
                if let Some(dialog) = weak_dialog.upgrade() {
                    dialog.response(gtk::ResponseType::Cancel);
                }
            });
            header.append(&close);
            dialog.set_titlebar(Some(&gtk::WindowHandle::builder().child(&header).build()));
            dialog.add_button("CANCEL", gtk::ResponseType::Cancel);
            dialog.add_button("DELETE", gtk::ResponseType::Accept);
            dialog.set_default_response(gtk::ResponseType::Cancel);

            let content = dialog.content_area();
            content.set_spacing(14);
            content.set_margin_top(24);
            content.set_margin_bottom(20);
            content.set_margin_start(26);
            content.set_margin_end(26);

            let heading = label("CONFIRM DELETION", "instrument-title");
            heading.add_css_class("lcars-delete-title");
            heading.set_xalign(0.0);
            content.append(&heading);

            let explanation = label(
                "This action permanently removes the selected item. This cannot be undone.",
                "muted",
            );
            explanation.add_css_class("lcars-delete-message");
            explanation.set_xalign(0.0);
            content.append(&explanation);

            let path_panel = column(6);
            path_panel.add_css_class("lcars-delete-path-panel");
            let path_caption = label("ITEM TO BE REMOVED", "instrument-title");
            path_caption.add_css_class("lcars-delete-caption");
            path_panel.append(&path_caption);
            let path_text = label(&target.display().to_string(), "file-name");
            path_text.add_css_class("lcars-delete-path");
            path_text.set_selectable(true);
            path_text.set_wrap(true);
            path_text.set_xalign(0.0);
            path_panel.append(&path_text);
            content.append(&path_panel);

            let provider = gtk::CssProvider::new();
            provider.load_from_data(
                ".lcars-delete-dialog { background-color: #171426; color: #f5e9d5; border: 3px solid #f5b84b; border-radius: 22px; } \
                 .lcars-delete-dialog .lcars-delete-header { background: #ffb84d; color: #171426; padding: 4px 12px; } \
                 .lcars-delete-dialog .lcars-delete-header label { color: #171426; } \
                 .lcars-delete-dialog button.lcars-delete-close { background: #a99bff; color: #171426; border-radius: 0; } \
                 .lcars-delete-dialog .lcars-delete-title { color: #ffb84d; font-size: 22px; font-weight: 800; letter-spacing: 1.5px; } \
                 .lcars-delete-dialog .lcars-delete-message { color: #e5d9cf; font-size: 15px; } \
                 .lcars-delete-dialog .lcars-delete-path-panel { background-color: #29233a; border: 1px solid #8f7cae; border-radius: 12px; padding: 12px; } \
                 .lcars-delete-dialog .lcars-delete-caption { color: #ffcc78; font-size: 11px; font-weight: 800; } \
                 .lcars-delete-dialog .lcars-delete-path { color: #ffffff; font-size: 14px; } \
                 .lcars-delete-dialog button { min-height: 48px; min-width: 116px; border-radius: 12px; font-weight: 800; } \
                 .lcars-delete-dialog button.lcars-delete-cancel { background: #655d78; color: #ffffff; } \
                 .lcars-delete-dialog button.lcars-delete-confirm { background: #f0a34a; color: #21182b; } \
                 .lcars-delete-dialog button.lcars-delete-confirm:hover { background: #ffd16e; }",
            );
            let display = gtk::gdk::Display::default().expect("Display required");
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
            if let Some(cancel) = dialog.widget_for_response(gtk::ResponseType::Cancel) {
                cancel.add_css_class("lcars-delete-cancel");
            }
            if let Some(confirm) = dialog.widget_for_response(gtk::ResponseType::Accept) {
                confirm.add_css_class("lcars-delete-confirm");
            }

            let target_for_response = target.clone();
            let status_for_response = delete_status.clone();
            let list_for_response = delete_list.clone();
            let entries_for_response = delete_entries.clone();
            let generation_for_response = delete_generation.clone();
            let current_for_response = delete_current_path.clone();
            let display_for_response = display.clone();
            dialog.connect_response(move |dialog, response| {
                if response == gtk::ResponseType::Accept {
                    let result = if target_for_response.is_dir() {
                        std::fs::remove_dir(&target_for_response)
                    } else {
                        std::fs::remove_file(&target_for_response)
                    };
                    match result {
                        Ok(()) => load_directory(
                            PathBuf::from(current_for_response.text().as_str()),
                            list_for_response.clone(),
                            entries_for_response.clone(),
                            status_for_response.clone(),
                            generation_for_response.clone(),
                        ),
                        Err(e) => status_for_response.set_text(&format!("Delete failed: {e}")),
                    }
                }
                gtk::style_context_remove_provider_for_display(&display_for_response, &provider);
                dialog.close();
            });
            dialog.present();
        }
    });

    let run_path = selected_path.clone();
    let run_status = action_status.clone();
    run_action.connect_clicked(move |_| {
        if let Some(target) = run_path.borrow().clone() {
            use std::os::unix::fs::PermissionsExt;
            let executable = std::fs::metadata(&target)
                .map(|m| m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false);
            if !executable {
                run_status.set_text("RUN is available only for executable files.");
            } else {
                match std::process::Command::new(&target).spawn() {
                    Ok(_) => run_status.set_text("Executable launched."),
                    Err(e) => run_status.set_text(&format!("Run failed: {e}")),
                }
            }
        }
    });

    file_workspace.append(&action_menu);
    p.append(&file_workspace);
    p.append(&label("SELECTED ITEM / PROPERTIES", "instrument-title"));
    p.append(&details);
    let filter = gtk::SearchEntry::new();
    filter.add_css_class("files-search");
    filter.set_placeholder_text(Some("Search this folder…"));
    let list_copy = list.clone();
    let es_filter = entries.clone();
    filter.connect_search_changed(move |search| {
        let query = search.text().to_lowercase();
        for (i, item) in es_filter.borrow().iter().enumerate() {
            if let Some(r) = list_copy.row_at_index(i as i32) {
                r.set_visible(item.name.to_lowercase().contains(&query));
            }
        }
    });
    p.insert_child_after(&filter, Some(&controls));
    let navigate: Rc<dyn Fn(PathBuf)> = {
        let history = history.clone();
        let list = list.clone();
        let entries = entries.clone();
        let status = status.clone();
        let path = path.clone();
        Rc::new(move |target| {
            let current = PathBuf::from(path.text().as_str());
            if current != target {
                history.borrow_mut().push(current);
            }
            filter.set_text("");
            path.set_text(&target.to_string_lossy());
            load_directory(
                target,
                list.clone(),
                entries.clone(),
                status.clone(),
                generation.clone(),
            );
        })
    };
    let update_mounts: Rc<dyn Fn(&gio::VolumeMonitor)> = {
        let mounted = mounted.clone();
        let navigate = navigate.clone();
        let status = status.clone();
        Rc::new(move |monitor| {
            clear_focus_within(&mounted);
            while let Some(c) = mounted.first_child() {
                mounted.remove(&c);
            }
            let mounts = monitor.mounts();
            let ids: Vec<String> = mounts
                .iter()
                .map(|m| {
                    m.uuid()
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| m.root().uri().to_string())
                })
                .collect();
            match services::drive_labels(&ids) {
                Ok(labels) => {
                    for (mount, letter) in mounts.iter().zip(labels) {
                        if let Some(path) = mount.root().path() {
                            let b = button(&format!("{letter} {}", mount.name()), "secondary");
                            b.set_tooltip_text(Some(&path.to_string_lossy()));
                            let n = navigate.clone();
                            b.connect_clicked(move |_| n(path.clone()));
                            mounted.append(&b);
                        }
                    }
                }
                Err(e) => status.set_text(&e),
            }
        })
    };
    update_mounts(&volumes);
    let update = update_mounts.clone();
    let added = volumes.connect_mount_added(move |m, _| update(m));
    let update = update_mounts.clone();
    let removed = volumes.connect_mount_removed(move |m, _| update(m));
    let changed = volumes.connect_mount_changed(move |m, _| update_mounts(m));
    // D-06 / TC-31 and TC-34: GIO keeps only a weak singleton reference.
    // Keep this monitor alive for the Files page's whole lifetime, including
    // while another sidebar page is visible. Otherwise its signal handlers
    // disappear as soon as this constructor returns. Disconnect on destruction
    // to release captured widgets and navigation state without a reference cycle.
    let handlers = RefCell::new(Some([added, removed, changed]));
    p.connect_destroy(move |_| {
        if let Some(handlers) = handlers.borrow_mut().take() {
            for id in handlers {
                volumes.disconnect(id);
            }
        }
    });
    for (name, target) in [
        ("DOCUMENTS", services::home().join("Documents")),
        ("DOWNLOADS", services::home().join("Downloads")),
        ("EXCHANGE", PathBuf::from("/mnt/macos")),
    ] {
        let b = button(name, "compact");
        let n = navigate.clone();
        b.connect_clicked(move |_| n(target.clone()));
        drives.append(&b);
    }
    let n = navigate.clone();
    home.connect_clicked(move |_| n(services::home()));
    let n = navigate.clone();
    root.connect_clicked(move |_| n(PathBuf::from("/")));
    let n = navigate.clone();
    let pa = path.clone();
    up.connect_clicked(move |_| {
        let current = PathBuf::from(pa.text().as_str());
        n(current
            .parent()
            .unwrap_or(std::path::Path::new("/"))
            .to_path_buf());
    });
    let n = navigate.clone();
    let pa = path.clone();
    go.connect_clicked(move |_| n(PathBuf::from(pa.text().as_str())));
    let n = navigate.clone();
    path.connect_activate(move |p| n(PathBuf::from(p.text().as_str())));
    // A single click selects only. File operations are performed with the
    // explicit OPEN / DELETE / RUN controls in the right-hand action rail.
    list.set_activate_on_single_click(false);
    let back_history = history.clone();
    let back_navigate = navigate.clone();
    back.connect_clicked(move |_| {
        let previous = back_history.borrow_mut().pop();
        if let Some(previous) = previous {
            back_navigate(previous);
            // Back navigation must not add the folder we just left to history again.
            back_history.borrow_mut().pop();
        }
    });
    navigate(services::home());
    p
}

#[cfg(test)]
mod gtk_adapter_tests {
    use super::*;
    #[track_caller]
    fn until(mut ready: impl FnMut() -> bool) {
        let context = glib::MainContext::default();
        let start = std::time::Instant::now();
        while !ready() {
            while context.pending() {
                context.iteration(false);
            }
            assert!(
                start.elapsed() < Duration::from_secs(8),
                "GTK adapter check timed out"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    // A delayed initial configure can overwrite a resize request in GTK/VMs.
    // Retry the request while waiting for actual allocation; never relax the target.
    #[track_caller]
    fn resize_to(window: &impl IsA<gtk::Window>, width: i32, height: i32) {
        let window = window.as_ref();
        let mut next_request = std::time::Instant::now();
        let started = next_request;
        until(|| {
            if window.width() == width && window.height() == height {
                return true;
            }
            if std::time::Instant::now() >= next_request {
                if started.elapsed().as_secs() >= 6 {
                    eprintln!(
                        "Resize target {width}x{height}, actual {}x{}, minimum {:?} {:?}",
                        window.width(),
                        window.height(),
                        window.measure(gtk::Orientation::Horizontal, -1),
                        window.measure(gtk::Orientation::Vertical, width)
                    );
                }
                window.set_default_size(width, height);
                next_request = std::time::Instant::now() + Duration::from_millis(200);
            }
            false
        });
    }
    #[test]
    #[ignore = "requires active Fedora display and LCARS_MEDIA_FIXTURE; run explicitly"]
    fn gtk_adapters_preserve_input_and_shared_video_stream() {
        gtk::init().expect("GTK display required for adapter validation");
        let style = gtk::CssProvider::new();
        let errors = Rc::new(RefCell::new(Vec::new()));
        let captured = errors.clone();
        style.connect_parsing_error(move |_, _, error| {
            captured.borrow_mut().push(error.to_string())
        });
        style.load_from_data(&crate::theme::stylesheet());
        assert!(
            errors.borrow().is_empty(),
            "GTK CSS errors: {:?}",
            errors.borrow()
        );
        let validation_app = gtk::Application::builder()
            .application_id("org.lcars.AdapterCheck")
            .build();
        validation_app
            .register(None::<&gio::Cancellable>)
            .expect("register validation application");
        let window = gtk::ApplicationWindow::builder()
            .application(&validation_app)
            .default_width(800)
            .default_height(400)
            .build();
        let content = column(8);
        let inputs = row(8);
        let first = gtk::Entry::new();
        first.set_width_chars(6);
        first.set_text("selected value");
        let second = gtk::Entry::new();
        second.set_width_chars(6);
        second.set_text("persistent query");
        inputs.append(&first);
        inputs.append(&second);
        content.append(&inputs);
        adaptive_row(&inputs, window.upcast_ref(), 520);
        window.set_child(Some(&content));
        window.present();
        until(|| window.width() >= 750);
        assert_eq!(inputs.orientation(), gtk::Orientation::Horizontal);
        // Let the initial map/configure finish before requesting another size.
        settle();
        resize_to(&window, 400, 400);
        until(|| inputs.orientation() == gtk::Orientation::Vertical);
        assert_eq!(first.text(), "selected value");
        assert_eq!(second.text(), "persistent query");
        resize_to(&window, 800, 400);
        until(|| inputs.orientation() == gtk::Orientation::Horizontal);
        assert_eq!(second.text(), "persistent query");
        let fixture =
            std::env::var("LCARS_MEDIA_FIXTURE").expect("explicit media fixture required");
        let stream = gtk::MediaFile::for_filename(fixture);
        stream.set_muted(true);
        let inline = gtk::Video::new();
        inline.set_media_stream(Some(&stream));
        content.append(&inline);
        until(|| stream.is_prepared() || stream.error().is_some());
        assert!(
            stream.error().is_none(),
            "fixture decode failed: {:?}",
            stream.error()
        );
        assert!(stream.is_seekable());
        let target = stream.duration() / 2;
        assert!(target > 0);
        stream.seek(target);
        until(|| (stream.timestamp() - target).abs() < 250_000);
        let expanded = gtk::Video::new();
        expanded.set_media_stream(inline.media_stream().as_ref());
        content.append(&expanded);
        assert_eq!(expanded.media_stream(), inline.media_stream());
        assert!((expanded.media_stream().unwrap().timestamp() - target).abs() < 250_000);
        assert!(
            !stream.is_playing(),
            "opening expanded view must respect paused state"
        );
        window.close();
        let config =
            std::env::temp_dir().join(format!("lcars-adapter-check-{}", std::process::id()));
        std::env::set_var("XDG_CONFIG_HOME", &config);
        Preferences {
            sound: false,
            reduced_motion: true,
            workspace_mode: false,
            ..Preferences::default()
        }
        .save()
        .unwrap();
        build(&validation_app);
        let full = validation_app
            .windows()
            .into_iter()
            .find(|w| w.title().as_deref() == Some("LCARS • Fedora Operations"))
            .expect("full interface window");
        settle();
        fn find_pages(widget: &gtk::Widget) -> Option<gtk::Stack> {
            if let Some(stack) = widget.downcast_ref::<gtk::Stack>() {
                if stack.child_by_name("dashboard").is_some() {
                    return Some(stack.clone());
                }
            }
            let mut child = widget.first_child();
            while let Some(w) = child {
                child = w.next_sibling();
                if let Some(found) = find_pages(&w) {
                    return Some(found);
                }
            }
            None
        }
        let pages = find_pages(full.upcast_ref()).expect("six system pages");
        for (route, _) in PANELS {
            pages.set_visible_child_name(route);
            let page = pages.child_by_name(route).unwrap();
            for (width, height) in [(1000, 720), (640, 540), (800, 440), (640, 740), (1000, 720)] {
                resize_to(&full, width, height);
                until(|| {
                    page.is_mapped()
                        && page.width() > 0
                        && full.width() == width
                        && full.height() == height
                });
                let start = std::time::Instant::now();
                while start.elapsed() < Duration::from_millis(180) {
                    while glib::MainContext::default().pending() {
                        glib::MainContext::default().iteration(false);
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                assert!(page.width() > 0 && page.height() > 0);
                assert_eq!(
                    full.width(),
                    width,
                    "{route}: shell must fit requested width"
                );
                assert_eq!(
                    full.height(),
                    height,
                    "{route}: shell must fit requested height"
                );
                println!("PAGE_RENDERED {route}: requested={width}x{height}, actual={}x{}, content={}x{}",full.width(),full.height(),page.width(),page.height());
            }
        }
        let motion_toggle = descendants(full.upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::CheckButton>().ok())
            .find(|b| b.label().is_some_and(|s| s.starts_with("Reduce motion")))
            .expect("visible motion preference");
        motion_toggle.set_active(false);
        assert!(!Preferences::load().reduced_motion);
        motion_toggle.set_active(true);
        assert!(Preferences::load().reduced_motion);
        full.close();
        workflow_continuity(&validation_app, &config);
        println!("GTK_ADAPTERS_VERIFIED: wide/narrow/wide preserves input; prepared shared video preserves seek and pause");
    }
    fn settle() {
        let start = std::time::Instant::now();
        until(|| start.elapsed() >= Duration::from_millis(400));
    }
    fn descendants(widget: &gtk::Widget) -> Vec<gtk::Widget> {
        let mut out = vec![widget.clone()];
        let mut child = widget.first_child();
        while let Some(w) = child {
            child = w.next_sibling();
            out.extend(descendants(&w));
        }
        out
    }
    /// D-03/D-04/D-05 use controlled inputs and disposable files; no real
    /// adapter is disconnected and no user file is modified.
    #[test]
    #[ignore = "requires a GTK display and private D-Bus session"]
    fn gtk_remaining_report_defects() {
        use std::os::unix::fs::PermissionsExt;
        gtk::init().unwrap();
        let app = gtk::Application::new(
            Some("org.lcars.RemainingDefects"),
            gio::ApplicationFlags::NON_UNIQUE,
        );
        app.register(None::<&gio::Cancellable>).unwrap();
        let config = std::env::temp_dir().join(format!("lcars-remaining-{}", std::process::id()));
        std::fs::create_dir_all(&config).unwrap();
        std::env::set_var("XDG_CONFIG_HOME", &config);
        let fixture = config.join("files");
        std::fs::create_dir_all(&fixture).unwrap();
        let empty = fixture.join("empty.txt");
        std::fs::write(&empty, "").unwrap();
        std::fs::set_permissions(&empty, std::fs::Permissions::from_mode(0o640)).unwrap();
        let window = gtk::ApplicationWindow::new(&app);
        let data = Rc::new(RefCell::new(console::InstrumentData::default()));
        let files = files_page(&window, &data);
        window.set_child(Some(&files));
        window.present();
        let path = data.borrow().sources.files_path.clone().unwrap();
        let list = data.borrow().sources.files_list.clone().unwrap();
        let root = descendants(files.upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Button>().ok())
            .find(|b| b.label().as_deref() == Some("C:"))
            .expect("BR-11 root alias");
        root.emit_clicked();
        assert_eq!(path.text().as_str(), "/");
        until(|| list.is_sensitive());
        assert!(list.first_child().is_some());
        println!("D04_OK C: opens Linux root and displays entries");
        path.set_text(&fixture.to_string_lossy());
        path.emit_activate();
        until(|| list.is_sensitive() && list.row_at_index(0).is_some());
        list.select_row(list.row_at_index(0).as_ref());
        let details = data.borrow().sources.file_details.clone().unwrap();
        for expected in [
            "File",
            "0 bytes",
            "Permissions 640",
            "Modified:",
            empty.to_str().unwrap(),
        ] {
            assert!(
                details.text().contains(expected),
                "{expected}: {}",
                details.text()
            );
        }
        let modified = std::fs::metadata(&empty)
            .unwrap()
            .modified()
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let expected = glib::DateTime::from_unix_local(modified as i64)
            .unwrap()
            .format("%Y-%m-%d %H:%M:%S")
            .unwrap();
        assert!(details.text().contains(expected.as_str()));
        list.unselect_all();
        assert_eq!(details.text(), "Select an item to view its properties.");
        println!("D05_OK type/zero-byte size/permissions/path/mtime and clear selection");
        let findings = column(0);
        let devices = services::parse_devices("test0:ethernet:unavailable:--");
        render_network_findings(&findings, &devices, &[], "", "");
        let texts: Vec<_> = descendants(findings.upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Label>().ok())
            .map(|l| l.text().to_string())
            .collect();
        assert!(texts.iter().any(|t| t.contains("NO ACTIVE CONNECTION")));
        assert!(texts.iter().any(|t| t.contains("FEDORA NETWORK SETTINGS")
            && t.contains("reconnect")
            && t.contains("Run local diagnostics again")));
        println!("D03_OK offline finding includes explicit reconnection/VM recovery instructions");
        window.destroy();
    }

    /// D-01/D-02: inspect live widgets and exercise every confirmation exit
    /// using disposable files/configuration, never the user's actual documents.
    #[test]
    #[ignore = "requires a GTK display and private D-Bus session"]
    fn gtk_report_architecture_and_delete_controls() {
        gtk::init().unwrap();
        let app = gtk::Application::new(
            Some("org.lcars.ReportRegression"),
            gio::ApplicationFlags::NON_UNIQUE,
        );
        app.register(None::<&gio::Cancellable>).unwrap();
        let config = std::env::temp_dir().join(format!("lcars-cycle2-{}", std::process::id()));
        std::fs::create_dir_all(&config).unwrap();
        std::env::set_var("XDG_CONFIG_HOME", &config);
        Preferences {
            sound: false,
            ..Preferences::default()
        }
        .save()
        .unwrap();
        build(&app);
        let full = app
            .windows()
            .into_iter()
            .find(|w| w.title().as_deref() == Some("LCARS • Fedora Operations"))
            .unwrap();
        let architecture = services::command("uname", &["-m"]).unwrap();
        let texts: Vec<String> = descendants(full.upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Label>().ok())
            .map(|l| l.text().to_string())
            .collect();
        assert!(texts
            .iter()
            .any(|t| t.contains(&format!("FEDORA / {}", architecture.trim().to_uppercase()))));
        assert!(texts
            .iter()
            .any(|t| t.contains(&format!("ARCHITECTURE  /  {}", architecture.trim()))));
        println!("D01_ARCHITECTURE_OK {}", architecture.trim());
        full.destroy();

        let fixture = config.join("files");
        std::fs::create_dir_all(&fixture).unwrap();
        let target = fixture.join("sample.txt");
        std::fs::write(&target, "disposable confirmation fixture").unwrap();
        let window = gtk::ApplicationWindow::new(&app);
        window.set_default_size(1024, 600);
        let data = Rc::new(RefCell::new(console::InstrumentData::default()));
        let files = files_page(&window, &data);
        window.set_child(Some(&files));
        window.present();
        let path = data.borrow().sources.files_path.clone().unwrap();
        let list = data.borrow().sources.files_list.clone().unwrap();
        let delete = descendants(files.upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Button>().ok())
            .find(|b| b.label().as_deref() == Some("DELETE"))
            .unwrap();
        path.set_text(&fixture.to_string_lossy());
        path.emit_activate();
        until(|| list.row_at_index(0).is_some());
        for action in ["CLOSE", "CANCEL", "DELETE"] {
            list.select_row(list.row_at_index(0).as_ref());
            delete.emit_clicked();
            let dialog = gtk::Window::list_toplevels()
                .into_iter()
                .filter_map(|w| w.downcast::<gtk::Dialog>().ok())
                .find(|d| d.has_css_class("lcars-delete-dialog"))
                .unwrap();
            until(|| dialog.is_mapped());
            let header = dialog.titlebar().expect("LCARS custom titlebar");
            assert!(!descendants(&header)
                .iter()
                .any(|w| w.is::<gtk::WindowControls>()));
            assert!(descendants(&header).iter().any(|w| w
                .downcast_ref::<gtk::Button>()
                .is_some_and(|b| b.label().as_deref() == Some("CLOSE"))));
            let control = descendants(dialog.upcast_ref())
                .into_iter()
                .filter_map(|w| w.downcast::<gtk::Button>().ok())
                .find(|b| b.label().as_deref() == Some(action))
                .unwrap();
            control.emit_clicked();
            until(|| !dialog.is_visible());
            assert_eq!(target.exists(), action != "DELETE");
            println!("D02_DIALOG_OK {action}: expected file preservation/deletion");
        }
        window.destroy();
    }

    /// D-06: actual loop-mounted disposable filesystem, not synthetic signals.
    /// Opt-in only: the caller supplies an ext4 image and empty mount directory;
    /// sudo must already authorize mount/umount. A guard unmounts on assertion failure.
    #[test]
    #[ignore = "requires GTK, private D-Bus, LCARS_TEST_MOUNT_IMAGE and LCARS_TEST_MOUNT_POINT"]
    fn gtk_files_live_mount_add_remove() {
        gtk::init().unwrap();
        let image = PathBuf::from(
            std::env::var_os("LCARS_TEST_MOUNT_IMAGE").expect("disposable ext4 image"),
        );
        let point =
            PathBuf::from(std::env::var_os("LCARS_TEST_MOUNT_POINT").expect("empty mount point"));
        assert!(image.is_absolute() && image.is_file() && point.is_absolute() && point.is_dir());
        assert!(!std::process::Command::new("mountpoint")
            .args(["-q"])
            .arg(&point)
            .status()
            .unwrap()
            .success());
        struct MountGuard(PathBuf, bool);
        impl Drop for MountGuard {
            fn drop(&mut self) {
                if self.1 {
                    let _ = std::process::Command::new("sudo")
                        .args(["-n", "umount"])
                        .arg(&self.0)
                        .status();
                }
            }
        }
        let mut mounted = MountGuard(point.clone(), false);
        let app = gtk::Application::new(
            Some("org.lcars.MountEventCheck"),
            gio::ApplicationFlags::NON_UNIQUE,
        );
        app.register(None::<&gio::Cancellable>).unwrap();
        let config = std::env::temp_dir().join(format!("lcars-mount-check-{}", std::process::id()));
        std::env::set_var("XDG_CONFIG_HOME", &config);
        let window = gtk::ApplicationWindow::new(&app);
        let data = Rc::new(RefCell::new(console::InstrumentData::default()));
        let files = files_page(&window, &data);
        let pages = gtk::Stack::new();
        pages.add_named(&files, Some("files"));
        pages.add_named(&column(0), Some("other"));
        window.set_child(Some(&pages));
        window.present();
        settle();
        let drive = || {
            descendants(files.upcast_ref())
                .into_iter()
                .filter_map(|w| w.downcast::<gtk::Button>().ok())
                .find(|b| b.tooltip_text().as_deref() == point.to_str())
        };
        let mut first_letter = None;
        for hidden in [false, true] {
            pages.set_visible_child_name(if hidden { "other" } else { "files" });
            let start = std::time::Instant::now();
            assert!(std::process::Command::new("sudo")
                .args(["-n", "mount", "-o", "loop"])
                .arg(&image)
                .arg(&point)
                .status()
                .unwrap()
                .success());
            mounted.1 = true;
            until(|| drive().is_some());
            let button = drive().unwrap();
            let letter = button
                .label()
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .to_string();
            if let Some(expected) = &first_letter {
                assert_eq!(&letter, expected);
            }
            first_letter = Some(letter);
            println!(
                "D06_MOUNT_ADDED_OK hidden={hidden}: {:.3}s",
                start.elapsed().as_secs_f64()
            );
            pages.set_visible_child_name("files");
            settle();
            button.emit_clicked();
            let path = data.borrow().sources.files_path.clone().unwrap();
            assert_eq!(path.text().as_str(), point.to_str().unwrap());
            let list = data.borrow().sources.files_list.clone().unwrap();
            until(|| list.row_at_index(0).is_some());
            // UDisks can follow mount-added with mount-changed, replacing the
            // original widget. Focus the currently displayed drive, not that
            // stale pre-navigation reference.
            until(|| drive().is_some_and(|b| b.is_mapped()));
            assert!(drive().unwrap().grab_focus());
            let start = std::time::Instant::now();
            assert!(std::process::Command::new("sudo")
                .args(["-n", "umount"])
                .arg(&point)
                .status()
                .unwrap()
                .success());
            mounted.1 = false;
            until(|| drive().is_none());
            println!(
                "D06_MOUNT_REMOVED_OK focused=true: {:.3}s",
                start.elapsed().as_secs_f64()
            );
        }
        window.destroy();
    }

    /// D-06: the page must retain the monitor after its constructor returns.
    /// A weak reference detects the original lost-owner defect without mounting disks.
    #[test]
    #[ignore = "requires a GTK display; run explicitly in a private D-Bus session"]
    fn gtk_files_retains_volume_monitor() {
        gtk::init().unwrap();
        let config =
            std::env::temp_dir().join(format!("lcars-monitor-lifetime-{}", std::process::id()));
        std::env::set_var("XDG_CONFIG_HOME", &config);
        let monitor = gio::VolumeMonitor::get();
        let weak = monitor.downgrade();
        let app = gtk::Application::new(
            Some("org.lcars.MonitorLifetimeCheck"),
            gio::ApplicationFlags::NON_UNIQUE,
        );
        app.register(None::<&gio::Cancellable>).unwrap();
        let window = gtk::ApplicationWindow::new(&app);
        let data = Rc::new(RefCell::new(console::InstrumentData::default()));
        let files = files_page(&window, &data);
        window.set_child(Some(&files));
        drop(monitor);
        assert!(
            weak.upgrade().is_some(),
            "D-06: Files dropped its live volume monitor"
        );
        window.destroy();
    }

    #[test]
    #[ignore = "requires a GTK display; run via scripts/verify.sh"]
    fn gtk_focused_file_navigation_and_panel_lifecycle() {
        gtk::init().expect("GTK display required");
        let app = gtk::Application::builder()
            .application_id("org.lcars.FocusCheck")
            .build();
        app.register(None::<&gio::Cancellable>).unwrap();
        let config = std::env::temp_dir().join(format!("lcars-focus-check-{}", std::process::id()));
        std::fs::create_dir_all(&config).unwrap();
        std::env::set_var("XDG_CONFIG_HOME", &config);
        let directory = config.join("folders");
        std::fs::create_dir_all(directory.join("child")).unwrap();
        std::fs::write(
            directory.join("sample.txt"),
            "temporary LCARS focus regression fixture",
        )
        .unwrap();
        let window = gtk::ApplicationWindow::builder()
            .application(&app)
            .default_width(1000)
            .default_height(720)
            .build();
        let data = Rc::new(RefCell::new(console::InstrumentData::default()));
        let files = files_page(&window, &data);
        window.set_child(Some(&files));
        window.present();
        settle();
        let path = data.borrow().sources.files_path.clone().unwrap();
        let list = data.borrow().sources.files_list.clone().unwrap();
        for _ in 0..12 {
            path.set_text(&directory.to_string_lossy());
            path.emit_activate();
            until(|| list.row_at_index(1).is_some());
            let row = list.row_at_index(0).unwrap();
            assert!(row.grab_focus());
            list.select_row(Some(&row));
            list.emit_by_name::<()>("row-activated", &[&row]);
            drop(row);
            until(|| list.is_sensitive() && list.first_child().is_none());
            assert_eq!(
                path.text().as_str(),
                directory.join("child").to_str().unwrap()
            );
        }
        window.close();
        settle();
        workflow_continuity(&app, &config);
        println!("FOCUS_LIFECYCLE_VERIFIED");
    }
    fn workflow_continuity(app: &gtk::Application, config: &std::path::Path) {
        let fixture = config.join("directory-fixture");
        std::fs::create_dir_all(&fixture).unwrap();
        for i in 0..100 {
            std::fs::write(
                fixture.join(format!("sample-{i:03}.txt")),
                "LCARS test fixture",
            )
            .unwrap();
        }
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .default_width(1000)
            .default_height(720)
            .build();
        let data = Rc::new(RefCell::new(console::InstrumentData::default()));
        let files = files_page(&window, &data);
        let (tools, _, report) = crate::tools::page(data.borrow().demand.clone());
        let pages = gtk::Stack::new();
        for (route, _) in PANELS {
            let page = match route {
                "files" => scrolled(&files),
                "tools" => scrolled(&tools),
                _ => scrolled(&label(route, "muted")),
            };
            pages.add_named(&page, Some(route));
        }
        let prefs = Rc::new(RefCell::new(Preferences {
            sound: false,
            reduced_motion: true,
            workspace_mode: false,
            ..Preferences::default()
        }));
        let (host, navigate, mode) = console::build(&pages, &prefs, data.clone());
        window.set_child(Some(&host));
        window.present();
        mode(true);
        navigate("files");
        settle();
        let path = data.borrow().sources.files_path.clone().unwrap();
        let list = data.borrow().sources.files_list.clone().unwrap();
        path.set_text(&fixture.to_string_lossy());
        path.emit_activate();
        until(|| list.row_at_index(99).is_some());
        let filter = descendants(files.upcast_ref())
            .into_iter()
            .find_map(|w| w.downcast::<gtk::SearchEntry>().ok())
            .unwrap();
        filter.set_text("sample-");
        settle();
        let selected = list.row_at_index(20).unwrap();
        list.select_row(Some(&selected));
        let metadata = data.borrow().sources.file_details.clone().unwrap();
        let details = metadata.text();
        let scroll = list
            .ancestor(gtk::ScrolledWindow::static_type())
            .unwrap()
            .downcast::<gtk::ScrolledWindow>()
            .unwrap();
        settle();
        scroll.vadjustment().set_value(300.0);
        settle();
        let position = scroll.vadjustment().value();
        assert!(position > 0.0);
        filter.grab_focus();
        settle();
        for desktop in [false, true, false] {
            if desktop {
                mode(false);
                navigate("files");
                settle();
                mode(true);
            } else {
                navigate("__home");
                settle();
            }
            navigate("files");
            settle();
            assert_eq!(path.text().as_str(), fixture.to_string_lossy().as_ref());
            assert_eq!(filter.text(), "sample-");
            let input = gtk::prelude::RootExt::focus(&window).expect("restored content focus");
            assert!(
                input.is_ancestor(&filter),
                "last text field must regain focus (desktop transition: {desktop}), got {}",
                input.type_().name()
            );
            assert_eq!(list.selected_row(), Some(selected.clone()));
            assert_eq!(metadata.text(), details);
            assert!(
                (scroll.vadjustment().value() - position).abs() < 1.0,
                "scroll position lost: {} vs {position}",
                scroll.vadjustment().value()
            );
        }
        navigate("tools");
        settle();
        let scan = descendants(tools.upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Button>().ok())
            .find(|b| b.label().as_deref() == Some("SCAN SYSTEM / PROCESS DIAGNOSTICS"))
            .unwrap();
        scan.emit_clicked();
        assert!(!scan.is_sensitive());
        navigate("__home");
        settle();
        mode(false);
        navigate("files");
        until(|| scan.is_sensitive());
        let result = report.text(&report.start_iter(), &report.end_iter(), false);
        assert!(result.contains("KERNEL") && result.contains("PROCESSES"));
        mode(true);
        navigate("tools");
        settle();
        assert_eq!(
            report.text(&report.start_iter(), &report.end_iter(), false),
            result
        );
        navigate("__auto");
        settle();
        let tile = descendants(host.upcast_ref())
            .into_iter()
            .find(|w| w.widget_name() == "lcars-panel-files")
            .unwrap();
        let baseline = (tile.width(), tile.height());
        let demand = data.borrow().demand.clone();
        demand
            .borrow_mut()
            .set(lcars_desktop::attention::Task::Preview, true);
        settle();
        settle();
        assert!(
            tile.width() * tile.height() > baseline.0 * baseline.1,
            "selected media should receive additional area"
        );
        demand
            .borrow_mut()
            .set(lcars_desktop::attention::Task::Preview, false);
        settle();
        settle();
        assert_eq!(
            (tile.width(), tile.height()),
            baseline,
            "ending attention restores automatic composition"
        );
        navigate("files");
        settle();
        demand
            .borrow_mut()
            .set(lcars_desktop::attention::Task::Transfer, true);
        settle();
        assert!(files.is_mapped(), "background task must not steal focus");
        demand
            .borrow_mut()
            .set(lcars_desktop::attention::Task::Transfer, false);
        navigate("__home");
        settle();
        navigate("__arrange");
        settle();
        navigate("__arrange");
        settle();
        let manual = (tile.width(), tile.height());
        demand
            .borrow_mut()
            .set(lcars_desktop::attention::Task::Preview, true);
        settle();
        settle();
        demand
            .borrow_mut()
            .set(lcars_desktop::attention::Task::Preview, false);
        settle();
        settle();
        assert_eq!(
            (tile.width(), tile.height()),
            manual,
            "manual composition survives temporary attention"
        );
        prefs.borrow_mut().reduced_motion = false;
        for route in [
            "files", "__home", "tools", "files", "__home", "network", "files",
        ] {
            navigate(route);
            let start = std::time::Instant::now();
            until(|| start.elapsed() >= Duration::from_millis(60));
        }
        settle();
        assert!(files.is_mapped());
        for panel in descendants(host.upcast_ref())
            .into_iter()
            .filter(|w| w.widget_name().starts_with("lcars-panel-"))
        {
            assert_eq!(
                panel.can_target(),
                panel.widget_name() == "lcars-panel-files",
                "hidden or moving panels must not accept input"
            );
        }
        prefs.borrow_mut().reduced_motion = true;
        navigate("__home");
        assert!(tile.can_target(), "reduced motion has no animation delay");
        navigate("files");
        assert!(
            tile.can_target(),
            "reduced-motion focus is immediately interactive"
        );
        settle();
        assert_eq!(filter.text(), "sample-");
        println!("MOTION_VERIFIED: rapid reversals retain Files state; hidden panels cannot receive input; reduced motion finishes immediately");
        println!("ATTENTION_ADAPTER_VERIFIED: temporary media space restores baseline; background task leaves focused Files visible");
        println!("WORKFLOW_CONTINUITY_VERIFIED: real Files path/filter/selection/metadata/scroll; diagnostic worker completes while hidden across modes");
        window.close();
    }
}
