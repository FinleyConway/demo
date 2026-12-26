use super::{
    asset::handle,
    asset::{Asset, Handle, LoadAsset},
};
use sola_raylib::prelude::*;

// maybe put this into a seperate file?
handle!(TextureID);
impl LoadAsset for TextureID {
    fn load(assets: &mut AssetContext, path: &str) -> Option<Self> {
        assets.load_texture(path)
    }
}

pub struct Assets {
    textures: Asset<Texture2D, TextureID>,
}

impl Assets {
    pub fn new() -> Self {
        return Self {
            textures: Asset::default(),
        };
    }

    pub fn to_context<'a>(
        assets: &'a mut Assets,
        raylib: &'a mut (RaylibHandle, RaylibThread),
    ) -> AssetContext<'a> {
        return AssetContext {
            raylib: raylib,
            assets: assets,
        };
    }
}

pub struct AssetContext<'a> {
    pub raylib: &'a mut (RaylibHandle, RaylibThread),
    pub assets: &'a mut Assets,
}

impl<'a> AssetContext<'a> {
    pub fn load_texture(&mut self, path: &str) -> Option<TextureID> {
        let (handle, thread) = &mut self.raylib;

        let texture = match handle.load_texture(thread, path) {
            Ok(texture) => texture,
            Err(e) => {
                eprintln!("AssetContext: {e}");
                return None;
            }
        };

        return Some(self.assets.textures.add(texture));
    }
}
