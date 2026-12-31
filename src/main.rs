pub mod board;
pub mod cuckoo;
pub mod common;
pub mod engine;
pub mod position;
pub mod score;
pub mod tools;
pub mod uci;
pub mod util;
pub mod search;

fn main() {
    engine::Engine::new().run();
}