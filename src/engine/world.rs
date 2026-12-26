use crate::engine::{resources::Assets, serialisation::EntityLoader};
use bevy_ecs::world;
use bevy_reflect::GetTypeRegistration;
use sola_raylib::prelude::*;
use std::{io, path::Path};

pub struct World {
    pub(super) raylib: (RaylibHandle, RaylibThread),
    pub(super) registry: world::World,
    pub(super) assets: Assets,
    entity_loader: EntityLoader,
}

impl World {
    pub fn new(
        window_width: i32,
        window_height: i32,
        title: &str,
        log_level: Option<TraceLogLevel>,
    ) -> Self {
        let mut builder = sola_raylib::init();
        builder.size(window_width, window_height).title(title);

        if let Some(level) = log_level {
            builder.log_level(level);
        }

        let (rl, thread) = builder.build();

        return Self {
            raylib: (rl, thread),
            registry: world::World::new(),
            assets: Assets::new(),
            entity_loader: EntityLoader::new(),
        };
    }

    pub fn registry(&mut self) -> &mut world::World {
        return &mut self.registry;
    }

    pub fn reflect_component<T: GetTypeRegistration>(&mut self) {
        self.entity_loader.register::<T>();
    }

    pub fn load(&mut self, entity_path: &str) -> io::Result<()> {
        let path = Path::new(entity_path);
        let mut asset_context = Assets::to_context(&mut self.assets, &mut self.raylib);

        return self
            .entity_loader
            .load(&mut self.registry, &mut asset_context, &path);
    }
}
