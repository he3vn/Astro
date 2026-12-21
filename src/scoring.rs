//This file will analyze/read the  hands,to get mult/chips a,d Joker modifiers for AStro

use crate::cards::Card;
use crate::jokers::Joker;

#[derive(Debug, Clone)]
pub struct ScoreBreakdown {
    pub hand_type: String,
    pub chips: u32,
    pub mult: u32,
    pub total: u32,
}

pub fn is_flush(cards: &[Card]) -> bool {
    if cards.len() < 5 {
        return false;
    }
    let first = cards[0].suit;
    cards.iter().all(|c| c.suit == first)
}

//Added support for straights now
fn is_straight(cards: &[Card]) -> bool {
    if cards.len() != 5 {
        return false;
    }
    let mut ranks: Vec<u8> = cards.iter().map(|c| c.rank).collect();
    ranks.sort_unstable();
    ranks.dedup();
    if ranks.len() != 5 {
        return false;
    }
    if ranks[4] - ranks[0] == 4 {
        return true;
    }
    ranks == vec![2, 3, 4, 5, 14]
}

pub fn score_hand(cards: &[Card], jokers: &[Joker], discards_left: u32) -> ScoreBreakdown {
    if cards.is_empty() {
        return ScoreBreakdown {
            hand_type: String::from("None"),
            chips: 0,
            mult: 0,
            total: 0,
        };
    }

    let mut freqs = [0_u8; 15];
    for c in cards {
        let idx = (c.rank as usize).min(14);
        freqs[idx] += 1;
    }

    let mut fours = 0_u8;
    let mut threes = 0_u8;
    let mut pairs = 0_u8;
    for &f in &freqs {
        match f {
            4 => fours += 1,
            3 => threes += 1,
            2 => pairs += 1,
            _ => {}
        }
    }

    let flush = is_flush(cards);
    let straight = is_straight(cards);
    let (hand_type, base_chips, base_mult): (&str, u32, u32) = if flush && straight {
        ("Straight Flush", 100, 8)
    } else if fours > 0 {
        ("Four of a Kind", 60, 7)
    } else if threes > 0 && pairs > 0 {
        ("Full House", 40, 4)
    } else if flush {
        ("Flush", 35, 4)
    } else if straight {
        ("Straight", 30, 4)
    } else if threes > 0 {
        ("Three of a Kind", 30, 3)
    } else if pairs >= 2 {
        ("Two Pair", 20, 2)
    } else if pairs == 1 {
        ("Pair", 10, 2)
    } else {
        ("High Card", 5, 1)
    };

    let has_pair = pairs > 0 || threes > 0 || fours > 0;
    let card_chips: u32 = if flush || straight || (threes > 0 && pairs > 0) {
        cards.iter().map(|c| c.chip_value()).sum()
    } else if fours > 0 {
        cards
            .iter()
            .filter(|c| freqs[(c.rank as usize).min(14)] == 4)
            .map(|c| c.chip_value())
            .sum()
    } else if threes > 0 {
        cards
            .iter()
            .filter(|c| freqs[(c.rank as usize).min(14)] == 3)
            .map(|c| c.chip_value())
            .sum()
    } else if pairs > 0 {
        cards
            .iter()
            .filter(|c| freqs[(c.rank as usize).min(14)] == 2)
            .map(|c| c.chip_value())
            .sum()
    } else {
        cards.iter().map(|c| c.chip_value()).max().unwrap_or(0)
    };

    let mut chips: u32 = base_chips.saturating_add(card_chips);
    let mut mult: u32 = base_mult;
    for joker in jokers {
        chips = chips.saturating_add(joker.chip_bonus);
        if joker.discard_chip_bonus > 0 {
            chips = chips.saturating_add(discards_left.saturating_mul(joker.discard_chip_bonus));
        }
        mult = mult.saturating_add(joker.mult_bonus);
        if joker.discard_mult_bonus > 0 && discards_left == 0 {
            mult = mult.saturating_add(joker.discard_mult_bonus);
        }
        if joker.pair_mult_bonus > 0 && has_pair {
            mult = mult.saturating_add(joker.pair_mult_bonus);
        }
        if joker.x_mult_permille > 1000 && (joker.id != 6 || has_pair) {
            mult = mult.saturating_mul(joker.x_mult_permille) / 1000;
        }
    }
    let total = chips.saturating_mul(mult);
    ScoreBreakdown {
        hand_type: String::from(hand_type),
        chips,
        mult,
        total,
    }
}