//! This file contains the shared Protocol that defines the messages that can be sent between the client and server.
//!
//! You will need to define the Components, Messages and Inputs that make up the protocol.
//! You can use the `#[protocol]` attribute to specify additional behaviour:
//! - how entities contained in the message should be mapped from the remote world to the local world
//! - how the component should be synchronized between the `Confirmed` entity and the `Predicted`/`Interpolated` entity

use bevy::ecs::entity::MapEntities;
use bevy::math::Curve;
use bevy::prelude::*;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};

// Player
#[derive(Bundle)]
pub(crate) struct PlayerBundle {
    id: PlayerId,
    position: PlayerPosition,
    rotation: PlayerRotation,
    animation_state: AnimationState,
    color: PlayerColor,
}

impl PlayerBundle {
    pub(crate) fn new(id: PeerId, position: Vec3) -> Self {
        // Generate pseudo random color from client id.
        let h = (((id.to_bits().wrapping_mul(30)) % 360) as f32) / 360.0;
        let s = 0.8;
        let l = 0.5;
        let color = Color::hsl(h, s, l);
        Self {
            id: PlayerId(id),
            position: PlayerPosition(position),
            rotation: PlayerRotation::default(),
            animation_state: AnimationState::Idle,
            color: PlayerColor(color),
        }
    }
}

// Components

#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlayerId(PeerId);

#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Reflect, Deref, DerefMut)]
pub struct PlayerPosition(pub Vec3);

impl Ease for PlayerPosition {
    fn interpolating_curve_unbounded(start: Self, end: Self) -> impl Curve<Self> {
        FunctionCurve::new(Interval::UNIT, move |t| {
            PlayerPosition(Vec3::lerp(start.0, end.0, t))
        })
    }
}

#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Reflect)]
pub struct PlayerRotation(pub Quat);

impl Default for PlayerRotation {
    fn default() -> Self {
        Self(Quat::IDENTITY)
    }
}

impl Ease for PlayerRotation {
    fn interpolating_curve_unbounded(start: Self, end: Self) -> impl Curve<Self> {
        FunctionCurve::new(Interval::UNIT, move |t| {
            PlayerRotation(start.0.slerp(end.0, t))
        })
    }
}

#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Reflect)]
pub enum AnimationState {
    Idle,
    Walking,
}

impl Default for AnimationState {
    fn default() -> Self {
        Self::Idle
    }
}

#[derive(Component, Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct PlayerColor(pub(crate) Color);

#[derive(Component, Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct Character3D {
    /// Distance from the character
    pub camera_distance: f32,
    /// Height above the character
    pub camera_height: f32,
    /// Angle around the character (in radians)
    pub camera_angle: f32,
}

impl Default for Character3D {
    fn default() -> Self {
        Self {
            camera_distance: 10.0,
            camera_height: 9.0,
            camera_angle: std::f32::consts::PI, // Start behind the character (180 degrees)
        }
    }
}

// Example of a component that contains an entity.
// This component, when replicated, needs to have the inner entity mapped from the Server world
// to the client World.
// You will need to derive the `MapEntities` trait for the component, and register
// app.add_map_entities<PlayerParent>() in your protocol
#[derive(Component, Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct PlayerParent(Entity);

impl MapEntities for PlayerParent {
    fn map_entities<M: EntityMapper>(&mut self, entity_mapper: &mut M) {
        self.0 = entity_mapper.get_mapped(self.0);
    }
}

// Channels
pub struct Channel1;

// Messages

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Message1(pub usize);

// Inputs

#[derive(Serialize, Deserialize, Debug, Default, PartialEq, Eq, Clone, Reflect)]
pub struct Direction3D {
    pub(crate) forward: bool,
    pub(crate) backward: bool,
    pub(crate) left: bool,
    pub(crate) right: bool,
    pub(crate) camera_left: bool,
    pub(crate) camera_right: bool,
}

impl Direction3D {
    pub(crate) fn is_none(&self) -> bool {
        !self.forward && !self.backward && !self.left && !self.right && !self.camera_left && !self.camera_right
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Reflect)]
pub enum Inputs {
    Direction3D(Direction3D),
}

impl Default for Inputs {
    fn default() -> Self {
        Self::Direction3D(Direction3D::default())
    }
}

impl MapEntities for Inputs {
    fn map_entities<M: EntityMapper>(&mut self, entity_mapper: &mut M) {}
}

// Protocol
#[derive(Clone)]
pub struct ProtocolPlugin;

impl Plugin for ProtocolPlugin {
    fn build(&self, app: &mut App) {
        // messages
        app.register_message::<Message1>()
            .add_direction(NetworkDirection::ServerToClient);

        // inputs
        app.add_plugins(input::native::InputPlugin::<Inputs>::default());
        // components
        app.register_component::<PlayerId>();

        app.register_component::<PlayerPosition>()
            .add_prediction()
            .add_linear_interpolation();

        app.register_component::<PlayerRotation>()
            .add_prediction()
            .add_linear_interpolation();

        app.register_component::<AnimationState>()
            .add_prediction();

        app.register_component::<PlayerColor>();
        app.register_component::<Character3D>();

        // channels
        app.add_channel::<Channel1>(ChannelSettings {
            mode: ChannelMode::OrderedReliable(ReliableSettings::default()),
            ..default()
        })
        .add_direction(NetworkDirection::ServerToClient);
    }
}
