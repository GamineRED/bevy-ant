use std::ops::{Deref, DerefMut};

use bevy::ecs::{entity::Entity, resource::Resource};

#[derive(Default, Resource)]
pub struct TileMap {
    tiles: Vec<Vec<Entity>>,
}

impl Deref for TileMap {
    type Target = Vec<Vec<Entity>>;

    fn deref(&self) -> &Self::Target {
        &self.tiles
    }
}

impl DerefMut for TileMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.tiles
    }
}
