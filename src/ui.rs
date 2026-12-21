//Yh so im going to make thebalatro ui all assets in here good luck soldier
use macroquad::prelude::*;

fn draw_button(
    normal: &Texture2D,
    pressed: &Texture2D,
    x: f32,
    y: f32,
    scale: f32,
) -> bool {
    let w = normal.width() * scale;
    let h = normal.height() * scale;
    let (mx, my) = mouse_position();
    let hovered = mx >= x && mx <= x + w && my >= y && my <= y + h;
    let down = hovered && is_mouse_button_down(MouseButton::Left);
    let tex = if down { pressed } else { normal };
    draw_texture_ex(
        tex,
        x,
        y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            ..Default::default()
        },
    );
    hovered && is_mouse_button_released(MouseButton::Left)
}

pub async fn run() {
    let astrologo: Texture2D = load_texture("assets/textures/2x/astro.png").await.unwrap();
    let ace_spades: Texture2D =
        load_texture("balatro-r/All Balatro cards/Standard cards/Ace/Ace_of_Spades.png")
            .await
            .unwrap();
    ace_spades.set_filter(FilterMode::Nearest);
    let bg_sheet: Texture2D = load_texture("assets/textures/2x/bgastro_sheet.png")
        .await
        .unwrap();

    let bar: Texture2D = load_texture("balatro-r/UI/Bar.png").await.unwrap();
    let play_btn: Texture2D = load_texture("balatro-r/UI/Play button.png").await.unwrap();
    let play_btn_p: Texture2D = load_texture("balatro-r/UI/Play button_P.png").await.unwrap();
    let opts_btn: Texture2D = load_texture("balatro-r/UI/Options button.png").await.unwrap();
    let opts_btn_p: Texture2D = load_texture("balatro-r/UI/Options button_P.png").await.unwrap();
    let exit_btn: Texture2D = load_texture("balatro-r/UI/Exit button.png").await.unwrap();
    let exit_btn_p: Texture2D = load_texture("balatro-r/UI/Exit button_P.png").await.unwrap();
    let coll_btn: Texture2D = load_texture("balatro-r/UI/Collection button.png").await.unwrap();
    let coll_btn_p: Texture2D = load_texture("balatro-r/UI/Collection button_P.png")
        .await
        .unwrap();

    for tex in [
        &bar,
        &play_btn,
        &play_btn_p,
        &opts_btn,
        &opts_btn_p,
        &exit_btn,
        &exit_btn_p,
        &coll_btn,
        &coll_btn_p,
    ] {
        tex.set_filter(FilterMode::Nearest);
    }

    let cols = 10;
    let total_frames = 100;
    let frame_w = 384.0;
    let frame_h = 216.0;
    let frame_delay = 1.0 / 24.0;
    let mut timer = 0.0;
    let mut frame_idx: i32 = 0;
    let mut dir: i32 = 1;

    loop {
        timer += get_frame_time();
        if timer >= frame_delay {
            timer -= frame_delay;
            frame_idx += dir;
            if frame_idx >= total_frames - 1 {
                frame_idx = total_frames - 1;
                dir = -1;
            } else if frame_idx <= 0 {
                frame_idx = 0;
                dir = 1;
            }
        }

        let col = (frame_idx % cols) as f32;
        let row = (frame_idx / cols) as f32;

        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / frame_w).max(sh / frame_h);
        let dw = frame_w * scale;
        let dh = frame_h * scale;
        let dx = (sw - dw) * 0.5;
        let dy = (sh - dh) * 0.5;

        clear_background(BLACK);
        draw_texture_ex(
            &bg_sheet,
            dx,
            dy,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(col * frame_w, row * frame_h, frame_w, frame_h)),
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );

        let logo_scale = (sw * 0.68 / astrologo.width()).min(sh * 0.82 / astrologo.height());
        let lw = astrologo.width() * logo_scale;
        let lh = astrologo.height() * logo_scale;
        let ly = (sh * 0.72 - lh) * 0.5;
        draw_texture_ex(
            &astrologo,
            (sw - lw) * 0.5,
            ly,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(lw, lh)),
                ..Default::default()
            },
        );

        let cw = lh * 0.32 * (ace_spades.width() / ace_spades.height());
        let ch = lh * 0.32;
        let t = get_time() as f32;
        let cx = (sw - cw) * 0.5 - cw * 0.04;
        let cy = ly + (lh - ch) * 0.5 + (t * 2.0).sin() * 6.0;
        draw_texture_ex(
            &ace_spades,
            cx,
            cy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(cw, ch)),
                rotation: (t * 1.3).sin() * 0.04,
                ..Default::default()
            },
        );

        let bar_w = sw * 0.60;
        let ui_scale = bar_w / bar.width();
        let bar_h = bar.height() * ui_scale;
        let bar_x = (sw - bar_w) * 0.5;
        let bar_y = sh - bar_h - sh * 0.04;

        draw_texture_ex(
            &bar,
            bar_x,
            bar_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(bar_w, bar_h)),
                ..Default::default()
            },
        );

        let raw_btns_w =
            play_btn.width() + opts_btn.width() + exit_btn.width() + coll_btn.width();
        let btn_scale = ((bar_w * 0.94) / raw_btns_w).min((bar_h * 0.80) / play_btn.height());
        let gap = (bar_w * 0.96 - raw_btns_w * btn_scale) / 3.0;
        let total_btns_w = raw_btns_w * btn_scale + gap * 3.0;
        let mut bx = (sw - total_btns_w) * 0.5;
        let by = bar_y + (bar_h - play_btn.height() * btn_scale) * 0.5;

        let _play_clicked = draw_button(&play_btn, &play_btn_p, bx, by, btn_scale);
        bx += play_btn.width() * btn_scale + gap;

        let _opts_clicked = draw_button(&opts_btn, &opts_btn_p, bx, by, btn_scale);
        bx += opts_btn.width() * btn_scale + gap;

        if draw_button(&exit_btn, &exit_btn_p, bx, by, btn_scale) {
            break;
        }
        bx += exit_btn.width() * btn_scale + gap;

        let _coll_clicked = draw_button(&coll_btn, &coll_btn_p, bx, by, btn_scale);

        next_frame().await;
    }
}
