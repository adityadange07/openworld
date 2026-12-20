use bevy::prelude::*;

/// Versioned save structures and persistence systems will be registered here.
pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, _app: &mut App) {}
}
