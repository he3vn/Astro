//This is going to be like the one that take all the modules from all the files u can do mod to take the file from each it also starts the run.
mod cards;
mod game;
//you re prob wondering why im doing main.rs before the actual files i need to wire up
//Im doing it bec when working on the other ones i want it to work directly rather that instead
//also without fn main i dont get suggestions and i had rather code like this even js a little
mod jokers;
mod scoring;
use std::io;
use game::{GameState, Phase, PlayerAction};
fn print_banner(seed:u64) {
    println!("===================================");
    println!("Astro Party");
    println!("===================================");
}
//So this one prints the current state and your stuff this is horrible for now i really wanna get ui working
fn print_snapshot(state: &GameState) {
    println!(
        "Ante {} Blind {} | Score {}/{} | Hands {} | Discards {} | Money ${}",
        state.ante,
        state.blind_index+1,
        state.current_score,
        state.target_score,
        state.hands_left,
        state.discards_left,
        state.money
    );
}
fn print_raw_hand(state:&GameState) {
    for (i,card) in state.hand.iter().enumerate() {
        println!(" {i}: {card}");
    }
}
fn main() {
    let seed=42_u64;
    print_banner(seed);

    let mut state=GameState::new(seed);
    print_snapshot(&state);
    print_raw_hand(&state);

    println!("Enter one card index to toggle,then press Enter:");
    let mut input=String::new();
    let _=io::stdin().read_line(&mut input);
    if let Ok(idx)=input.trim().parse::<usize() {
        state.apply(PlayerAction::ToggleSelect(idx));
    }
    if state.phase ==Phase::Playing {
        state.apply(PlayerAction::PlaySelected);
    }
    println!("Result: {}", state.status_message);
    if let Some(ref breakdown) = state.last_score {
        println!(
            "Last hand: {} ({} chips x {} mult = {})",
            breakdown.hand_type, breakdown.chips, breakdown.mult, breakdown.total
        );
    }
    println!("Exsisting after 1 hand(missing REPL loop,shop handling, and victory/gameover exists).");
}
