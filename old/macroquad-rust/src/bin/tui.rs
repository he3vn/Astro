use std::io::{self, BufRead, Write};

use astro::WebGame;

fn main() {
    let seed: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);

    let mut game = WebGame::new(seed);

    let stdout = io::stdout();
    let mut out = stdout.lock();
    let stdin = io::stdin();
    let mut input = stdin.lock();

    let _ = write!(out, "{}\r\n", game.render());
    let _ = out.flush();

    while !game.is_over() {
        let _ = write!(out, "\r\n> ");
        let _ = out.flush();

        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }

        let text = game.step(line.trim());
        let _ = write!(out, "\x1b[2J\x1b[H{}\r\n", text);
        let _ = out.flush();
    }
}
