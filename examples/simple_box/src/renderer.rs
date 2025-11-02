use crate::protocol::*;
use bevy::prelude::*;
use bevy::pbr::PbrBundle;

#[derive(Component)]
pub struct Model;

#[derive(Component)]
pub struct PlayerCharacter;

#[derive(Clone)]
pub struct ExampleRendererPlugin;

impl Plugin for ExampleRendererPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera_and_environment);
        app.add_systems(Update, render_3d_characters);
        app.add_systems(Update, camera_follow_system);
        app.add_systems(Update, camera_rotation_control);
        app.add_observer(handle_character_spawn);
    }
}

fn setup_camera_and_environment(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    /* ---- Camera ---- */
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 10.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    /* ---- Lights ---- */
    commands.spawn(AmbientLight {
        brightness: 0.4,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -55.0_f32.to_radians(),
            25.0_f32.to_radians(),
            0.0,
        )),
    ));

    /* ---- Ground ---- */
    commands.spawn(PbrBundle {
        mesh: meshes.add(Plane3d::default().mesh().size(50.0, 50.0)),
        material: materials.add(Color::srgb(0.3, 0.5, 0.3)),
        transform: Transform::from_xyz(0.0, 0.0, 0.0),
        ..default()
    });
}

fn handle_character_spawn(
    trigger: On<Add, PlayerId>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    character_query: Query<&PlayerColor>,
) {
    let entity = trigger.entity;
    if let Ok(color) = character_query.get(entity) {
        // Create a simple capsule as a placeholder for the 3D character
        commands.entity(entity).with_children(|parent| {
            parent.spawn((
                PbrBundle {
                    mesh: meshes.add(Capsule3d::new(0.5, 1.5)),
                    material: materials.add(StandardMaterial {
                        base_color: color.0,
                        ..default()
                    }),
                    transform: Transform::from_xyz(0.0, 0.75, 0.0),
                    ..default()
                },
                Model,
                PlayerCharacter,
            ));
        });
    }
}

fn render_3d_characters(
    character_query: Query<(&PlayerPosition, &PlayerRotation, &AnimationState), (With<PlayerId>, Without<Model>)>,
    mut model_query: Query<(&mut Transform, &PlayerCharacter)>,
) {
    for (position, rotation, animation_state) in character_query.iter() {
        // Update all child models for this character
        for (mut model_transform, _) in model_query.iter_mut() {
            model_transform.translation = position.0 + Vec3::new(0.0, 0.75, 0.0);
            model_transform.rotation = rotation.0;
            
            // Simple animation: scale up slightly when walking
            let scale = match animation_state {
                AnimationState::Walking => 1.1,
                AnimationState::Idle => 1.0,
            };
            model_transform.scale = Vec3::splat(scale);
        }
    }
}

fn camera_follow_system(
    mut camera_query: Query<&mut Transform, (With<Camera3d>, Without<PlayerId>)>,
    character_query: Query<(&PlayerPosition, &Character3D), With<PlayerId>>,
) {
    if let (Ok(mut camera_transform), Ok((player_pos, character_3d))) = 
        (camera_query.single_mut(), character_query.single()) {
        
        // Calculate the desired camera position behind and above the player
        let camera_x = player_pos.x + character_3d.camera_distance * character_3d.camera_angle.cos();
        let camera_z = player_pos.z + character_3d.camera_distance * character_3d.camera_angle.sin();
        let camera_y = player_pos.y + character_3d.camera_height;
        
        // Update camera position
        camera_transform.translation = Vec3::new(camera_x, camera_y, camera_z);
        
        // Make camera look at the player
        camera_transform.look_at(player_pos.0, Vec3::Y);
    }
}

fn camera_rotation_control(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut character_query: Query<&mut Character3D, With<PlayerId>>,
) {
    if let Ok(mut character) = character_query.single_mut() {
        let rotation_speed = std::f32::consts::PI / 2.0; // 90 degrees rotation
        
        if keyboard_input.pressed(KeyCode::KeyQ) {
            character.camera_angle -= rotation_speed * 0.02; // Scale by delta time would be better
        }
        if keyboard_input.pressed(KeyCode::KeyE) {
            character.camera_angle += rotation_speed * 0.02; // Scale by delta time would be better
        }
    }
}
