//This is going to tell you when ur playing a round the actions u can do and other stuff for the game
use crate::cards::{Card, Deck};
use crate::jokers::{catalog, Joker};
use crate::scoring::score_hand;

//These are the stuff the game should always know while playing so its like the gamestate
pub struct GameState {
    pub round: u32,
    pub score: u32,
    pub goal: u32,
    pub hands: u32,
    pub discards: u32,
    pub cash: u32,
    pub deck: Deck,
    pub hand: Vec<Card>,
    pub picked: Vec<usize>,
    pub jokers: Vec<Joker>,
    pub shop: Vec<Joker>,
    pub game_over: bool,
    pub log: String,
}

impl GameState {
    pub fn new(seed: u64) -> Self {
        let mut deck = Deck::new_standard(seed);
        let mut hand = Vec::new();
        for _ in 0..8 {
            hand.push(deck.draw().unwrap());
        }
        Self {
            round: 1,
            score: 0,
            goal: 300,
            hands: 4,
            discards: 3,
            cash: 4,
            deck,
            hand,
            picked: Vec::new(),
            jokers: Vec::new(),
            shop: catalog().into_iter().take(2).collect(),
            game_over: false,
            log: String::from("Pick indices and play"),
        }
    }

    pub fn pick(&mut self, idx: usize) {
        if self.picked.len() < 5 && idx < self.hand.len() {
            self.picked.push(idx);
        }
    }
    pub fn play_picked(&mut self) {
        if self.game_over || self.picked.is_empty() {
            return; 
        }
        let mut cards=Vec::new();
        for idx in &self.picked {
            cards.push(self.hand[*idx]);
        }
        let breakdown=score_hand(&cards,&self.jokers,self.discards);
        self.score+=breakkdown.total;
        self.hands-=1;
        self.log=format!("{} -> {}", breakdown.hand_type, breakdown.total);
        for idx in &self.picked {
            self.hand.remove(*idx);
        }
        self.picked.clear();
        while self.hand.len() <8 {
            if let Some(c)=self.deck.draw () {
                self.hand.push(c);
            } else {
                self.deck.reset_and_shuffle();
            }
        }
        if self.score>=self.goal {
            self.cash +=5;
            sel.round+=1;
            self.goal=self.goal *2;
            self.score=0;
            self.hands=4;
            self.dsicards=3;
            self.log=String::from("the next roud started( no  shop");
        } else if self.hands==0 {
            self.game_over=true;
        }
    }
    //The variables are slesf explanatory this will discard one of the cards picked for a terminal based its pretty hard for now
    pub fn discard_picked(&mut self) {
        for idx in &self.picked {
            self.hand.remove(*idx);
        }
        self.picked.clear();
        self.discards-=1;
        for _ in 0..3 {
            if let Some(c) = self.deck.draw() {
                self.hand.push(c);
            }
        }
    }
    //This is how you buy the joker in the shop
    pub fn buy_joker(&mut self,slot: usize) {
        if slot < self.shop.len() && self.cash >= self.shop [slot].cost {
            self.cash-=self.shop[slot].cost;
            self.jokers.push(self.shop[slot].clone());
        }
    }
}

