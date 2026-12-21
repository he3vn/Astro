
//Yh so im going to make thebalatro ui all assets in here good luck soldier
use macroquad::prelude::*;

pub async fn run() {
    let texture:Texture2D=load_texture("assets/textures/2x/astro.png").await.unwrap();
    loop {
        clear_background(LIGHTGRAY);
        draw_text("Astro UI", 40.0, 60.0, 40.0, WHITE);
        draw_texture(&texture, 300., 10., WHITE);
        next_frame().await;
    }
}
