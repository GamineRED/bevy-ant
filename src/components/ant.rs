use bevy::ecs::component::Component;

use crate::{components::tile_coordinate::TileCoordinate, AntDirection};

#[derive(Default, Component)]
#[require(TileCoordinate)]
pub struct Ant {
    pub direction: AntDirection,
}
