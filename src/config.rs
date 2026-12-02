use rust_embed::RustEmbed;
use std::fs;
use std::path::PathBuf;
use ratatui::style::Color;
use syntect::highlighting::Theme;

// Embed the top-level "themes" directory into the binary
#[derive(RustEmbed)]
#[folder = "themes/"]
pub struct BundledThemes;

pub struct Config;

impl Config {
    // pub fn get_base_dir() -> Option<PathBuf> {
    //     // use the `dirs` crate to find home directory across platforms
    //     dirs::home_dir().map(|p| p.join(".xtop"))
    // }

    // get base directory (~/.config/xtop)
    pub fn get_base_dir() -> Option<PathBuf> {
        dirs::home_dir().map(|p| p.join(".config").join("xtop"))
    }

    // get (and create if needed) the themes directory (~/.config/xtop/themes)
    pub fn get_theme_dir() -> Option<PathBuf> {
        Self::get_base_dir().map(|p| {
            let theme_path = p.join("themes");
            let _ = fs::create_dir_all(&theme_path);
            theme_path
        })
    }

    // write the embedded themes to ~/.config/xtop/themes if the directory is empty
    pub fn initialize_themes() -> std::io::Result<()> {
        if let Some(theme_dir) = Self::get_theme_dir() {
            // Check if the directory is empty
            if fs::read_dir(&theme_dir)?.next().is_none() {
                // Iterate through the embedded files
                for file in BundledThemes::iter() {
                    if let Some(embedded_file) = BundledThemes::get(&file) {
                        let path = theme_dir.join(file.as_ref());

                        // Ensure parent directories exist (in case of subfolders in themes/)
                        if let Some(parent) = path.parent() {
                            fs::create_dir_all(parent)?;
                        }

                        // Write the embedded bytes to disk
                        fs::write(path, embedded_file.data)?;
                    }
                }
            }
        }
        Ok(())
    }

    // get path to config file (~/.config/xtop/xtoprc)
    pub fn get_config_path() -> Option<PathBuf> {
        Self::get_base_dir().map(|p| p.join("xtoprc"))
    }

    // load the configuration - return the saved theme name
    pub fn load_config() -> String {
        let mut theme = String::from("Default-Dark"); // The fallback default

        if let Some(path) = Self::get_config_path() {
            if let Ok(content) = fs::read_to_string(path) {
                for line in content.lines() {
                    let parts: Vec<&str> = line.splitn(2, '=').collect();
                    if parts.len() == 2 {
                        match parts[0].trim() {
                            "theme" => theme = parts[1].trim().to_string(),
                            _ => {}
                        }
                    }
                }
            }
        }
        theme
    }

    // save the current config
    pub fn save_config(theme: &str) {
        if let Some(path) = Self::get_config_path() {
            let content = format!("theme={}\n", theme);
            let _ = fs::write(path, content);
        }
    }
}

#[derive(Clone, Copy)]
pub struct UiColors {
    pub bg: Color,
    pub fg: Color,
    pub menu_bg: Color,
    pub selected_bg: Color,
    pub accent: Color,
    pub title: Color,
    pub is_dark: bool,
}

impl UiColors {
    pub fn from_theme(theme: &Theme) -> Self {
        let raw_bg = theme.settings.background.unwrap_or(syntect::highlighting::Color { r: 0, g: 0, b: 0, a: 255 });
        let raw_fg = theme.settings.foreground.unwrap_or(syntect::highlighting::Color { r: 255, g: 255, b: 255, a: 255 });

        let bg = Color::Rgb(raw_bg.r, raw_bg.g, raw_bg.b);
        let fg = Color::Rgb(raw_fg.r, raw_fg.g, raw_fg.b);

        let is_dark = (raw_bg.r as u32 + raw_bg.g as u32 + raw_bg.b as u32) < 384;

        let ui_bg = if is_dark {
            Color::Rgb(raw_bg.r.saturating_add(20), raw_bg.g.saturating_add(20), raw_bg.b.saturating_add(20))
        } else {
            Color::Rgb(raw_bg.r.saturating_sub(20), raw_bg.g.saturating_sub(20), raw_bg.b.saturating_sub(20))
        };

        let selected_bg = if raw_bg.r < 128 {
            Color::Rgb(raw_bg.r.saturating_add(40), raw_bg.g.saturating_add(40), raw_bg.b.saturating_add(40))
        } else {
            Color::Rgb(raw_bg.r.saturating_sub(40), raw_bg.g.saturating_sub(40), raw_bg.b.saturating_sub(40))
        };

        let find_theme_color = |keys: &[&str], exclude: &[Color], min_diff: i16| -> Option<Color> {
            for key in keys {
                for item in &theme.scopes {
                    let scope_str = format!("{:?}", item.scope).to_lowercase();
                    if scope_str.contains(key) {
                        if let Some(c) = item.style.foreground {
                            let col = Color::Rgb(c.r, c.g, c.b);
                            let too_close = exclude.iter().any(|&ex| match ex {
                                Color::Rgb(r, g, b) => {
                                    (c.r as i16 - r as i16).abs()
                                        + (c.g as i16 - g as i16).abs()
                                        + (c.b as i16 - b as i16).abs()
                                        < min_diff
                                }
                                _ => col == ex,
                            });
                            if !too_close {
                                return Some(col);
                            }
                        }
                    }
                }
            }
            None
        };

        let accent_keys = &["variable", "support", "storage"];
        let mut accent = find_theme_color(accent_keys, &[bg, fg], 60)
            .or_else(|| find_theme_color(accent_keys, &[bg, fg], 1))
            .unwrap_or(if is_dark { Color::Rgb(100, 200, 255) } else { Color::Rgb(20, 100, 180) });

        let title_keys = &[
            "keyword",
            "entity.name.tag",
            "string",
            "constant",
            "storage",
            "support",
        ];
        let mut title = find_theme_color(title_keys, &[bg, fg, accent], 60)
            .or_else(|| find_theme_color(title_keys, &[bg, fg, accent], 1))
            .unwrap_or(if is_dark { Color::Rgb(200, 200, 100) } else { Color::Rgb(100, 100, 50) });

        // if let Some(name) = &theme.name {
        //     if name.to_lowercase().contains("github") {
        //         std::mem::swap(&mut accent, &mut title);
        //     }
        // }

        Self { bg, fg, menu_bg: ui_bg, selected_bg, accent, title, is_dark }
    }
}

// use rust_embed::RustEmbed;
// use std::fs;
// use std::path::PathBuf;
// use ratatui::style::Color;
// use syntect::highlighting::Theme;
//
// // Embed the top-level "themes" directory into the binary
// #[derive(RustEmbed)]
// #[folder = "themes/"]
// pub struct BundledThemes;
//
// pub struct Config;
//
// impl Config {
//     // pub fn get_base_dir() -> Option<PathBuf> {
//     //     // use the `dirs` crate to find home directory across platforms
//     //     dirs::home_dir().map(|p| p.join(".xtop"))
//     // }
//
//     // get base directory (~/.config/xtop)
//     pub fn get_base_dir() -> Option<PathBuf> {
//         dirs::home_dir().map(|p| p.join(".config").join("xtop"))
//     }
//
//     // get (and create if needed) the themes directory (~/.config/xtop/themes)
//     pub fn get_theme_dir() -> Option<PathBuf> {
//         Self::get_base_dir().map(|p| {
//             let theme_path = p.join("themes");
//             let _ = fs::create_dir_all(&theme_path);
//             theme_path
//         })
//     }
//
//     // write the embedded themes to ~/.config/xtop/themes if the directory is empty
//     pub fn initialize_themes() -> std::io::Result<()> {
//         if let Some(theme_dir) = Self::get_theme_dir() {
//             // Check if the directory is empty
//             if fs::read_dir(&theme_dir)?.next().is_none() {
//                 // Iterate through the embedded files
//                 for file in BundledThemes::iter() {
//                     if let Some(embedded_file) = BundledThemes::get(&file) {
//                         let path = theme_dir.join(file.as_ref());
//
//                         // Ensure parent directories exist (in case of subfolders in themes/)
//                         if let Some(parent) = path.parent() {
//                             fs::create_dir_all(parent)?;
//                         }
//
//                         // Write the embedded bytes to disk
//                         fs::write(path, embedded_file.data)?;
//                     }
//                 }
//             }
//         }
//         Ok(())
//     }
//
//     // get path to config file (~/.config/xtop/xtoprc)
//     pub fn get_config_path() -> Option<PathBuf> {
//         Self::get_base_dir().map(|p| p.join("xtoprc"))
//     }
//
//     // load the configuration - return the saved theme name
//     pub fn load_config() -> String {
//         let mut theme = String::from("Default-Dark"); // The fallback default
//
//         if let Some(path) = Self::get_config_path() {
//             if let Ok(content) = fs::read_to_string(path) {
//                 for line in content.lines() {
//                     let parts: Vec<&str> = line.splitn(2, '=').collect();
//                     if parts.len() == 2 {
//                         match parts[0].trim() {
//                             "theme" => theme = parts[1].trim().to_string(),
//                             _ => {}
//                         }
//                     }
//                 }
//             }
//         }
//         theme
//     }
//
//     // save the current config
//     pub fn save_config(theme: &str) {
//         if let Some(path) = Self::get_config_path() {
//             let content = format!("theme={}\n", theme);
//             let _ = fs::write(path, content);
//         }
//     }
// }
//
// #[derive(Clone, Copy)]
// pub struct UiColors {
//     pub bg: Color,
//     pub fg: Color,
//     pub menu_bg: Color,
//     pub selected_bg: Color,
//     pub accent: Color,
//     pub title: Color,
//     pub is_dark: bool,
// }
//
// impl UiColors {
//     pub fn from_theme(theme: &Theme) -> Self {
//         let raw_bg = theme.settings.background.unwrap_or(syntect::highlighting::Color { r: 0, g: 0, b: 0, a: 255 });
//         let raw_fg = theme.settings.foreground.unwrap_or(syntect::highlighting::Color { r: 255, g: 255, b: 255, a: 255 });
//
//         let bg = Color::Rgb(raw_bg.r, raw_bg.g, raw_bg.b);
//         let fg = Color::Rgb(raw_fg.r, raw_fg.g, raw_fg.b);
//
//         let is_dark = (raw_bg.r as u32 + raw_bg.g as u32 + raw_bg.b as u32) < 384;
//
//         let ui_bg = if is_dark {
//             Color::Rgb(raw_bg.r.saturating_add(20), raw_bg.g.saturating_add(20), raw_bg.b.saturating_add(20))
//         } else {
//             Color::Rgb(raw_bg.r.saturating_sub(20), raw_bg.g.saturating_sub(20), raw_bg.b.saturating_sub(20))
//         };
//
//         let selected_bg = if raw_bg.r < 128 {
//             Color::Rgb(raw_bg.r.saturating_add(40), raw_bg.g.saturating_add(40), raw_bg.b.saturating_add(40))
//         } else {
//             Color::Rgb(raw_bg.r.saturating_sub(40), raw_bg.g.saturating_sub(40), raw_bg.b.saturating_sub(40))
//         };
//
//         let find_theme_color = |keys: &[&str], exclude: &[Color], min_diff: i16| -> Option<Color> {
//             for key in keys {
//                 for item in &theme.scopes {
//                     let scope_str = format!("{:?}", item.scope).to_lowercase();
//                     if scope_str.contains(key) {
//                         if let Some(c) = item.style.foreground {
//                             let col = Color::Rgb(c.r, c.g, c.b);
//                             let too_close = exclude.iter().any(|&ex| match ex {
//                                 Color::Rgb(r, g, b) => {
//                                     (c.r as i16 - r as i16).abs()
//                                         + (c.g as i16 - g as i16).abs()
//                                         + (c.b as i16 - b as i16).abs()
//                                         < min_diff
//                                 }
//                                 _ => col == ex,
//                             });
//                             if !too_close {
//                                 return Some(col);
//                             }
//                         }
//                     }
//                 }
//             }
//             None
//         };
//
//         let accent_keys = &["entity.name.function", "variable", "support", "storage"];
//         let accent = find_theme_color(accent_keys, &[bg, fg], 60)
//             .or_else(|| find_theme_color(accent_keys, &[bg, fg], 1))
//             .unwrap_or(if is_dark { Color::Rgb(100, 200, 255) } else { Color::Rgb(20, 100, 180) });
//
//         let title_keys = &[
//             "keyword",
//             "entity.name.tag",
//             "string",
//             "constant",
//             "storage",
//             "support",
//         ];
//         let title = find_theme_color(title_keys, &[bg, fg, accent], 60)
//             .or_else(|| find_theme_color(title_keys, &[bg, fg, accent], 1))
//             .unwrap_or(if is_dark { Color::Rgb(200, 200, 100) } else { Color::Rgb(100, 100, 50) });
//
//         Self { bg, fg, menu_bg: ui_bg, selected_bg, accent, title, is_dark }
//     }
// }
//
// // use rust_embed::RustEmbed;
// // use std::fs;
// // use std::path::PathBuf;
// // use ratatui::style::Color;
// // use syntect::highlighting::Theme;
// //
// // // Embed the top-level "themes" directory into the binary
// // #[derive(RustEmbed)]
// // #[folder = "themes/"]
// // pub struct BundledThemes;
// //
// // pub struct Config;
// //
// // impl Config {
// //     // get base directory (~/.config/xtop)
// //     pub fn get_base_dir() -> Option<PathBuf> {
// //         dirs::home_dir().map(|p| p.join(".config").join("xtop"))
// //     }
// //
// //     // get (and create if needed) the themes directory (~/.config/xtop/themes)
// //     pub fn get_theme_dir() -> Option<PathBuf> {
// //         Self::get_base_dir().map(|p| {
// //             let theme_path = p.join("themes");
// //             let _ = fs::create_dir_all(&theme_path);
// //             theme_path
// //         })
// //     }
// //
// //     // write the embedded themes to ~/.config/xtop/themes if the directory is empty
// //     pub fn initialize_themes() -> std::io::Result<()> {
// //         if let Some(theme_dir) = Self::get_theme_dir() {
// //             // Check if the directory is empty
// //             if fs::read_dir(&theme_dir)?.next().is_none() {
// //                 // Iterate through the embedded files
// //                 for file in BundledThemes::iter() {
// //                     if let Some(embedded_file) = BundledThemes::get(&file) {
// //                         let path = theme_dir.join(file.as_ref());
// //
// //                         // Ensure parent directories exist (in case of subfolders in themes/)
// //                         if let Some(parent) = path.parent() {
// //                             fs::create_dir_all(parent)?;
// //                         }
// //
// //                         // Write the embedded bytes to disk
// //                         fs::write(path, embedded_file.data)?;
// //                     }
// //                 }
// //             }
// //         }
// //         Ok(())
// //     }
// //
// //     // get path to config file (~/.config/xtop/xtoprc)
// //     pub fn get_config_path() -> Option<PathBuf> {
// //         Self::get_base_dir().map(|p| p.join("xtoprc"))
// //     }
// //
// //     // load the configuration - return the saved theme name
// //     pub fn load_config() -> String {
// //         let mut theme = String::from("Default-Dark"); // The fallback default
// //
// //         if let Some(path) = Self::get_config_path() {
// //             if let Ok(content) = fs::read_to_string(path) {
// //                 for line in content.lines() {
// //                     let parts: Vec<&str> = line.splitn(2, '=').collect();
// //                     if parts.len() == 2 {
// //                         match parts[0].trim() {
// //                             "theme" => theme = parts[1].trim().to_string(),
// //                             _ => {}
// //                         }
// //                     }
// //                 }
// //             }
// //         }
// //         theme
// //     }
// //
// //     // save the current config
// //     pub fn save_config(theme: &str) {
// //         if let Some(path) = Self::get_config_path() {
// //             let content = format!("theme={}\n", theme);
// //             let _ = fs::write(path, content);
// //         }
// //     }
// // }
// //
// // #[derive(Clone, Copy)]
// // pub struct UiColors {
// //     pub bg: Color,
// //     pub fg: Color,
// //     pub menu_bg: Color,
// //     pub selected_bg: Color,
// //     pub accent: Color,
// //     pub title: Color,
// //     pub is_dark: bool,
// // }
// //
// // impl UiColors {
// //     pub fn from_theme(theme: &Theme) -> Self {
// //         let raw_bg = theme.settings.background.unwrap_or(syntect::highlighting::Color { r: 0, g: 0, b: 0, a: 255 });
// //         let raw_fg = theme.settings.foreground.unwrap_or(syntect::highlighting::Color { r: 255, g: 255, b: 255, a: 255 });
// //
// //         let bg = Color::Rgb(raw_bg.r, raw_bg.g, raw_bg.b);
// //         let fg = Color::Rgb(raw_fg.r, raw_fg.g, raw_fg.b);
// //
// //         let is_dark = (raw_bg.r as u32 + raw_bg.g as u32 + raw_bg.b as u32) < 384;
// //
// //         let ui_bg = if is_dark {
// //             Color::Rgb(raw_bg.r.saturating_add(20), raw_bg.g.saturating_add(20), raw_bg.b.saturating_add(20))
// //         } else {
// //             Color::Rgb(raw_bg.r.saturating_sub(20), raw_bg.g.saturating_sub(20), raw_bg.b.saturating_sub(20))
// //         };
// //
// //         let selected_bg = if raw_bg.r < 128 {
// //             Color::Rgb(raw_bg.r.saturating_add(40), raw_bg.g.saturating_add(40), raw_bg.b.saturating_add(40))
// //         } else {
// //             Color::Rgb(raw_bg.r.saturating_sub(40), raw_bg.g.saturating_sub(40), raw_bg.b.saturating_sub(40))
// //         };
// //
// //         let get_theme_color = |keys: &[&str]| -> Option<Color> {
// //             for item in &theme.scopes {
// //                 let scope_str = format!("{:?}", item.scope).to_lowercase();
// //                 for key in keys {
// //                     if scope_str.contains(key) {
// //                         if let Some(c) = item.style.foreground {
// //                             return Some(Color::Rgb(c.r, c.g, c.b));
// //                         }
// //                     }
// //                 }
// //             }
// //             None
// //         };
// //
// //         let mut accent = get_theme_color(&["entity.name.function", "variable"])
// //             .unwrap_or(if is_dark { Color::Rgb(100, 200, 255) } else { Color::Rgb(20, 100, 180) });
// //
// //         let mut title = get_theme_color(&["keyword", "string", "constant"])
// //             .unwrap_or(if is_dark { Color::Rgb(200, 200, 100) } else { Color::Rgb(100, 100, 50) });
// //
// //         if title == accent {
// //             let find_distinct = |keys: &[&str]| -> Option<Color> {
// //                 for key in keys {
// //                     for item in &theme.scopes {
// //                         let scope_str = format!("{:?}", item.scope).to_lowercase();
// //                         if scope_str.contains(key) {
// //                             if let Some(c) = item.style.foreground {
// //                                 let col = Color::Rgb(c.r, c.g, c.b);
// //                                 if col != accent && col != fg && col != bg {
// //                                     return Some(col);
// //                                 }
// //                             }
// //                         }
// //                     }
// //                 }
// //                 None
// //             };
// //
// //             if let Some(alt) = find_distinct(&[
// //                 "keyword",
// //                 "entity.name.tag",
// //                 "string",
// //                 "entity.name.function",
// //                 "storage",
// //                 "support",
// //             ]) {
// //                 title = alt;
// //             }
// //         }
// //
// //         if let Some(name) = &theme.name {
// //             let lower_name = name.to_lowercase();
// //             if lower_name.contains("catppuccin") {
// //                 accent = if is_dark { Color::Rgb(249, 226, 175) } else { Color::Rgb(223, 142, 29) };
// //                 title = if is_dark { Color::Rgb(166, 227, 161) } else { Color::Rgb(64, 160, 43) };
// //             } else if lower_name.contains("base16") {
// //                 accent = if is_dark { Color::Rgb(250, 188, 45) } else { Color::Rgb(200, 60, 20) };
// //                 title = if is_dark { Color::Rgb(181, 189, 104) } else { Color::Rgb(113, 140, 0) };
// //             }
// //         }
// //
// //         Self { bg, fg, menu_bg: ui_bg, selected_bg, accent, title, is_dark }
// //     }
// // }
// //
// // // use rust_embed::RustEmbed;
// // // use std::fs;
// // // use std::path::PathBuf;
// // // use ratatui::style::Color;
// // // use syntect::highlighting::Theme;
// // //
// // // // Embed the top-level "themes" directory into the binary
// // // #[derive(RustEmbed)]
// // // #[folder = "themes/"]
// // // pub struct BundledThemes;
// // //
// // // pub struct Config;
// // //
// // // impl Config {
// // //     // get base directory (~/.config/xtop)
// // //     pub fn get_base_dir() -> Option<PathBuf> {
// // //         dirs::home_dir().map(|p| p.join(".config").join("xtop"))
// // //     }
// // //
// // //     // get (and create if needed) the themes directory (~/.xtop/themes)
// // //     pub fn get_theme_dir() -> Option<PathBuf> {
// // //         Self::get_base_dir().map(|p| {
// // //             let theme_path = p.join("themes");
// // //             let _ = fs::create_dir_all(&theme_path);
// // //             theme_path
// // //         })
// // //     }
// // //
// // //     // write the embedded themes to ~/.xtop/themes if the directory is empty
// // //     pub fn initialize_themes() -> std::io::Result<()> {
// // //         if let Some(theme_dir) = Self::get_theme_dir() {
// // //             // Check if the directory is empty
// // //             if fs::read_dir(&theme_dir)?.next().is_none() {
// // //                 // Iterate through the embedded files
// // //                 for file in BundledThemes::iter() {
// // //                     if let Some(embedded_file) = BundledThemes::get(&file) {
// // //                         let path = theme_dir.join(file.as_ref());
// // //
// // //                         // Ensure parent directories exist (in case of subfolders in themes/)
// // //                         if let Some(parent) = path.parent() {
// // //                             fs::create_dir_all(parent)?;
// // //                         }
// // //
// // //                         // Write the embedded bytes to disk
// // //                         fs::write(path, embedded_file.data)?;
// // //                     }
// // //                 }
// // //             }
// // //         }
// // //         Ok(())
// // //     }
// // //
// // //     // get path to config file (~/.xtop/xtoprc)
// // //     pub fn get_config_path() -> Option<PathBuf> {
// // //         Self::get_base_dir().map(|p| p.join("xtoprc"))
// // //     }
// // //
// // //     // load the configuration - return the saved theme name
// // //     pub fn load_config() -> String {
// // //         let mut theme = String::from("Default-Dark"); // The fallback default
// // //
// // //         if let Some(path) = Self::get_config_path() {
// // //             if let Ok(content) = fs::read_to_string(path) {
// // //                 for line in content.lines() {
// // //                     let parts: Vec<&str> = line.splitn(2, '=').collect();
// // //                     if parts.len() == 2 {
// // //                         match parts[0].trim() {
// // //                             "theme" => theme = parts[1].trim().to_string(),
// // //                             _ => {}
// // //                         }
// // //                     }
// // //                 }
// // //             }
// // //         }
// // //         theme
// // //     }
// // //
// // //     // save the current config
// // //     pub fn save_config(theme: &str) {
// // //         if let Some(path) = Self::get_config_path() {
// // //             let content = format!("theme={}\n", theme);
// // //             let _ = fs::write(path, content);
// // //         }
// // //     }
// // // }
// // //
// // // #[derive(Clone, Copy)]
// // // pub struct UiColors {
// // //     pub bg: Color,
// // //     pub fg: Color,
// // //     pub menu_bg: Color,
// // //     pub selected_bg: Color,
// // //     pub accent: Color,
// // //     pub title: Color,
// // //     pub is_dark: bool,
// // // }
// // //
// // // impl UiColors {
// // //     pub fn from_theme(theme: &Theme) -> Self {
// // //         let raw_bg = theme.settings.background.unwrap_or(syntect::highlighting::Color { r: 0, g: 0, b: 0, a: 255 });
// // //         let raw_fg = theme.settings.foreground.unwrap_or(syntect::highlighting::Color { r: 255, g: 255, b: 255, a: 255 });
// // //
// // //         let bg = Color::Rgb(raw_bg.r, raw_bg.g, raw_bg.b);
// // //         let fg = Color::Rgb(raw_fg.r, raw_fg.g, raw_fg.b);
// // //
// // //         let is_dark = (raw_bg.r as u32 + raw_bg.g as u32 + raw_bg.b as u32) < 384;
// // //
// // //         let ui_bg = if is_dark {
// // //             Color::Rgb(raw_bg.r.saturating_add(20), raw_bg.g.saturating_add(20), raw_bg.b.saturating_add(20))
// // //         } else {
// // //             Color::Rgb(raw_bg.r.saturating_sub(20), raw_bg.g.saturating_sub(20), raw_bg.b.saturating_sub(20))
// // //         };
// // //
// // //         let selected_bg = if raw_bg.r < 128 {
// // //             Color::Rgb(raw_bg.r.saturating_add(40), raw_bg.g.saturating_add(40), raw_bg.b.saturating_add(40))
// // //         } else {
// // //             Color::Rgb(raw_bg.r.saturating_sub(40), raw_bg.g.saturating_sub(40), raw_bg.b.saturating_sub(40))
// // //         };
// // //
// // //         let get_theme_color = |keys: &[&str]| -> Option<Color> {
// // //             for item in &theme.scopes {
// // //                 let scope_str = format!("{:?}", item.scope).to_lowercase();
// // //                 for key in keys {
// // //                     if scope_str.contains(key) {
// // //                         if let Some(c) = item.style.foreground {
// // //                             return Some(Color::Rgb(c.r, c.g, c.b));
// // //                         }
// // //                     }
// // //                 }
// // //             }
// // //             None
// // //         };
// // //
// // //         let mut accent = get_theme_color(&["entity.name.function", "variable"])
// // //             .unwrap_or(if is_dark { Color::Rgb(100, 200, 255) } else { Color::Rgb(20, 100, 180) });
// // //
// // //         let mut title = get_theme_color(&["keyword", "string", "constant"])
// // //             .unwrap_or(if is_dark { Color::Rgb(200, 200, 100) } else { Color::Rgb(100, 100, 50) });
// // //
// // //         if let Some(name) = &theme.name {
// // //             let lower_name = name.to_lowercase();
// // //             if lower_name.contains("catppuccin") {
// // //                 accent = if is_dark { Color::Rgb(249, 226, 175) } else { Color::Rgb(223, 142, 29) };
// // //                 title = if is_dark { Color::Rgb(166, 227, 161) } else { Color::Rgb(64, 160, 43) };
// // //             } else if lower_name.contains("base16") {
// // //                 accent = if is_dark { Color::Rgb(250, 188, 45) } else { Color::Rgb(200, 60, 20) };
// // //                 title = if is_dark { Color::Rgb(181, 189, 104) } else { Color::Rgb(113, 140, 0) };
// // //             }
// // //         }
// // //
// // //         Self { bg, fg, menu_bg: ui_bg, selected_bg, accent, title, is_dark }
// // //     }
// // // }
// // //
