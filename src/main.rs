mod cards;
mod game;
mod jokers;
mod scoring;

use std::collections::VecDeque;
use std::env;
use std::io::{self, BufRead, Write};

use game::{GameState, Phase, PlayerAction};

fn parse_seed_from_args() -> u64 {
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--seed" {
            if let Some(val) = args.next() {
                if let Ok(parsed) = val.parse::<u64>() {
                    return parsed;
                }
            }
        }
    }
    2026
}

fn clear_selection(state: &mut GameState) {
    for i in 0..state.selected.len() {
        if state.selected[i] {
            state.apply(PlayerAction::ToggleSelect(i));
        }
    }
}

fn print_jokers(state: &GameState) {
    print!("\x1b[1;33mJokers ({}/{}):\x1b[0m ", state.jokers.len(), state.max_jokers);
    if state.jokers.is_empty() {
        println!("\x1b[90mnone\x1b[0m");
        return;
    }
    for (i, j) in state.jokers.iter().enumerate() {
        if i > 0 {
            print!("  ");
        }
        print!("\x1b[1;35m[{i}] {}\x1b[0m \x1b[90m(${})\x1b[0m", j.name, j.sell_value());
    }
    println!();
}

fn print_last_score(state: &GameState) {
    if let Some(ref b) = state.last_score {
        println!(
            "Last Hand: \x1b[1m{}\x1b[0m | \x1b[1;34m{} chips\x1b[0m x \x1b[1;31m{} mult\x1b[0m = \x1b[1;33m{}\x1b[0m",
            b.hand_type, b.chips, b.mult, b.total
        );
    }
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

fn format_suit(suit: crate::cards::Suit) -> (&'static str, &'static str) {
    match suit {
        crate::cards::Suit::Spades => ("♠", "\x1b[97m"),
        crate::cards::Suit::Hearts => ("♥", "\x1b[91m"),
        crate::cards::Suit::Diamonds => ("♦", "\x1b[91m"),
        crate::cards::Suit::Clubs => ("♣", "\x1b[96m"),
    }
}

fn print_hand(state: &GameState) {
    if state.hand.is_empty() {
        println!("Hand is empty.");
        return;
    }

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
        println!("{row}");
    }
}

fn print_shop(state: &GameState) {
    println!("Shop (Cash: ${}):", state.money);
    for (slot, entry) in state.shop_jokers.iter().enumerate() {
        match entry {
            Some(j) => println!("  [{slot}] {} — ${} ({})", j.name, j.cost, j.description),
            None => println!("  [{slot}] [SOLD]"),
        }
    }
}

fn push_history(history: &mut VecDeque<String>, line: String) {
    if history.len() >= 5 {
        history.pop_front();
    }
    history.push_back(line);
}

fn print_hud(state: &GameState, history: &VecDeque<String>) {
    println!("\n\x1b[90m━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\x1b[0m");
    println!(
        "\x1b[1;36mAnte {}\x1b[0m - \x1b[1m{}\x1b[0m  |  Score: \x1b[1;33m{}\x1b[0m / \x1b[1;37m{}\x1b[0m",
        state.ante,
        state.blind_name(),
        state.current_score,
        state.target_score
    );
    println!(
        "\x1b[1;34mHands: {}\x1b[0m  |  \x1b[1;31mDiscards: {}\x1b[0m  |  \x1b[1;33mCash: ${}\x1b[0m  |  \x1b[90mDeck: {}\x1b[0m",
        state.hands_left,
        state.discards_left,
        state.money,
        state.deck.remaining()
    );
    print_jokers(state);
    print_last_score(state);
    println!("\x1b[90m────────────────────────────────────────────────────────────\x1b[0m");

    match state.phase {
        Phase::Playing => {
            print_hand(state);
            if let Some(preview) = state.selected_preview() {
                println!(
                    "  \x1b[1;32m▶ {}\x1b[0m  [ \x1b[1;34m{} Chips\x1b[0m x \x1b[1;31m{} Mult\x1b[0m = \x1b[1;33m{}\x1b[0m ]",
                    preview.hand_type, preview.chips, preview.mult, preview.total
                );
            }
            println!("\x1b[90mCommands: <idx...> | p [idx...] | d [idx...] | sort | clear | sell <slot> | help | quit\x1b[0m");
        }
        Phase::Shop => {
            print_shop(state);
            println!("Commands: buy <slot> | sell <slot> | reroll | next | help | quit");
        }
        Phase::Victory | Phase::GameOver => {
            println!("Result: {}", state.status_message);
        }
    }

    if !history.is_empty() {
        println!("Recent:");
        for item in history {
            println!("  - {item}");
        }
    }
}

//FINALLY THE REAL HELP MENU OMG SO MUCH TRIAL AD ERRORS
fn print_help() {
    println!("Commands:");
    println!("  0..7 (one or more)  It selct 1 card with the index");
    println!("  clear / c  Deselect all the cards");
    println!("  play [idx...] / p   PLAY your current cards (or pass indices directly)");
    println!("  discard [idx...] / d Discard selected cards (or pass indices directly)");
    println!("  sort / s            Sort hand by rank");
    println!("  buy <slot> / b      Buy a joker from that slot");
    println!("  sell <slot>         Sell one of your jokers");
    println!("  reroll / r          Reroll shop ($2)");
    println!("  next / n            Advance to next blind");
    println!("  quit / q            Exit the game");
}

fn main() {
    let seed = parse_seed_from_args();
    let mut state = GameState::new(seed);
    let mut history: VecDeque<String> = VecDeque::new();

    println!("Astro started, seed is {seed}.");
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        print_hud(&state, &history);
        if matches!(state.phase, Phase::Victory | Phase::GameOver) {
            println!("Final Score: {} | Ante {}", state.current_score, state.ante);
            break;
        }
        print!("> ");
        if io::stdout().flush().is_err() {
            break;
        }
        let line = match lines.next() {
            Some(Ok(l)) => l,
            _ => break,
        };
        let parts: Vec<&str> = line.trim().split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        match parts[0].to_lowercase().as_str() {
            "q" | "quit" => break,
            "h" | "help" => print_help(),
            "clear" | "c" => {
                clear_selection(&mut state);
                state.status_message = String::from("Cleared selection.");
                push_history(&mut history, state.status_message.clone());
            }
            "play" | "p" => {
                if parts.len() > 1 {
                    clear_selection(&mut state);
                    for token in &parts[1..] {
                        if let Ok(idx) = token.parse::<usize>() {
                            state.apply(PlayerAction::ToggleSelect(idx));
                        }
                    }
                }
                state.apply(PlayerAction::PlaySelected);
                push_history(&mut history, state.status_message.clone());
            }
            "discard" | "d" => {
                if parts.len() > 1 {
                    clear_selection(&mut state);
                    for token in &parts[1..] {
                        if let Ok(idx) = token.parse::<usize>() {
                            state.apply(PlayerAction::ToggleSelect(idx));
                        }
                    }
                }
                state.apply(PlayerAction::DiscardSelected);
                push_history(&mut history, state.status_message.clone());
            }
            "sort" | "s" => {
                state.apply(PlayerAction::SortHand);
                push_history(&mut history, state.status_message.clone());
            }
            "sell" => {
                if let Some(slot) = parts.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    state.apply(PlayerAction::SellJoker(slot));
                    push_history(&mut history, state.status_message.clone());
                } else {
                    println!("Usage: sell <slot>");
                }
            }
            "reroll" | "r" => {
                state.apply(PlayerAction::RerollShop);
                push_history(&mut history, state.status_message.clone());
            }
            "next" | "n" => {
                state.apply(PlayerAction::NextBlind);
                push_history(&mut history, state.status_message.clone());
            }
            "buy" | "b" => {
                if let Some(slot) = parts.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    state.apply(PlayerAction::BuyShopJoker(slot));
                    push_history(&mut history, state.status_message.clone());
                } else {
                    println!("Usage: buy <slot>");
                }
            }
            _ => {
                for token in &parts {
                    if let Ok(idx) = token.parse::<usize>() {
                        state.apply(PlayerAction::ToggleSelect(idx));
                    } else {
                        println!("Unknown token: {token}");
                    }
                }
            }
        }
    }
}