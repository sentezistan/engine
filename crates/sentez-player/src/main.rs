//! Standalone player binary.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result<()> {
    sentez_player::diagnostics::attach_parent_console();
    sentez_player::diagnostics::install(
        sentez_types::text::get("player_player.sentez_engine_game").to_owned(),
    );
    sentez_player::run()
}
