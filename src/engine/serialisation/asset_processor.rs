use crate::engine::resources::{Assets, TextureID};
use bevy_reflect::serde::ReflectDeserializerProcessor;
use bevy_reflect::{PartialReflect, TypeRegistration, TypeRegistry};
use serde::{Deserialize, Deserializer, de::Error};
use std::any::TypeId;

pub struct AssetProcessor<'a> {
    pub assets: &'a Assets,
}

impl AssetProcessor<'_> {
    fn lookup<'de, H, D>(
        deserializer: D,
        find: impl FnOnce(&str) -> Option<H>,
    ) -> Result<Result<Box<dyn PartialReflect>, D>, D::Error>
    where
        H: PartialReflect,
        D: Deserializer<'de>,
    {
        let name = String::deserialize(deserializer)?;
        let handle = find(&name).ok_or_else(|| {
            D::Error::custom(format!("unknown {}: {name}", std::any::type_name::<H>()))
        })?;

        return Ok(Ok(Box::new(handle)));
    }
}

impl ReflectDeserializerProcessor for AssetProcessor<'_> {
    fn try_deserialize<'de, D: Deserializer<'de>>(
        &mut self,
        registration: &TypeRegistration,
        _: &TypeRegistry,
        deserializer: D,
    ) -> Result<Result<Box<dyn PartialReflect>, D>, D::Error> {
        let id = registration.type_id();
        let assets = self.assets;

        if id == TypeId::of::<TextureID>() {
            return Self::lookup(deserializer, |name| assets.textures().handle_by_name(name));
        } else {
            return Ok(Err(deserializer)); // not an asset
        }
    }
}
