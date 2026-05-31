use bevy::prelude::*;

#[derive(Component)]
pub struct HitPoints {
    pub current: f32,
    pub max: f32,
}

impl HitPoints {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }
}

#[derive(Component)]
pub struct Shield {
    pub current: f32,
    pub max: f32,
    pub regen_rate: f32,
}

impl Shield {
    pub fn new(max: f32, regen_rate: f32) -> Self {
        Self {
            current: max,
            max,
            regen_rate,
        }
    }
}

#[derive(Component)]
pub struct Energy {
    pub current: f32,
    pub max: f32,
    pub regen_rate: f32,
}

impl Energy {
    pub fn new(max: f32, regen_rate: f32) -> Self {
        Self {
            current: max,
            max,
            regen_rate,
        }
    }
}
