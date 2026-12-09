pub mod app;
pub mod ui;
pub mod config;

use app::{main_loop, App, ExitAction};
use config::Config;
use crossterm::{
    cursor::Show,
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    env, fs, io, panic,
    path::Path,
    process::Command,
};

fn restore_terminal() -> io::Result<()> {
    let raw_res = disable_raw_mode();
    let exec_res = execute!(io::stdout(), LeaveAlternateScreen, Show);
    raw_res.and(exec_res)
}

fn install_panic_hook() {
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        let _ = restore_terminal();
        original_hook(panic_info);
    }));
}

fn run_brew_upgrade_and_relaunch(brew_bin: &Path, xtop_bin: &Path) {
    let old_canonical = fs::canonicalize(xtop_bin).ok();

    println!("Updating xtop via Homebrew...\n");

    let update_ok = Command::new(brew_bin)
        .arg("update")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !update_ok {
        eprintln!(
            "\nHomebrew update failed. Try running: brew update && brew upgrade mabognar/tap/xtop"
        );
        return;
    }

    let upgrade_ok = Command::new(brew_bin)
        .args(["upgrade", "mabognar/tap/xtop"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !upgrade_ok {
        eprintln!("\nHomebrew upgrade failed. Try running: brew upgrade mabognar/tap/xtop");
        return;
    }

    // Avoid relaunching into the same version if the tap formula hasn't been updated yet
    let new_canonical = fs::canonicalize(xtop_bin).ok();
    if old_canonical.is_some() && new_canonical == old_canonical {
        eprintln!(
            "\nHomebrew formula has not been updated to the new release yet. \
             Try again shortly with: brew update && brew upgrade mabognar/tap/xtop"
        );
        return;
    }

    println!("\nRelaunching xtop...");
    relaunch(xtop_bin);
}

#[cfg(unix)]
fn relaunch(xtop_bin: &Path) {
    use std::os::unix::process::CommandExt;

    let bin = if xtop_bin.exists() {
        xtop_bin
    } else {
        Path::new("xtop")
    };
    let args: Vec<_> = env::args_os().skip(1).collect();
    let err = Command::new(bin).args(args).exec();
    eprintln!("Failed to relaunch {}: {}", bin.display(), err);
}

#[cfg(not(unix))]
fn relaunch(xtop_bin: &Path) {
    let bin = if xtop_bin.exists() {
        xtop_bin
    } else {
        Path::new("xtop")
    };
    let args: Vec<_> = env::args_os().skip(1).collect();
    if let Err(err) = Command::new(bin).args(args).status() {
        eprintln!("Failed to relaunch {}: {}", bin.display(), err);
    }
}

fn main() -> Result<(), io::Error> {
    let _ = Config::initialize_themes();
    install_panic_hook();

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create app state, run the main loop
    let mut app = App::new();
    let res = main_loop(&mut terminal, &mut app);

    // Drop terminal and app before restoring terminal or exec'ing
    drop(terminal);
    drop(app);

    // restore terminal
    restore_terminal()?;

    match res {
        Ok(ExitAction::Quit) => {}
        Ok(ExitAction::BrewUpgrade { brew_bin, xtop_bin }) => {
            run_brew_upgrade_and_relaunch(&brew_bin, &xtop_bin);
        }
        Err(err) => {
            eprintln!("{:?}", err);
        }
    }

    Ok(())
}

// pub mod app;
// pub mod ui;
// pub mod config;
//
// use app::{main_loop, App};
// use config::Config;
// use crossterm::{
//     cursor::Show,
//     execute,
//     terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
// };
// use ratatui::{backend::CrosstermBackend, Terminal};
// use std::{io, panic};
//
// fn restore_terminal() -> io::Result<()> {
//     let raw_res = disable_raw_mode();
//     let exec_res = execute!(io::stdout(), LeaveAlternateScreen, Show);
//     raw_res.and(exec_res)
// }
//
// fn install_panic_hook() {
//     let original_hook = panic::take_hook();
//     panic::set_hook(Box::new(move |panic_info| {
//         let _ = restore_terminal();
//         original_hook(panic_info);
//     }));
// }
//
// fn main() -> Result<(), io::Error> {
//     let _ = Config::initialize_themes();
//     install_panic_hook();
//
//     // Setup terminal
//     enable_raw_mode()?;
//     let mut stdout = io::stdout();
//     execute!(stdout, EnterAlternateScreen)?;
//     let backend = CrosstermBackend::new(stdout);
//     let mut terminal = Terminal::new(backend)?;
//
//     // create app state, run the main loop
//     let mut app = App::new();
//     let res = main_loop(&mut terminal, &mut app);
//
//     // restore terminal
//     restore_terminal()?;
//
//     if let Err(err) = res {
//         eprintln!("{:?}", err);
//     }
//
//     Ok(())
// }
//
