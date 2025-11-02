use bevy::{prelude::*, scene::SceneInstanceReady, gltf::GltfAssetLabel, input::common_conditions::input_just_pressed};

// An example asset that contains a mesh and animation.
const IDLE_GLTF_PATH: &str = "idle.glb";
const WALKING_GLTF_PATH: &str = "Walking.glb";

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_mesh_and_animation)
        .add_systems(Startup, setup_camera_and_environment)
        .add_systems(Update, camera_follow_system)
        .add_systems(Update, camera_rotation_control.run_if(input_just_pressed(KeyCode::KeyQ)))
        .add_systems(Update, camera_rotation_control.run_if(input_just_pressed(KeyCode::KeyE)))
        .add_systems(Update, character_movement_system)
        .add_systems(Update, animation_switching_system)
        //.add_systems(Update, rotate_model)
        .run();
}

// A component that stores a reference to an animation we want to play. This is
// created when we start loading the mesh (see `setup_mesh_and_animation`) and
// read when the mesh has spawned (see `play_animation_once_loaded`).
#[derive(Component)]
struct AnimationToPlay {
    graph_handle: Handle<AnimationGraph>,
    index: AnimationNodeIndex,
}

#[derive(Component)]
struct CharacterMovement {
    speed: f32,
    is_moving: bool,
}

#[derive(Component)]
struct CharacterAnimations {
    idle_graph: Handle<AnimationGraph>,
    idle_index: AnimationNodeIndex,
    walking_graph: Handle<AnimationGraph>,
    walking_index: AnimationNodeIndex,
}

#[derive(Component)]
struct Model;

#[derive(Component)]
struct PlayerCharacter;

#[derive(Component)]
struct ThirdPersonCamera {
    /// Distance from the character
    distance: f32,
    /// Height above the character
    height: f32,
    /// Angle around the character (in radians)
    angle: f32,
}

fn setup_mesh_and_animation(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    // Create animation graphs for both idle and walking animations
    let (idle_graph, idle_index) = AnimationGraph::from_clip(
        asset_server.load(GltfAssetLabel::Animation(0).from_asset(IDLE_GLTF_PATH)),
    );
    let (walking_graph, walking_index) = AnimationGraph::from_clip(
        asset_server.load(GltfAssetLabel::Animation(0).from_asset(WALKING_GLTF_PATH)),
    );

    // Store the animation graphs as assets.
    let idle_graph_handle = graphs.add(idle_graph);
    let walking_graph_handle = graphs.add(walking_graph);

    // Create character animations component
    let character_animations = CharacterAnimations {
        idle_graph: idle_graph_handle.clone(),
        idle_index,
        walking_graph: walking_graph_handle.clone(),
        walking_index,
    };

    // Create initial animation to play (idle)
    let animation_to_play = AnimationToPlay {
        graph_handle: idle_graph_handle,
        index: idle_index,
    };

    // Start loading the idle asset as a scene
    let mesh_scene = SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(IDLE_GLTF_PATH)));

    // Spawn an entity with our components
    commands
        .spawn((
            animation_to_play,
            mesh_scene,
            Model,
            PlayerCharacter,
            CharacterMovement {
                speed: 5.0,
                is_moving: false,
            },
            character_animations,
        ))
        .observe(play_animation_when_ready);
}

fn play_animation_when_ready(
    scene_ready: On<SceneInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    animations_to_play: Query<&AnimationToPlay>,
    mut players: Query<&mut AnimationPlayer>,
) {
    // The entity we spawned in `setup_mesh_and_animation` is the trigger's target.
    // Start by finding the AnimationToPlay component we added to that entity.
    if let Ok(animation_to_play) = animations_to_play.get(scene_ready.entity) {
        // The SceneRoot component will have spawned the scene as a hierarchy
        // of entities parented to our entity. Since the asset contained a skinned
        // mesh and animations, it will also have spawned an animation player
        // component. Search our entity's descendants to find the animation player.
        for child in children.iter_descendants(scene_ready.entity) {
            if let Ok(mut player) = players.get_mut(child) {
                // Tell the animation player to start the animation and keep
                // repeating it.
                player.play(animation_to_play.index).repeat();

                // Add the animation graph. This only needs to be done once to
                // connect the animation player to the mesh.
                commands
                    .entity(child)
                    .insert(AnimationGraphHandle(animation_to_play.graph_handle.clone()));
            }
        }
    }
}

// Spawn a camera and a simple environment with lights.
fn setup_camera_and_environment(
    mut commands: Commands,
) {
    /* ---- Camera ---- */
    commands.spawn((
        Camera3d::default(),
        ThirdPersonCamera {
            distance: 10.0,
            height: 9.0,
            angle: std::f32::consts::PI, // Start behind the character (180 degrees)
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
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
}

fn camera_follow_system(
    mut camera_query: Query<(&mut Transform, &ThirdPersonCamera), Without<PlayerCharacter>>,
    player_query: Query<&Transform, (With<PlayerCharacter>, Without<ThirdPersonCamera>)>,
) {
    if let (Ok((mut camera_transform, camera_config)), Ok(player_transform)) =
        (camera_query.single_mut(), player_query.single()) {
        
        // Calculate the desired camera position behind and above the player
        let player_pos = player_transform.translation;
        let camera_x = player_pos.x + camera_config.distance * camera_config.angle.cos();
        let camera_z = player_pos.z + camera_config.distance * camera_config.angle.sin();
        let camera_y = player_pos.y + camera_config.height;
        
        // Update camera position
        camera_transform.translation = Vec3::new(camera_x, camera_y, camera_z);
        
        // Make camera look at the player
        camera_transform.look_at(player_pos, Vec3::Y);
    }
}

fn camera_rotation_control(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut camera_query: Query<&mut ThirdPersonCamera>,
) {
    if let Ok(mut camera) = camera_query.single_mut() {
        let rotation_speed = std::f32::consts::PI / 2.0; // 90 degrees rotation
        
        if keyboard_input.just_pressed(KeyCode::KeyQ) {
            camera.angle -= rotation_speed;
        }
        if keyboard_input.just_pressed(KeyCode::KeyE) {
            camera.angle += rotation_speed;
        }
    }
}

fn character_movement_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    camera_query: Query<&ThirdPersonCamera>,
    mut character_query: Query<(&mut Transform, &mut CharacterMovement), With<PlayerCharacter>>,
) {
    if let (Ok(camera), Ok((mut transform, mut movement))) = (camera_query.single(), character_query.single_mut()) {
        let was_moving = movement.is_moving;
        movement.is_moving = keyboard_input.pressed(KeyCode::KeyW);
        
        if movement.is_moving {
            // Calculate movement direction based on camera angle
            let forward_direction = Vec3::new(
                -camera.angle.sin(),
                0.0,
                -camera.angle.cos(),
            ).normalize();
            
            // Move character in camera direction
            let movement_delta = forward_direction * movement.speed * time.delta_secs();
            transform.translation += movement_delta;
            
            // Rotate character to face movement direction
            let target_rotation = Quat::from_rotation_y(camera.angle);
            transform.rotation = transform.rotation.slerp(target_rotation, 0.1);
        }
    }
}

fn animation_switching_system(
    character_query: Query<(&CharacterMovement, &CharacterAnimations), With<PlayerCharacter>>,
    mut animation_players: Query<&mut AnimationPlayer>,
    mut commands: Commands,
    children: Query<&Children>,
    player_entity: Query<Entity, With<PlayerCharacter>>,
) {
    if let (Ok((movement, animations)), Ok(player_entity)) = (character_query.single(), player_entity.single()) {
        // Find the animation player in the character's children
        for child in children.iter_descendants(player_entity) {
            if let Ok(mut player) = animation_players.get_mut(child) {
                if movement.is_moving {
                    // Switch to walking animation
                    player.play(animations.walking_index).repeat();
                    commands.entity(child).insert(AnimationGraphHandle(animations.walking_graph.clone()));
                } else {
                    // Switch to idle animation
                    player.play(animations.idle_index).repeat();
                    commands.entity(child).insert(AnimationGraphHandle(animations.idle_graph.clone()));
                }
                break;
            }
        }
    }
}

fn rotate_model(time: Res<Time>, mut q: Query<&mut Transform, With<Model>>) {
    for mut t in &mut q {
        t.rotate_y(time.delta_secs() * 0.3);
    }
}