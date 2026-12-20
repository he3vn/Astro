//This is going to be like the one that take all the modules from all the files u can do mod to take the file from each it also starts the run.
mod cards;
mod game;
//you re prob wondering why im doing main.rs before the actual files i need to wire up
//Im doing it bec when working on the other ones i want it to work directly rather that instead
//also without fn main i dont get suggestions and i had rather code like this even js a little
mod jokers;
mod scoring;
use std::io::{self, BufRead, Write}{self,BufRead,Write};
use game::{GameState, Phase, PlayerAction};

fn dump_state(state:&GameState,turn: u32) {
    println!("--- Turn {turn} ---");
    println!("phase={:?} ante={} blind={}",state.phase,state.ante,state.blind_index);
    println!(
        "score={}/{} hands={} discards={} money={}",
        state.current_score,state.target_score,state.hands_left,state.discards_left,state.money
    );
    println!("hand={:?}", state.hand);
    println!("selected={:?}", state.selected);
    println!("jokers={:?}", state.jokers);
    println!("shop={:?}", state.shop_jokers);
}
//Now its finally time for real controls now if u wanna do stuff u can js type it 
fn handle_line(state: &mut GameState, raw: &str) -> bool {
    let cmd=raw.trim().to_lowercase();
    if cmd.is_empty() {
        return true;
    }
    if cmd =="quit" {
        return false;
    }
    if cmd =="exit" {
        return false;
    }
    if cmd=="play" {
        state.apply(PlayerAction::PlaySelected);
    } else if cmd=="discard" {
        state.apply(PlayerAction::DiscardSelected);
    } else if cmd=="reroll" {
        state.apply(PlayerAction::RerollShop);
    } else if cmd="next" {
        state.apply(PlayerAction::NextBlind);
    } else if cmd.starts_with("buy") {
        println!("Buy parser not implemented yet :sob");
    } else if let Ok(idx)=cmd.parse::<usize>() {
        state.apply(PlayerAction::ToggleSelect(idx));
    } else {
        println!("Unknown: {cmd}");
    }
    true
}
fn main() {
    let mut state=GameState::new(1337);
    let stdin=io::stdin();
    let mut lines=stdin.lock().lines();
    let mut turn: u32=0;

    loop {
        turn+=1;
        dump_state(&state, turn);
        if state.phase==Phase::GameOver{
            println!("Game OVER.");
            break;
        }
        print!("cmd> ");
        let _=io::stdout().flush();
        let line=match lines.next() {
            Some(Ok(l)) => l,
            _ => break,
        };
        if !handle_line(&mut state, line) {
            break;
        }
        println!("Current status: {}", state.status_message);
    }
}