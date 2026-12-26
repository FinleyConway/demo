use super::AssetContext;
use bevy_reflect::PartialReflect;
use std::marker::PhantomData;

pub trait Handle: Copy {
    fn new(index: usize) -> Self;
    fn index(self) -> usize;
}

pub trait LoadAsset: PartialReflect + Sized {
    fn load(assets: &mut AssetContext, path: &str) -> Option<Self>;
}

pub struct Asset<T, H: Handle> {
    items: Vec<T>,
    handle: PhantomData<H>,
}

impl<T, H: Handle> Asset<T, H> {
    pub fn add(&mut self, item: T) -> H {
        let handle = H::new(self.items.len());
        self.items.push(item);

        return handle;
    }

    pub fn get(&self, handle: H) -> Option<&T> {
        return self.items.get(handle.index());
    }
}

impl<T, H: Handle> Default for Asset<T, H> {
    fn default() -> Self {
        return Self {
            items: Vec::new(),
            handle: PhantomData,
        };
    }
}

#[macro_export]
macro_rules! handle {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, ::bevy_reflect::Reflect)]
        pub struct $name(usize);

        impl Handle for $name {
            fn new(index: usize) -> Self {
                return Self(index);
            }

            fn index(self) -> usize {
                return self.0;
            }
        }
    };
}
pub use handle;
