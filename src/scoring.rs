//This file will analyze/read the  hands,to get mult/chips a,d Joker modifiers for AStro

use crate::cards::Card;
use crate::jokers::Joker;
pub struct ScoreBreakdown {
    pub hand_type:String;
    pub chips: u64,
    pub chips:U64,
}
pub fn score_hand(cards: &[Card], _jokers: &[Joker],_discards_left:u32)->ScoreBreakdown {
    let base_chips=(cards.len() as u32)*10;
    scoreBreakdown {
        hand_type:String::from("Pair"),
        chips:base_chips,
        mult:2,
    }
}
