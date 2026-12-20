//This is going to tell you when ur playing a round the actions u can do and other stuff for the game
use crate::cards::{Card, Deck};
use crate::jokers::{catalog, Joker};
use crate::scoring::{score_hand, ScoreBreakdown};

//These are the stuff the game should always know while playing so its like the gamestate
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Phase {
    Playing,
    Shop,
    GameOver,
}
#[derive(Debug,Clone)]
pub enum PlayerAction {
    Select(usize),
    Play,
    Discard,
    Buy(usize),
    Next,
}
//The reason i chose u32 its because its around 4 billion numbers
//and my mods are going to push it crazy so i might even get integer workflow but this good for now
//but sicne its terminal based ima keep it u32 then u64 later
pub struct GameState {
    pub ante: u32,
    pub blind: u32,
    pub target: u32,
    pub score: u32,
    pub hands_left: u32,
    pub discards_left: u32,
    pub money: u32,
    pub phase: Phase,
    pub deck: Deck,
    pub hand: Vec<Card>,
    pub selected_indices: Vec<usize>,
    pub jokers: Vec<Joker>,
    pub shop_jokers: Vec<Joker>,
    pub last_score: Option<ScoreBreakdown>,
    pub status: String,
}

impl GameState {
    pub fn new(seed: u64) -> Self {
        let mut deck = Deck::new_standard(seed);
        let mut hand = Vec::new();
        for _ in 0..8 {
            if let Some(c) = deck.draw() {
                hand.push(c);
            }
        }
        Self {
            ante:1,
            blind:0,
            target:300,
            score:0,
            hands_left:4,
            discards_left:3,
            money:4,
            phase:Phase::Playing,
            deck,
            hand,
            selected_indices:Vec::new(),
            jokers:Vec::new(),
            shop_jokers:catalog().into_iter().take(2).collect(),
            last_score:None,
            status:String::from("Ready"),
        }
    }
    fn toggle_card(&mut self,idx:usize) {
        if idx < self.hand.len() {
            self.selected_indices.push(idx);
        }
    }
    fn play_hand(&mut self) {
        if self.selected_indices.is_empty() {
            self.status=String::from("Nothing selected");
            return;
        }
        let mut played=Vec::new();
        for &i in &self.selected_indices {
            if i <self.hand.len() {
                played.push(self.hand[i]);
            }
        }
        let breakdown=score_hand(&played,&self.jokers,self.discards_left);
        self.score+=breakdown.total;
        self.hands_left-=1;
        self.last_score=Some(breakdown.clone());

        let mut sorted=self.selected_indices.clone();
        sorted.sort();
        for i in(0..sorted.len()).rev() {
            let idx=sorted[i];
            if idx < self.hand.len() {
                self.hand.remove(idx);
            }
        }
        self.selected_indices.clear();

        while self.hand.len() <8 {
            if let Some(c)=self.deck.draw() {
                self.hand.push(c);
            } else {
                self.deck.reset_and_shuffle();
            }
        }
        if self.score>=self.target {
            self.money +=4;
            self.phase=Phase::Shop;
            self.status=format!("Cleared {}! Shop open.",breakdown.hand_type);
        } else if self.hands_left ==0 {
            self.phase= Phase::GameOver;
            self.status=String::from("Game over");
        }
    }
    fn buy_slot(&mut self, slot: usize) {
        if slot >= self.shop_jokers.len() {
            return;
        }
        let cost=self.shop_jokers[slot].cost;
        if self.money<cost {
            self.status=String::from("Too broke");
            return;
        }
        self.money-=cost;
        let bought=self.shop_jokers.remove(slot);
        self.jokers.push(bought);
    }
    //Little bug/problem rn it never increments the antes or check if u win and doesnt reset the last score imas search in the rust book how to do that rq
    fn next_blind(&mut self) {
        self.blind +=1;
        self.score=0;
        self.hands_left=4;
        self.discards_left=4;
        self.target+=500;
        self.deck.reset_and_shuffle();
        self.hand.clear();
        while self.hand.len() <8 {
            if let Some(c) =self.deck.draw() {
                self.hand.push(c);
            }
        }
        self.phase=Phase::Playing;
    }
    pub fn apply(&mut self,action: PlayerAction) {
        match action {
            PlayerAction::Select(i) => self.toggle_card(i),
            PlayerAction::Play => self.play_hand(),
            PlayerAction::Discard => {
                self.selected_indices.clear();
                self.discards_left=self.discards_left.saturating_sub(1);
            }
            PlayerAction::Buy(slot) => self.buy_slot(slot),
            PlayerAction::Next => self.next_blind(),
        }
    }
}