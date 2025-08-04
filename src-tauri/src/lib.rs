// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
  };

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct FriendInfo {
    steamid: String,
    personaname: String,
    avatar: String,
    personastate: u8,
}

#[derive(Deserialize)]
struct GetPlayerSummariesResponse {
    response: PlayersResponse,
}

#[derive(Deserialize)]
struct PlayersResponse {
    players: Vec<FriendInfo>,
}


#[tauri::command]
async fn get_friend_info(steam_id: String) -> Result<FriendInfo, String> {
    let api_key = std::env::var("STEAM_API_KEY").expect("STEAM_API_KEY not set");

    let url = format!(
        "https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/?key={}&steamids={}",
        api_key, steam_id
    );

    let response = reqwest::get(url)
        .await
        .map_err(|e| e.to_string())?
        .json::<GetPlayerSummariesResponse>()
        .await
        .map_err(|e| e.to_string())?;

    response.response.players.into_iter().next().ok_or("No player found".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    dotenv::dotenv().ok();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit_i])?;
            let _tray = TrayIconBuilder::new()
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| match event.id.as_ref() {
                "quit" => {
                  app.exit(0);
                }
                _ => {
                  println!("menu item {:?} not handled", event.id);
                }
              })
            .icon(app.default_window_icon().unwrap().clone())
            .build(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_friend_info])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
