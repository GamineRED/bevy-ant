use bevy::ecs::resource::Resource;

use crate::components::tile_coordinate::TileCoordinate;

#[derive(Resource)]
pub struct TileSettings {
    pub tile_size: f32,
    pub width: u16,
    pub height: u16,
    pub init_ant_pos: TileCoordinate,
}
impl Default for TileSettings {
    fn default() -> Self {
        TileSettings {
            tile_size: 20.,
            width: 256,
            height: 256,
            init_ant_pos: TileCoordinate { x: 128, y: 128 },
        }
    }
}
