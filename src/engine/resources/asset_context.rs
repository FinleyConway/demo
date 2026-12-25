use super::assets::{Assets, Handle, handle};
use crate::engine::World;
use sola_raylib::prelude::*;

handle!(TextureID);

pub struct AssetContext<'a> {
    world: &'a mut World,
    textures: Assets<Texture2D, TextureID>,
}

impl<'a> AssetContext<'a> {
    pub fn new(world: &'a mut World) -> Self {
        return Self {
            world: world,
            textures: Assets::default(),
        };
    }

    pub fn load_texture(&mut self, path: &str) -> Option<TextureID> {
        let (handle, thread) = &mut self.world.raylib;

        let texture = match handle.load_texture(thread, path) {
            Ok(texture) => texture,
            Err(e) => {
                eprintln!("AssetContext: {e}");
                return None;
            }
        };

        return Some(self.textures.add(texture));
    }
}
