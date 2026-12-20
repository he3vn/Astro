//This file will analyze/read the  hands,to get mult/chips a,d Joker modifiers for AStro

use crate::cards::Card;
use crate::jokers::Joker;
#[derive(Debug,Clone)]
pub struct ScoreBreakdown {
    pub hand_type:String;
    pub chips: u32,
    pub mult: u32,
    pub total:u32,
}
pub is_flush(cards: &[Card])-> bool {
    if cards.len()<5 {
        return false;
    }
    let first=cards[0].suit;
    cards.iter().all(|c| c.suit == first)
}
pub fn score_hand(cards: &[Card], jokers: &[Joker], discards_left: u32) -> ScoreBreakdown {
    let mut freqs=[0_u8;15];
    for c in cards {
        freqs[c.rank as usize]+=1;
    }
    let mut threes=0;
    let mut pairs=0;
    for &f in &freqs {
        if f>=3 {
            threes+=1;
        } else if f==2 {
            pairs +=1;
        }
    }
    let (label,base_c,base_m)=if is_flush(cards) && threes >0 {
        ("Flush House",140,14)
    } else if is_flush(cards) {
        ("Flush",35,4)
    } else if threes>0 && pairs> 0 {
        ("Full House",40,4)
    } else if threes>0 {
        ("Three of a Kind",30,3)
    } else if pairs>=2 {
        ("Two Pair",20,2)
    } else if pairs==1 {
        ("Pair",10,2)
    } else {
        ("High Card",5,1)
    };
    let card_chips: u32 = cards.iter().map(|c| c.chip_value()).sum();
    let mut chips=base_c+card_chips;
    let mut mult=base_m;
    for j in jokers {
        chips +=j.chips;
        mult += j.mult+(discards_left/10);
    }
    let total=chips.saturating_mul(mult);
    ScoreBreakdown{
        hand_type:String::from(label),
        chips,
        mult,
        total,
    }
}
