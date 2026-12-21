mod cards;
mod game;
mod jokers;
mod scoring;
mod ui;

#[macroquad::main("Astro")]
async fn main() {
    ui::run().await;
}
