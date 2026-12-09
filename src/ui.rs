use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::{Line, Style, Stylize},
    style::Color,
    symbols,
    text::Span,
    widgets::{Block, BorderType, Borders, Cell, Clear, LineGauge, Paragraph, Row, Table},
    Frame,
};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

pub fn ui(f: &mut Frame, app: &mut crate::App) {
    let colors = app.ui_colors;

    // map colors
    let c_bg = colors.bg;
    let c_fg = colors.fg;
    let c_border = colors.accent;

    let c_pipe = match colors.menu_bg {
        Color::Rgb(r, g, b) => {
            if colors.is_dark {
                Color::Rgb(r.saturating_add(40), g.saturating_add(40), b.saturating_add(40))
            } else {
                Color::Rgb(r.saturating_sub(40), g.saturating_sub(40), b.saturating_sub(40))
            }
        }
        _ => Color::DarkGray, // fallback
    };
    let c_row_highlight = colors.selected_bg;
    let c_border_search = colors.accent;
    let c_title = colors.title;
    let c_menu_mut = colors.accent;
    let c_hot_key = colors.accent;
    let c_table_header = colors.accent;
    let c_popup_border = colors.accent;
    let c_menu = colors.fg; // normal text
    let c_mem_total = Color::Rgb(200, 200, 100);
    let c_mem_used = Color::Rgb(200, 100, 100);
    let c_mem_avail = Color::Rgb(100, 200, 100);
    let c_mem_free = Color::Rgb(50, 255, 255);

    let mut process_list: Vec<_> = app.s.processes().values().collect();
    if !app.filter_text.is_empty() {
        let query = app.filter_text.to_lowercase();
        process_list.retain(|p| {
            p.pid().to_string().contains(&query)
                || p.name().to_string_lossy().to_lowercase().contains(&query)
        });
    }
    let len = process_list.len();
    app.visible_process_count = len;
    if len == 0 {
        app.table_state.select(None);
        app.process_info = 0;
    } else {
        let clamped = app.table_state.selected().map_or(0, |i| i.min(len - 1));
        app.table_state.select(Some(clamped));
    }

    // setup terminal
    let size = f.area();
    let terminal_width = size.width;
    let terminal_height = size.height;

    if terminal_width < 66 || terminal_height < 20 {
        let horizontal = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(100)])
            .split(size);
        let p = Paragraph::new("Terminal size must be at least\n 66 x 20\n to display 'xtop'").centered();
        f.render_widget(p, horizontal[0]);
        return;
    }

    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Fill(1), Constraint::Length(1)])
        .split(size);

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(main_layout[0]); // Notice we split main_layout[0] now, not size

    let left_panel = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Fill(1), Constraint::Length(6), Constraint::Length(6)])
        .split(horizontal[0]);

    let right_panel = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3 * if app.editing { 1 } else { 0 }),
            Constraint::Fill(1),
            Constraint::Length((app.process_info as u16) * 8),
        ])
        .split(horizontal[1]);

    // search Box
    let search_style = match app.editing {
        false => Style::default(),
        true => Style::default().fg(Color::White),
    };

    let search_bar = Paragraph::new(app.filter_text.as_str())
        .style(search_style)
        .block(
            Block::default()
                .title_style(c_title)
                .borders(Borders::ALL)
                .border_style(c_border_search)
                .border_type(BorderType::Rounded)
                .title(
                    Line::from(" Type to search, escape to exit ")
                        .style(Style::default().bold()),
                ),
        )
        .bg(c_bg)
        .fg(c_fg);
    f.render_widget(search_bar, right_panel[0]);

    if app.editing {
        let inner_width = right_panel[0].width.saturating_sub(2);
        let cursor_x = (app.cursor_position as u16).min(inner_width);

        f.set_cursor_position((
            right_panel[0].x + 1 + cursor_x,
            right_panel[0].y + 1,
        ));
    }


    ////////////////////////////////////////////////////////////////////////////////////////
    // CPU
    ////////////////////////////////////////////////////////////////////////////////////////

    let cpu_data: Vec<f32> = app
        .s
        .cpus()
        .iter()
        .map(|cpu| cpu.usage())
        // .cycle().take(32) // temporary cpu stress test
        .collect();

    render_cpu_panel(
        f,
        left_panel[0],
        &cpu_data,
        app.cpu_temp(),
        colors,
        c_title,
        c_menu_mut,
        c_table_header,
    );


    ////////////////////////////////////////////////////////////////////////////////////////
    // Memory
    ////////////////////////////////////////////////////////////////////////////////////////

    let total_mem = app.s.total_memory();
    let used_mem = app.s.used_memory();
    let avail_mem = total_mem.saturating_sub(used_mem);
    let free_mem = app.s.free_memory();
    let total_swap = app.s.total_swap();
    let used_swap = app.s.used_swap();

    const GIB: f64 = 1_073_741_824.0; // 1024^3

    let mem_rows = vec![
        Row::new(vec![
            Cell::from("Total: "),
            Cell::from(Line::from(format!("{:.1}", total_mem as f64 / GIB)).right_aligned()),
        ]),
        Row::new(vec![
            Cell::from("Used: "),
            Cell::from(Line::from(format!("{:.1}", used_mem as f64 / GIB)).right_aligned()),
        ]),
        Row::new(vec![
            Cell::from("Avail: "),
            Cell::from(Line::from(format!("{:.1}", avail_mem as f64 / GIB)).right_aligned()),
        ]),
        Row::new(vec![
            Cell::from("Free: "),
            Cell::from(Line::from(format!("{:.1}", free_mem as f64 / GIB)).right_aligned()),
        ]),
    ];

    let memory_vec = vec![
        total_mem as f64,
        used_mem as f64,
        avail_mem as f64,
        free_mem as f64,
    ];

    let mem_table = Table::new(mem_rows, [Constraint::Length(6), Constraint::Length(5)])
        .block(Block::default().borders(Borders::ALL))
        .column_spacing(1)
        .block(
            Block::default()
                .title(Line::from(" Memory (GB) ").style(Style::default().bold()))
                .title_style(c_title)
                .borders(Borders::ALL)
                .border_style(c_border)
                .border_type(BorderType::Rounded)
                .title_bottom(
                    Line::from(vec![
                        Span::styled(" Swap (Used/Tot): ", Style::default().fg(c_menu_mut)),
                        Span::styled(
                            format!("{:.1}/{:.1} ", used_swap as f64 / GIB, total_swap as f64 / GIB),
                            Style::default().fg(c_menu_mut),
                        ),
                    ])
                        .right_aligned(),
                )
                .bg(c_bg)
                .fg(c_fg),
        );

    f.render_widget(mem_table, left_panel[1]);

    // memory gauge
    let color_memory = vec![c_mem_total, c_mem_used, c_mem_avail, c_mem_free];
    let mut area_vec = vec![];
    for i in 0..4 {
        area_vec.push(Rect::new(
            14,
            left_panel[1].y + (i + 1) as u16,
            left_panel[1].width - 16,
            1,
        ));

        let gauge = LineGauge::default()
            .label("")
            .filled_style(Style::new().fg(color_memory[i]))
            .unfilled_style(Style::new().fg(colors.menu_bg))
            .filled_symbol(symbols::line::THICK_HORIZONTAL)
            .ratio(memory_vec[i] / memory_vec[0]);
        f.render_widget(&gauge, area_vec[i]);
    }


    ////////////////////////////////////////////////////////////////////////////////////////
    // Network
    ////////////////////////////////////////////////////////////////////////////////////////

    let (iface_name, iface_ip) = app.current_interface();
    let mut iface_rec = 0;
    let mut iface_tra = 0;

    // Use the networks data stored in app state
    if let Some(net_data) = app.networks.get(std::ffi::OsStr::new(iface_name)) {
        let freq_multiplier = 1000.0 / (app.update_freq as f64);
        iface_rec = (net_data.received() as f64 * freq_multiplier) as u64;
        iface_tra = (net_data.transmitted() as f64 * freq_multiplier) as u64;
    }

    let net_rows = vec![
        Row::new(vec![
            Cell::from("Inter: "),
            Cell::from(Line::from(iface_name).right_aligned()),
        ]),
        Row::new(vec![
            Cell::from("IPv4: "),
            Cell::from(Line::from(iface_ip).right_aligned()),
        ]),
        Row::new(vec![
            Cell::from("Rcvd: "),
            Cell::from(Line::from(format!("{:.2} kB/s", iface_rec as f64 / 1024.0)).right_aligned()),
        ]),
        Row::new(vec![
            Cell::from("Trans: "),
            Cell::from(Line::from(format!("{:.2} kB/s", iface_tra as f64 / 1024.0)).right_aligned()),
        ]),
    ];

    let mut net_block = Block::default()
        .title(
            Line::from(" Network ")
                .style(Style::default().bold())
                .left_aligned(),
        )
        .title_style(c_title)
        .borders(Borders::ALL)
        .border_style(c_border)
        .border_type(BorderType::Rounded)
        .bg(c_bg)
        .fg(c_fg)
        .title_bottom(
            Line::from(vec![
                Span::styled(" Update (ms):", Style::default().fg(c_menu_mut)),
                Span::styled(" - ", Style::default().fg(c_hot_key)),
                Span::styled(
                    format!("{:.0}", app.update_freq),
                    Style::default().fg(c_menu_mut),
                ),
                Span::styled(" + ", Style::default().fg(c_hot_key)),
            ])
                .right_aligned(),
        );

    if app.interfaces.len() > 1 {
        net_block = net_block.title(
            Line::from(vec![
                Span::styled(" ← ", Style::default().fg(c_hot_key)),
                Span::styled(
                    format!("{}/{}", app.iface_idx + 1, app.interfaces.len()),
                    Style::default().fg(c_menu_mut),
                ),
                Span::styled(" → ", Style::default().fg(c_hot_key)),
            ])
                .right_aligned(),
        );
    }

    let net_table = Table::new(net_rows, [Constraint::Length(7), Constraint::Fill(1)])
        .column_spacing(1)
        .block(net_block);

    f.render_widget(net_table, left_panel[2]);


    ////////////////////////////////////////////////////////////////////////////////////////
    // Process List
    ////////////////////////////////////////////////////////////////////////////////////////

    if app.sort_col != app.current_col {
        app.reverse = false;
    }

    match app.sort_col {
        0 => {
            process_list.sort_by(|a, b| a.pid().cmp(&b.pid()).reverse());
            app.current_col = 0;
        }
        1 => {
            process_list.sort_by(|a, b| a.name().cmp(&b.name()));
            app.current_col = 1;
        }
        2 => {
            process_list.sort_by(|a, b| a.memory().cmp(&b.memory()).reverse());
            app.current_col = 2;
        }
        3 => {
            process_list.sort_by(|a, b| a.cpu_usage().total_cmp(&b.cpu_usage()).reverse());
            app.current_col = 3;
        }
        _ => {}
    }

    if app.reverse {
        process_list.reverse();
    }

    app.selected_pid = app
        .table_state
        .selected()
        .and_then(|idx| process_list.get(idx))
        .map(|p| (p.pid(), p.name().to_string_lossy().to_string()));

    // let uptime_secs: u64 = System::uptime();
    let uptime_secs: u64 = System::uptime().unwrap_or(0);
    let d = uptime_secs / 86400;
    let h = (uptime_secs / 3600) % 24;
    let m = (uptime_secs / 60) % 60;
    let s = uptime_secs % 60;

    let proc_rows: Vec<Row> = process_list
        .iter()
        .map(|p| {
            Row::new(vec![
                Cell::from(Line::from(p.pid().to_string()).right_aligned()),
                Cell::from(p.name().to_string_lossy().to_string()),
                Cell::from(Line::from(format!("{:.1} MB", p.memory() as f64 / 1_048_576.0)).right_aligned()),
                Cell::from(Line::from(format!("{:.1}%", p.cpu_usage())).right_aligned()),
            ])
        })
        .collect();

    let nrows = proc_rows.len();
    let srow = match app.table_state.selected() {
        Some(i) if nrows > 0 => i + 1,
        _ => 0,
    };

    let proc_table = Table::new(
        proc_rows,
        [
            Constraint::Length(7),
            Constraint::Min(12),
            Constraint::Length(10),
            Constraint::Length(6),
        ],
    )
        .header(Row::new(vec![
            Line::from(vec![
                Span::styled("p", Style::default().fg(c_hot_key)),
                Span::styled("id", Style::default().fg(c_menu)),
            ])
                .right_aligned()
                .style(Style::default().bold()),
            Line::from(vec![
                Span::styled("n", Style::default().fg(c_hot_key)),
                Span::styled("ame", Style::default().fg(c_menu)),
            ])
                .left_aligned()
                .style(Style::default().bold()),
            Line::from(vec![
                Span::styled("m", Style::default().fg(c_hot_key)),
                Span::styled("emory", Style::default().fg(c_menu)),
            ])
                .right_aligned()
                .style(Style::default().bold()),
            Line::from(vec![
                Span::styled("c", Style::default().fg(c_hot_key)),
                Span::styled("pu", Style::default().fg(c_menu)),
            ])
                .right_aligned()
                .style(Style::default().bold()),
        ]))
        .row_highlight_style(Style::default().bg(c_row_highlight))
        .block(
            Block::default()
                .title(
                    Line::from(format!(" Processes [{}/{}] ", srow, nrows))
                        .style(Style::default().bold())
                        .left_aligned(),
                )
                .title(
                    Line::from(vec![
                        Span::styled(
                            if f.area().width >= 70 { " Uptime:" } else { "" },
                            Style::default().fg(c_menu_mut),
                        ),
                        Span::styled(
                            format!(" {:01}d {:02}:{:02}:{:02} ", d, h, m, s),
                            Style::default().fg(c_menu_mut),
                        ),
                    ])
                        .right_aligned(),
                )
                .borders(Borders::ALL)
                .border_style(c_border)
                .border_type(BorderType::Rounded)
                .title_style(c_title)
                .bg(c_bg)
                .fg(c_fg),
        );

    f.render_stateful_widget(proc_table, right_panel[1], &mut app.table_state);


    ////////////////////////////////////////////////////////////////////////////////////////
    // Process Details
    ////////////////////////////////////////////////////////////////////////////////////////

    if app.table_state.selected().is_none() && app.process_info == 1 {
        app.process_info = 0;
    }

    if app.table_state.selected().is_some() && app.process_info == 1 {
        let selected_pid = app
            .table_state
            .selected()
            .and_then(|idx| process_list.get(idx))
            .map(|p| p.pid());

        // release the immutable borrow of `app.s` before refreshing the selected PID
        drop(process_list);

        if let Some(pid) = selected_pid {
            app.s.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[pid]),
                false,
                ProcessRefreshKind::nothing()
                    .with_user(UpdateKind::OnlyIfNotSet)
                    .with_exe(UpdateKind::OnlyIfNotSet)
                    .with_cmd(UpdateKind::OnlyIfNotSet)
                    .with_disk_usage(),
            );

            if let Some(proc) = app.s.process(pid) {
                let (hours, minutes, seconds) = s_to_hms(proc.run_time());
                let disk = proc.disk_usage();

                let user_name = proc
                    .user_id()
                    .and_then(|uid| app.users.as_ref()?.get_user_by_id(uid))
                    .map(|user| user.name())
                    .unwrap_or("Unknown");

                let path = match proc.exe() {
                    Some(p) => p.to_str().unwrap_or("Unknown"),
                    None => "Unknown",
                };

                let selected_processes_rows = vec![
                    Row::new(vec![Cell::from("PID: "), Cell::from(pid.to_string())]),
                    Row::new(vec![Cell::from("User Name: "), Cell::from(user_name)]),
                    Row::new(vec![Cell::from("Path: "), Cell::from(path)]),
                    Row::new(vec![
                        Cell::from("Command: "),
                        Cell::from(format!("{:?}", proc.cmd())),
                    ]),
                    Row::new(vec![
                        Cell::from("Run Time: "),
                        Cell::from(format!("{:?}:{:02}:{:02}", hours, minutes, seconds)),
                    ]),
                    Row::new(vec![
                        Cell::from("Disk I/O: "),
                        Cell::from(format!(
                            "Read: {} | Write: {}",
                            format_bytes(disk.total_read_bytes),
                            format_bytes(disk.total_written_bytes)
                        )),
                    ]),
                ];

                let selected_process_table = Table::new(
                    selected_processes_rows,
                    [Constraint::Fill(1), Constraint::Fill(3)],
                )
                    .row_highlight_style(Style::default().bg(Color::Rgb(100, 100, 50)))
                    .block(
                        Block::default()
                            .title(Line::from(" Process Details ").style(Style::default().bold()))
                            .borders(Borders::ALL)
                            .border_style(c_border)
                            .border_type(BorderType::Rounded)
                            .title_style(c_title)
                            .title_bottom(Line::from(vec![
                                Span::styled(" ↵ ", Style::default().fg(c_hot_key)),
                                Span::styled("Close ", Style::default().fg(c_menu)),
                            ]))
                            .bg(c_bg)
                            .fg(c_fg),
                    );

                f.render_widget(selected_process_table, right_panel[2]);
            }
        }
    }

    let menu_layout = Layout::default()
        .direction(Direction::Horizontal)
        // Let the left side expand infinitely, pinning the right side to exactly 42 characters
        .constraints([Constraint::Fill(1), Constraint::Length(45)])
        .split(main_layout[1]);

    let show_theme_name = match app.theme_changed_time {
        Some(time) => time.elapsed().as_secs() < 3,
        None => false,
    };

    let show_notification = match app.notification_time {
        Some(time) => time.elapsed().as_secs() < 3,
        None => false,
    };

    let mut left_menu_spans = Vec::new();
    if let Some((pid, ref name)) = app.kill_target {
        left_menu_spans.push(Span::styled(
            format!(" Kill {} ({})? ", name, pid),
            Style::default().fg(c_menu).bold(),
        ));
        left_menu_spans.push(Span::styled("y", Style::default().fg(c_hot_key).bold()));
        left_menu_spans.push(Span::styled("es/", Style::default().fg(c_menu).bold()));
        left_menu_spans.push(Span::styled("n", Style::default().fg(c_hot_key).bold()));
        left_menu_spans.push(Span::styled("o ", Style::default().fg(c_menu).bold()));
    } else if show_notification {
        if let Some(ref msg) = app.notification {
            // A quick and easy split trick right in the UI layer
            let parts: Vec<&str> = msg.split(" u ").collect();
            if parts.len() == 2 {
                left_menu_spans.push(Span::styled(format!(" {}", parts[0]), Style::default().fg(c_menu).bold()));
                left_menu_spans.push(Span::styled(" u ", Style::default().fg(c_hot_key).bold()));
                left_menu_spans.push(Span::styled(format!("{} ", parts[1]), Style::default().fg(c_menu).bold()));
            } else {
                left_menu_spans.push(Span::styled(format!(" {} ", msg), Style::default().fg(c_menu).bold()));
            }
        }
    } else if show_theme_name {
        left_menu_spans.push(Span::styled(format!(" {} ", app.current_theme), Style::default().fg(c_menu)));
    } else {
        left_menu_spans.push(Span::raw(" "));
    }

    let left_menu = Paragraph::new(Line::from(left_menu_spans))
        .block(Block::default().bg(colors.menu_bg));

    let right_menu = Paragraph::new(Line::from(vec![
        Span::styled("↵", Style::default().fg(c_hot_key)), Span::styled(" info ", Style::default().fg(c_menu)), Span::styled("| ", Style::default().fg(c_pipe)),
        Span::styled("^k", Style::default().fg(c_hot_key)), Span::styled("ill ", Style::default().fg(c_menu)), Span::styled("| ", Style::default().fg(c_pipe)),
        Span::styled("s", Style::default().fg(c_hot_key)), Span::styled("earch ", Style::default().fg(c_menu)), Span::styled("| ", Style::default().fg(c_pipe)),
        Span::styled("t", Style::default().fg(c_hot_key)), Span::styled("heme ", Style::default().fg(c_menu)), Span::styled("| ", Style::default().fg(c_pipe)),
        Span::styled("q", Style::default().fg(c_hot_key)), Span::styled("uit ", Style::default().fg(c_menu)), Span::styled("| ", Style::default().fg(c_pipe)),
        Span::styled("? ", Style::default().fg(c_hot_key)), Span::styled("", Style::default().fg(c_menu)),
    ])).alignment(ratatui::layout::Alignment::Right).bg(colors.menu_bg);


    f.render_widget(left_menu, menu_layout[0]);
    f.render_widget(right_menu, menu_layout[1]);


    ////////////////////////////////
    // Help popup display
    ////////////////////////////////
    if app.show_popup {
        let key_line = |key: &str, desc: &str| {
            Line::from(vec![
                Span::styled(
                    format!("  {:<12} ", key),
                    Style::default().fg(c_hot_key).bold(),
                ),
                Span::styled(desc.to_string(), Style::default().fg(c_fg)),
            ])
        };

        let help_text = vec![
            key_line("", ""),
            // Line::from(Span::styled(
            //     "Processes",
            //     Style::default().fg(c_fg).bold(),
            // )),
            key_line("↑/↓, ^p/^n", "Move to previous/next process"),
            key_line("f/l", "Jump to first/last process"),
            key_line("Enter", "Toggle process details"),
            key_line("^k", "Kill selected process"),
            key_line("", ""),
            // Line::from(Span::styled(
            //     " Sorting & App",
            //     Style::default().fg(c_fg).bold(),
            // )),
            key_line("p", "Sort by PID (repeat reverses)"),
            key_line("n", "Sort name (repeat reverses)"),
            key_line("m", "Sort by memory (repeat reverses)"),
            key_line("c", "Sort by CPU (repeat reverses)"),
            key_line("", ""),
            key_line("s", "Search for name or PID"),
            key_line("-/+", "Adjust refresh rate"),
            key_line("t", "Cycle theme"),
            key_line("←/→", "Switch network interface"),
            // key_line("u", "Open update URL"),
            key_line(
                "u",
                if app.is_homebrew() {
                    "Upgrade via Homebrew"
                } else {
                    "Open update URL"
                },
            ),
            key_line("?", "Toggle help"),
            key_line("q", "Quit xtop"),
            Line::from(""),
            Line::from(Span::styled(
                "  https://github.com/mabognar",
                Style::default().fg(c_menu_mut),
            )),
            Line::from(Span::styled(
                "  https://crates.io/crates/xtop",
                Style::default().fg(c_menu_mut),
            )),
        ];

        let area = centered_rect(f.area(), 58, (help_text.len() as u16) + 2);

        const PKG_VERSION: &str = env!("CARGO_PKG_VERSION");
        let block = Block::default()
            .title(
                Line::from(format!(" xtop v{} — Help ", PKG_VERSION))
                    .style(Style::default().fg(c_title).bold()),
            )
            .title_bottom(
                Line::from(vec![
                    Span::raw(" Press "),
                    Span::styled("?", Style::default().fg(c_hot_key).bold()),
                    Span::raw(" or "),
                    Span::styled("Esc", Style::default().fg(c_hot_key).bold()),
                    Span::raw(" to close "),
                ])
                    .right_aligned(),
            )
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(c_popup_border).bg(c_bg))
            .bg(c_bg);

        let help_para = Paragraph::new(help_text)
            .block(block)
            .wrap(ratatui::widgets::Wrap { trim: false });

        f.render_widget(Clear, area);
        f.render_widget(help_para, area);
    }
}

fn centered_rect(r: Rect, width: u16, height: u16) -> Rect {
    let popup_width = width.min(r.width);
    let popup_height = height.min(r.height);

    let popup_layout = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(popup_height),
        Constraint::Fill(1),
    ])
        .split(r);

    Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(popup_width),
        Constraint::Fill(1),
    ])
        .split(popup_layout[1])[1]
}

fn s_to_hms(secs: u64) -> (u64, u64, u64) {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    (h, m, s)
}

fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

    let b = bytes as f64;
    if b >= GIB {
        format!("{:.1} GB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KB", b / KIB)
    } else {
        format!("{} B", bytes)
    }
}

fn render_cpu_panel(
    f: &mut Frame,
    area: Rect,
    cpus: &[f32],
    cpu_temp: Option<f32>,
    colors: crate::config::UiColors,
    c_title: Color,
    c_menu_mut: Color,
    c_table_header: Color,
) {
    let loadavg = System::load_average().unwrap_or(sysinfo::LoadAvg {
        one: 0.0,
        five: 0.0,
        fifteen: 0.0,
    });

    let mut block = Block::default()
        .title(
            Line::from(" Core Information ")
                .style(Style::default().bold())
                .left_aligned(),
        )
        .title_style(c_title)
        .borders(Borders::ALL)
        .border_style(colors.accent)
        .border_type(BorderType::Rounded)
        .title_bottom(
            Line::from(vec![
                Span::styled(" Load Ave: ", Style::default().fg(c_menu_mut)),
                Span::styled(
                    format!("{:.2} {:.2} {:.2} ", loadavg.one, loadavg.five, loadavg.fifteen),
                    Style::default().fg(c_menu_mut),
                ),
            ])
                .right_aligned(),
        )
        .bg(colors.bg)
        .fg(colors.fg);

    // if let Some(temp) = cpu_temp {
    //     block = block.title(
    //         Line::from(Span::styled(
    //             format!(" {:.0}°C ", temp),
    //             Style::default().fg(temp_color(temp, colors)),
    //         ))
    //             .right_aligned(),
    //     );
    // }

    if let Some(temp) = cpu_temp {
        block = block.title(
            Line::from(Span::styled(
                format!(" {:.0}°C ", temp),
                Style::default().fg(colors.accent),
            ))
                .right_aligned(),
        );
    }

    let inner = block.inner(area);
    f.render_widget(block, area);

    let ncpus = cpus.len();
    if ncpus == 0 || inner.width == 0 || inner.height == 0 {
        return;
    }

    let pad_x = inner.x.saturating_add(1);
    let pad_w_u16 = inner.width.saturating_sub(2);
    let pad_w = pad_w_u16 as usize;
    if pad_w == 0 {
        return;
    }

    // -------------------------------------------------------------------------
    // avg cpu row
    // -------------------------------------------------------------------------
    let summary_label = "Avg";
    let summary_w = summary_label.len();
    let summary_text_w = summary_w + 7; // label + " " + "100.0%"

    let avg_usage = (cpus.iter().map(|u| u.clamp(0.0, 100.0)).sum::<f32>() / ncpus as f32)
        .clamp(0.0, 100.0);

    let avg_line = Line::from(vec![
        Span::styled(summary_label, Style::default().fg(c_table_header)),
        Span::styled(
            format!(" {:>5.1}%", avg_usage),
            Style::default().fg(c_table_header),
        ),
    ]);
    f.render_widget(
        Paragraph::new(avg_line),
        Rect::new(pad_x, inner.y, pad_w_u16.min(summary_text_w as u16), 1),
    );

    let avg_gauge_x = pad_x.saturating_add((summary_text_w + 1) as u16);
    let avg_gauge_w = pad_w_u16.saturating_sub((summary_text_w + 1) as u16);
    if avg_gauge_w > 0 {
        let gauge = LineGauge::default()
            .label("")
            .filled_style(Style::new().fg(cpu_color(avg_usage)))
            .unfilled_style(Style::new().fg(colors.menu_bg))
            .filled_symbol(symbols::line::THICK_HORIZONTAL)
            .ratio((avg_usage / 100.0) as f64);
        f.render_widget(&gauge, Rect::new(avg_gauge_x, inner.y, avg_gauge_w, 1));
    }

    let avail_rows = (inner.height as usize).saturating_sub(1);
    if avail_rows == 0 {
        return;
    }
    let y_start = inner.y + 1;

    // -------------------------------------------------------------------------
    // tier 1: single column with full LineGauge
    // -------------------------------------------------------------------------
    if ncpus <= avail_rows {
        let num_w: usize = (ncpus - 1).to_string().len();
        let label_w: usize = num_w.max(summary_w);
        let text_w: usize = label_w + 7; // label_w + " " + "100.0%"
        let gauge_x = pad_x.saturating_add((text_w + 1) as u16);
        let gauge_w = pad_w_u16.saturating_sub((text_w + 1) as u16);

        for (i, &raw_usage) in cpus.iter().enumerate() {
            let y = y_start + i as u16;
            let usage = raw_usage.clamp(0.0, 100.0);
            let id_col = format!("{:<lw$}", format!("{:>nw$}", i, nw = num_w), lw = label_w);

            let label = Line::from(vec![
                Span::styled(id_col, Style::default().fg(colors.fg)),
                Span::styled(
                    format!(" {:>5.1}%", usage),
                    Style::default().fg(colors.fg),
                ),
            ]);
            f.render_widget(
                Paragraph::new(label),
                Rect::new(pad_x, y, pad_w_u16.min(text_w as u16), 1),
            );

            if gauge_w > 0 {
                let gauge = LineGauge::default()
                    .label("")
                    .filled_style(Style::new().fg(cpu_color(usage)))
                    .unfilled_style(Style::new().fg(colors.menu_bg))
                    .filled_symbol(symbols::line::THICK_HORIZONTAL)
                    .ratio((usage / 100.0) as f64);
                f.render_widget(&gauge, Rect::new(gauge_x, y, gauge_w, 1));
            }
        }
        return;
    }

    // ------------------------------------------------------------------------------
    // tier 2: two columns (column-major), mini LineGauge when wide (else bar glyph)
    // ------------------------------------------------------------------------------
    let id_w: usize = (ncpus - 1).to_string().len().max(2);
    let two_col_rows = ncpus.div_ceil(2);
    // Min column width: id_w + " " (1) + "100.0%" (6) + " " (1) + bar (1)
    let min_col_w = id_w + 9;
    let col_gap: usize = if pad_w >= min_col_w * 2 + 2 { 2 } else { 1 };

    if two_col_rows <= avail_rows && pad_w >= min_col_w * 2 + col_gap {
        let col_w = (pad_w - col_gap) / 2;
        let text_w = id_w + 1 + 6;
        let gauge_w = col_w.saturating_sub(text_w + 1);
        let use_mini_gauge = gauge_w >= 5;
        let col_offsets = [0usize, pad_w - col_w];

        for row in 0..two_col_rows {
            let y = y_start + row as u16;
            for col in 0..2 {
                let idx = col * two_col_rows + row;
                if idx >= ncpus {
                    continue;
                }
                let usage = cpus[idx].clamp(0.0, 100.0);
                let x = pad_x + col_offsets[col] as u16;
                let pct_str = format!("{:>5.1}%", usage);

                if use_mini_gauge {
                    let label = Line::from(vec![
                        Span::styled(
                            format!("{:>w$}", idx, w = id_w),
                            Style::default().fg(colors.fg),
                        ),
                        Span::styled(format!(" {}", pct_str), Style::default().fg(colors.fg)),
                    ]);
                    f.render_widget(Paragraph::new(label), Rect::new(x, y, text_w as u16, 1));

                    let gauge = LineGauge::default()
                        .label("")
                        .filled_style(Style::new().fg(cpu_color(usage)))
                        .unfilled_style(Style::new().fg(colors.menu_bg))
                        .filled_symbol(symbols::line::THICK_HORIZONTAL)
                        .ratio((usage / 100.0) as f64);
                    f.render_widget(
                        &gauge,
                        Rect::new(x + (text_w + 1) as u16, y, gauge_w as u16, 1),
                    );
                } else {
                    let line = Line::from(vec![
                        Span::styled(
                            format!("{:>w$}", idx, w = id_w),
                            Style::default().fg(colors.fg),
                        ),
                        Span::styled(format!(" {} ", pct_str), Style::default().fg(colors.fg)),
                        Span::styled(
                            usage_bar_char(usage).to_string(),
                            Style::default().fg(usage_bar_color(usage, colors)),
                        ),
                    ]);
                    f.render_widget(Paragraph::new(line), Rect::new(x, y, col_w as u16, 1));
                }
            }
        }
        return;
    }

    // -------------------------------------------------------------------------
    // tier 3A: compact numeric heatmap ("00: 42%", "00:100%")
    // -------------------------------------------------------------------------
    let cell_w_3a = id_w + 5;
    let cols_3a_wide = (pad_w + 2) / (cell_w_3a + 2);
    let cols_3a_tight = (pad_w + 1) / (cell_w_3a + 1);
    let (cols_3a, sep_3a) = if cols_3a_wide > 0 && ncpus.div_ceil(cols_3a_wide) <= avail_rows {
        (cols_3a_wide, 2usize)
    } else {
        (cols_3a_tight, 1usize)
    };

    if cols_3a > 0 && ncpus.div_ceil(cols_3a) <= avail_rows {
        let rows_used = ncpus.div_ceil(cols_3a);

        for row in 0..rows_used {
            let mut spans = Vec::with_capacity(cols_3a * 3);
            for col in 0..cols_3a {
                let idx = col * rows_used + row;
                if idx >= ncpus {
                    continue;
                }
                if col > 0 {
                    spans.push(Span::raw(" ".repeat(sep_3a)));
                }
                let usage = cpus[idx].clamp(0.0, 100.0);
                let pct = usage.round() as u8;
                spans.push(Span::styled(
                    format!("{:0w$}:", idx, w = id_w),
                    Style::default().fg(colors.fg),
                ));
                spans.push(Span::styled(
                    format!("{:>3}%", pct),
                    Style::default().fg(cpu_text_color(usage, colors)),
                ));
            }
            f.render_widget(
                Paragraph::new(Line::from(spans)),
                Rect::new(pad_x, y_start + row as u16, pad_w_u16, 1),
            );
        }
        return;
    }

    // -------------------------------------------------------------------------
    // tier 3B: compact block-meter grid ("00▆ 01▄ 02▁ ...")
    // -------------------------------------------------------------------------
    let cell_w_3b = id_w + 1;
    let max_cols_3b = (pad_w + 1) / (cell_w_3b + 1);
    let cols_3b = if max_cols_3b >= 8 && ncpus.div_ceil(8) <= avail_rows {
        8
    } else {
        max_cols_3b
    };

    if cols_3b > 0 && ncpus.div_ceil(cols_3b) <= avail_rows {
        let rows_used = ncpus.div_ceil(cols_3b);

        for row in 0..rows_used {
            let mut spans = Vec::with_capacity(cols_3b * 3);
            for col in 0..cols_3b {
                let idx = row * cols_3b + col;
                if idx >= ncpus {
                    break;
                }
                if col > 0 {
                    spans.push(Span::raw(" "));
                }
                let usage = cpus[idx].clamp(0.0, 100.0);
                spans.push(Span::styled(
                    format!("{:0w$}", idx, w = id_w),
                    Style::default().fg(colors.fg),
                ));
                spans.push(Span::styled(
                    usage_bar_char(usage).to_string(),
                    Style::default().fg(usage_bar_color(usage, colors)),
                ));
            }
            f.render_widget(
                Paragraph::new(Line::from(spans)),
                Rect::new(pad_x, y_start + row as u16, pad_w_u16, 1),
            );
        }
        return;
    }

    // -------------------------------------------------------------------------
    // tier 3C: grouped equalizer strips ("00-15: ▁▃█▂▁▁▄▆ ▁▂▁▁▃▅▂▁")
    // -------------------------------------------------------------------------
    let prefix_w = id_w * 2 + 3;
    let bar_space = pad_w.saturating_sub(prefix_w);
    if bar_space == 0 {
        return;
    }

    let max_grouped = {
        let mut k = 0usize;
        while (k + 1) + k / 8 <= bar_space {
            k += 1;
        }
        k
    };

    let (cores_per_row, use_group_spaces, bucket_size) = if max_grouped > 0
        && ncpus.div_ceil(max_grouped) <= avail_rows
    {
        let nice = if max_grouped >= 16 && ncpus.div_ceil(16) <= avail_rows {
            16
        } else if max_grouped >= 8 && ncpus.div_ceil(8) <= avail_rows {
            8
        } else {
            max_grouped
        };
        (nice, true, 1usize)
    } else if ncpus.div_ceil(bar_space) <= avail_rows {
        (bar_space, false, 1usize)
    } else {
        // Extreme density fallback: bucket cores per cell using peak usage
        let total_cells = bar_space * avail_rows;
        let bsize = ncpus.div_ceil(total_cells);
        (bar_space * bsize, false, bsize)
    };

    let rows_used = ncpus.div_ceil(cores_per_row);

    for row in 0..rows_used {
        let start = row * cores_per_row;
        if start >= ncpus {
            break;
        }
        let end = (start + cores_per_row).min(ncpus);
        let mut spans = Vec::new();
        spans.push(Span::styled(
            format!("{:0w$}-{:0w$}: ", start, end - 1, w = id_w),
            Style::default().fg(colors.fg),
        ));

        if bucket_size == 1 {
            for (pos, idx) in (start..end).enumerate() {
                if use_group_spaces && pos > 0 && pos % 8 == 0 {
                    spans.push(Span::raw(" "));
                }
                let usage = cpus[idx].clamp(0.0, 100.0);
                spans.push(Span::styled(
                    usage_bar_char(usage).to_string(),
                    Style::default().fg(usage_bar_color(usage, colors)),
                ));
            }
        } else {
            let mut idx = start;
            while idx < end {
                let b_end = (idx + bucket_size).min(end);
                let max_u = cpus[idx..b_end]
                    .iter()
                    .map(|u| u.clamp(0.0, 100.0))
                    .fold(0.0f32, f32::max);
                spans.push(Span::styled(
                    usage_bar_char(max_u).to_string(),
                    Style::default().fg(usage_bar_color(max_u, colors)),
                ));
                idx = b_end;
            }
        }

        f.render_widget(
            Paragraph::new(Line::from(spans)),
            Rect::new(pad_x, y_start + row as u16, pad_w_u16, 1),
        );
    }
}

fn cpu_color(usage: f32) -> Color {
    let u = usage.clamp(0.0, 100.0);
    Color::Rgb(
        (u * 255.0 / 100.0) as u8,
        ((100.0 - u) * 255.0 / 100.0) as u8,
        0,
    )
}

fn cpu_text_color(usage: f32, colors: crate::config::UiColors) -> Color {
    let u = usage.clamp(0.0, 100.0);
    const IDLE_CUTOFF: f32 = 3.0;   // <= 3%: muted grey
    const ACTIVE_START: f32 = 15.0; // 3%..15%: grey -> green; >= 15%: green -> red

    let active_color = |val: f32| -> (u8, u8, u8) {
        let scale = if colors.is_dark { 1.0 } else { 0.72 };
        (
            (val * 255.0 / 100.0 * scale) as u8,
            ((100.0 - val) * 255.0 / 100.0 * scale) as u8,
            0,
        )
    };

    if u >= ACTIVE_START {
        let (r, g, b) = active_color(u);
        return Color::Rgb(r, g, b);
    }

    // Blend 45% from bg toward fg so idle percentages stay legible on dark & light themes
    let (ir, ig, ib) = match (colors.bg, colors.fg) {
        (Color::Rgb(br, bg, bb), Color::Rgb(fr, fg, fb)) => (
            (br as f32 + (fr as f32 - br as f32) * 0.45).round() as u8,
            (bg as f32 + (fg as f32 - bg as f32) * 0.45).round() as u8,
            (bb as f32 + (fb as f32 - bb as f32) * 0.45).round() as u8,
        ),
        _ => (128, 128, 128),
    };

    if u <= IDLE_CUTOFF {
        return Color::Rgb(ir, ig, ib);
    }

    let t = (u - IDLE_CUTOFF) / (ACTIVE_START - IDLE_CUTOFF);
    let (ar, ag, ab) = active_color(ACTIVE_START);
    let lerp = |a: u8, b: u8| -> u8 {
        (a as f32 + (b as f32 - a as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };

    Color::Rgb(lerp(ir, ar), lerp(ig, ag), lerp(ib, ab))
}

fn usage_bar_color(usage: f32, colors: crate::config::UiColors) -> Color {
    let u = usage.clamp(0.0, 100.0);
    const IDLE_CUTOFF: f32 = 3.0;   // <= 3%: matches unfilled gauge track
    const ACTIVE_START: f32 = 15.0; // 3%..15%: blend to green; >= 15%: green -> red

    if u >= ACTIVE_START {
        return cpu_color(u);
    }

    if u <= IDLE_CUTOFF {
        return colors.menu_bg;
    }

    let Color::Rgb(ir, ig, ib) = colors.menu_bg else {
        return colors.menu_bg;
    };
    let Color::Rgb(ar, ag, ab) = cpu_color(ACTIVE_START) else {
        return colors.menu_bg;
    };

    let t = (u - IDLE_CUTOFF) / (ACTIVE_START - IDLE_CUTOFF);
    let lerp = |a: u8, b: u8| -> u8 {
        (a as f32 + (b as f32 - a as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };

    Color::Rgb(lerp(ir, ar), lerp(ig, ag), lerp(ib, ab))
}

fn usage_bar_char(usage: f32) -> char {
    const BARS: [char; 7] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇'];
    let u = usage.clamp(0.0, 100.0);
    let idx = ((u / 100.0) * 6.0).round() as usize;
    BARS[idx.min(6)]
}

// fn temp_color(temp: f32, colors: crate::config::UiColors) -> Color {
//     // Thermal ramp (°C): Blue (<=35) -> Cyan (50) -> Yellow (65) -> Orange (80) -> Red (>=95)
//     let stops: [(f32, (u8, u8, u8)); 5] = if colors.is_dark {
//         [
//             (35.0, (80, 150, 255)),
//             (50.0, (60, 215, 210)),
//             (65.0, (245, 220, 65)),
//             (80.0, (255, 140, 40)),
//             (95.0, (255, 60, 60)),
//         ]
//     } else {
//         [
//             (35.0, (20, 90, 215)),
//             (50.0, (0, 140, 145)),
//             (65.0, (175, 135, 0)),
//             (80.0, (210, 90, 0)),
//             (95.0, (205, 25, 25)),
//         ]
//     };
//
//     if temp <= stops[0].0 {
//         let (r, g, b) = stops[0].1;
//         return Color::Rgb(r, g, b);
//     }
//     for w in stops.windows(2) {
//         let (t0, (r0, g0, b0)) = w[0];
//         let (t1, (r1, g1, b1)) = w[1];
//         if temp <= t1 {
//             let frac = (temp - t0) / (t1 - t0);
//             let lerp = |a: u8, b: u8| -> u8 {
//                 (a as f32 + (b as f32 - a as f32) * frac)
//                     .round()
//                     .clamp(0.0, 255.0) as u8
//             };
//             return Color::Rgb(lerp(r0, r1), lerp(g0, g1), lerp(b0, b1));
//         }
//     }
//     let (r, g, b) = stops[stops.len() - 1].1;
//     Color::Rgb(r, g, b)
// }
