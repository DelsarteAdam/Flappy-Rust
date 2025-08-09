use bevy::prelude::*;

use crate::{
    components::*,
    constants::{ WINDOW_HEIGHT, WINDOW_WIDTH },
    utils::random_pipe_position,
};

pub fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>
) {
    // Spawn a 2D camera
    commands.spawn(Camera2d::default());
    // Spawn the background
    commands.spawn((
        Sprite {
            image: asset_server.load("texture/background.png"),
            image_mode: SpriteImageMode::Tiled {
                tile_x: true, // Only repeat on the x-axis
                tile_y: false, // no repeat on the y-axis
                stretch_value: 1.0, // no stretching
            },
            custom_size: Some(Vec2::new(WINDOW_WIDTH + 288.0 * 2.0, WINDOW_HEIGHT)),
            ..Default::default()
        },
        Background,
    ));

    commands.spawn((
        Sprite {
            image: asset_server.load("texture/base.png"),
            image_mode: SpriteImageMode::Tiled {
                tile_x: true,
                tile_y: false,
                stretch_value: 1.0,
            },
            custom_size: Some(Vec2::new(WINDOW_WIDTH + 288.0 * 2.0, 112.0)),
            ..Default::default()
        },
        Transform::from_xyz(0.0, -250.0, 1.0),
        Ground,
    ));

    commands.spawn((
        Sprite {
            image: asset_server.load("texture/game-over.png"),
            ..Default::default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
        Visibility::Hidden,
        GameOverText,
    ));

    commands.spawn((
        Sprite {
            image: asset_server.load("texture/space.png"),
            ..default()
        },
        Transform::from_xyz(0.0, -50.0, 1.0),
        PressSpaceBarText(Timer::from_seconds(0.5, TimerMode::Repeating)),
    ));

    for i in 0..3 {
        let starting_point = -350.0 + (i as f32) * (24.0 + 2.0);

        let number_layout: TextureAtlasLayout = TextureAtlasLayout::from_grid(
            UVec2::new(24, 36),
            1,
            10,
            None,
            None
        );
        let number_texture_atlas_layout: Handle<TextureAtlasLayout> =
            texture_atlas_layouts.add(number_layout);
        let scoretexture = asset_server.load("texture/numbers.png");

        commands.spawn((
            Sprite::from_atlas_image(scoretexture, TextureAtlas {
                layout: number_texture_atlas_layout,
                index: 0,
            }),
            Transform::from_xyz(starting_point, 200.0, 1.0),
            ScoreText,
        ));
    }

    let number_layout: TextureAtlasLayout = TextureAtlasLayout::from_grid(
        UVec2::new(34, 24),
        3,
        1,
        None,
        None
    );
    let number_texture_atlas_layout: Handle<TextureAtlasLayout> =
        texture_atlas_layouts.add(number_layout);
    let scoretexture = asset_server.load("texture/bird.png");

    commands.spawn((
        Sprite::from_atlas_image(scoretexture, TextureAtlas {
            layout: number_texture_atlas_layout,
            index: 1,
        }),
        Transform::from_xyz(0.0, 0.0, 2.0),
        Bird {
            timer: Timer::from_seconds(0.2, TimerMode::Repeating),
            velocity: 0.0,
        },
    ));

    for i in 0..5 {
        let delta_x = (i as f32) * 200.0;
        let (lower_y, upper_y) = random_pipe_position();
        let mut transform = Transform::from_xyz(350.0 + delta_x, lower_y, 0.5);

        commands.spawn((
            Sprite {
                image: asset_server.load("texture/pipe.png"),
                ..default()
            },
            transform,
            LowerPipe,
        ));

        // Rotating the upper pipe
        transform.rotate(Quat::from_rotation_z(std::f32::consts::PI));
        // Changing the y position of the upper pipe
        transform.translation.y = upper_y;

        commands.spawn((
            Sprite {
                image: asset_server.load("texture/pipe.png"),
                ..default()
            },
            transform,
            UpperPipe { passed: false },
        ));
    }
}

// Transform::from_xyz(0., -250., 1.),
