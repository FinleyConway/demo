mod engine;

use bevy_ecs::component::Component;
use bevy_ecs::reflect::ReflectComponent;
use bevy_ecs::world::World;
use bevy_reflect::{
    FromReflect, PartialReflect, Reflect, TypeRegistry, serde::ReflectDeserializer,
};
use serde::de::DeserializeSeed;

#[derive(Debug, Component, Reflect)]
#[reflect(Component)]
#[type_path = "game"]
pub struct Test {
    a: usize,
    b: f32,
    name: String,
}

fn main() {
    //     let mut world = World::new(640, 480, "Demo");
    //     let mut resource = AssetContext::new(&mut world);
    //
    //     let duck: TextureID = match resource.load_texture("/var/home/finley/Desktop/Duck.png") {
    //         Some(asset) => asset,
    //         None => return,
    //     };
    //
    //     println!("{duck:?}");

    // let mut value = Test {
    //     a: 123213213,
    //     b: 3.14,
    //     name: "testtesttest".to_string(),
    // };

    let mut world = World::new();

    let mut registry = TypeRegistry::default();
    registry.register::<Test>();

    let value = serde_json::json!({
          "Test": {
            "a": 123213213,
            "b": 3.14,
            "name": "testtesttest"
          }
        }
    )
    .to_string();

    let mut de = serde_json::Deserializer::from_str(&value);
    let value = ReflectDeserializer::new(&registry)
        .deserialize(&mut de)
        .unwrap();

    let type_id = value.get_represented_type_info().unwrap().type_id();

    let reflect_component = registry
        .get_type_data::<ReflectComponent>(type_id)
        .expect("not a registered component");

    let mut entity = world.spawn_empty();
    reflect_component.insert(&mut entity, value.as_ref(), &registry);

    let comp = entity.get::<Test>();

    println!("{comp:?}");
}
