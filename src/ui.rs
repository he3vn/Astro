use std::iter::Filter;

use macroquad::audio::{load_sound, play_sound, PlaySoundParams};
use macroquad::prelude::*;

fn draw_button(
    normal: &Texture2D,
    pressed: &Texture2D,
    font: &Font,
    label: &str,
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

    let hover_scale = if hovered && !down { 1.05 } else { 1.0 };
    let dw = w * hover_scale;
    let dh = h * hover_scale;
    let dx = x - (dw - w) * 0.5;
    let dy = y - (dh - h) * 0.5;

    draw_texture_ex(
        tex,
        dx,
        dy,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(dw, dh)),
            ..Default::default()
        },
    );

    if hovered && !down {
        draw_rectangle(dx, dy, dw, dh, Color::from_rgba(255, 255, 255, 35));
    }

    let mut font_size = (dh * 0.34).round() as u16;
    let mut dims = measure_text(label, Some(font), font_size, 1.0);
    while dims.width > dw * 0.58 && font_size > 10 {
        font_size -= 1;
        dims = measure_text(label, Some(font), font_size, 1.0);
    }
    let press_offset = if down { 3.0 * scale } else { 0.0 };
    let tx = dx + (dw - dims.width) * 0.5;
    let ty = dy + (dh + dims.offset_y) * 0.5 + press_offset;
    draw_text_ex(
        label,
        tx,
        ty,
        TextParams {
            font: Some(font),
            font_size,
            color: WHITE,
            ..Default::default()
        },
    );

    hovered && is_mouse_button_released(MouseButton::Left)
}

fn clicked_rect(x: f32, y: f32, w: f32, h: f32) -> bool {
    let (mx, my) = mouse_position();
    let hovered = mx >= x && mx <= x + w && my >= y && my <= y + h;
    if hovered {
        draw_rectangle(x, y, w, h, Color::from_rgba(200, 200, 200, 45));
    }
    hovered && is_mouse_button_released(MouseButton::Left)
}

pub async fn run() {
    let click_sfx = load_sound("assets/sounds/button.ogg").await.unwrap();
    let music = load_sound("assets/sounds/music1.ogg").await.unwrap();
    let mut music_started = false;
    let font = load_ttf_font("assets/fonts/m6x11plus.ttf").await.unwrap();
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

    let options2: Texture2D = load_texture("assets/textures/2x/options.png").await.unwrap();
    options2.set_filter(FilterMode::Nearest);
    let mut show_options = false;

    let cols = 10;
    let total_frames = 100;
    let frame_w = 384.0;
    let frame_h = 216.0;
    let frame_delay = 1.0 / 24.0;
    let mut timer = 0.0;
    let mut frame_idx: i32 = 0;
    let mut dir: i32 = 1;

    loop {
        if !music_started {
            play_sound(
                &music,
                PlaySoundParams {
                    looped: true,
                    volume: 0.6,
                },
            );
            music_started = true;
        }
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

        if draw_button(&play_btn, &play_btn_p, &font, "PLAY", bx, by, btn_scale) {
            play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
        }
        bx += play_btn.width() * btn_scale + gap;

        if draw_button(&opts_btn, &opts_btn_p, &font, "OPTIONS", bx, by, btn_scale) {
            play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            show_options = !show_options;
        }
        bx += opts_btn.width() * btn_scale + gap;

        if draw_button(&exit_btn, &exit_btn_p, &font, "EXIT", bx, by, btn_scale) {
            play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            break;
        }
        bx += exit_btn.width() * btn_scale + gap;

        if draw_button(&coll_btn, &coll_btn_p, &font, "COLLECTION", bx, by, btn_scale) {
            play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
        }

        if show_options {
            let ox = (sw - options2.width()) * 0.5;
            let oy = (sh - options2.height()) * 0.5;
            let ow = options2.width();
            let oh = options2.height();
            draw_texture(&options2, ox, oy, WHITE);

            if clicked_rect(ox + ow * 0.16, oy + oh * 0.06, ow * 0.68, oh * 0.16) {
                play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            }
            if clicked_rect(ox + ow * 0.16, oy + oh * 0.25, ow * 0.68, oh * 0.16) {
                play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            }
            if clicked_rect(ox + ow * 0.16, oy + oh * 0.44, ow * 0.68, oh * 0.16) {
                play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            }
            if clicked_rect(ox + ow * 0.16, oy + oh * 0.63, ow * 0.68, oh * 0.16) {
                play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            }
            if clicked_rect(ox + ow * 0.02, oy + oh * 0.85, ow * 0.96, oh * 0.12) {
                play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                show_options = false;
            }
        }

        next_frame().await;
    }
}
