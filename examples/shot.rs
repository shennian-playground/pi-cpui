//! Offscreen render for measurement: no window, exact logical size
//! and scale, PPM out. Usage: shot <width> <height> <scale> <out.ppm>
//! Matches the user's 150% display: shot 1280 720 1.5 out.ppm gives
//! a 1920x1080 frame directly comparable to a browser screenshot.

use std::io::Write;

use cpui::{Context, Offscreen, Theme};
use pi_cpui::app::Shell;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let width: f32 = args.get(1).map(|s| s.parse()).transpose()?.unwrap_or(1280.0);
    let height: f32 = args.get(2).map(|s| s.parse()).transpose()?.unwrap_or(720.0);
    let scale: f32 = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(1.5);
    let out = args.get(4).map(String::as_str).unwrap_or("/tmp/pi-cpui-shot.ppm");

    let mut app = Shell::default();

    let mut target = Offscreen::with_fonts(width, height, scale, &pi_cpui::fonts::font_set())?;
    let mut ctx = Context::new(Theme::dark());
    // Two frames: layout settles, spinner/stream state advances.
    ctx.frame(&mut target, &mut app);
    if let Ok(session) = std::env::var("PI_CPUI_SHOT_SESSION") {
        app.select_session(&session);
    }
    if let Ok(file) = std::env::var("PI_CPUI_SHOT_FILE") {
        app.open_file(&file);
    }
    if let Ok(panel) = std::env::var("PI_CPUI_SHOT_PANEL") {
        app.sidebar_panel = Some(Box::leak(panel.into_boxed_str()));
    }
    // PI_CPUI_SHOT_MENU=thinking|tool opens that composer dropdown.
    // Also: group -> open the first project group's floating menu;
    // row -> open the first session row's floating menu; upload -> the
    // files upload menu.
    match std::env::var("PI_CPUI_SHOT_MENU").as_deref() {
        Ok("thinking") => {
            app.thinking_level = "off".to_string();
            app.thinking_menu_open = true;
        }
        Ok("tool") => app.tool_menu_open = true,
        Ok("project") => app.hero_project_menu_open = true,
        Ok("sideproject") => app.sidebar_panel = Some("项目"),
        Ok("dirpicker") => { app.dir_picker_last = "/mnt/shared".to_string(); app.open_dir_picker(); }
        Ok("drawer") => app.sidebar_open_mobile = true,
        Ok("more") => app.mobile_more_open = true,
        Ok("controls") => app.mobile_controls_open = true,
        Ok("minimap") => app.mobile_minimap_open = true,
        Ok("debug") => pi_cpui::components::app_shell::set_active_top_panel(Some(pi_cpui::lib::top_panel_dismiss::TopPanel::Debug)),
        Ok("session") | Ok("sessioninfo") => pi_cpui::components::app_shell::set_active_top_panel(Some(pi_cpui::lib::top_panel_dismiss::TopPanel::Session)),
        _ => {}
    }
    let want_session = std::env::var("PI_CPUI_SHOT_SESSION").is_ok();
    // PI_CPUI_SHOT_INPUT fills the composer with a multi-line draft.
    if let Ok(text) = std::env::var("PI_CPUI_SHOT_INPUT") {
        app.input = text.replace("\\n", "\n");
    }
    // Menu scenes wait for the session scan to land, then set the open state
    // once (a later frame would otherwise keep the anchor stale).
    let menu_scene = std::env::var("PI_CPUI_SHOT_MENU").unwrap_or_default();
    let mut menu_applied = false;
    let max_frames = if want_session { 100 } else { 30 };
    for i in 0..max_frames {
        if std::env::var("PI_CPUI_SHOT_END").is_ok() && !app.messages.is_empty() {
            app.jump_row = Some(app.messages.len() - 1);
        }
        if std::env::var("PI_CPUI_SHOT_LAST").is_ok() && app.messages.len() > 1 {
            app.messages = vec![app.messages.last().unwrap().clone()];
        }
        if !menu_applied && !app.groups.is_empty() {
            match menu_scene.as_str() {
                "group" => {
                    let (_, rows) = &app.groups[0];
                    if let Some(first) = rows.first() {
                        app.group_menu = Some(first.cwd.clone());
                        app.group_menu_anchor = (250.0, 44.0, 28.0, 28.0);
                    }
                }
                "row" => {
                    let (_, rows) = &app.groups[0];
                    if let Some(first) = rows.first() {
                        app.selected_path = first.path.clone();
                        app.row_menu_path = Some(first.path.clone());
                        app.row_menu_anchor = (250.0, 44.0, 24.0, 24.0);
                    }
                }
                "upload" => {
                    app.upload_menu_open = true;
                    app.upload_menu_anchor = (150.0, 330.0, 24.0, 24.0);
                }
                "file" => {
                    app.file_menu = Some(("/tmp/a.txt".to_string(), false, "a.txt".to_string()));
                    app.file_menu_anchor = (150.0, 330.0, 24.0, 24.0);
                }
                _ => {}
            }
            menu_applied = true;
        }
        ctx.frame(&mut target, &mut app);
        std::thread::sleep(std::time::Duration::from_millis(100));
        // A session switch goes through pi RPC; wait (up to 10s) until its
        // messages arrive, after at least 30 frames for layout/spinners.
        if want_session && i >= 30 && !app.messages.is_empty() {
            break;
        }
    }

    if let Ok(path) = std::env::var("PI_CPUI_SHOT_GEOM") {
        pi_cpui::geom::write_json(&path);
    }
    let snapshot = target.snapshot();
    let mut file = std::fs::File::create(out)?;
    write!(file, "P6\n{} {}\n255\n", snapshot.width, snapshot.height)?;
    let mut rgb = Vec::with_capacity(snapshot.pixels.len() * 3);
    for pixel in &snapshot.pixels {
        rgb.extend_from_slice(&[(pixel >> 16) as u8, (pixel >> 8) as u8, *pixel as u8]);
    }
    file.write_all(&rgb)?;
    println!(
        "wrote {out} {}x{} (logical {width}x{height} @ {scale}x)",
        snapshot.width, snapshot.height
    );
    Ok(())
}
