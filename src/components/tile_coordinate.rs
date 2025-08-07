use std::ops::{Add, Sub};

use bevy::{ecs::component::Component, math::Vec2, transform::components::Transform};

#[derive(Clone, Copy, Default, Component)]
#[require(Transform)]
pub struct TileCoordinate {
    pub x: u16,
    pub y: u16,
}

impl TileCoordinate {
    pub fn new(x: u16, y: u16) -> TileCoordinate {
        TileCoordinate { x, y }
    }

    pub fn to_translation(&self, tile_size: f32) -> Vec2 {
        Vec2::new(self.x as f32, self.y as f32) * tile_size
    }
}


impl Add for TileCoordinate {
    type Output = TileCoordinate;

    fn add(self, rhs: Self) -> Self::Output {
        TileCoordinate {
            x: self.x.wrapping_add(rhs.x),
            y: self.y.wrapping_add(rhs.y),
        }
    }
}

impl Sub for TileCoordinate {
    type Output = TileCoordinate;

    fn sub(self, rhs: Self) -> Self::Output {
        TileCoordinate {
            x: self.x.wrapping_sub(rhs.x),
            y: self.y.wrapping_sub(rhs.y),
        }
    }
}
