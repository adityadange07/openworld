use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameplaySet {
    Input,
    Movement,
    Camera,
    Interaction,
    Ai,
    Missions,
    Ui,
}

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (
                GameplaySet::Input,
                GameplaySet::Movement,
                GameplaySet::Camera,
                GameplaySet::Interaction,
                GameplaySet::Ai,
                GameplaySet::Missions,
                GameplaySet::Ui,
            )
                .chain(),
        );
    }
}
