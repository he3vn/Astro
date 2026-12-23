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
    while dims.width > dw * 0.62 && font_size > 10 {
        font_size -= 1;
        dims = measure_text(label, Some(font), font_size, 1.0);
    }
    let press_offset = if down { 3.0 * scale } else { 0.0 };
    let tx = dx + (dw - dims.width) * 0.5;
    let ty = dy + (dh + dims.offset_y) * 0.5 + press_offset;
    let shadow_off = (font_size as f32 * 0.08).max(2.0);
    draw_text_ex(
        label,
        tx + shadow_off,
        ty + shadow_off,
        TextParams {
            font: Some(font),
            font_size,
            color: Color::from_rgba(0, 0, 0, 140),
            ..Default::default()
        },
    );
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

    let game_options_tex: Texture2D = load_texture("assets/imgb/game.png").await.unwrap();
    game_options_tex.set_filter(FilterMode::Nearest);
    let mut show_game_options = false;

    let collections: Texture2D = load_texture("assets/textures/2x/collections.png").await.unwrap();
    collections.set_filter(FilterMode::Nearest);
    let mut show_collections = false;
    let discovered_jokers: Vec<u32> = Vec::new();

    let stats_tex: Texture2D = load_texture("assets/textures/2x/stats.png").await.unwrap();
    stats_tex.set_filter(FilterMode::Nearest);
    let mut show_stats = false;
    let mut show_credits = false;
    let mut show_customize = false;
    let game1_tex: Texture2D = load_texture("assets/textures/2x/game1.png").await.unwrap();
    game1_tex.set_filter(FilterMode::Nearest);
    let mut show_blind_select = false;

    let blind_chips: Texture2D = load_texture("assets/textures/2x/BlindChips.png").await.unwrap();
    blind_chips.set_filter(FilterMode::Nearest);
    let enhancers: Texture2D = load_texture("assets/textures/2x/Enhancers.png").await.unwrap();
    enhancers.set_filter(FilterMode::Nearest);
    let chip_icons: Texture2D = load_texture("assets/textures/2x/chips.png").await.unwrap();
    chip_icons.set_filter(FilterMode::Nearest);

    let felt_vert = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
}
"#;
    let felt_frag = r#"#version 100
precision mediump float;
varying vec2 uv;
uniform float time;
uniform vec2 resolution;
void main() {
    vec2 p = (uv * resolution - 0.5 * resolution) / min(resolution.x, resolution.y);
    float d = length(p);
    float a = atan(p.y, p.x);
    float swirl = sin(d * 5.0 - time * 0.6 + sin(a * 3.0 + time * 0.35) * 1.4);
    float pattern = 0.5 + 0.5 * swirl;
    vec3 c1 = vec3(0.14, 0.36, 0.29);
    vec3 c2 = vec3(0.22, 0.52, 0.42);
    vec3 col = mix(c1, c2, smoothstep(0.15, 0.85, pattern));
    float scan = 0.96 + 0.04 * sin(uv.y * resolution.y * 1.5);
    gl_FragColor = vec4(col * scan, 1.0);
}
"#;
    let felt_mat = load_material(
        ShaderSource::Glsl {
            vertex: felt_vert,
            fragment: felt_frag,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("time", UniformType::Float1),
                UniformDesc::new("resolution", UniformType::Float2),
            ],
            ..Default::default()
        },
    )
    .unwrap();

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
        let lx = (sw - lw) * 0.5 - lw * 0.04;
        let ly = (sh * 0.72 - lh) * 0.5;
        draw_texture_ex(
            &astrologo,
            lx,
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
        let cx = lx + (lw - cw) * 0.5 - cw * 0.08;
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
        let btn_scale = ((bar_w * 0.90) / raw_btns_w).min((bar_h * 0.78) / play_btn.height());
        let gap = (bar_w * 0.94 - raw_btns_w * btn_scale) / 3.0;
        let total_btns_w = raw_btns_w * btn_scale + gap * 3.0;
        let mut bx = (sw - total_btns_w) * 0.5;
        let by = bar_y + (bar_h - play_btn.height() * btn_scale) * 0.5;

        if draw_button(&play_btn, &play_btn_p, &font, "PLAY", bx, by, btn_scale) {
            play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            show_blind_select = true;
            show_options = false;
            show_collections = false;
        }
        bx += play_btn.width() * btn_scale + gap;

        if draw_button(&opts_btn, &opts_btn_p, &font, "OPTIONS", bx, by, btn_scale) {
            play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            show_options = !show_options;
            if !show_options {
                show_game_options = false;
            }
            show_collections = false;
        }
        bx += opts_btn.width() * btn_scale + gap;

        if draw_button(&exit_btn, &exit_btn_p, &font, "EXIT", bx, by, btn_scale) {
            play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            break;
        }
        bx += exit_btn.width() * btn_scale + gap;

        if draw_button(&coll_btn, &coll_btn_p, &font, "COLLECTION", bx, by, btn_scale) {
            play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
            show_collections = !show_collections;
            show_options = false;
            show_game_options = false;
        }

        if show_collections {
            draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 140));
            let cx = (sw - collections.width()) * 0.5;
            let cy = (sh - collections.height()) * 0.5;
            let cw = collections.width();
            let ch = collections.height();
            draw_texture(&collections, cx, cy, WHITE);

            let btn_red = Color::from_rgba(255, 76, 64, 255);
            let joker_count = discovered_jokers.len();
            let count_text = format!("{joker_count} / 150");
            draw_rectangle(cx + cw * 0.16, cy + ch * 0.15, cw * 0.20, ch * 0.045, btn_red);
            let dims = measure_text(&count_text, Some(&font), 22, 1.0);
            draw_text_ex(
                &count_text,
                cx + cw * 0.26 - dims.width * 0.5,
                cy + ch * 0.185,
                TextParams {
                    font: Some(&font),
                    font_size: 22,
                    color: WHITE,
                    ..Default::default()
                },
            );

            for (rx, ry, rw, rh) in [
                (0.05, 0.07, 0.43, 0.15),
                (0.05, 0.24, 0.43, 0.08),
                (0.05, 0.34, 0.43, 0.09),
                (0.11, 0.48, 0.35, 0.09),
                (0.11, 0.59, 0.35, 0.09),
                (0.11, 0.70, 0.35, 0.09),
                (0.52, 0.07, 0.43, 0.09),
                (0.52, 0.18, 0.43, 0.09),
                (0.52, 0.29, 0.43, 0.09),
                (0.52, 0.40, 0.43, 0.09),
                (0.52, 0.51, 0.43, 0.09),
                (0.52, 0.62, 0.43, 0.19),
            ] {
                if clicked_rect(cx + cw * rx, cy + ch * ry, cw * rw, ch * rh) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                }
            }

            if clicked_rect(cx + cw * 0.02, cy + ch * 0.86, cw * 0.96, ch * 0.10) {
                play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                show_collections = false;
            }
        }

        if show_options {
            draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 140));
            let ox = (sw - options2.width()) * 0.5;
            let oy = (sh - options2.height()) * 0.5;
            let ow = options2.width();
            let oh = options2.height();

            if !show_game_options && !show_stats && !show_credits && !show_customize {
                draw_texture(&options2, ox, oy, WHITE);

                if clicked_rect(ox + ow * 0.16, oy + oh * 0.06, ow * 0.68, oh * 0.16) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                    show_game_options = true;
                }
                if clicked_rect(ox + ow * 0.16, oy + oh * 0.25, ow * 0.68, oh * 0.16) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                    show_stats = true;
                }
                if clicked_rect(ox + ow * 0.16, oy + oh * 0.44, ow * 0.68, oh * 0.16) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                    show_customize = true;
                }
                if clicked_rect(ox + ow * 0.16, oy + oh * 0.63, ow * 0.68, oh * 0.16) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                    show_credits = true;
                }
                if clicked_rect(ox + ow * 0.02, oy + oh * 0.85, ow * 0.96, oh * 0.12) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                    show_options = false;
                    show_game_options = false;
                }
            } else if show_stats {
                let sx = (sw - stats_tex.width()) * 0.5;
                let sy = (sh - stats_tex.height()) * 0.5;
                let stw = stats_tex.width();
                let sth = stats_tex.height();
                draw_texture(&stats_tex, sx, sy, WHITE);

                if clicked_rect(sx + stw * 0.02, sy + sth * 0.87, stw * 0.96, sth * 0.10) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                    show_stats = false;
                }
            } else if show_credits {
                let pw = 520.0;
                let ph = 260.0;
                let px = (sw - pw) * 0.5;
                let py = (sh - ph) * 0.5;
                draw_rectangle(px, py, pw, ph, Color::from_rgba(45, 58, 66, 250));
                draw_rectangle_lines(px, py, pw, ph, 4.0, Color::from_rgba(92, 112, 122, 255));

                let line1 = "Original game by LocalThunk";
                let line2 = "Rebuilt by Bastion";
                let d1 = measure_text(line1, Some(&font), 30, 1.0);
                let d2 = measure_text(line2, Some(&font), 30, 1.0);
                draw_text_ex(line1, px + (pw - d1.width) * 0.5, py + 88.0, TextParams {
                    font: Some(&font),
                    font_size: 30,
                    color: WHITE,
                    ..Default::default()
                });
                draw_text_ex(line2, px + (pw - d2.width) * 0.5, py + 132.0, TextParams {
                    font: Some(&font),
                    font_size: 30,
                    color: WHITE,
                    ..Default::default()
                });

                let bx = px + 16.0;
                let by = py + ph - 58.0;
                let bw = pw - 32.0;
                let bh = 42.0;
                draw_rectangle(bx, by, bw, bh, Color::from_rgba(255, 162, 0, 255));
                let bd = measure_text("Back", Some(&font), 28, 1.0);
                draw_text_ex("Back", bx + (bw - bd.width) * 0.5, by + (bh + bd.offset_y) * 0.5, TextParams {
                    font: Some(&font),
                    font_size: 28,
                    color: WHITE,
                    ..Default::default()
                });
                if clicked_rect(bx, by, bw, bh) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                    show_credits = false;
                }
            } else if show_customize {
                let pw = 420.0;
                let ph = 220.0;
                let px = (sw - pw) * 0.5;
                let py = (sh - ph) * 0.5;
                draw_rectangle(px, py, pw, ph, Color::from_rgba(45, 58, 66, 250));
                draw_rectangle_lines(px, py, pw, ph, 4.0, Color::from_rgba(92, 112, 122, 255));

                let line = "Coming soon";
                let d = measure_text(line, Some(&font), 34, 1.0);
                draw_text_ex(line, px + (pw - d.width) * 0.5, py + 95.0, TextParams {
                    font: Some(&font),
                    font_size: 34,
                    color: WHITE,
                    ..Default::default()
                });

                let bx = px + 16.0;
                let by = py + ph - 58.0;
                let bw = pw - 32.0;
                let bh = 42.0;
                draw_rectangle(bx, by, bw, bh, Color::from_rgba(255, 162, 0, 255));
                let bd = measure_text("Back", Some(&font), 28, 1.0);
                draw_text_ex("Back", bx + (bw - bd.width) * 0.5, by + (bh + bd.offset_y) * 0.5, TextParams {
                    font: Some(&font),
                    font_size: 28,
                    color: WHITE,
                    ..Default::default()
                });
                if clicked_rect(bx, by, bw, bh) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                    show_customize = false;
                }
            } else {
                let gx = (sw - game_options_tex.width()) * 0.5;
                let gy = (sh - game_options_tex.height()) * 0.5;
                draw_texture(&game_options_tex, gx, gy, WHITE);

                // Adjust these ratios to match the Back button on game.png
                let gw = game_options_tex.width();
                let gh = game_options_tex.height();
                if clicked_rect(gx + gw * 0.02, gy + gh * 0.85, gw * 0.96, gh * 0.12) {
                    play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                    show_game_options = false;
                }
            }
        }

        if show_blind_select {
            felt_mat.set_uniform("time", get_time() as f32);
            felt_mat.set_uniform("resolution", vec2(sw, sh));
            gl_use_material(&felt_mat);
            draw_rectangle(0.0, 0.0, sw, sh, WHITE);
            gl_use_default_material();

            if is_key_pressed(KeyCode::Escape) {
                play_sound(&click_sfx, PlaySoundParams { looped: false, volume: 0.8 });
                show_blind_select = false;
            }
        }

        next_frame().await;
    }
}