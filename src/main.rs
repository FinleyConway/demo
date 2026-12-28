mod engine;

use crate::engine::{TextureID, World};
use bevy_ecs::entity::Entity;
use bevy_ecs::reflect::ReflectComponent;
use bevy_ecs::{component::Component, system::Query};
use bevy_reflect::Reflect;
use sola_raylib::consts::TraceLogLevel;

#[derive(Debug, Component, Reflect)]
#[reflect(Component)]
pub struct Test {
    a: usize,
    texture: TextureID,
}

fn test(query: Query<(Entity, &mut Test)>) {
    for (_, test) in &query {
        println!("{test:?}");
    }
}

fn main() {
    let mut world = World::new(640, 480, "Demo", Some(TraceLogLevel::LOG_NONE));
    world.reflect_component::<Test>();
    world
        .load(
            "/var/home/finley/Projects/Git/demo_rs/assets/assets",
            "/var/home/finley/Projects/Git/demo_rs/assets/entities",
        )
        .unwrap();

    let i = world.registry().register_system(test);

    world.registry().run_system(i).unwrap();
}
