//This is going to be like the one that take all the modules from all the files u can do mod to take the file from each it also starts the run.
mod cards;
mod game;
//you re prob wondering why im doing main.rs before the actual files i need to wire up
//Im doing it bec when working on the other ones i want it to work directly rather that instead
//also without fn main i dont get suggestions and i had rather code like this even js a little
mod jokers;
mod scoring;
use std::collections::VecDeque;
use std::io::{self, Write};//duplicate std was the issue
use game::{GameState, Phase, PlayerAction};
//i will add an like a representation of command then map it to PlayerAction.
enum ParsedCommand {
    ToggleList(Vec<usize>),
    Play,
    Discard,
    Buy(usize),
    Reroll,
    Next,
    Help,
    Quit,
    Invalid(String),
}
//now i map it to keybinds so players cann press
fn parse_command(raw: &str) -> ParsedCommand {
    let tokens: Vec<&str>=raw.split_whitespace().collect();
    if tokens.is_empty() {
        return ParsedCommand::Invalid(String::new());
    }
    match tokens[0].to_lowercase().as_str() {
        "q" => ParsedCommand::Quit,
        "quit" =>ParsedCommand::Quit,
        "h" => ParsedCommand::Help,
        "help" =>ParsedCommand::Help,
        "p" =>ParsedCommand::Play,
        "play"=>ParsedCommand::Play,
        "d"=>ParsedCommand::Discard,
        "discard"=>ParsedCommand::Discard,
        "r"=>ParsedCommand::Reroll,
        "reroll"=>ParsedCommand::Reroll,
        "n"=>ParsedCommand::Next,
        "next"=>ParsedCommand::Next,
        "b" => {
            if tokens.len() != 2 {
                return ParsedCommand::Invalid(String::from("buy takes 1 slot index"));
            }
            match tokens[1].parse::<usize>() {
                Ok(slot) =>ParsedCommand::Buy(slot),
                Err(_) => ParsedCommand::Invalid(String::from("slot must be a number")),
            }
        }
        "buy" => {
            if tokens.len() !=2 {
                return ParsedCommand::Invalid(String::from("buy takes  1 slot index"));
            }
            match tokens[1].parse::<usize>() {
                Ok(slot)=>ParsedCommand::Buy(slot),
                Err(_)=>ParsedCommand::Invalid(String::from("slot must be an number")),
            }
        }
        "s" => {
            let mut list=Vec::new();
            for t in &tokens[1..] {
                if let Ok(idx)=t.parse::<usize>() {
                    list.push(idx);
                }
            }
            ParsedCommand::ToggleList(list)
        }
        "sel" => {
            let mut list=Vec::new();
            for  t in &tokens[1..] {
                if let Ok(idx)=t.parse::<usize>() {
                    list.push(idx);
                }
            }
            ParsedCommand::ToggleList(list)
        }
        "select" => {
            let mut list=Vec::new();
            for t in &tokens[1..] {
                if let Ok(idx)=t.parse::<usize>() {
                    list.push(idx);
                }
            }
            ParsedCommand::ToggleList(list)

        }
        other => ParsedCommand::Invalid(format!("unrecognized command: {other}")),

    }
}
fn push_log(log: &mut VecDeque<String>, entry: String) {
    if log.len() >=8 {
        log.pop_front();
    }
    log.push_back(entry);
}
fn print_cards(state: &GameState) {
    for (i,card) in state.hand.iter().enumerate() {
        let sel=if state.selected.get(i).copied().unwrap_or(false) { "[X]" } else { "[ ]" };
        println!(" {i}: {sel} {card}");
    }
}

fn main() {
    let mut state=GameState::new(9001);
    let mut log:VecDeque<String>=VecDeque::new();
    let mut local_picks:Vec<usize>=Vec::new();
    loop {
        println!(
            "\n=== ASTRO | Ante {} Blind {} | {:?} ===",
            state.ante,
            state.blind_index+1,
            state.phase
        );
        println!(
            "Score: {}/{} | Hands: {} | Discards: {} | Cash: ${}",
            state.current_score, state.target_score, state.hands_left, state.discards_left, state.money
        );
        println!("Local picks (desynced): {:?}",local_picks);
        print_cards(&state);
        if state.phase==Phase::GameOver {
            println!("Run ended:: {}",state.status_message);
            break;
        }
        print!("astro> ");
        let _=io::stdout().flush();
        let mut input=String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }
        match parse_command(&input) {
            ParsedCommand::Quit => break,
            ParsedCommand::Help => {
                println!("Select <i...>,play,discard,buy <slot>,reroll,next,quit");
            }
            ParsedCommand::ToggleList(list) => {
                for idx in list {
                    local_picks.push(idx);
                    state.apply(PlayerAction::ToggleSelect(idx));
                }
            }
            ParsedCommand::Play=> {
                state.apply(PlayerAction::PlaySelected);
                local_picks.clear();
                push_log(&mut log, state.status_message.clone());
            }
            ParsedCommand::Discard => {
                state.apply(PlayerAction::DiscardSelected);
                local_picks.clear();
                push_log(&mut log, state.status_message.clone());
            }
            ParsedCommand::Buy(slot)=> {
                state.apply(PlayerAction::BuyShopJoker(slot));
                push_log(&mut log,state.status_message.clone());
            }
            ParsedCommand::Reroll => {
                state.apply(PlayerAction::NextBlind);
                push_log(&mut log, state.status_message.clone());
            }
            ParsedCommand::Next => {
                state.apply(PlayerAction::NextBlind);
                push_log(&mut log, state.status_message.clone());
            }
            ParsedCommand::Invalid(msg) => {
                if !msg.is_empty() {
                    println!("Error: {msg}");
                }
            }
        }
        for entry in &log {
            println!(" log: {entry}");
        }
    }
}
