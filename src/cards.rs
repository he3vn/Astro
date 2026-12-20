// This will define a card know the value of each card the multi etc im going to scale it down a little for an mvp so like yh
use std::collections::HashSet;
use std::fmt;
//Im going to define the basic stuff from cards so i can do all the logic from that.
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub enum Suit {
    Spades,
    Hearts,
    Clubs,
    Diamonds,
}
//The BRILLIANCE BETWEEN THIS RANK IS THE POSSIBLITY OFR STRAIGHT/FLISHES
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash,PartialOrd,Ord)]
pub enum Rank {
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
    Ten = 10,
    Jack = 11,
    Queen = 12,
    King = 13,
    Ace = 14,
}

#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

//I rewrote using a looop instead of by hand like before im learning as i go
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
    pub fn is_face(self) -> bool {
        self == Rank::Jack || self == Rank::Queen || self == Rank::King
    }
    pub fn label(self) -> &'static str {
        match self {
            Rank::Two => "2",
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "10",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
        }
    }
}
impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.rank.label(), self.suit.symbol())
    }
}

#[derive(Debug,Clone)]
pub struct Deck {
    cards: Vec<Card>,
    seed: u64,
}
impl Deck {
    pub fn new_standard(seed:u64) -> Self {
        let mut cards = Vec::with_capacity(52);
        for suit in ALL_SUITS {
            for rank in ALL_RANKS {
                cards.push(Card { suit,rank });
            }
        }
        let mut deck=Self {cards,seed};
        deck.shuffle();
        deck
    }
    fn next_rand(&mut self) -> u64 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.seed
    }
    pub fn shuffle(&mut self) {
        for i in (1..self.cards.len()).rev() {
            let j =(self.next_rand() as usize) % (i+1);
            self.cards.swap(i,j);
        }
    }
    pub fn draw(&mut self) -> Option<Card> {
        self.cards.pop()
    }
    pub fn remaining(&self) -> usize {
        self.cards.len()
    }
    pub fn reset_and_shuffle(&mut self) {
        self.cards.clear();
        for suit in ALL_SUITS {
            for rank in ALL_RANKS {
                self.cards.push(Card {suit,rank});
            }
        }
        self.shuffle();
    }
}
impl Suit {
    pub fn symbol(self ) -> &'static str {
        match self {
            Suit::Spades => "S",
            Suit::Hearts => "H",
            Suit::Clubs => "C",
            Suit::Diamonds => "D",
        }
    }
    pub fn is_red(self) -> bool {
        if self == Suit::Hearts || self == Suit::Diamonds {
            true
        } else {
            false
        }
    }
}

pub fn all_unique(cards: &[Card]) -> bool {
    let set: HashSet<Card> = cards.iter().copied().collect();
    set.len() == cards.len()
}