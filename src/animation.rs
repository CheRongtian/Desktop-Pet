use bevy::prelude::*;

#[derive(Component, Clone, Copy)]
pub struct AnimationIndices {
    pub first: usize, 
    pub last: usize,
}

#[derive(Component, Deref, DerefMut)]
pub struct AnimationTimer(pub Timer);

pub fn animate_sprite(
    time: Res<Time>,
    mut query: Query<(&AnimationIndices, &mut AnimationTimer, &mut Sprite)>,
){
    for (indices, mut timer, mut sprite) in &mut query {
        timer.tick(time.delta());

        if timer.just_finished() {
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = if atlas.index >= indices.last {
                    indices.first
                }
                else {
                    atlas.index + 1
                };
            }
        }
    }
}

pub enum PetMood {
    Happy,  // frame 0~3
    Hungry, // frame 4~7
    Sleepy, // frame 8~11
    Sad,    // frame 12~15
}