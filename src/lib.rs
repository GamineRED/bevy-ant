use bevy::prelude::*;

pub mod components;
pub mod resources;

use crate::components::{ant::Ant, tile::Tile, tile_coordinate::TileCoordinate};
use crate::resources::{tile_map::TileMap, tile_settings::TileSettings};

pub struct AntPlugin;
impl Plugin for AntPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Update, step_ant)
            .add_systems(PostUpdate, (
                on_change_tile_to_change_sprite,
                coordinate_to_transform.before(TransformSystem::TransformPropagate),
            ));
    }
}

#[derive(Default)]
pub enum AntDirection {
    #[default]
    Up,
    Down,
    Left,
    Right,
}
impl AntDirection {
    pub fn get_move_to(&self, coord: TileCoordinate) -> TileCoordinate {
        match self {
            AntDirection::Right => coord + TileCoordinate { x: 1, y: 0 },
            AntDirection::Left => coord - TileCoordinate { x: 1, y: 0 },
            AntDirection::Up => coord + TileCoordinate { x: 0, y: 1 },
            AntDirection::Down => coord - TileCoordinate { x: 0, y: 1 },
        }
    }
    pub fn right(&self) -> AntDirection {
        match self {
            AntDirection::Right => AntDirection::Down,
            AntDirection::Left => AntDirection::Up,
            AntDirection::Up => AntDirection::Right,
            AntDirection::Down => AntDirection::Left,
        }
    }
    pub fn left(&self) -> AntDirection {
        match self {
            AntDirection::Right => AntDirection::Up,
            AntDirection::Left => AntDirection::Down,
            AntDirection::Up => AntDirection::Left,
            AntDirection::Down => AntDirection::Right,
        }
    }
}

fn step_ant(
    query: Query<(&mut TileCoordinate, &mut Ant)>,
    mut tiles: Query<&mut Tile>,
    tile_settings: Res<TileSettings>,
    tile_map: Res<TileMap>,
) {
    for (mut coord, mut ant) in query {
        let tile = tile_map
            .get((coord.x % tile_settings.width) as usize)
            .unwrap()
            .get((coord.y % tile_settings.height) as usize)
            .unwrap();

        let mut tile = tiles.get_mut(*tile).unwrap();

        match *tile {
            Tile::Black => {
                ant.direction = ant.direction.left();
                *tile = Tile::White;
            }
            Tile::White => {
                ant.direction = ant.direction.right();
                *tile = Tile::Black;
            }
        }

        *coord = ant.direction.get_move_to(*coord);
    }
}

fn on_change_tile_to_change_sprite(query: Query<(&Tile, &mut Sprite), Changed<Tile>>) {
    for (tile, mut sprite) in query {
        match tile {
            Tile::Black => sprite.color = Color::BLACK,
            Tile::White => sprite.color = Color::WHITE,
        }
    }
}

fn coordinate_to_transform(
    query: Query<(&mut Transform, &TileCoordinate)>,
    tile_settings: Res<TileSettings>,
) {
    for (mut transform, coord) in query {
        transform.translation = coord.to_translation(tile_settings.tile_size).extend(0.);
    }
}
