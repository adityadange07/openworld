use bevy::prelude::*;
use game_core::GameplaySet;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
struct MainCamera;

#[derive(Component)]
struct PlayerInput {
    movement: Vec2,
}

#[derive(Component)]
struct PlayerMovement {
    walk_speed: f32,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(Update, read_player_input.in_set(GameplaySet::Input))
            .add_systems(Update, move_player.in_set(GameplaySet::Movement))
            .add_systems(Update, follow_player_camera.in_set(GameplaySet::Camera));
    }
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Player,
        PlayerInput { movement: Vec2::ZERO },
        PlayerMovement { walk_speed: 7.0 },
        Mesh3d(meshes.add(Capsule3d::new(0.45, 1.7))),
        MeshMaterial3d(materials.add(Color::srgb(0.12, 0.55, 0.82))),
        Transform::from_xyz(0.0, 1.05, 18.0),
    ));

    commands.spawn((
        Camera3d::default(),
        MainCamera,
        Transform::from_xyz(0.0, 7.0, 29.0).looking_at(Vec3::new(0.0, 1.0, 18.0), Vec3::Y),
    ));
}

fn read_player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut players: Query<&mut PlayerInput, With<Player>>,
) {
    let x = keyboard.pressed(KeyCode::KeyD) as u8 as f32
        - keyboard.pressed(KeyCode::KeyA) as u8 as f32;
    let y = keyboard.pressed(KeyCode::KeyW) as u8 as f32
        - keyboard.pressed(KeyCode::KeyS) as u8 as f32;
    let movement = Vec2::new(x, y).normalize_or_zero();

    for mut input in &mut players {
        input.movement = movement;
    }
}

fn move_player(
    time: Res<Time>,
    mut players: Query<(&PlayerInput, &PlayerMovement, &mut Transform), With<Player>>,
) {
    for (input, movement, mut transform) in &mut players {
        transform.translation += Vec3::new(input.movement.x, 0.0, -input.movement.y)
            * movement.walk_speed
            * time.delta_secs();
    }
}

fn follow_player_camera(
    players: Query<&Transform, (With<Player>, Without<MainCamera>)>,
    mut cameras: Query<&mut Transform, (With<MainCamera>, Without<Player>)>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };

    let focus = player.translation + Vec3::Y;
    camera.translation = player.translation + Vec3::new(0.0, 7.0, 11.0);
    camera.look_at(focus, Vec3::Y);
}
