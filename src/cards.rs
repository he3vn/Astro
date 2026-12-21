use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suit {
    Spades,
    Hearts,
    Clubs,
    Diamonds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    pub rank: u8,
    pub suit: Suit,
}

impl Card {
    pub fn new(rank: u8, suit: Suit) -> Self {
        Self { rank, suit }
    }

    pub fn rank_label(self) -> &'static str {
        match self.rank {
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
            _ => "2",
        }
    }

    pub fn suit_symbol(self) -> &'static str {
        match self.suit {
            Suit::Spades => "S",
            Suit::Hearts => "H",
            Suit::Clubs => "C",
            Suit::Diamonds => "D",
        }
    }

    pub fn chip_value(self) -> u32 {
        match self.rank {
            14 => 11,
            11..=13 => 10,
            r => r as u32,
        }
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.rank_label(), self.suit_symbol())
    }
}

#[derive(Debug, Clone)]
pub struct Deck {
    seed: u64,
    rng_state: u64,
    cards: Vec<Card>,
}

impl Deck {
    pub fn new_standard(seed: u64) -> Self {
        let mut deck = Self {
            seed,
            rng_state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
            cards: Vec::new(),
        };
        deck.reset_and_shuffle();
        deck
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn reset_and_shuffle(&mut self) {
        let suits = [Suit::Spades, Suit::Hearts, Suit::Clubs, Suit::Diamonds];
        let mut fresh = Vec::with_capacity(52);
        for &suit in &suits {
            for rank in 2..=14_u8 {
                fresh.push(Card::new(rank, suit));
            }
        }
        for i in (1..fresh.len()).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            fresh.swap(i, j);
        }
        self.cards = fresh;
    }

    pub fn draw(&mut self) -> Option<Card> {
        self.cards.pop()
    }

    pub fn remaining(&self) -> usize {
        self.cards.len()
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }
}