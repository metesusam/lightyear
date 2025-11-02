//! This module contains the shared code between the client and the server.
//!
//! The simulation logic (movement, etc.) should be shared between client and server to guarantee that there won't be
//! mispredictions/rollbacks.
use crate::protocol::*;
use bevy::prelude::*;
use lightyear_examples_common::shared::SharedSettings;

pub struct SharedPlugin;

impl Plugin for SharedPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ProtocolPlugin);
    }
}

pub const SHARED_SETTINGS: SharedSettings = SharedSettings {
    protocol_id: 0,
    private_key: [0; 32],
};

// This system defines how we update the player's positions when we receive an input
pub(crate) fn shared_movement_behaviour(
    mut position: Mut<PlayerPosition>,
    mut rotation: Mut<PlayerRotation>,
    mut animation_state: Mut<AnimationState>,
    input: &Inputs,
) {
    const MOVE_SPEED: f32 = 5.0;
    let Inputs::Direction3D(direction) = input;
    
    let mut movement = Vec3::ZERO;
    let mut is_moving = false;
    
    if direction.forward {
        movement.z -= MOVE_SPEED;
        is_moving = true;
    }
    if direction.backward {
        movement.z += MOVE_SPEED;
        is_moving = true;
    }
    if direction.left {
        movement.x -= MOVE_SPEED;
        is_moving = true;
    }
    if direction.right {
        movement.x += MOVE_SPEED;
        is_moving = true;
    }
    
    // Update position
    if movement != Vec3::ZERO {
        position.x += movement.x;
        position.z += movement.z;
        
        // Update rotation to face movement direction
        let target_rotation = Quat::from_rotation_y(movement.x.atan2(-movement.z));
        rotation.0 = rotation.0.slerp(target_rotation, 0.1);
    }
    
    // Update animation state
    *animation_state = if is_moving {
        AnimationState::Walking
    } else {
        AnimationState::Idle
    };
}
