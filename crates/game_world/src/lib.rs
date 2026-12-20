use bevy::prelude::*;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_blockout_district);
    }
}

fn build_blockout_district(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ground_material = materials.add(Color::srgb(0.18, 0.25, 0.19));
    let road_material = materials.add(Color::srgb(0.10, 0.11, 0.12));
    let building_materials = [
        materials.add(Color::srgb(0.46, 0.37, 0.31)),
        materials.add(Color::srgb(0.35, 0.40, 0.45)),
        materials.add(Color::srgb(0.55, 0.49, 0.38)),
        materials.add(Color::srgb(0.37, 0.44, 0.39)),
    ];

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(120.0, 0.2, 120.0))),
        MeshMaterial3d(ground_material),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));

    // Two broad roads divide the first district into simple city blocks.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(12.0, 0.03, 120.0))),
        MeshMaterial3d(road_material.clone()),
        Transform::from_xyz(0.0, 0.02, 0.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(120.0, 0.03, 12.0))),
        MeshMaterial3d(road_material),
        Transform::from_xyz(0.0, 0.025, 0.0),
    ));

    let block_centers = [-30.0_f32, 30.0_f32];
    for (block_index, x) in block_centers.into_iter().enumerate() {
        for z in block_centers {
            let height = 8.0 + ((block_index as f32 + z.abs() / 30.0) % 3.0) * 3.0;
            let material = building_materials[block_index % building_materials.len()].clone();
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(22.0, height, 22.0))),
                MeshMaterial3d(material),
                Transform::from_xyz(x, height * 0.5, z),
            ));
        }
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-30.0, 55.0, 25.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
