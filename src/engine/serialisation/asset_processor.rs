use crate::engine::resources::{AssetContext, LoadAsset, TextureID};
use bevy_reflect::serde::ReflectDeserializerProcessor;
use bevy_reflect::{PartialReflect, TypeRegistration, TypeRegistry};
use serde::{Deserialize, Deserializer, de::Error};
use std::any::TypeId;

pub struct AssetProcessor<'a, 'w> {
    pub assets: &'a mut AssetContext<'w>,
}

impl AssetProcessor<'_, '_> {
    fn load<'de, T: LoadAsset, D: Deserializer<'de>>(
        &mut self,
        deserializer: D,
    ) -> Result<Result<Box<dyn PartialReflect>, D>, D::Error> {
        let path = String::deserialize(deserializer)?;
        let id = T::load(self.assets, &path)
            .ok_or_else(|| D::Error::custom(format!("couldn't load {path}")))?;

        Ok(Ok(Box::new(id)))
    }
}

impl ReflectDeserializerProcessor for AssetProcessor<'_, '_> {
    fn try_deserialize<'de, D: Deserializer<'de>>(
        &mut self,
        registration: &TypeRegistration,
        _registry: &TypeRegistry,
        deserializer: D,
    ) -> Result<Result<Box<dyn PartialReflect>, D>, D::Error> {
        let id = registration.type_id();

        if id == TypeId::of::<TextureID>() {
            self.load::<TextureID, D>(deserializer)
        } else {
            Ok(Err(deserializer)) // not an asset
        }
    }
}
