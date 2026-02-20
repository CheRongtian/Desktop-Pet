use bevy::prelude::*;

#[derive(Component)]
pub struct PetSprite;

#[derive(Component)]
pub struct ActionMenuContainer;

pub fn setup_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
){
    commands.spawn(Camera2d);

    commands.spawn((
        Sprite {
            image: asset_server.load("textures/pony.png"),
            custom_size: Some(Vec2::new(128.0, 128.0)),
            ..default()
        },
        PetSprite,
    ));

    commands.spawn((
        ActionMenuContainer,
        Visibility::Hidden,
    ));
}