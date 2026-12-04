mod backend;
mod instance;
mod service;
mod uqtheme;
#[allow(dead_code)] // vendored whole; this app uses part of it
#[rustfmt::skip]
mod uq_theme;

use cxx_qt_lib::{QQmlApplicationEngine, QQuickStyle, QString, QUrl};

unsafe extern "C" {
    fn appofholding_set_palette(which: i32);
    fn appofholding_set_uq_palette(json: *const std::ffi::c_char) -> bool;
    fn appofholding_app_new(argc: i32, argv: *mut *mut std::ffi::c_char);
    fn appofholding_app_exec() -> i32;
}

/// Create the (widgets) application object from this process's arguments; see app.cpp.
fn create_application() {
    use std::os::unix::ffi::OsStringExt;
    // Qt keeps pointers into argv for the life of the program, so these are never freed.
    let args: Vec<*mut std::ffi::c_char> = std::env::args_os()
        .filter_map(|a| std::ffi::CString::new(a.into_vec()).ok())
        .map(std::ffi::CString::into_raw)
        .chain(std::iter::once(std::ptr::null_mut()))
        .collect();
    let argc = (args.len() - 1) as i32;
    let argv = Box::leak(args.into_boxed_slice()).as_mut_ptr();
    // SAFETY: argv holds argc valid C strings and a final null, and is never freed.
    unsafe { appofholding_app_new(argc, argv) };
}

/// Our own colour themes replace the application palette; "system" leaves the desktop's alone.
/// Needs the application to exist, and has to happen before the interface is loaded.
fn apply_theme() -> bool {
    let name = backend::current_theme();
    if name == "uq" {
        return backend::apply_uq_palette().is_some();
    }
    let which = match name.as_str() {
        "gruvbox-dark" => 1,
        "gruvbox-light" => 2,
        _ => return false,
    };
    // SAFETY: plain C function defined in theme.cpp; the application object exists.
    unsafe { appofholding_set_palette(which) };
    true
}

/// When appOFholding is packaged as an AppImage, its menu entries and timer call the AppImage
/// file, which starts this binary: hand those command-line jobs to the CLI next to it.
fn forward_cli_commands() {
    use std::os::unix::process::CommandExt;
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let is_cli = args
        .first()
        .is_some_and(|a| a == "run" || a == "update" || a == "--cli");
    if !is_cli {
        return;
    }
    let Some(cli) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("appofholding")))
        .filter(|p| p.exists())
    else {
        return;
    };
    let rest = if args[0] == "--cli" {
        &args[1..]
    } else {
        &args[..]
    };
    let err = std::process::Command::new(cli).args(rest).exec();
    eprintln!("appofholding-gui: [APPOFHOLDING-001] could not start the command-line tool: {err}");
    std::process::exit(127);
}

/// When appOFholding already runs (often hidden in the tray), show that window instead of
/// opening a second one, and give it any files this start was asked to open.
fn hand_over_to_running_copy() {
    let Some(path) = instance::socket_path() else {
        return;
    };
    let req = instance::Request {
        files: backend::startup_file_list(),
        show: !backend::started_in_tray(),
        open: backend::startup_open(),
    };
    if instance::forward(&path, &req) {
        std::process::exit(0);
    }
}

const HELP: &str = "Usage: appofholding-gui [OPTION]... [APPIMAGE]...

appOFholding's window. AppImage files given are offered for adding.

  --tray             start hidden in the tray
  --app ID           open the page of the app with this id
  --desktop-id FILE  the same, by its menu entry (appofholding-ID.desktop)
  --tab TAB          the tab to show on that page
  --cli ARGS...      run the command-line tool (`appofholding ARGS`)
  -V, --version      print the version
  -h, --help         print this help
";

/// `--version` and `--help` answer on the terminal, before anything needs a display.
fn answer_version_or_help() {
    for a in std::env::args_os().skip(1) {
        match a.to_str() {
            Some("--version" | "-V") => println!("appofholding-gui {}", env!("CARGO_PKG_VERSION")),
            Some("--help" | "-h") => print!("{HELP}"),
            _ => continue,
        }
        std::process::exit(0);
    }
}

fn main() {
    appofholding_core::uq_diag::install_panic_hook("appofholding-gui");
    forward_cli_commands();
    answer_version_or_help();
    hand_over_to_running_copy();
    create_application();
    // A custom palette needs a style that obeys it; the desktop style follows the system.
    let themed = apply_theme();
    QQuickStyle::set_style(&QString::from(if themed {
        "Fusion"
    } else {
        "org.kde.desktop"
    }));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(e) = engine.as_mut() {
        e.load(&QUrl::from(
            "qrc:/qt/qml/io/github/appofholding/qml/Main.qml",
        ));
    }
    // SAFETY: the application object exists (create_application).
    let code = unsafe { appofholding_app_exec() };
    drop(engine);
    std::process::exit(code);
}
