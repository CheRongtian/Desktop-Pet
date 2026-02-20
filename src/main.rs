use bevy::prelude::*;

mod animation;
mod pet;
mod ui;
mod window;

use animation::animate_sprite;
use pet::update_pet_state;
use ui::setup_ui;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::NONE)) // transparent background
        .add_plugins(DefaultPlugins.set(window::window_plugin()))
        .add_systems(Startup, setup_ui)
        .add_systems(Update, (
            animate_sprite,
            update_pet_state,
            // update_mood_animation,
            // handle_pet_click,
            // handle_menu_actions,
        ))
        .run();
}