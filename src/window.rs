use bevy::prelude::*;
use bevy::window::{WindowPlugin, CompositeAlphaMode, WindowLevel};

pub fn window_plugin() -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(Window {
            title: "AI Assistant".into(),
            resolution: (140_u32, 180_u32).into(),
            decorations: false,                     // no side line
            transparent: true,                      // transparent background
            resizable: false,
            movable_by_window_background: true,     // moveable
            window_level: WindowLevel::AlwaysOnTop, // always on the top
            #[cfg(target_os = "macos")]
            composite_alpha_mode: CompositeAlphaMode::PostMultiplied,
            #[cfg(target_os = "linux")]
            composite_alpha_mode: CompositeAlphaMode::PreMultiplied,
            ..default()
        }),
        ..default()
    }
}