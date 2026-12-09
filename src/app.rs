use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{backend::Backend, widgets::TableState, Terminal};
use std::env;
use std::fs;
use std::io;
use std::path::{Component, PathBuf};
use std::time::{Duration, Instant};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use sysinfo::{Components, Networks, Pid, ProcessRefreshKind, ProcessesToUpdate, System, Users};
use syntect::highlighting::ThemeSet;
use ratatui::prelude::Color;
use crate::ui::ui;
use netdev::{get_default_interface, get_interfaces};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallMethod {
    Homebrew { brew_bin: PathBuf, xtop_bin: PathBuf },
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExitAction {
    Quit,
    BrewUpgrade { brew_bin: PathBuf, xtop_bin: PathBuf },
}

pub fn detect_install_method() -> InstallMethod {
    let Ok(exe) = env::current_exe() else {
        return InstallMethod::Other;
    };
    let canonical = fs::canonicalize(&exe).unwrap_or(exe);

    // Canonical Homebrew path: <prefix>/Cellar/xtop/<version>/bin/xtop
    let mut prefix = PathBuf::new();
    for component in canonical.components() {
        if component == Component::Normal("Cellar".as_ref()) {
            let brew_bin = prefix.join("bin").join("brew");
            if brew_bin.exists() {
                let xtop_bin = prefix.join("bin").join("xtop");
                return InstallMethod::Homebrew { brew_bin, xtop_bin };
            }
            break;
        }
        prefix.push(component);
    }

    InstallMethod::Other
}

pub struct App {
    pub(crate) s: System,
    pub(crate) networks: Networks,
    pub(crate) users: Option<Users>,
    pub(crate) interfaces: Vec<(String, String)>,
    pub(crate) iface_idx: usize,
    pub(crate) update_freq: u64,
    pub(crate) table_state: TableState,
    pub(crate) filter_text: String,
    pub(crate) cursor_position: usize,
    pub(crate) sort_col: u8,
    pub(crate) current_col: u8,
    pub(crate) reverse: bool,
    pub(crate) editing: bool,
    pub(crate) show_popup: bool,
    pub(crate) process_info: u8,
    theme_set: ThemeSet,
    available_themes: Vec<String>,
    pub current_theme: String,
    pub ui_colors: crate::config::UiColors,
    pub theme_changed_time: Option<Instant>,
    pub notification: Option<String>,
    pub notification_time: Option<Instant>,
    pub update_rx: Option<Receiver<String>>,
    pub update_version: Option<String>,
    pub install_method: InstallMethod,
    pub selected_pid: Option<(Pid, String)>,
    pub kill_target: Option<(Pid, String)>,
    pub(crate) visible_process_count: usize,
    pub(crate) components: Option<Components>,
    pub(crate) cpu_temp_indices: Vec<usize>,
}

impl App {

    fn show_notification(&mut self, msg: String) {
        self.notification = Some(msg);
        self.notification_time = Some(Instant::now());
    }

    pub fn is_homebrew(&self) -> bool {
        matches!(self.install_method, InstallMethod::Homebrew { .. })
    }

    pub fn new() -> Self {
        let mut table_state = TableState::default();
        table_state.select(Some(0)); // Start with first row selected

        let mut theme_set = ThemeSet::load_defaults();

        if let Some(theme_dir) = crate::config::Config::get_theme_dir() {
            let _ = theme_set.add_from_folder(&theme_dir);
        }

        let mut available_themes: Vec<String> = theme_set.themes.keys().cloned().collect();
        available_themes.sort();

        let saved_theme = crate::config::Config::load_config();

        let current_theme = if available_themes.contains(&saved_theme) {
            saved_theme // Use the user's saved preference
        } else if available_themes.contains(&"Default-Dark".to_string()) {
            "Default-Dark".to_string() // Fallback to standard default
        } else if !available_themes.is_empty() {
            available_themes[0].clone() // Fallback to first available
        } else {
            "No-Themes-Found".to_string()
        };

        let ui_colors = if let Some(theme) = theme_set.themes.get(&current_theme) {
            crate::config::UiColors::from_theme(theme)
        } else {
            // fallback if parsing fails
            crate::config::UiColors {
                bg: Color::Rgb(0,0,0), fg: Color::Rgb(255,255,255),
                menu_bg: Color::Rgb(40,40,40), selected_bg: Color::Rgb(60,60,60),
                accent: Color::Rgb(100,200,255),
                title: Color::Rgb(200, 200, 100),
                is_dark: true,
            }
        };

        let (components, cpu_temp_indices) = match Components::new_with_refreshed_list() {
            Ok(comps) => {
                let indices = find_cpu_temp_indices(&comps);
                if indices.is_empty() {
                    (None, Vec::new())
                } else {
                    (Some(comps), indices)
                }
            }
            Err(_) => (None, Vec::new()),
        };

        let (update_tx, update_rx) = mpsc::channel();
        thread::spawn(move || {
            let current_version = env!("CARGO_PKG_VERSION");
            if let Ok(mut resp) = ureq::get("https://api.github.com/repos/mabognar/xtop/releases/latest")
                .header("User-Agent", "xtop-update-checker")
                .config()
                .timeout_global(Some(Duration::from_secs(3)))
                .build()
                .call()
            {
                if let Ok(json) = resp.body_mut().read_json::<serde_json::Value>() {
                    if let Some(tag) = json["tag_name"].as_str() {
                        let latest_version = tag.trim_start_matches('v');
                        if latest_version != current_version {
                            let _ = update_tx.send(latest_version.to_string());
                        }
                    }
                }
            }
        });

        let default_iface = get_default_interface().ok();
        let default_name = default_iface.as_ref().map(|i| i.name.clone());

        let mut interfaces: Vec<(String, String)> = get_interfaces()
            .into_iter()
            .filter(|iface| iface.is_up() && !iface.is_loopback() && !iface.ipv4.is_empty())
            .filter_map(|iface| {
                let ip = iface.ipv4.first()?.addr().to_string();
                Some((iface.name, ip))
            })
            .collect();

        interfaces.sort_by(|a, b| a.0.cmp(&b.0));
        interfaces.dedup_by(|a, b| a.0 == b.0);

        if let Some(def_name) = default_name {
            if let Some(pos) = interfaces.iter().position(|(name, _)| name == &def_name) {
                let def = interfaces.remove(pos);
                interfaces.insert(0, def);
            } else if let Some(iface) = default_iface {
                let ip = iface
                    .ipv4
                    .first()
                    .map(|net| net.addr().to_string())
                    .unwrap_or_else(|| "None".to_string());
                interfaces.insert(0, (iface.name, ip));
            }
        }

        if interfaces.is_empty() {
            interfaces.push(("Unknown".to_string(), "Unknown".to_string()));
        }

        Self {
            s: System::new_all().expect("Failed to initialize system info"),
            networks: Networks::new_with_refreshed_list()
                .expect("Failed to initialize network info"),
            users: Users::new_with_refreshed_list().ok(),
            // iface_name,
            // iface_ip,
            interfaces,
            iface_idx: 0,
            update_freq: 1000,
            table_state,
            filter_text: String::new(),
            cursor_position: 0,
            sort_col: 2,
            current_col: 2,
            reverse: false,
            editing: false,
            show_popup: false,
            process_info: 0,
            theme_set,
            available_themes,
            current_theme,
            ui_colors,
            theme_changed_time: None,
            notification: None,
            notification_time: None,
            update_rx: Some(update_rx),
            update_version: None,
            install_method: detect_install_method(),
            selected_pid: None,
            kill_target: None,
            visible_process_count: 0,
            components,
            cpu_temp_indices,
        }
    }

    fn cycle_theme(&mut self) {
        if self.available_themes.is_empty() { return; }
        if let Some(current_idx) = self.available_themes.iter().position(|t| t == &self.current_theme) {
            let next_idx = (current_idx + 1) % self.available_themes.len();
            self.current_theme = self.available_themes[next_idx].clone();
        }

        crate::config::Config::save_config(&self.current_theme);

        // recalculate colors after switching
        if let Some(theme) = self.theme_set.themes.get(&self.current_theme) {
            self.ui_colors = crate::config::UiColors::from_theme(theme);
        }

        self.theme_changed_time = Some(Instant::now());
    }

    fn select_next(&mut self) {
        if self.visible_process_count == 0 {
            self.table_state.select(None);
            return;
        }
        let last = self.visible_process_count - 1;
        let i = self
            .table_state
            .selected()
            .map_or(0, |i| i.saturating_add(1).min(last));
        self.table_state.select(Some(i));
    }

    fn select_prev(&mut self) {
        if self.visible_process_count == 0 {
            self.table_state.select(None);
            return;
        }
        let last = self.visible_process_count - 1;
        let i = self
            .table_state
            .selected()
            .map_or(0, |i| i.min(last).saturating_sub(1));
        self.table_state.select(Some(i));
    }

    fn select_first(&mut self) {
        if self.visible_process_count == 0 {
            self.table_state.select(None);
        } else {
            self.table_state.select(Some(0));
        }
    }

    fn select_last(&mut self) {
        if self.visible_process_count == 0 {
            self.table_state.select(None);
        } else {
            self.table_state.select(Some(self.visible_process_count - 1));
        }
    }

    pub fn current_interface(&self) -> (&str, &str) {
        self.interfaces
            .get(self.iface_idx)
            .map(|(name, ip)| (name.as_str(), ip.as_str()))
            .unwrap_or(("Unknown", "Unknown"))
    }

    fn next_interface(&mut self) {
        if self.interfaces.len() > 1 {
            self.iface_idx = (self.iface_idx + 1) % self.interfaces.len();
        }
    }

    fn prev_interface(&mut self) {
        if self.interfaces.len() > 1 {
            self.iface_idx = if self.iface_idx == 0 {
                self.interfaces.len() - 1
            } else {
                self.iface_idx - 1
            };
        }
    }

    pub fn refresh_cpu_temp(&mut self) {
        if let Some(ref mut comps) = self.components {
            for &idx in &self.cpu_temp_indices {
                if let Some(comp) = comps.get_mut(idx) {
                    comp.refresh();
                }
            }
        }
    }

    pub fn cpu_temp(&self) -> Option<f32> {
        let comps = self.components.as_ref()?;
        let mut sum = 0.0f32;
        let mut count = 0usize;
        for &idx in &self.cpu_temp_indices {
            if let Some(t) = comps.get(idx).and_then(|c| valid_temp(c.temperature())) {
                sum += t;
                count += 1;
            }
        }
        (count > 0).then(|| sum / count as f32)
    }
}


pub fn main_loop<B: Backend<Error = io::Error>>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<ExitAction> {

    let mut last_refresh = Instant::now() - Duration::from_millis(app.update_freq);

    loop {
        if let Some(ref rx) = app.update_rx {
            if let Ok(new_ver) = rx.try_recv() {
                app.update_version = Some(new_ver.clone());
                let msg = if app.is_homebrew() {
                    format!("Press u to brew upgrade to {}", new_ver)
                } else {
                    format!("Press u to update to {}", new_ver)
                };
                app.show_notification(msg);
                app.update_rx = None;
            }
        }

        if last_refresh.elapsed() >= Duration::from_millis(app.update_freq) {
            app.s.refresh_cpu_usage();
            app.s.refresh_memory();
            app.s.refresh_processes_specifics(
                ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing()
                    .with_cpu()
                    .with_memory()
                    .without_tasks(),
            );
            app.networks.refresh(false);
            app.refresh_cpu_temp();
            last_refresh = Instant::now();
        }

        terminal.draw(|f| ui(f, app))?;

        let timeout = Duration::from_millis(app.update_freq)
            .saturating_sub(last_refresh.elapsed());

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    if app.show_popup {
                        match key.code {
                            KeyCode::Char('?') | KeyCode::Esc => app.show_popup = false,
                            KeyCode::Char('q') => return Ok(ExitAction::Quit),
                            _ => {}
                        }
                        continue;
                    }
                    if let Some((pid, name)) = app.kill_target.take() {
                        match key.code {
                            KeyCode::Char('y') | KeyCode::Char('Y') => {
                                let killed = app.s.process(pid).map(|p| p.kill()).unwrap_or(false);
                                if killed {
                                    app.show_notification(format!("Killed {} ({})", name, pid));
                                } else {
                                    app.show_notification(format!("Failed to kill {} ({})", name, pid));
                                }
                            }
                            _ => {
                                app.show_notification(String::from("Kill cancelled"));
                            }
                        }
                        continue;
                    }
                    if matches!(key.code, KeyCode::Char('k') | KeyCode::Char('K'))
                        && key.modifiers.contains(event::KeyModifiers::CONTROL)
                    {
                        if let Some(target) = app.selected_pid.clone() {
                            app.kill_target = Some(target);
                        }
                        continue;
                    }
                    match app.editing {
                        false => match key.code {
                            KeyCode::Char('q') => return Ok(ExitAction::Quit),
                            KeyCode::Char('t') => app.cycle_theme(),
                            KeyCode::Char('s') => {
                                app.editing = true;
                                app.process_info = 0;
                                app.cursor_position = app.filter_text.chars().count();
                            }
                            // In match app.editing -> false:
                            KeyCode::Char('f') => app.select_first(),
                            KeyCode::Char('l') => app.select_last(),
                            KeyCode::Up => app.select_prev(),
                            KeyCode::Down => app.select_next(),
                            KeyCode::Left => app.prev_interface(),
                            KeyCode::Right => app.next_interface(),
                            KeyCode::Char('p') => {
                                if key.modifiers.contains(event::KeyModifiers::CONTROL) {
                                    app.select_prev();
                                } else {
                                    if app.sort_col == app.current_col {
                                        app.reverse = !app.reverse;
                                    }
                                    app.sort_col = 0;
                                }
                            }
                            KeyCode::Char('n') => {
                                if key.modifiers.contains(event::KeyModifiers::CONTROL) {
                                    app.select_next();
                                } else {
                                    if app.sort_col == app.current_col {
                                        app.reverse = !app.reverse;
                                    }
                                    app.sort_col = 1;
                                }
                            }
                            KeyCode::Char('-') => {
                                if app.update_freq > 200 {
                                    app.update_freq -= 200;
                                }
                            }
                            KeyCode::Char('+') => {
                                if app.update_freq < 3000 {
                                    app.update_freq += 200;
                                }
                            }
                            KeyCode::Char('m') => {
                                if app.sort_col == app.current_col {
                                    app.reverse = !app.reverse;
                                }
                                app.sort_col = 2;
                            }
                            KeyCode::Char('c') => {
                                if app.sort_col == app.current_col {
                                    app.reverse = !app.reverse;
                                }
                                app.sort_col = 3;
                            }
                            KeyCode::Char('?') => {
                                app.show_popup = !app.show_popup;
                            }
                            KeyCode::Enter => {
                                if app.table_state.selected().is_some() {
                                    app.process_info = if app.process_info == 0 { 1 } else { 0 };
                                }
                            }
                            KeyCode::Char('u') => {
                                if app.update_version.is_some() {
                                    match &app.install_method {
                                        InstallMethod::Homebrew { brew_bin, xtop_bin } => {
                                            return Ok(ExitAction::BrewUpgrade {
                                                brew_bin: brew_bin.clone(),
                                                xtop_bin: xtop_bin.clone(),
                                            });
                                        }
                                        InstallMethod::Other => {
                                            let _ = webbrowser::open("https://github.com/mabognar/xtop/releases/latest");
                                            app.show_notification(String::from("Opened browser for update"));
                                        }
                                    }
                                } else {
                                    app.show_notification(String::from("No updates available"));
                                }
                            }
                            _ => {}
                        },

                        true => match key.code {
                            KeyCode::Esc => {
                                app.editing = false;
                                app.filter_text.clear();
                                app.cursor_position = 0;
                            }
                            KeyCode::Enter => {
                                if app.table_state.selected().is_some() {
                                    app.process_info = if app.process_info == 0 { 1 } else { 0 };
                                }
                            }
                            KeyCode::Char(c) => {
                                // Handle Ctrl shortcuts
                                if key.modifiers.contains(event::KeyModifiers::CONTROL) {
                                    if c == 'b' && app.cursor_position > 0 {
                                        app.cursor_position -= 1;
                                    } else if c == 'f' && app.cursor_position < app.filter_text.chars().count() {
                                        app.cursor_position += 1;
                                    } else if c == 'p' {
                                        app.select_prev();
                                    } else if c == 'n' {
                                        app.select_next();
                                    }
                                }
                                // standard typing
                                else if !key.modifiers.intersects(event::KeyModifiers::CONTROL | event::KeyModifiers::ALT) {
                                    let mut chars: Vec<char> = app.filter_text.chars().collect();
                                    chars.insert(app.cursor_position, c);
                                    app.filter_text = chars.into_iter().collect();
                                    app.cursor_position += 1;

                                    if app.filter_text.is_empty() {
                                        app.process_info = 0;
                                    }
                                }
                            }
                            KeyCode::Backspace => {
                                if app.filter_text.is_empty() {
                                    app.editing = false;
                                    app.process_info = 0;
                                    app.cursor_position = 0;
                                } else if app.cursor_position > 0 {
                                    let mut chars: Vec<char> = app.filter_text.chars().collect();
                                    app.cursor_position -= 1;
                                    chars.remove(app.cursor_position);
                                    app.filter_text = chars.into_iter().collect();

                                    if app.filter_text.is_empty() {
                                        app.process_info = 0;
                                    }
                                }
                            }
                            KeyCode::Delete => {
                                if app.cursor_position < app.filter_text.chars().count() {
                                    let mut chars: Vec<char> = app.filter_text.chars().collect();
                                    chars.remove(app.cursor_position);
                                    app.filter_text = chars.into_iter().collect();

                                    if app.filter_text.is_empty() {
                                        app.process_info = 0;
                                    }
                                }
                            }
                            KeyCode::Left => {
                                if app.cursor_position > 0 {
                                    app.cursor_position -= 1;
                                }
                            }
                            KeyCode::Right => {
                                if app.cursor_position < app.filter_text.chars().count() {
                                    app.cursor_position += 1;
                                }
                            }
                            KeyCode::Up => app.select_prev(),
                            KeyCode::Down => app.select_next(),
                            _ => {}
                        },
                    }
                }
            }
        }
    }
}

fn valid_temp(temp: Option<f32>) -> Option<f32> {
    temp.filter(|&t| t.is_finite() && t > 0.0 && t < 150.0)
}

fn find_cpu_temp_indices(comps: &Components) -> Vec<usize> {
    let mut apple_cluster = Vec::new();
    let mut apple_tdie = Vec::new();
    let mut per_core = Vec::new();
    let mut fallback = None;

    for (idx, comp) in comps.iter().enumerate() {
        if valid_temp(comp.temperature()).is_none() {
            continue;
        }
        let label = comp.label().to_lowercase();

        // Dedicated overall CPU package sensor -> use immediately
        if label.contains("package id")
            || label.contains("tctl")
            || (label.contains("tdie") && !label.contains("pmu"))
            || label.contains("peci cpu")
            || label.contains("cpu proximity")
            || label.contains("x86_pkg_temp")
            || label.contains("cpu_thermal")
            || label.contains("cpu-thermal")
        {
            return vec![idx];
        }

        // Fallbacks when only per-die or per-core sensors exist
        if !label.contains("gpu") {
            if label.contains("eacc") || label.contains("pacc") {
                apple_cluster.push(idx);
            } else if label.contains("pmu tdie") {
                apple_tdie.push(idx);
            } else if label.contains("core ") {
                per_core.push(idx);
            } else if label.contains("cpu") && !label.contains("fan") {
                fallback.get_or_insert(idx);
            }
        }
    }

    if !apple_cluster.is_empty() {
        apple_cluster
    } else if !apple_tdie.is_empty() {
        apple_tdie
    } else if !per_core.is_empty() {
        per_core
    } else {
        fallback.into_iter().collect()
    }
}

// use crossterm::event::{self, Event, KeyCode, KeyEventKind};
// use ratatui::{backend::Backend, widgets::TableState, Terminal};
// use std::io;
// use std::time::{Duration, Instant};
// use std::sync::mpsc::{self, Receiver};
// use std::thread;
// use sysinfo::{Components, Networks, Pid, ProcessRefreshKind, ProcessesToUpdate, System, Users};
// use syntect::highlighting::ThemeSet;
// use ratatui::prelude::Color;
// use crate::ui::ui;
// use netdev::{get_default_interface, get_interfaces};
//
// pub struct App {
//     pub(crate) s: System,
//     pub(crate) networks: Networks,
//     pub(crate) users: Option<Users>,
//     pub(crate) interfaces: Vec<(String, String)>,
//     pub(crate) iface_idx: usize,
//     pub(crate) update_freq: u64,
//     pub(crate) table_state: TableState,
//     pub(crate) filter_text: String,
//     pub(crate) cursor_position: usize,
//     pub(crate) sort_col: u8,
//     pub(crate) current_col: u8,
//     pub(crate) reverse: bool,
//     pub(crate) editing: bool,
//     pub(crate) show_popup: bool,
//     pub(crate) process_info: u8,
//     theme_set: ThemeSet,
//     available_themes: Vec<String>,
//     pub current_theme: String,
//     pub ui_colors: crate::config::UiColors,
//     pub theme_changed_time: Option<Instant>,
//     pub notification: Option<String>,
//     pub notification_time: Option<Instant>,
//     pub update_rx: Option<Receiver<String>>,
//     pub update_version: Option<String>,
//     pub selected_pid: Option<(Pid, String)>,
//     pub kill_target: Option<(Pid, String)>,
//     pub(crate) visible_process_count: usize,
//     pub(crate) components: Option<Components>,
//     pub(crate) cpu_temp_indices: Vec<usize>,
// }
//
// impl App {
//
//     fn show_notification(&mut self, msg: String) {
//         self.notification = Some(msg);
//         self.notification_time = Some(Instant::now());
//     }
//
//     pub fn new() -> Self {
//         let mut table_state = TableState::default();
//         table_state.select(Some(0)); // Start with first row selected
//
//         let mut theme_set = ThemeSet::load_defaults();
//
//         if let Some(theme_dir) = crate::config::Config::get_theme_dir() {
//             let _ = theme_set.add_from_folder(&theme_dir);
//         }
//
//         let mut available_themes: Vec<String> = theme_set.themes.keys().cloned().collect();
//         available_themes.sort();
//
//         let saved_theme = crate::config::Config::load_config();
//
//         let current_theme = if available_themes.contains(&saved_theme) {
//             saved_theme // Use the user's saved preference
//         } else if available_themes.contains(&"Default-Dark".to_string()) {
//             "Default-Dark".to_string() // Fallback to standard default
//         } else if !available_themes.is_empty() {
//             available_themes[0].clone() // Fallback to first available
//         } else {
//             "No-Themes-Found".to_string()
//         };
//
//         let ui_colors = if let Some(theme) = theme_set.themes.get(&current_theme) {
//             crate::config::UiColors::from_theme(theme)
//         } else {
//             // fallback if parsing fails
//             crate::config::UiColors {
//                 bg: Color::Rgb(0,0,0), fg: Color::Rgb(255,255,255),
//                 menu_bg: Color::Rgb(40,40,40), selected_bg: Color::Rgb(60,60,60),
//                 accent: Color::Rgb(100,200,255),
//                 title: Color::Rgb(200, 200, 100),
//                 is_dark: true,
//             }
//         };
//
//         let (components, cpu_temp_indices) = match Components::new_with_refreshed_list() {
//             Ok(comps) => {
//                 let indices = find_cpu_temp_indices(&comps);
//                 if indices.is_empty() {
//                     (None, Vec::new())
//                 } else {
//                     (Some(comps), indices)
//                 }
//             }
//             Err(_) => (None, Vec::new()),
//         };
//
//         let (update_tx, update_rx) = mpsc::channel();
//         thread::spawn(move || {
//             let current_version = env!("CARGO_PKG_VERSION");
//             if let Ok(mut resp) = ureq::get("https://api.github.com/repos/mabognar/xtop/releases/latest")
//                 .header("User-Agent", "xtop-update-checker")
//                 .config()
//                 .timeout_global(Some(Duration::from_secs(3)))
//                 .build()
//                 .call()
//             {
//                 if let Ok(json) = resp.body_mut().read_json::<serde_json::Value>() {
//                     if let Some(tag) = json["tag_name"].as_str() {
//                         let latest_version = tag.trim_start_matches('v');
//                         if latest_version != current_version {
//                             let _ = update_tx.send(latest_version.to_string());
//                         }
//                     }
//                 }
//             }
//         });
//
//         let default_iface = get_default_interface().ok();
//         let default_name = default_iface.as_ref().map(|i| i.name.clone());
//
//         let mut interfaces: Vec<(String, String)> = get_interfaces()
//             .into_iter()
//             .filter(|iface| iface.is_up() && !iface.is_loopback() && !iface.ipv4.is_empty())
//             .filter_map(|iface| {
//                 let ip = iface.ipv4.first()?.addr().to_string();
//                 Some((iface.name, ip))
//             })
//             .collect();
//
//         interfaces.sort_by(|a, b| a.0.cmp(&b.0));
//         interfaces.dedup_by(|a, b| a.0 == b.0);
//
//         if let Some(def_name) = default_name {
//             if let Some(pos) = interfaces.iter().position(|(name, _)| name == &def_name) {
//                 let def = interfaces.remove(pos);
//                 interfaces.insert(0, def);
//             } else if let Some(iface) = default_iface {
//                 let ip = iface
//                     .ipv4
//                     .first()
//                     .map(|net| net.addr().to_string())
//                     .unwrap_or_else(|| "None".to_string());
//                 interfaces.insert(0, (iface.name, ip));
//             }
//         }
//
//         if interfaces.is_empty() {
//             interfaces.push(("Unknown".to_string(), "Unknown".to_string()));
//         }
//
//         Self {
//             s: System::new_all().expect("Failed to initialize system info"),
//             networks: Networks::new_with_refreshed_list()
//                 .expect("Failed to initialize network info"),
//             users: Users::new_with_refreshed_list().ok(),
//             // iface_name,
//             // iface_ip,
//             interfaces,
//             iface_idx: 0,
//             update_freq: 1000,
//             table_state,
//             filter_text: String::new(),
//             cursor_position: 0,
//             sort_col: 2,
//             current_col: 2,
//             reverse: false,
//             editing: false,
//             show_popup: false,
//             process_info: 0,
//             theme_set,
//             available_themes,
//             current_theme,
//             ui_colors,
//             theme_changed_time: None,
//             notification: None,
//             notification_time: None,
//             update_rx: Some(update_rx),
//             update_version: None,
//             selected_pid: None,
//             kill_target: None,
//             visible_process_count: 0,
//             components,
//             cpu_temp_indices,
//         }
//     }
//
//     fn cycle_theme(&mut self) {
//         if self.available_themes.is_empty() { return; }
//         if let Some(current_idx) = self.available_themes.iter().position(|t| t == &self.current_theme) {
//             let next_idx = (current_idx + 1) % self.available_themes.len();
//             self.current_theme = self.available_themes[next_idx].clone();
//         }
//
//         crate::config::Config::save_config(&self.current_theme);
//
//         // recalculate colors after switching
//         if let Some(theme) = self.theme_set.themes.get(&self.current_theme) {
//             self.ui_colors = crate::config::UiColors::from_theme(theme);
//         }
//
//         self.theme_changed_time = Some(Instant::now());
//     }
//
//     fn select_next(&mut self) {
//         if self.visible_process_count == 0 {
//             self.table_state.select(None);
//             return;
//         }
//         let last = self.visible_process_count - 1;
//         let i = self
//             .table_state
//             .selected()
//             .map_or(0, |i| i.saturating_add(1).min(last));
//         self.table_state.select(Some(i));
//     }
//
//     fn select_prev(&mut self) {
//         if self.visible_process_count == 0 {
//             self.table_state.select(None);
//             return;
//         }
//         let last = self.visible_process_count - 1;
//         let i = self
//             .table_state
//             .selected()
//             .map_or(0, |i| i.min(last).saturating_sub(1));
//         self.table_state.select(Some(i));
//     }
//
//     fn select_first(&mut self) {
//         if self.visible_process_count == 0 {
//             self.table_state.select(None);
//         } else {
//             self.table_state.select(Some(0));
//         }
//     }
//
//     fn select_last(&mut self) {
//         if self.visible_process_count == 0 {
//             self.table_state.select(None);
//         } else {
//             self.table_state.select(Some(self.visible_process_count - 1));
//         }
//     }
//
//     pub fn current_interface(&self) -> (&str, &str) {
//         self.interfaces
//             .get(self.iface_idx)
//             .map(|(name, ip)| (name.as_str(), ip.as_str()))
//             .unwrap_or(("Unknown", "Unknown"))
//     }
//
//     fn next_interface(&mut self) {
//         if self.interfaces.len() > 1 {
//             self.iface_idx = (self.iface_idx + 1) % self.interfaces.len();
//         }
//     }
//
//     fn prev_interface(&mut self) {
//         if self.interfaces.len() > 1 {
//             self.iface_idx = if self.iface_idx == 0 {
//                 self.interfaces.len() - 1
//             } else {
//                 self.iface_idx - 1
//             };
//         }
//     }
//
//     pub fn refresh_cpu_temp(&mut self) {
//         if let Some(ref mut comps) = self.components {
//             for &idx in &self.cpu_temp_indices {
//                 if let Some(comp) = comps.get_mut(idx) {
//                     comp.refresh();
//                 }
//             }
//         }
//     }
//
//     pub fn cpu_temp(&self) -> Option<f32> {
//         let comps = self.components.as_ref()?;
//         let mut sum = 0.0f32;
//         let mut count = 0usize;
//         for &idx in &self.cpu_temp_indices {
//             if let Some(t) = comps.get(idx).and_then(|c| valid_temp(c.temperature())) {
//                 sum += t;
//                 count += 1;
//             }
//         }
//         (count > 0).then(|| sum / count as f32)
//     }
// }
//
//
// pub fn main_loop<B: Backend<Error = io::Error>>(terminal: &mut Terminal<B>,
//     app: &mut App, ) -> io::Result<()> {
//
//     let mut last_refresh = Instant::now() - Duration::from_millis(app.update_freq);
//
//     loop {
//         if let Some(ref rx) = app.update_rx {
//             if let Ok(new_ver) = rx.try_recv() {
//                 app.update_version = Some(new_ver.clone());
//                 app.show_notification(format!("Press u to update to {}", new_ver));
//                 app.update_rx = None;
//             }
//         }
//
//         if last_refresh.elapsed() >= Duration::from_millis(app.update_freq) {
//             app.s.refresh_cpu_usage();
//             app.s.refresh_memory();
//             app.s.refresh_processes_specifics(
//                 ProcessesToUpdate::All,
//                 true,
//                 ProcessRefreshKind::nothing()
//                     .with_cpu()
//                     .with_memory()
//                     .without_tasks(),
//             );
//             app.networks.refresh(false);
//             app.refresh_cpu_temp();
//             last_refresh = Instant::now();
//         }
//
//         terminal.draw(|f| ui(f, app))?;
//
//         let timeout = Duration::from_millis(app.update_freq)
//             .saturating_sub(last_refresh.elapsed());
//
//         if event::poll(timeout)? {
//             if let Event::Key(key) = event::read()? {
//                 if key.kind == KeyEventKind::Press {
//                     if app.show_popup {
//                         match key.code {
//                             KeyCode::Char('?') | KeyCode::Esc => app.show_popup = false,
//                             KeyCode::Char('q') => return Ok(()),
//                             _ => {}
//                         }
//                         continue;
//                     }
//                     if let Some((pid, name)) = app.kill_target.take() {
//                         match key.code {
//                             KeyCode::Char('y') | KeyCode::Char('Y') => {
//                                 let killed = app.s.process(pid).map(|p| p.kill()).unwrap_or(false);
//                                 if killed {
//                                     app.show_notification(format!("Killed {} ({})", name, pid));
//                                 } else {
//                                     app.show_notification(format!("Failed to kill {} ({})", name, pid));
//                                 }
//                             }
//                             _ => {
//                                 app.show_notification(String::from("Kill cancelled"));
//                             }
//                         }
//                         continue;
//                     }
//                     if matches!(key.code, KeyCode::Char('k') | KeyCode::Char('K'))
//                         && key.modifiers.contains(event::KeyModifiers::CONTROL)
//                     {
//                         if let Some(target) = app.selected_pid.clone() {
//                             app.kill_target = Some(target);
//                         }
//                         continue;
//                     }
//                     match app.editing {
//                         false => match key.code {
//                             KeyCode::Char('q') => return Ok(()),
//                             KeyCode::Char('t') => app.cycle_theme(),
//                             KeyCode::Char('s') => {
//                                 app.editing = true;
//                                 app.process_info = 0;
//                                 app.cursor_position = app.filter_text.chars().count();
//                             }
//                             // In match app.editing -> false:
//                             KeyCode::Char('f') => app.select_first(),
//                             KeyCode::Char('l') => app.select_last(),
//                             KeyCode::Up => app.select_prev(),
//                             KeyCode::Down => app.select_next(),
//                             KeyCode::Left => app.prev_interface(),
//                             KeyCode::Right => app.next_interface(),
//                             KeyCode::Char('p') => {
//                                 if key.modifiers.contains(event::KeyModifiers::CONTROL) {
//                                     app.select_prev();
//                                 } else {
//                                     if app.sort_col == app.current_col {
//                                         app.reverse = !app.reverse;
//                                     }
//                                     app.sort_col = 0;
//                                 }
//                             }
//                             KeyCode::Char('n') => {
//                                 if key.modifiers.contains(event::KeyModifiers::CONTROL) {
//                                     app.select_next();
//                                 } else {
//                                     if app.sort_col == app.current_col {
//                                         app.reverse = !app.reverse;
//                                     }
//                                     app.sort_col = 1;
//                                 }
//                             }
//                             KeyCode::Char('-') => {
//                                 if app.update_freq > 200 {
//                                     app.update_freq -= 200;
//                                 }
//                             }
//                             KeyCode::Char('+') => {
//                                 if app.update_freq < 3000 {
//                                     app.update_freq += 200;
//                                 }
//                             }
//                             KeyCode::Char('m') => {
//                                 if app.sort_col == app.current_col {
//                                     app.reverse = !app.reverse;
//                                 }
//                                 app.sort_col = 2;
//                             }
//                             KeyCode::Char('c') => {
//                                 if app.sort_col == app.current_col {
//                                     app.reverse = !app.reverse;
//                                 }
//                                 app.sort_col = 3;
//                             }
//                             KeyCode::Char('?') => {
//                                 app.show_popup = !app.show_popup;
//                             }
//                             KeyCode::Enter => {
//                                 if app.table_state.selected().is_some() {
//                                     app.process_info = if app.process_info == 0 { 1 } else { 0 };
//                                 }
//                             }
//                             KeyCode::Char('u') => {
//                                 if app.update_version.is_some() {
//                                     let _ = webbrowser::open("https://github.com/mabognar/xtop/releases/latest");
//                                     app.show_notification(String::from("Opened browser for update"));
//                                 } else {
//                                     app.show_notification(String::from("No updates available"));
//                                 }
//                             }
//                             _ => {}
//                         },
//
//                         true => match key.code {
//                             KeyCode::Esc => {
//                                 app.editing = false;
//                                 app.filter_text.clear();
//                                 app.cursor_position = 0;
//                             }
//                             KeyCode::Enter => {
//                                 if app.table_state.selected().is_some() {
//                                     app.process_info = if app.process_info == 0 { 1 } else { 0 };
//                                 }
//                             }
//                             KeyCode::Char(c) => {
//                                 // Handle Ctrl shortcuts
//                                 if key.modifiers.contains(event::KeyModifiers::CONTROL) {
//                                     if c == 'b' && app.cursor_position > 0 {
//                                         app.cursor_position -= 1;
//                                     } else if c == 'f' && app.cursor_position < app.filter_text.chars().count() {
//                                         app.cursor_position += 1;
//                                     } else if c == 'p' {
//                                         app.select_prev();
//                                     } else if c == 'n' {
//                                         app.select_next();
//                                     }
//                                 }
//                                 // standard typing
//                                 else if !key.modifiers.intersects(event::KeyModifiers::CONTROL | event::KeyModifiers::ALT) {
//                                     let mut chars: Vec<char> = app.filter_text.chars().collect();
//                                     chars.insert(app.cursor_position, c);
//                                     app.filter_text = chars.into_iter().collect();
//                                     app.cursor_position += 1;
//
//                                     if app.filter_text.is_empty() {
//                                         app.process_info = 0;
//                                     }
//                                 }
//                             }
//                             KeyCode::Backspace => {
//                                 if app.filter_text.is_empty() {
//                                     app.editing = false;
//                                     app.process_info = 0;
//                                     app.cursor_position = 0;
//                                 } else if app.cursor_position > 0 {
//                                     let mut chars: Vec<char> = app.filter_text.chars().collect();
//                                     app.cursor_position -= 1;
//                                     chars.remove(app.cursor_position);
//                                     app.filter_text = chars.into_iter().collect();
//
//                                     if app.filter_text.is_empty() {
//                                         app.process_info = 0;
//                                     }
//                                 }
//                             }
//                             KeyCode::Delete => {
//                                 if app.cursor_position < app.filter_text.chars().count() {
//                                     let mut chars: Vec<char> = app.filter_text.chars().collect();
//                                     chars.remove(app.cursor_position);
//                                     app.filter_text = chars.into_iter().collect();
//
//                                     if app.filter_text.is_empty() {
//                                         app.process_info = 0;
//                                     }
//                                 }
//                             }
//                             KeyCode::Left => {
//                                 if app.cursor_position > 0 {
//                                     app.cursor_position -= 1;
//                                 }
//                             }
//                             KeyCode::Right => {
//                                 if app.cursor_position < app.filter_text.chars().count() {
//                                     app.cursor_position += 1;
//                                 }
//                             }
//                             KeyCode::Up => app.select_prev(),
//                             KeyCode::Down => app.select_next(),
//                             _ => {}
//                         },
//                     }
//                 }
//             }
//         }
//     }
// }
//
// fn valid_temp(temp: Option<f32>) -> Option<f32> {
//     temp.filter(|&t| t.is_finite() && t > 0.0 && t < 150.0)
// }
//
// fn find_cpu_temp_indices(comps: &Components) -> Vec<usize> {
//     let mut apple_cluster = Vec::new();
//     let mut apple_tdie = Vec::new();
//     let mut per_core = Vec::new();
//     let mut fallback = None;
//
//     for (idx, comp) in comps.iter().enumerate() {
//         if valid_temp(comp.temperature()).is_none() {
//             continue;
//         }
//         let label = comp.label().to_lowercase();
//
//         // Dedicated overall CPU package sensor -> use immediately
//         if label.contains("package id")
//             || label.contains("tctl")
//             || (label.contains("tdie") && !label.contains("pmu"))
//             || label.contains("peci cpu")
//             || label.contains("cpu proximity")
//             || label.contains("x86_pkg_temp")
//             || label.contains("cpu_thermal")
//             || label.contains("cpu-thermal")
//         {
//             return vec![idx];
//         }
//
//         // Fallbacks when only per-die or per-core sensors exist
//         if !label.contains("gpu") {
//             if label.contains("eacc") || label.contains("pacc") {
//                 apple_cluster.push(idx);
//             } else if label.contains("pmu tdie") {
//                 apple_tdie.push(idx);
//             } else if label.contains("core ") {
//                 per_core.push(idx);
//             } else if label.contains("cpu") && !label.contains("fan") {
//                 fallback.get_or_insert(idx);
//             }
//         }
//     }
//
//     if !apple_cluster.is_empty() {
//         apple_cluster
//     } else if !apple_tdie.is_empty() {
//         apple_tdie
//     } else if !per_core.is_empty() {
//         per_core
//     } else {
//         fallback.into_iter().collect()
//     }
// }
