mod commands;
mod eitaa_client;
mod eitaa_tl;
mod privacy;
mod storage;

use commands::AppState;
use eitaa_client::EitaaEngine;
use privacy::PrivacyFirewall;
use std::sync::Arc;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let firewall = Arc::new(PrivacyFirewall::new());
    firewall.record_telemetry_probe("etrack.eitaa.com", "Sentry crash reporter blocked");
    firewall.record_telemetry_probe("plausible.eitaa.com", "Plausible analytics stripped");
    firewall.record_telemetry_probe("crashReport", "TL telemetry RPC disabled");
    firewall.record_telemetry_probe("statAd", "TL ad-tracking RPC disabled");

    let session = storage::load_session();
    let engine = Arc::new(EitaaEngine::new(firewall, session));

    tauri::Builder::default()
        .manage(AppState { engine })
        .setup(|app| {
            use tauri::Manager;
            storage::init_mobile_dirs(
                app.path().app_data_dir().ok(),
                app.path().app_cache_dir().ok(),
            );
            if let Some(win) = app.get_webview_window("main") {
                #[cfg(desktop)]
                if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png")) {
                    let _ = win.set_icon(icon);
                }
                commands::configure_webview_webrtc(&win);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_session_info,
            commands::get_privacy_snapshot,
            commands::set_privacy_options,
            commands::test_telemetry_block,
            commands::send_phone_code,
            commands::sign_in_code,
            commands::connect_eitaayar,
            commands::enter_preview_mode,
            commands::get_dialogs,
            commands::get_chat_history,
            commands::load_more_messages,
            commands::send_chat_message,
            commands::fetch_eitaa_media,
            commands::save_eitaa_file,
            commands::send_eitaa_file,
            commands::get_media_cache_size,
            commands::clear_media_cache,
            commands::toggle_reaction,
            commands::edit_chat_message,
            commands::delete_chat_message,
            commands::toggle_chat_pin,
            commands::forward_chat_message,
            commands::set_app_pin,
            commands::verify_app_pin,
            commands::rotate_device_fingerprint,
            commands::export_privacy_report,
            commands::save_preferences,
            commands::save_theme_pref,
            commands::wipe_local_data,
            commands::start_eitaa_group_call,
            commands::get_eitaa_call_logs,
            commands::open_eitaa_web_window,
            commands::get_platform_info,
            commands::set_content_protection,
            commands::set_window_icon_png,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Eitaa Client");
}
