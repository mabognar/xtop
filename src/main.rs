pub mod app;
pub mod ui;
pub mod config;

use app::{main_loop, App};
use config::Config;
use crossterm::{
    cursor::Show,
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, panic};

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

    // restore terminal
    restore_terminal()?;

    if let Err(err) = res {
        eprintln!("{:?}", err);
    }

    Ok(())
}

// pub mod app;
// pub mod ui;
// pub mod config;
//
// use app::{App, main_loop};
// use config::Config;
// use crossterm::{
//     execute,
//     terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
// };
// use ratatui::{backend::CrosstermBackend, Terminal};
// use std::io;
//
// fn main() -> Result<(), io::Error> {
//     let _ = Config::initialize_themes();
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
//     disable_raw_mode()?;
//     execute!(
//         terminal.backend_mut(),
//         LeaveAlternateScreen
//     )?;
//     terminal.show_cursor()?;
//
//     if let Err(err) = res {
//         println!("{:?}", err);
//     }
//
//     Ok(())
// }
//
