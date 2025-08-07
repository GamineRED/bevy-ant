use bevy::{ecs::component::Component, sprite::Sprite};

use crate::components::tile_coordinate::TileCoordinate;

#[derive(Default, Component)]
#[require(Sprite, TileCoordinate)]
pub enum Tile {
    #[default]
    Black,
    White,
}
