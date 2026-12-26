use super::asset_processor::AssetProcessor;
use crate::engine::resources::AssetContext;
use bevy_ecs::{reflect::ReflectComponent, world::World};
use bevy_reflect::{GetTypeRegistration, TypeRegistry, serde::TypedReflectDeserializer};
use serde::de::DeserializeSeed;
use std::{fs, io, path::Path};

pub struct EntityLoader {
    type_registry: TypeRegistry,
}

type EntityDef = serde_json::Map<String, serde_json::Value>;

impl EntityLoader {
    pub fn new() -> Self {
        return Self {
            type_registry: TypeRegistry::default(),
        };
    }

    pub fn register<T: GetTypeRegistration>(&mut self) {
        self.type_registry.register::<T>();
    }

    pub fn load(
        &mut self,
        registry: &mut World,
        assets: &mut AssetContext,
        dir: &Path,
    ) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();

            // skips directories and non json files
            if !path.is_file() || path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }

            let json = fs::read_to_string(&path)?;
            let entities: Vec<EntityDef> = serde_json::from_str(&json)?;

            for components in entities {
                self.spawn(registry, assets, components)?;
            }
        }

        return Ok(());
    }

    fn spawn(
        &mut self,
        registry: &mut World,
        assets: &mut AssetContext,
        components: EntityDef,
    ) -> io::Result<()> {
        let mut entity = registry.spawn_empty();

        for (name, data) in components {
            let Some(registration) = self.type_registry.get_with_short_type_path(&name) else {
                eprintln!("unknown or ambiguous component: {name}");
                continue;
            };
            let Some(reflect_component) = registration.data::<ReflectComponent>() else {
                eprintln!("not a component: {name}");
                continue;
            };

            let mut processor = AssetProcessor { assets };
            let value = TypedReflectDeserializer::with_processor(
                registration,
                &self.type_registry,
                &mut processor,
            )
            .deserialize(data)?;

            reflect_component.insert(&mut entity, value.as_ref(), &self.type_registry);
        }

        return Ok(());
    }
}
