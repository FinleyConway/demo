use super::{
    asset::handle,
    asset::{Asset, Handle},
};
use serde::Deserialize;
use sola_raylib::{RaylibHandle, RaylibThread, error::Error, texture::Texture2D};
use std::{fs, io};

handle!(TextureID);

#[derive(Deserialize)]
#[serde(tag = "resource_type", rename_all = "snake_case")]
enum AssetDef {
    Texture { name: String, file_path: String },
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

    pub fn load(&mut self, raylib: &mut (RaylibHandle, RaylibThread), dir: &str) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();

            // skips directories and non json files
            if !path.is_file() || path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }

            let json = fs::read_to_string(&path)?;
            let asset: AssetDef = serde_json::from_str(&json)?;

            match asset {
                AssetDef::Texture { name, file_path } => {
                    self.load_texture(raylib, name, &file_path)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{e}")))?;
                }
            }
        }

        return Ok(());
    }

    pub fn textures(&self) -> &Asset<Texture2D, TextureID> {
        return &self.textures;
    }

    fn load_texture(
        &mut self,
        raylib: &mut (RaylibHandle, RaylibThread),
        name: String,
        path: &str,
    ) -> Result<(), Error> {
        let (handle, thread) = raylib;

        let texture = match handle.load_texture(thread, path) {
            Ok(texture) => texture,
            Err(e) => {
                return Err(e);
            }
        };

        self.textures.add(name, texture);

        return Ok(());
    }
}
