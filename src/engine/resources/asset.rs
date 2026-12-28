use std::{collections::HashMap, marker::PhantomData};

pub trait Handle: Copy {
    fn new(index: usize) -> Self;
    fn index(self) -> usize;
}

pub struct Asset<T, H: Handle> {
    items: Vec<T>,
    lookup: HashMap<String, H>,
    handle: PhantomData<H>,
}

impl<T, H: Handle> Asset<T, H> {
    pub fn add(&mut self, item_name: String, item: T) {
        let handle = H::new(self.items.len());
        self.items.push(item);
        self.lookup.insert(item_name, handle);
    }

    pub fn get(&self, handle: H) -> Option<&T> {
        return self.items.get(handle.index());
    }

    pub fn handle_by_name(&self, name: &str) -> Option<H> {
        return self.lookup.get(name).cloned();
    }
}

impl<T, H: Handle> Default for Asset<T, H> {
    fn default() -> Self {
        return Self {
            items: Vec::new(),
            lookup: HashMap::new(),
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
