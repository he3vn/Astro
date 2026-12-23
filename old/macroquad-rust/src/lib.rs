pub mod cards;
pub mod game;
pub mod jokers;
pub mod scoring;

use std::collections::VecDeque;
use std::fmt::Write as _;
use wasm_bindgen::prelude::*;

use game::{GameState, Phase, PlayerAction};

#[wasm_bindgen]
pub struct WebGame {
    state: GameState,
    history: VecDeque<String>,
}

#[wasm_bindgen]
impl WebGame {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32) -> Self {
        Self {
            state: GameState::new(seed as u64),
            history: VecDeque::new(),
        }
    }

    pub fn render(&self) -> String {
        render_hud(&self.state, &self.history)
    }

    pub fn is_over(&self) -> bool {
        matches!(self.state.phase, Phase::Victory | Phase::GameOver)
    }

    pub fn step(&mut self, input: &str) -> String {
        let parts: Vec<&str> = input.trim().split_whitespace().collect();
        if parts.is_empty() {
            return self.render();
        }
        let mut extra = String::new();
        match parts[0].to_lowercase().as_str() {
            "h" | "help" => {
                extra.push_str(&render_help());
            }
            "clear" | "c" => {
                for i in 0..self.state.selected.len() {
                    if self.state.selected[i] {
                        self.state.apply(PlayerAction::ToggleSelect(i));
                    }
                }
                self.state.status_message = String::from("Cleared selection.");
                push_history(&mut self.history, self.state.status_message.clone());
            }
            "play" | "p" => {
                if parts.len() > 1 {
                    for i in 0..self.state.selected.len() {
                        if self.state.selected[i] {
                            self.state.apply(PlayerAction::ToggleSelect(i));
                        }
                    }
                    for token in &parts[1..] {
                        if let Ok(idx) = token.parse::<usize>() {
                            self.state.apply(PlayerAction::ToggleSelect(idx));
                        }
                    }
                }
                self.state.apply(PlayerAction::PlaySelected);
                push_history(&mut self.history, self.state.status_message.clone());
            }
            "discard" | "d" => {
                if parts.len() > 1 {
                    for i in 0..self.state.selected.len() {
                        if self.state.selected[i] {
                            self.state.apply(PlayerAction::ToggleSelect(i));
                        }
                    }
                    for token in &parts[1..] {
                        if let Ok(idx) = token.parse::<usize>() {
                            self.state.apply(PlayerAction::ToggleSelect(idx));
                        }
                    }
                }
                self.state.apply(PlayerAction::DiscardSelected);
                push_history(&mut self.history, self.state.status_message.clone());
            }
            "sort" | "s" => {
                self.state.apply(PlayerAction::SortHand);
                push_history(&mut self.history, self.state.status_message.clone());
            }
            "sell" => {
                if let Some(slot) = parts.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    self.state.apply(PlayerAction::SellJoker(slot));
                    push_history(&mut self.history, self.state.status_message.clone());
                } else {
                    let _ = writeln!(extra, "Usage: sell <slot>");
                }
            }
            "reroll" | "r" => {
                self.state.apply(PlayerAction::RerollShop);
                push_history(&mut self.history, self.state.status_message.clone());
            }
            "next" | "n" => {
                self.state.apply(PlayerAction::NextBlind);
                push_history(&mut self.history, self.state.status_message.clone());
            }
            "buy" | "b" => {
                if let Some(slot) = parts.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    self.state.apply(PlayerAction::BuyShopJoker(slot));
                    push_history(&mut self.history, self.state.status_message.clone());
                } else {
                    let _ = writeln!(extra, "Usage: buy <slot>");
                }
            }
            _ => {
                for token in &parts {
                    if let Ok(idx) = token.parse::<usize>() {
                        self.state.apply(PlayerAction::ToggleSelect(idx));
                    } else {
                        let _ = writeln!(extra, "Unknown token: {token}");
                    }
                }
            }
        }
        format!("{extra}{}", self.render())
    }
}

fn push_history(history: &mut VecDeque<String>, line: String) {
    if history.len() >= 5 {
        history.pop_front();
    }
    history.push_back(line);
}

fn format_rank(rank: u8) -> &'static str {
    match rank {
        14 => "A",
        13 => "K",
        12 => "Q",
        11 => "J",
        10 => "10",
        9 => "9",
        8 => "8",
        7 => "7",
        6 => "6",
        5 => "5",
        4 => "4",
        3 => "3",
        2 => "2",
        _ => "?",
    }
}

fn format_suit(suit: cards::Suit) -> (&'static str, &'static str) {
    match suit {
        cards::Suit::Spades => ("♠", "\x1b[97m"),
        cards::Suit::Hearts => ("♥", "\x1b[91m"),
        cards::Suit::Diamonds => ("♦", "\x1b[91m"),
        cards::Suit::Clubs => ("♣", "\x1b[96m"),
    }
}

fn render_help() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Commands:");
    let _ = writeln!(out, "  0..7 (one or more)  Select/deselect cards");
    let _ = writeln!(out, "  clear / c           Deselect all cards");
    let _ = writeln!(out, "  play [idx...] / p   Play selected cards");
    let _ = writeln!(out, "  discard [idx...] / d Discard selected cards");
    let _ = writeln!(out, "  sort / s            Sort hand by rank");
    let _ = writeln!(out, "  buy <slot> / b      Buy a joker from that slot");
    let _ = writeln!(out, "  sell <slot>         Sell one of your jokers");
    let _ = writeln!(out, "  reroll / r          Reroll shop ($2)");
    let _ = writeln!(out, "  next / n            Advance to next blind");
    out
}

fn render_hud(state: &GameState, history: &VecDeque<String>) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "\n\x1b[90m━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\x1b[0m");
    let _ = writeln!(
        out,
        "\x1b[1;36mAnte {}\x1b[0m - \x1b[1m{}\x1b[0m  |  Score: \x1b[1;33m{}\x1b[0m / \x1b[1;37m{}\x1b[0m",
        state.ante,
        state.blind_name(),
        state.current_score,
        state.target_score
    );
    let _ = writeln!(
        out,
        "\x1b[1;34mHands: {}\x1b[0m  |  \x1b[1;31mDiscards: {}\x1b[0m  |  \x1b[1;33mCash: ${}\x1b[0m  |  \x1b[90mDeck: {}\x1b[0m",
        state.hands_left,
        state.discards_left,
        state.money,
        state.deck.remaining()
    );
    let _ = write!(out, "\x1b[1;33mJokers ({}/{}):\x1b[0m ", state.jokers.len(), state.max_jokers);
    if state.jokers.is_empty() {
        let _ = writeln!(out, "\x1b[90mnone\x1b[0m");
    } else {
        for (i, j) in state.jokers.iter().enumerate() {
            if i > 0 {
                let _ = write!(out, "  ");
            }
            let _ = write!(out, "\x1b[1;35m[{i}] {}\x1b[0m \x1b[90m(${})\x1b[0m", j.name, j.sell_value());
        }
        let _ = writeln!(out);
    }
    if let Some(ref b) = state.last_score {
        let _ = writeln!(
            out,
            "Last Hand: \x1b[1m{}\x1b[0m | \x1b[1;34m{} chips\x1b[0m x \x1b[1;31m{} mult\x1b[0m = \x1b[1;33m{}\x1b[0m",
            b.hand_type, b.chips, b.mult, b.total
        );
    }
    let _ = writeln!(out, "\x1b[90m────────────────────────────────────────────────────────────\x1b[0m");

    match state.phase {
        Phase::Playing => {
            if !state.hand.is_empty() {
                let n = state.hand.len();
                let mut rows = vec![String::new(); 6];
                for i in 0..n {
                    let card = state.hand[i];
                    let sel = state.selected.get(i).copied().unwrap_or(false);
                    let r = format_rank(card.rank);
                    let (s, suit_color) = format_suit(card.suit);
                    let border = if sel { "\x1b[1;33m" } else { "\x1b[90m" };
                    let reset = "\x1b[0m";

                    let top = format!("{border}┌─────┐{reset} ");
                    let mid1 = if r.len() == 2 {
                        format!("{border}│{suit_color}{r}{s}  {border}│{reset} ")
                    } else {
                        format!("{border}│{suit_color}{r}{s}   {border}│{reset} ")
                    };
                    let mid2 = format!("{border}│  {suit_color}{s}  {border}│{reset} ");
                    let mid3 = if r.len() == 2 {
                        format!("{border}│  {suit_color}{r}{s}{border}│{reset} ")
                    } else {
                        format!("{border}│   {suit_color}{r}{s}{border}│{reset} ")
                    };
                    let bot = format!("{border}└─────┘{reset} ");

                    if sel {
                        rows[0].push_str(&top);
                        rows[1].push_str(&mid1);
                        rows[2].push_str(&mid2);
                        rows[3].push_str(&mid3);
                        rows[4].push_str(&bot);
                        rows[5].push_str(&format!(" \x1b[1;33m[{i}]*\x1b[0m  "));
                    } else {
                        rows[0].push_str("        ");
                        rows[1].push_str(&top);
                        rows[2].push_str(&mid1);
                        rows[3].push_str(&mid2);
                        rows[4].push_str(&bot);
                        rows[5].push_str(&format!("  \x1b[90m[{i}]\x1b[0m   "));
                    }
                }
                for row in &rows {
                    let _ = writeln!(out, "{row}");
                }
            }
            if let Some(preview) = state.selected_preview() {
                let _ = writeln!(
                    out,
                    "  \x1b[1;32m▶ {}\x1b[0m  [ \x1b[1;34m{} Chips\x1b[0m x \x1b[1;31m{} Mult\x1b[0m = \x1b[1;33m{}\x1b[0m ]",
                    preview.hand_type, preview.chips, preview.mult, preview.total
                );
            }
            let _ = writeln!(out, "\x1b[90mCommands: <idx...> | p [idx...] | d [idx...] | sort | clear | sell <slot> | help\x1b[0m");
        }
        Phase::Shop => {
            let _ = writeln!(out, "Shop (Cash: ${}):", state.money);
            for (slot, entry) in state.shop_jokers.iter().enumerate() {
                match entry {
                    Some(j) => {
                        let _ = writeln!(out, "  [{slot}] {} — ${} ({})", j.name, j.cost, j.description);
                    }
                    None => {
                        let _ = writeln!(out, "  [{slot}] [SOLD]");
                    }
                }
            }
            let _ = writeln!(out, "\x1b[90mCommands: buy <slot> | sell <slot> | reroll | next | help\x1b[0m");
        }
        Phase::Victory | Phase::GameOver => {
            let _ = writeln!(out, "Result: {}", state.status_message);
            let _ = writeln!(out, "Final Score: {} | Ante {}", state.current_score, state.ante);
        }
    }

    if !history.is_empty() {
        let _ = writeln!(out, "Recent:");
        for item in history {
            let _ = writeln!(out, "  - {item}");
        }
    }
    out
}
