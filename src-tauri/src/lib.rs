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
            commands::send_chat_message,
            commands::toggle_reaction,
            commands::edit_chat_message,
            commands::delete_chat_message,
            commands::toggle_chat_pin,
            commands::forward_chat_message,
            commands::save_preferences,
            commands::save_theme_pref,
            commands::wipe_local_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Eitaa Client");
}
