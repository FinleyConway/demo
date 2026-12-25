use sola_raylib::prelude::*;

pub struct World {
    pub(super) raylib: (RaylibHandle, RaylibThread),
}

impl World {
    pub fn new(window_width: i32, window_height: i32, title: &str) -> Self {
        let (rl, thread) = sola_raylib::init()
            .size(window_width, window_height)
            .title(title)
            .build();

        return Self {
            raylib: (rl, thread),
        };
    }
}
