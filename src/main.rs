use bevy::{prelude::*, window::WindowResolution};

use bevy_ant::{AntDirection, AntPlugin};
use bevy_ant::components::{ant::Ant, tile::Tile, tile_coordinate::TileCoordinate};
use bevy_ant::resources::{tile_map::TileMap, tile_settings::TileSettings};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Langton's ant".into(),
                resolution:
                    Into::<WindowResolution>::into((700., 800.)).with_scale_factor_override(1.0),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(AntPlugin)
        .init_resource::<TileSettings>()
        .init_resource::<TileMap>()
        .add_systems(Startup, setup)
        // Debug Gizmos
        .add_systems(Update, gizmos_ant)
        .run();
}

fn setup(mut commands: Commands, tile_settings: Res<TileSettings>, mut tile_map: ResMut<TileMap>) {
    let board_size = (
        tile_settings.tile_size * tile_settings.width as f32,
        tile_settings.tile_size * tile_settings.height as f32,
    );

    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scale: 7.,
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(board_size.0 / 2., board_size.1 / 2., 0.),
    ));
    commands.spawn((Ant::default(), tile_settings.init_ant_pos));

    for x in 0..tile_settings.width {
        tile_map.push(
            (0..tile_settings.height)
                .map(|y| {
                    commands
                        .spawn((
                            Tile::default(),
                            Sprite {
                                custom_size: Some(Vec2::splat(tile_settings.tile_size)),
                                color: Color::BLACK,
                                ..default()
                            },
                            TileCoordinate { x, y },
                        ))
                        .id()
                })
                .collect(),
        );
    }
}

fn gizmos_ant(mut gizmos: Gizmos, ant_quey: Query<(&Transform, &Ant)>) {
    for (transform, ant) in ant_quey {
        const COLOR: Srgba = bevy::color::palettes::css::RED;

        let translation = transform.translation;

        match ant.direction {
            AntDirection::Right => {
                gizmos.arrow(translation, translation + Vec3::new(20., 0., 0.), COLOR)
            }
            AntDirection::Left => {
                gizmos.arrow(translation, translation + Vec3::new(-20., 0., 0.), COLOR)
            }
            AntDirection::Up => {
                gizmos.arrow(translation, translation + Vec3::new(0., 20., 0.), COLOR)
            }
            AntDirection::Down => {
                gizmos.arrow(translation, translation + Vec3::new(0., -20., 0.), COLOR)
            }
        };
    }
}
