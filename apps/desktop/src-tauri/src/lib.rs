use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde::Serialize;
use serde_json::{json, Value};
#[cfg(windows)]
use keyring::Entry;
use std::{io::Cursor, sync::{Mutex, OnceLock}, thread, time::{Duration, Instant}};
use xcap::{image::{DynamicImage, ImageFormat}, Monitor};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
#[cfg(windows)]
use windows_sys::Win32::{Foundation::{LPARAM, WPARAM, LRESULT}, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::{CallNextHookEx, GetMessageW, SetWindowsHookExW, UnhookWindowsHookEx, MSLLHOOKSTRUCT, MSG, WH_MOUSE_LL, WM_RBUTTONDOWN}};

#[cfg(windows)]
static HOOK_APP: OnceLock<AppHandle> = OnceLock::new();
#[cfg(windows)]
static LAST_CORNER_RIGHT_CLICK: Mutex<Option<Instant>> = Mutex::new(None);


#[cfg(windows)]
unsafe extern "system" fn low_level_mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && wparam as u32 == WM_RBUTTONDOWN {
        let mouse = *(lparam as *const MSLLHOOKSTRUCT);
        // Observe only right-button presses in a 32x32 px activation target.
        // No coordinates outside this tiny corner, clicks, keys or content are retained.
        if mouse.pt.x >= 0 && mouse.pt.y >= 0 && mouse.pt.x < 32 && mouse.pt.y < 32 {
            let now = Instant::now();
            let mut last = LAST_CORNER_RIGHT_CLICK.lock().unwrap_or_else(|e| e.into_inner());
            let is_double = last.map(|previous| now.duration_since(previous) <= Duration::from_millis(500)).unwrap_or(false);
            *last = if is_double { None } else { Some(now) };
            if is_double {
                if let Some(app) = HOOK_APP.get() {
                    let _ = open_overlay(app);
                }
            }
        } else {
            *LAST_CORNER_RIGHT_CLICK.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

#[cfg(windows)]
fn start_corner_mouse_trigger(app: AppHandle) {
    let _ = HOOK_APP.set(app);
    thread::spawn(|| unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(low_level_mouse_proc), module, 0);
        if hook.is_null() { return; }
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {}
        UnhookWindowsHookEx(hook);
    });
}

#[derive(Clone, Serialize, serde::Deserialize)]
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


const KEYRING_SERVICE: &str = "com.iyobtech.claritylens";
const KEYRING_ACCOUNT: &str = "openai_api_key";

#[tauri::command]
fn has_openai_api_key() -> Result<bool, String> {
    #[cfg(windows)] {
        let entry = Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT).map_err(|e| e.to_string())?;
        return match entry.get_password() {
            Ok(_) => Ok(true),
            Err(keyring::Error::NoEntry) => Ok(false),
            Err(error) => Err(format!("Could not read the Windows credential: {error}")),
        };
    }
    #[cfg(not(windows))] { Ok(false) }
}

#[tauri::command]
fn save_openai_api_key(api_key: String) -> Result<(), String> {
    let value = api_key.trim();
    if value.is_empty() || value.len() > 512 || value.chars().any(char::is_control) {
        return Err("Enter a valid API key.".into());
    }
    #[cfg(windows)] {
        let entry = Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT).map_err(|e| e.to_string())?;
        entry.set_password(value).map_err(|e| format!("Could not save the credential in Windows Credential Manager: {e}"))?;
        return Ok(());
    }
    #[cfg(not(windows))] { Err("Secure API-key storage is currently supported on Windows only.".into()) }
}

#[tauri::command]
fn remove_openai_api_key() -> Result<(), String> {
    #[cfg(windows)] {
        let entry = Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT).map_err(|e| e.to_string())?;
        return match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(format!("Could not remove the saved credential: {error}")),
        };
    }
    #[cfg(not(windows))] { Ok(()) }
}

#[tauri::command]
async fn analyze_with_openai(image_data: String, prompt: String, ocr_text: Option<String>) -> Result<String, String> {
    if !image_data.starts_with("data:image/png;base64,") || image_data.len() > 20 * 1024 * 1024 {
        return Err("The selected image is invalid or too large. Capture a smaller region and try again.".into());
    }
    let question = prompt.trim();
    if question.is_empty() || question.len() > 4000 {
        return Err("Enter a question of up to 4,000 characters.".into());
    }
    #[cfg(windows)] {
        let entry = Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT).map_err(|e| e.to_string())?;
        let api_key = entry.get_password().map_err(|_| "Save your OpenAI API key first in AI settings.".to_string())?;
        let mut user_text = question.to_string();
        if let Some(text) = ocr_text.filter(|text| !text.trim().is_empty()) {
            user_text.push_str("\n\nText extracted locally from the same image (may contain OCR errors):\n");
            user_text.push_str(&text.chars().take(12000).collect::<String>());
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(90))
            .build()
            .map_err(|e| format!("Could not initialize the secure network client: {e}"))?;
        let response = client.post("https://api.openai.com/v1/responses")
            .bearer_auth(api_key)
            .json(&json!({
                "model": "gpt-6.2-astra",
                "store": false,
                "input": [{
                    "role": "user",
                    "content": [
                        {"type": "input_text", "text": user_text},
                        {"type": "input_image", "image_url": image_data, "detail": "auto"}
                    ]
                }]
            }))
            .send().await.map_err(|e| format!("Could not reach the AI service: {e}"))?;
        let status = response.status();
        let body: Value = response.json().await.map_err(|e| format!("Could not read the AI response: {e}"))?;
        if !status.is_success() {
            let message = body.get("error").and_then(|v| v.get("message")).and_then(Value::as_str).unwrap_or("The AI provider rejected the request.");
            return Err(format!("AI request failed (HTTP {}): {}", status.as_u16(), message));
        }
        if let Some(output) = body.get("output_text").and_then(Value::as_str) {
            if !output.trim().is_empty() { return Ok(output.to_string()); }
        }
        let mut chunks = Vec::new();
        if let Some(items) = body.get("output").and_then(Value::as_array) {
            for item in items {
                if let Some(contents) = item.get("content").and_then(Value::as_array) {
                    for content in contents {
                        if content.get("type").and_then(Value::as_str) == Some("output_text") {
                            if let Some(text) = content.get("text").and_then(Value::as_str) { chunks.push(text); }
                        }
                    }
                }
            }
        }
        if chunks.is_empty() { Err("The AI provider returned no readable text. Please try again.".into()) }
        else { Ok(chunks.join("\n\n")) }
    }
    #[cfg(not(windows))] { Err("AI vision is currently supported in the Windows desktop build only.".into()) }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            open_selection_overlay,
            complete_selection,
            has_openai_api_key,
            save_openai_api_key,
            remove_openai_api_key,
            analyze_with_openai
        ])
        .setup(|app| {
            #[cfg(windows)]
            start_corner_mouse_trigger(app.handle().clone());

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
