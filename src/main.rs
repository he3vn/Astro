mod cards;
mod game;
mod jokers;
mod scoring;
mod ui;

use macroquad::prelude::Conf;

fn window_conf() -> Conf {
    Conf {
        window_title: "Astro".to_owned(),
        fullscreen: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    ui::run().await;
}
