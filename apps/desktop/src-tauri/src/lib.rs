use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde::Serialize;
use std::{io::Cursor, thread, time::Duration};
use xcap::{image::{DynamicImage, ImageFormat}, Monitor};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[derive(Clone, Serialize)]
struct SelectedRegion {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

fn tray_icon_image() -> tauri::image::Image<'static> {
    let mut rgba = vec![0_u8; 32 * 32 * 4];
    for y in 0..32_i32 {
        for x in 0..32_i32 {
            let dx = x - 13;
            let dy = y - 13;
            let radius = ((dx * dx + dy * dy) as f32).sqrt();
            let lens_ring = (radius - 8.0).abs() < 2.0;
            let handle = (19..=28).contains(&x)
                && (19..=28).contains(&y)
                && ((x - y).abs() <= 2);
            if lens_ring || handle {
                let offset = ((y as usize) * 32 + x as usize) * 4;
                rgba[offset..offset + 4].copy_from_slice(&[105, 231, 223, 255]);
            }
        }
    }
    tauri::image::Image::new_owned(rgba, 32, 32)
}

fn open_overlay(app: &AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("selection-overlay") {
        existing.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }

    WebviewWindowBuilder::new(
        app,
        "selection-overlay",
        WebviewUrl::App("index.html?mode=select".into()),
    )
    .title("Clarity Lens — Select a region")
    .fullscreen(true)
    .transparent(true)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .resizable(false)
    .build()
    .map(|_| ())
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_selection_overlay(app: AppHandle) -> Result<(), String> {
    open_overlay(&app)
}

#[tauri::command]
fn complete_selection(app: AppHandle, region: SelectedRegion) -> Result<(), String> {
    if region.width < 4.0 || region.height < 4.0 {
        return Err("Select a larger region before continuing.".into());
    }

    let overlay = app.get_webview_window("selection-overlay");
    if let Some(window) = &overlay {
        window.hide().map_err(|e| format!("Could not hide selection overlay: {e}"))?;
    }
    // Let the compositor remove the overlay before taking the still image.
    thread::sleep(Duration::from_millis(140));

    let capture_result = (|| -> Result<CapturedSelection, String> {
        let monitors = Monitor::all().map_err(|e| format!("Could not enumerate displays: {e}"))?;
        let monitor = monitors
            .into_iter()
            .find(|monitor| monitor.is_primary().unwrap_or(false))
            .ok_or_else(|| "No primary display was found.".to_string())?;
        let scale = monitor.scale_factor().map_err(|e| format!("Could not read display scale: {e}"))? as f64;
        let x = (region.x * scale).round().max(0.0) as u32;
        let y = (region.y * scale).round().max(0.0) as u32;
        let width = (region.width * scale).round().max(1.0) as u32;
        let height = (region.height * scale).round().max(1.0) as u32;
        let monitor_width = monitor.width().map_err(|e| e.to_string())?;
        let monitor_height = monitor.height().map_err(|e| e.to_string())?;
        if x >= monitor_width || y >= monitor_height {
            return Err("The selected region is outside the primary display.".into());
        }
        let width = width.min(monitor_width - x);
        let height = height.min(monitor_height - y);
        if width < 2 || height < 2 {
            return Err("The selected region is too small to capture.".into());
        }
        let image = monitor.capture_region(x, y, width, height)
            .map_err(|e| format!("Screen capture failed: {e}"))?;
        let image_width = image.width();
        let image_height = image.height();
        let mut png = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(image)
            .write_to(&mut png, ImageFormat::Png)
            .map_err(|e| format!("Could not encode captured image: {e}"))?;
        Ok(CapturedSelection {
            region,
            image_data: format!("data:image/png;base64,{}", BASE64.encode(png.into_inner())),
            image_width,
            image_height,
        })
    })();

    let captured = match capture_result {
        Ok(result) => result,
        Err(error) => {
            if let Some(window) = &overlay { let _ = window.show(); }
            return Err(error);
        }
    };

    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.set_focus();
    }
    app.emit("clarity-lens://region-selected", captured)
        .map_err(|e| e.to_string())
}

#[derive(Clone, Serialize)]
struct CapturedSelection {
    region: SelectedRegion,
    image_data: String,
    image_width: u32,
    image_height: u32,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shortcut_plugin = tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let _ = open_overlay(app);
            }
        })
        .build();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(shortcut_plugin)
        .invoke_handler(tauri::generate_handler![
            open_selection_overlay,
            complete_selection
        ])
        .setup(|app| {
            app.global_shortcut().register("ctrl+shift+space")?;

            let show = MenuItem::with_id(app, "show", "Open Clarity Lens", true, None::<&str>)?;
            let select = MenuItem::with_id(app, "select", "Select screen region", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Clarity Lens", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &select, &quit])?;

            TrayIconBuilder::new()
                    .icon(tray_icon_image())
                .menu(&menu)
                .tooltip("Clarity Lens")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "select" => { let _ = open_overlay(app); }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Clarity Lens");
}
