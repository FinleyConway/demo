use crate::engine::resources::{AssetContext, TextureID};
use bevy_reflect::serde::ReflectDeserializerProcessor;
use bevy_reflect::{PartialReflect, TypeRegistration, TypeRegistry};
use serde::{Deserialize, Deserializer, de::Error};
use std::any::TypeId;

pub struct AssetProcessor<'a, 'w> {
    pub assets: &'a mut AssetContext<'w>,
}

impl ReflectDeserializerProcessor for AssetProcessor<'_, '_> {
    fn try_deserialize<'de, D: Deserializer<'de>>(
        &mut self,
        registration: &TypeRegistration,
        _registry: &TypeRegistry,
        deserializer: D,
    ) -> Result<Result<Box<dyn PartialReflect>, D>, D::Error> {
        if registration.type_id() != TypeId::of::<TextureID>() {
            return Ok(Err(deserializer)); 
        }

        let path = String::deserialize(deserializer)?;
        let id = self
            .assets
            .load_texture(&path)
            .ok_or_else(|| D::Error::custom(format!("couldn't load {path}")))?;

        Ok(Ok(Box::new(id)))
    }
}
