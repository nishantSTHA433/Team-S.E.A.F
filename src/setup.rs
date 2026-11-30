//! Q20/Q21: recipient-approved first-run installation, requested November 29.
//! Only AppRun opts in; cargo run and the ordinary installed binary are unchanged.
//! User-local files are separate from preferences. Host package management always
//! runs with the host environment and requires the recipient's explicit action.
use gtk::prelude::*;
use std::os::unix::fs::PermissionsExt;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug)]
struct InstallPaths {
    image: PathBuf,
    launcher: PathBuf,
    desktop: PathBuf,
}
impl InstallPaths {
    fn new(data: &Path) -> Self {
        let dir = data.join("lcars-desktop/application");
        Self {
            image: dir.join("LCARS.AppImage"),
            launcher: dir.join("launch.sh"),
            desktop: data.join("applications/org.lcars.Console.desktop"),
        }
    }
}
fn data_home() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| crate::services::home().join(".local/share"))
}
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
fn desktop_quote(value: &str) -> String {
    // Desktop Exec quoting has two escaping layers; percent introduces field codes.
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '%' => out.push_str("%%"),
            '\\' => out.push_str("\\\\\\\\"),
            '"' | '$' | '`' => {
                out.push_str("\\\\");
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}
fn path_text(path: &Path) -> Result<&str, String> {
    let s = path
        .to_str()
        .ok_or("Installation path must be valid UTF-8")?;
    if s.chars().any(char::is_control) {
        return Err("Installation path contains control characters".into());
    }
    Ok(s)
}
fn atomic_write(path: &Path, bytes: &[u8], executable: bool) -> Result<(), String> {
    use std::io::Write;
    fs::create_dir_all(path.parent().ok_or("Missing parent directory")?)
        .map_err(|e| e.to_string())?;
    let tmp = path.with_extension(format!("pending-{}", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    let result = (|| {
        file.write_all(bytes)?;
        file.set_permissions(fs::Permissions::from_mode(if executable {
            0o755
        } else {
            0o644
        }))?;
        file.sync_all()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result.map_err(|e: std::io::Error| e.to_string())
}
fn install(source: &Path, paths: &InstallPaths) -> Result<(), String> {
    let image = path_text(&paths.image)?;
    let launcher = path_text(&paths.launcher)?;
    // Validate all text before writing anything. No user configuration is read/copied.
    let desktop = format!("[Desktop Entry]\nType=Application\nName=LCARS Console\nComment=LCARS desktop interface\nExec={}\nIcon=utilities-system-monitor-symbolic\nTerminal=false\nCategories=System;\nStartupWMClass=org.lcars.Console\nActions=Setup;\n\n[Desktop Action Setup]\nName=Repair or update setup\nExec=/usr/bin/env LCARS_FORCE_SETUP=1 {}\n", desktop_quote(launcher), desktop_quote(launcher));
    if fs::canonicalize(source).ok() != fs::canonicalize(&paths.image).ok() || !paths.image.exists()
    {
        // Stream the large image rather than keeping a second full copy in RAM.
        let dir = paths.image.parent().ok_or("Missing destination")?;
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let tmp = dir.join(format!("LCARS.pending-{}", std::process::id()));
        let mut input = fs::File::open(source).map_err(|e| e.to_string())?;
        let mut output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| e.to_string())?;
        let result = (|| {
            std::io::copy(&mut input, &mut output)?;
            output.set_permissions(fs::Permissions::from_mode(0o755))?;
            output.sync_all()?;
            fs::rename(&tmp, &paths.image)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result.map_err(|e: std::io::Error| e.to_string())?;
    }
    // Extract-and-run avoids requiring FUSE on subsequent menu launches.
    let wrapper = format!(
        "#!/bin/sh\nexport APPIMAGE_EXTRACT_AND_RUN=1\nexec {} \"$@\"\n",
        shell_quote(image)
    );
    atomic_write(&paths.launcher, wrapper.as_bytes(), true)?;
    atomic_write(&paths.desktop, desktop.as_bytes(), false)?;
    Ok(())
}
pub(crate) fn host_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    // Keep desktop session/polkit context, but do not load AppImage libraries into host tools.
    for key in [
        "LD_LIBRARY_PATH",
        "LD_PRELOAD",
        "GTK_PATH",
        "GTK_MEDIA",
        "GIO_EXTRA_MODULES",
        "GDK_PIXBUF_MODULE_FILE",
        "GDK_PIXBUF_MODULEDIR",
        "FONTCONFIG_FILE",
        "GST_PLUGIN_SYSTEM_PATH_1_0",
        "GST_PLUGIN_PATH_1_0",
        "GST_PLUGIN_SCANNER_1_0",
        "GST_REGISTRY_1_0",
        "LTDL_LIBRARY_PATH",
        "APPDIR",
        "APPIMAGE",
    ] {
        cmd.env_remove(key);
    }
    cmd.env(
        "PATH",
        "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
    );
    cmd.env("XDG_DATA_DIRS", "/usr/local/share:/usr/share");
    cmd
}
fn missing_packages() -> Vec<&'static str> {
    let mut packages = vec![];
    if !Path::new("/usr/bin/gnome-control-center").exists() {
        packages.push("gnome-control-center");
    }
    if !Path::new("/usr/bin/pactl").exists() {
        packages.push("pulseaudio-utils");
    }
    if !Path::new("/usr/sbin/NetworkManager").exists()
        && !Path::new("/usr/bin/NetworkManager").exists()
    {
        packages.push("NetworkManager");
    }
    packages
}
fn supported_package_install() -> bool {
    fs::read_to_string("/etc/os-release")
        .unwrap_or_default()
        .lines()
        .any(|s| s == "ID=fedora" || s == "ID=\"fedora\"")
        && !Path::new("/run/ostree-booted").exists()
        && Path::new("/usr/bin/pkexec").exists()
        && Path::new("/usr/bin/dnf").exists()
}
fn install_packages(packages: &[&str]) -> Result<(), String> {
    if !supported_package_install() {
        return Err("Automatic package setup is available on regular Fedora with administrator authorization. Ask your administrator to add the listed components.".into());
    }
    if packages
        .iter()
        .any(|p| !["gnome-control-center", "pulseaudio-utils", "NetworkManager"].contains(p))
    {
        return Err("Unexpected package request".into());
    }
    let status = host_command("/usr/bin/pkexec")
        .args(["/usr/bin/dnf", "install", "-y"])
        .args(packages)
        .stdin(std::process::Stdio::null())
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("Setup was cancelled or the package installation failed. You can continue without these optional features and retry setup later.".into());
    }
    if !missing_packages().is_empty() {
        return Err(
            "Some components are still unavailable. Retry setup or contact your administrator."
                .into(),
        );
    }
    Ok(())
}

/// Tear down native setup chrome before the console installs its display-wide CSS.
/// Keeping the application held avoids exiting between the two windows. This
/// separates setup teardown from construction of the normal application window.
/// Defer theme installation until teardown has returned to the main loop.
fn open_console(app: &gtk::Application, setup: &gtk::ApplicationWindow) {
    let hold = app.hold();
    setup.destroy();
    let app = app.clone();
    gtk::glib::idle_add_local_once(move || {
        crate::ui::build(&app);
        drop(hold);
    });
}

/// Returns true only when an AppImage setup window replaces ordinary activation.
/// An installed image skips setup unless the menu's Setup action requests it.
pub fn present_if_needed(app: &gtk::Application) -> bool {
    if std::env::var_os("LCARS_PORTABLE").is_some() {
        return false;
    }
    let Some(source) = std::env::var_os("LCARS_APPIMAGE_SOURCE")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
    else {
        return false;
    };
    let paths = InstallPaths::new(&data_home());
    let installed = fs::canonicalize(&source).ok() == fs::canonicalize(&paths.image).ok()
        && paths.desktop.is_file()
        && paths.launcher.is_file();
    if installed && std::env::var_os("LCARS_FORCE_SETUP").is_none() {
        return false;
    }
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("LCARS Console Setup")
        .default_width(600)
        .default_height(430)
        .build();
    let body = gtk::Box::new(gtk::Orientation::Vertical, 16);
    body.set_margin_top(24);
    body.set_margin_bottom(24);
    body.set_margin_start(24);
    body.set_margin_end(24);
    let title = gtk::Label::new(Some("Set up LCARS Console"));
    title.add_css_class("title-1");
    body.append(&title);
    let info = gtk::Label::new(Some("Install for your account to find LCARS Console in Fedora’s application menu. Existing preferences stay in place. No administrator password is needed for the application itself."));
    info.set_wrap(true);
    body.append(&info);
    let missing = missing_packages();
    let detail = if missing.is_empty() {
        "Host settings, audio tools and NetworkManager are present. A working network/audio service is still supplied by Fedora.".into()
    } else {
        format!("Optional components missing: {}. These enable Fedora settings, volume controls or connection status. Installing them requires internet and administrator authorization. LCARS can still open without them.", missing.join(", "))
    };
    let status = gtk::Label::new(Some(&detail));
    status.set_wrap(true);
    status.set_selectable(true);
    body.append(&status);
    let deps = gtk::Button::with_label("Install missing components");
    deps.set_visible(!missing.is_empty());
    deps.set_sensitive(supported_package_install());
    body.append(&deps);
    if !missing.is_empty() && !supported_package_install() {
        let help = gtk::Label::new(Some("Automatic package setup is unavailable on this system. Continue with LCARS and ask your administrator about the components listed above."));
        help.set_wrap(true);
        body.append(&help);
    }
    let install_button = gtk::Button::with_label("Install and open LCARS");
    install_button.add_css_class("suggested-action");
    body.append(&install_button);
    let once = gtk::Button::with_label("Open without installing");
    body.append(&once);
    let app_once = app.clone();
    let win_once = window.clone();
    once.connect_clicked(move |_| {
        open_console(&app_once, &win_once);
    });
    // Package work runs off the GTK thread. User may decline the native polkit prompt.
    let status_deps = status.clone();
    let install_deps = install_button.clone();
    let once_deps = once.clone();
    deps.connect_clicked(move |button| {
        button.set_sensitive(false);install_deps.set_sensitive(false);once_deps.set_sensitive(false);
        status_deps.set_text("Waiting for administrator authorization and package installation…");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {let packages=missing_packages();let _=tx.send(install_packages(&packages));});
        let status=status_deps.clone();let install=install_deps.clone();let once=once_deps.clone();let button=button.clone();
        gtk::glib::timeout_add_local(std::time::Duration::from_millis(150), move || {
            match rx.try_recv() {
                Ok(result) => {status.set_text(&result.map(|_| "Components installed. Choose Install and open LCARS. Existing network/audio services were not reconfigured.".into()).unwrap_or_else(|e| e));install.set_sensitive(true);once.set_sensitive(true);button.set_sensitive(!missing_packages().is_empty());gtk::glib::ControlFlow::Break},
                Err(std::sync::mpsc::TryRecvError::Empty) => gtk::glib::ControlFlow::Continue,
                Err(_) => {status.set_text("Setup worker stopped. Close setup and try again.");once.set_sensitive(true);gtk::glib::ControlFlow::Break}
            }
        });
    });
    let status_install = status.clone();
    let deps_install = deps.clone();
    let once_install = once.clone();
    let app_install = app.clone();
    let win_install = window.clone();
    install_button.connect_clicked(move |button| {
        button.set_sensitive(false);
        deps_install.set_sensitive(false);
        once_install.set_sensitive(false);
        status_install.set_text("Copying LCARS and adding it to your application menu…");
        let (tx, rx) = std::sync::mpsc::channel();
        let paths = paths.clone();
        let source = source.clone();
        std::thread::spawn(move || {
            let _ = tx.send(install(&source, &paths));
        });
        let status = status_install.clone();
        let button = button.clone();
        let once = once_install.clone();
        let app = app_install.clone();
        let window = win_install.clone();
        gtk::glib::timeout_add_local(std::time::Duration::from_millis(150), move || {
            match rx.try_recv() {
                Ok(Ok(())) => {
                    open_console(&app, &window);
                    gtk::glib::ControlFlow::Break
                }
                Ok(Err(e)) => {
                    status.set_text(&format!(
                        "Could not finish setup: {e}. Your preferences were not changed."
                    ));
                    button.set_sensitive(true);
                    once.set_sensitive(true);
                    gtk::glib::ControlFlow::Break
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => gtk::glib::ControlFlow::Continue,
                Err(_) => {
                    status.set_text("Setup worker stopped. Close setup and try again.");
                    once.set_sensitive(true);
                    gtk::glib::ControlFlow::Break
                }
            }
        });
    });
    window.set_child(Some(&body));
    window.present();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn install_replace_preserves_profile_and_handles_spaces() {
        let root = std::env::temp_dir().join(format!("lcars-setup-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let data = root.join("space ' quote % dollar$ back` slash\\ unicode-é");
        let paths = InstallPaths::new(&data);
        let source = root.join("source.AppImage");
        fs::write(&source, b"first image").unwrap();
        let config = root.join("preferences.json");
        fs::write(&config, b"preserve me").unwrap();
        install(&source, &paths).unwrap();
        assert_eq!(fs::read(&paths.image).unwrap(), b"first image");
        let syntax = Command::new("sh")
            .arg("-n")
            .arg(&paths.launcher)
            .status()
            .unwrap();
        assert!(syntax.success());
        fs::write(&source, b"replacement image").unwrap();
        install(&source, &paths).unwrap();
        assert_eq!(fs::read(&paths.image).unwrap(), b"replacement image");
        assert_eq!(fs::read(config).unwrap(), b"preserve me");
        install(&paths.image, &paths).unwrap();
        assert!(fs::read_to_string(paths.desktop)
            .unwrap()
            .contains("Name=LCARS Console"));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn refuses_control_characters_before_writing() {
        let paths = InstallPaths::new(Path::new("/tmp/bad\nentry"));
        assert!(install(Path::new("/missing"), &paths).is_err());
    }
    #[test]
    fn host_tools_do_not_inherit_packaged_loader_paths() {
        let cmd = host_command("/usr/bin/pkexec");
        assert!(cmd
            .get_envs()
            .any(|(k, v)| k == "LD_LIBRARY_PATH" && v.is_none()));
        assert!(cmd.get_envs().any(
            |(k, v)| k == "PATH" && v.unwrap().to_str().unwrap().starts_with("/usr/local/sbin")
        ));
        assert!(desktop_quote("a%f").contains("%%f"));
    }

    #[test]
    #[ignore = "requires an isolated GTK display; does not install system packages"]
    fn gtk_setup_installs_and_next_launch_skips_setup() {
        gtk::init().unwrap();
        let root = std::env::temp_dir().join(format!("lcars-setup-gui-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        std::env::set_var("HOME", &root);
        std::env::set_var("XDG_CONFIG_HOME", root.join("config"));
        std::env::set_var("XDG_DATA_HOME", root.join("data"));
        let source = root.join("download.AppImage");
        fs::write(&source, b"isolated install fixture").unwrap();
        std::env::set_var("LCARS_APPIMAGE_SOURCE", &source);
        let app = gtk::Application::builder()
            .application_id("org.lcars.SetupTest")
            .build();
        app.register(None::<&gtk::gio::Cancellable>).unwrap();
        assert!(present_if_needed(&app));
        let window = app
            .windows()
            .into_iter()
            .find(|w| w.title().as_deref() == Some("LCARS Console Setup"))
            .unwrap();
        let mut child = window.child().unwrap().first_child();
        let mut found = false;
        while let Some(widget) = child {
            if let Some(button) = widget.downcast_ref::<gtk::Button>() {
                if button.label().as_deref() == Some("Install and open LCARS") {
                    button.emit_clicked();
                    found = true;
                    break;
                }
            }
            child = widget.next_sibling();
        }
        assert!(found);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        while std::time::Instant::now() < deadline && window.is_visible() {
            while gtk::glib::MainContext::default().pending() {
                gtk::glib::MainContext::default().iteration(false);
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let paths = InstallPaths::new(&root.join("data"));
        assert!(paths.image.is_file());
        assert!(paths.desktop.is_file());
        assert!(!window.is_visible());
        let valid = Command::new("desktop-file-validate")
            .arg(&paths.desktop)
            .status()
            .unwrap();
        assert!(valid.success());
        std::env::set_var("LCARS_APPIMAGE_SOURCE", &paths.image);
        assert!(!present_if_needed(&app));
        for w in app.windows() {
            w.close();
        }
        fs::remove_dir_all(root).unwrap();
    }
}
