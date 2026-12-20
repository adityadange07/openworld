use bevy::prelude::*;

use game_ai::AiPlugin;
use game_combat::CombatPlugin;
use game_core::CorePlugin;
use game_inventory::InventoryPlugin;
use game_missions::MissionPlugin;
use game_player::PlayerPlugin;
use game_save::SavePlugin;
use game_ui::GameUiPlugin;
use game_vehicles::VehiclePlugin;
use game_world::WorldPlugin;

pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            CorePlugin,
            WorldPlugin,
            PlayerPlugin,
            AiPlugin,
            CombatPlugin,
            VehiclePlugin,
            MissionPlugin,
            InventoryPlugin,
            SavePlugin,
            GameUiPlugin,
        ));
    }
}
