use std::process::ExitCode;

use linux_desktop_engine::{Result, actions, config::Settings, paths::Dirs, platform, theme, tuning};

const HELP: &str = "linux-desktop-engine [OPTION]

  (no option)     open the theme chooser
  --session       run the dock and moving wallpaper
  --list          list themes
  --apply <id>    apply a theme
  --restore       put the desktop back the way it was
  --help          show this help";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let first = args.next();
    let result = match first.as_deref() {
        None => return gui(false),
        Some("--session") => return gui(true),
        Some("--help" | "-h") => {
            println!("{HELP}");
            Ok(())
        }
        Some("--list") => {
            for theme in theme::all(&Dirs::from_env()) {
                println!("{:<20} {}", theme.id, theme.name);
            }
            Ok(())
        }
        Some("--apply") => match args.next() {
            Some(id) => apply(&id),
            None => return usage(),
        },
        Some("--restore") => restore(),
        Some(_) => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{HELP}");
    ExitCode::FAILURE
}

fn apply(id: &str) -> Result<()> {
    let dirs = Dirs::from_env();
    actions::apply(&dirs, platform::current(&dirs)?.as_ref(), id)
}

fn restore() -> Result<()> {
    let dirs = Dirs::from_env();
    actions::restore(&dirs, platform::current(&dirs)?.as_ref())
}

#[cfg(feature = "gui")]
fn gui(session: bool) -> ExitCode {
    use linux_desktop_engine::ui;
    tuning::apply(Settings::load(&Dirs::from_env()).is_ok_and(|s| s.low_memory));
    let code = if session { ui::session::run() } else { ui::chooser::run() };
    ExitCode::from(code.get())
}

#[cfg(not(feature = "gui"))]
fn gui(_session: bool) -> ExitCode {
    eprintln!("this build has no graphical interface (the `gui` feature is off)");
    ExitCode::FAILURE
}
