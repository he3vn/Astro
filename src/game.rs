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
//Added more SPECIFIC player actions  should have done that before :sob now
#[derive(Debug,Clone)]
pub enum PlayerAction {
    ToggleSelected(usize),
    PlaySelected,
    DiscardSelected,
    BuyShopJoker(usize),
    RerollShop,
    NextBlind,
}
//The reason i chose u32 its because its around 4 billion numbers
//and my mods are going to push it crazy so i might even get integer workflow but this good for now
//but sicne its terminal based ima keep it u32 then u64 later
pub struct GameState {
    pub ante: u32,
    pub blind_index: u32,
    pub target_score: u32,
    pub current_score: u32,
    pub hands_left: u32,
    pub discards_left: u32,
    pub money: u32,
    pub max_jokers:usize,
    pub hand_size:usize,
    pub phase:Phase,
    pub deck:Deck,
    pub hand:Vec<Card>,
    pub selected:Vec<bool>,
    pub jokers:Vec<Joker>,
    pub shop_jokers:Vec<Option<Joker>>,
    pub last_score:Option<ScoreBreakdown>,
    pub status_message:String,
}

impl GameState {
    pub fn new(seed: u64) -> Self {
        let mut deck = Deck::new_standard(seed);
        let hand_size=8;
        let mut hand = Vec::new();
        for _ in 0..hand_size {
            if let Some(card) = deck.draw() {
                hand.push(card);
            }
        }
        let selected=vec![false;hand.len()];
        let all=catalog();
        Self {
            ante:1,
            blind_index:0,
            target_score:300,
            current_score:0,
            hands_left:4,
            discards_left:3,
            money:4,
            max_jokers:5,
            hand_size,
            phase:Phase::Playing,
            deck,
            hand,
            selected,
            jokers: Vec::new(),
            shop_jokers: vec![Some(all[0].clone()), Some(all[1].clone())],
            last_score:None,
            status_message: String::from("Select ze cards."),
        }
    }
    fn remove_selected_and_refill(&mut self) {
        let mut indices=Vec::new();
        for i in 0..self.selected.len() {
            if self.selected[i] {
                indices.push(i);
            }
        }
        for &i in indices.iter().rev() {
            self.hand.rremove(i);
        }
        if self.deck.remaining() < self.hand_size {
            self.deck.reset_and_shuffle();
        }
        while self.hand.len() < self.hand_size {
            if let Some(c) = self.deck.draw() {
                self.hand.push(c)
            } else {
                break;
            }
        }
        self.selected=vec![false;self.hand.len()];
    }
    pub fn apply(&mut self,action:Playeraction) {
        match action {
            PlayerAction::ToggleSelect(idx) => {
                if idx < self.selected.len() {
                    self.selected[idx]=!self.selected[idx];
                }
            }
            PlayerAction::PlaySelected => {
                let mut played=Vec::new();
                for i in 0..self.hand.len() {
                    if self.selected[i] {
                        played.push(self.hand[i]);
                    }
                }
                if played.is_empty() {
                    self.status_message=String::from("Pick at least 1 card.");
                    return;
                }
                let breakdown=score_hand(&played,&self.jokers,self.discards_left);
                self.current_score+=breakdown.total;
                self.hands_left=self.hands_left.saturating_sub(1);
                self.status_message=format! (
                    "Played {} for {}.",
                    breakdown.hand_type,breakdown.total
                );
                self.last_score=Some(breakdown);
                self.remove_selected_and_refill();
                if self.current_score>=self.target_score {
                    self.money+= 4+self.hands_left;
                    self.phase=Phase::Shop;
                } else if self.hands_left ==0 {
                    self.phase=Phase::GameOver;
                }
            // now i can finally define the player action actions
            }
            PlayerAction::DiscardSelected => {
                if self.discards_left==0 {
                    return;
                }
                self.discards_left -=1;
                self.remove_selected_and_refil();
            }
            PlayerAction::BuyShopJoker(slot)=> {
                if slot<self.shop_jokers.len() {
                    if let Some(j)=self.shop_jokers[slot].clone() {
                        if self.money>=j.cost {
                            self.money-=j.cost;
                            self.jokers.push(j);
                            self.shop_jokers[slot]=None;
                        }
                    }
                }
            }
            PlayerAction::RerollShop => {
                let all=catalog();
                self.shop_jokers=vec![Some(all[2].clone()),Some(all[3].clone())];
            }
            PlayerAction::NextBind=> {
                self.blind_index+=1;
                if self.blind_index>=3 {
                    self.blind_index=0;
                    self.ante+=1;
                }
                self.target_score=300 * self.ante;
                self.current_score=0;
                self.hands_left=4;
                self.discards_left=3;
                self.deck.reset_and_shuffle();
                self.hand.clear();
                self.remove_selected_and_refill();
                self.phase=Phase::Playing;
            }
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