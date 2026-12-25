mod engine;

use engine::World;
use engine::resources::{AssetContext, TextureID};

fn main() {
    let mut world = World::new(640, 480, "Demo");
    let mut resource = AssetContext::new(&mut world);
    
    let duck: TextureID = match resource.load_texture("/var/home/finley/Desktop/Duck.png") {
        Some(asset) => asset,
        None => return,
    };

    println!("{duck:?}");
}
