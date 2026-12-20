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
    print!("Jokers ({}/{}): ", state.jokers.len(), state.max_jokers);
    if state.jokers.is_empty() {
        println!("none");
        return;
    }
    for (i, j) in state.jokers.iter().enumerate() {
        if i > 0 {
            print!(", ");
        }
        print!("{} (${})", j.name, j.cost);
    }
    println!();
}

fn print_last_score(state: &GameState) {
    if let Some(ref b) = state.last_score {
        println!(
            "Last Hand: {} | {} chips x {} mult = {}",
            b.hand_type, b.chips, b.mult, b.total
        );
    }
}

fn print_hand(state: &GameState) {
    println!("Hand (toggle indices with numbers, e.g. `0 2 4`):");
    for (i, card) in state.hand.iter().enumerate() {
        let mark = if state.selected.get(i).copied().unwrap_or(false) {
            "*"
        } else {
            " "
        };
        println!("  [{i}] {mark} {card}");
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
    println!("\n============================================================");
    println!(
        "Phase: {:?} | Ante {} Blind {} | Score: {}/{}",
        state.phase,
        state.ante,
        state.blind_index + 1,
        state.current_score,
        state.target_score
    );
    println!(
        "Hands: {} | Discards: {} | Cash: ${} | Deck remaining: {}",
        state.hands_left,
        state.discards_left,
        state.money,
        state.deck.remaining()
    );
    print_jokers(state);
    print_last_score(state);
    println!("------------------------------------------------------------");

    match state.phase {
        Phase::Playing => {
            print_hand(state);
            println!("Commands: <idx...> | clear | play | discard | help | quit");
        }
        Phase::Shop => {
            print_shop(state);
            println!("Commands: buy <slot> | reroll | next | help | quit");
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
    println!("Commands: Sorry this is a little long");
    println!(" 0.7 (one or more) Use the keybinds to select card");
    println!(" clear Deselect the cards u selected");
    println!(" play /p Play cards u selected");
    println!(" discard / d Discard the cards u selected");
    println!(" buy <slot> / b This is to buy a joker from that slot");
    println!(" reroll / r use this to reroll shop");
    println!(" next / n use to advance to next blind");
    println!(" quit / q exit the game its js \"break\" on rust");
}
fn main() {
    let seed=parse_seed_from_args();
    let mut state=GameState::new(seed);
    let mut history:VecDeque<String>=VecDeque::new();

    println!("Astro started,seed is {seed}.");
    let stdin=io::stdin();
    let mut lines=stdin.lock().lines();
    loop {
        print_hud(&state, &history);
        if matches!(state.phase,Phase::Victory | Phase::GameOver) {
            println!("Final Score: {} | Ante {}", state.current_score, state.ante);
            break;
        }
        print!("> ");
        if io::stdout().flush().is_err() {
            break;
        }
        let line=match lines.next() {
            Some(Ok(l))=>l,
            _ => break,
        };
        let parts:Vec<&str>=line.trim().split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        match parts[0].to_lowercase().as_str() {
            "q"=>break,
            "quit"=>break,
            "h"=>print_help(),
            "help"=>print_help(),
            "clear"=> {
                clear_selection(&mut state);
                state.status_message=String::from("Cleared selection.");
                push_history(&mut history, state.status_message.clone());
            }
            "c" => {
                clear_selection(&mut state);
                state.status_message=String::from("Cleared selection.");
                push_history(&mut history, state.status_message.clone());
            }
            "play"=> {
                state.apply(PlayerAction::PlaySelected);
                push_history(&mut history, state.status_message.clone());
            }
            "p"=> {
                state.apply(PlayerAction::PlaySelected);
                push_history(&mut history,state.status_message.clone());
            }
            "d"=> {
                state.apply(PlayerAction::DiscardSelected);
                push_history(&mut history, state.status_message.clone());
            }
            "discard"=> {
                state.apply(PlayerAction::DiscardSelected);
                push_history(&mut history, state.status_message.clone());
            }
            "r"=> {
                state.apply(PlayerAction::RerollShop);
                push_history(&mut history, state.status_message.clone());
            }
            "reroll"=> {
                state.apply(PlayerAction::RerollShop);
                push_history(&mut history, state.status_message.clone());
            }
            "n" => {
                state.apply(PlayerAction::NextBlind);
                push_history(&mut history, state.status_message.clone());
            }
            "next"=> {
                state.apply(PlayerAction::NextBlind);
                push_history(&mut history, state.status_message.clone());
            }
            "b"=> {
                if let Some(slot) = parts.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    state.apply(PlayerAction::BuyShopJoker(slot));
                    push_history(&mut history, state.status_message.clone());
                } else {
                    println!("Usage: buy<slot>");
                }
            }
            "buy"=> {
                if let Some(slot) = parts.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    state.apply(PlayerAction::BuyShopJoker(slot));
                    push_history(&mut history, state.status_message.clone());
                } else {
                    println!("Usage: buy<slot>");
                }
            }
            _ => {
                let mut toggled=0_usize;
                for token in &parts {
                    if let Ok(idx)=token.parse::<usize>() {
                        state.apply(PlayerAction::ToggleSelect(idx));
                        toggled+=1;
                    } else {
                        println!("Unknown token: {token}");
                    }
                }
                if toggled >0 {
                    push_history(&mut history, state.status_message.clone());
                }
            }
        }
    }
}