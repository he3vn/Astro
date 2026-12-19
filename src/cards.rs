// This will define a card know the value of each card the multi etc im going to scale it down a little for an mvp so like yh
use std::collectons::HashSet;
use std::fmt;
//Im going to define the basic stuff from cards so i can do all the logic from that.
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub enum Suit {
    Spades,
    Hearts,
    Clubs,
    Diamonds,
}

#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

//I wrote by hand the different cads you can get :(
pub const ALL_SUITS: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Clubs, Suit::Diamonds];
pub const ALL_RANKS: [Rank; 13] = [
    Rank::Two, Rank::Three, Rank::Four, Rank::Five, Rank::Six, Rank::Seven, Rank::Eight, Rank::Nine, Rank::Ten, Rank::Jack, Rank::Queen, Rank::King, Rank::Ace,
];

pub fn standard_deck() -> Vec<Card> {
    let mut deck = Vec::with_capacity(52);
    for suit in ALL_SUITS {
        for rank in ALL_RANKS {
            deck.push(Card { suit, rank });
        }
    }
    deck
}

//Im going to add the multis
impl Rank {
    pub fn chips(self) -> u32 {
        match self {
            Rank::Two => 2,
            Rank::Three => 3,
            Rank::Four => 4,
            Rank::Five => 5,
            Rank::Six => 6,
            Rank::Seven => 7,
            Rank::Eight => 8,
            Rank::Nine => 9,
            Rank::Ten => 10,
            Rank::Jack => 10,
            Rank::Queen => 10,
            Rank::King => 10,
            Rank::Ace => 11,
        }
    }
}