//This is going to tell you when ur playing a round the actions u can do and other stuff for the game
use crate::cards::{Card, Deck};
use crate::jokers::{catalog, Joker};
use crate::scoring::{score_hand, ScoreBreakdown};
use rand::RngExt;

//These are the stuff the game should always know while playing so its like the gamestate
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Playing,
    Shop,
    Victory,
    GameOver,
}

//Added more SPECIFIC player actions  should have done that before :sob now
#[derive(Debug, Clone)]
pub enum PlayerAction {
    ToggleSelect(usize),
    PlaySelected,
    DiscardSelected,
    BuyShopJoker(usize),
    SellJoker(usize),
    SortHand,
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
    pub max_jokers: usize,
    pub hand_size: usize,
    pub phase: Phase,
    pub deck: Deck,
    pub hand: Vec<Card>,
    pub selected: Vec<bool>,
    pub jokers: Vec<Joker>,
    pub shop_jokers: Vec<Option<Joker>>,
    pub last_score: Option<ScoreBreakdown>,
    pub status_message: String,
}

//Rebult it from gamestate because of bugs i saved it in a notes folder because the changes are very sepcific
impl GameState {
    pub fn new(seed: u64) -> Self {
        //Before i said u32 before only so u wonder why i did 64 but this is because the seed is very longer than the limit of 32
        let mut deck = Deck::new_standard(seed);
        let hand_size = 8;
        let mut hand = Vec::new();
        for _ in 0..hand_size {
            if let Some(card) = deck.draw() {
                hand.push(card);
            }
        }
        let selected = vec![false; hand.len()];
        let mut state = Self {
            ante: 1,
            blind_index: 0,
            target_score: Self::blind_target(1, 0),
            current_score: 0,
            hands_left: 4,
            discards_left: 3,
            money: 4,
            max_jokers: 5,
            hand_size,
            phase: Phase::Playing,
            deck,
            hand,
            selected,
            jokers: Vec::new(),
            shop_jokers: Vec::new(),
            last_score: None,
            status_message: String::from("Select 1 to 5 cards to play/discard."),
        };
        state.sort_hand_by_rank();
        state.roll_shop();
        state
    }

    pub fn blind_target(ante: u32, blind_index: u32) -> u32 {
        let base = match ante {
            1 => 300,
            2 => 800,
            3 => 2000,
            4 => 5000,
            _ => 5000 * ante,
        };
        let mult = match blind_index {
            0 => 1,
            1 => 2,
            _ => 3,
        };
        (base * mult) / 2
    }

    pub fn blind_name(&self) -> &'static str {
        match self.blind_index {
            0 => "Small Blind",
            1 => "Big Blind",
            _ => "Boss Blind",
        }
    }

    pub fn selected_preview(&self) -> Option<ScoreBreakdown> {
        let indices = self.selected_indices();
        if indices.is_empty() {
            return None;
        }
        let played: Vec<Card> = indices.iter().map(|&i| self.hand[i]).collect();
        Some(score_hand(&played, &self.jokers, self.discards_left))
    }

    fn sort_hand_by_rank(&mut self) {
        self.hand.sort_by(|a, b| b.rank.cmp(&a.rank));
        self.selected = vec![false; self.hand.len()];
    }

    fn refill_hand(&mut self) {
        if self.deck.remaining() < self.hand_size {
            self.deck.reset_and_shuffle();
        }
        while self.hand.len() < self.hand_size {
            if let Some(card) = self.deck.draw() {
                self.hand.push(card);
            } else {
                break;
            }
        }
        self.sort_hand_by_rank();
    }

    fn selected_indices(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for i in 0..self.selected.len() {
            if self.selected[i] {
                out.push(i);
            }
        }
        out
    }

    fn roll_shop(&mut self) {
        let all = catalog();
        let mut rng = rand::rng();
        let mut slots = Vec::new();
        for _ in 0..2 {
            let idx = rng.random_range(0..all.len());
            slots.push(Some(all[idx].clone()));
        }
        self.shop_jokers = slots;
    }

    pub fn apply(&mut self, action: PlayerAction) {
        match action {
            //Ima add detail to each action the gyu can do and add limits SO NO FIXES ANYMORE IF THIS GOES RIGHT IM TIRED OF PLAYING THE ACTUAL GAME
            PlayerAction::ToggleSelect(idx) => {
                if self.phase != Phase::Playing {
                    return;
                }
                if idx >= self.hand.len() {
                    self.status_message = String::from("Card is out of range.");
                    return;
                }
                let currently = self.selected[idx];
                let count = self.selected.iter().filter(|&&b| b).count();
                if !currently && count >= 5 {
                    self.status_message =
                        String::from("You can only select 5 cards at most.");
                    return;
                }
                self.selected[idx] = !currently;
            }
            PlayerAction::PlaySelected => {
                if self.phase != Phase::Playing {
                    return;
                }
                let indices = self.selected_indices();
                if indices.is_empty() {
                    self.status_message = String::from("Select at least 1 card to play.");
                    return;
                }
                if self.hands_left == 0 {
                    self.phase = Phase::GameOver;
                    return;
                }
                let mut played = Vec::new();
                for i in &indices {
                    played.push(self.hand[*i]);
                }
                let breakdown = score_hand(&played, &self.jokers, self.discards_left);
                self.current_score += breakdown.total;
                self.hands_left -= 1;
                self.status_message = format!(
                    "Played {} for {} ({} x {}).",
                    breakdown.hand_type, breakdown.total, breakdown.chips, breakdown.mult
                );
                self.last_score = Some(breakdown);
                let mut rev = indices.clone();
                rev.reverse();
                for i in rev {
                    self.hand.remove(i);
                }
                self.refill_hand();
                if self.current_score >= self.target_score {
                    let blind_base = match self.blind_index {
                        0 => 3,
                        1 => 4,
                        _ => 5,
                    };
                    let interest = (self.money / 5).min(5);
                    let reward = blind_base + self.hands_left + interest;
                    self.money += reward;
                    self.roll_shop();
                    self.phase = Phase::Shop;
                    self.status_message = format!(
                        "{} cleared! +${} (${blind_base} blind + ${} hands + ${interest} interest).",
                        self.blind_name(),
                        reward,
                        self.hands_left
                    );
                } else if self.hands_left == 0 {
                    self.phase = Phase::GameOver;
                    self.status_message = String::from("Out of hands. Game over.");
                }
            }
            PlayerAction::DiscardSelected => {
                if self.phase != Phase::Playing {
                    return;
                }
                let indices = self.selected_indices();
                if indices.is_empty() {
                    self.status_message = String::from("Select at least 1 card to discard.");
                    return;
                }
                if self.discards_left == 0 {
                    self.status_message = String::from("No discards left.");
                    return;
                }
                let mut rev = indices.clone();
                rev.reverse();
                for i in rev {
                    self.hand.remove(i);
                }
                self.discards_left -= 1;
                self.refill_hand();
                self.status_message = format!("Discarded {} card(s).", indices.len());
            }
            PlayerAction::BuyShopJoker(slot) => {
                if self.phase != Phase::Shop {
                    return;
                }
                if slot >= self.shop_jokers.len() {
                    return;
                }
                if self.jokers.len() >= self.max_jokers {
                    self.status_message = String::from("Joker slots full.");
                    return;
                }
                if let Some(joker) = self.shop_jokers[slot].clone() {
                    if self.money < joker.cost {
                        self.status_message = String::from("Not enough money.");
                        return;
                    }
                    self.money -= joker.cost;
                    self.jokers.push(joker.clone());
                    self.shop_jokers[slot] = None;
                    self.status_message = format!("Bought {}.", joker.name);
                }
            }
            PlayerAction::SellJoker(slot) => {
                if slot >= self.jokers.len() {
                    self.status_message = String::from("No joker in that slot.");
                    return;
                }
                let joker = self.jokers.remove(slot);
                let val = joker.sell_value();
                self.money += val;
                self.status_message = format!("Sold {} for ${val}.", joker.name);
            }
            PlayerAction::SortHand => {
                if self.phase != Phase::Playing {
                    return;
                }
                self.sort_hand_by_rank();
                self.status_message = String::from("Sorted hand by rank.");
            }
            PlayerAction::RerollShop => {
                if self.phase != Phase::Shop {
                    return;
                }
                if self.money < 2 {
                    self.status_message = String::from("Need $2 to reroll.");
                    return;
                }
                self.money -= 2;
                self.roll_shop();
                self.status_message = String::from("Rerolled shop.");
            }
            PlayerAction::NextBlind => {
                if self.phase != Phase::Shop {
                    return;
                }
                self.blind_index += 1;
                if self.blind_index >= 3 {
                    self.blind_index = 0;
                    self.ante += 1;
                }
                if self.ante > 3 {
                    self.phase = Phase::Victory;
                    self.status_message =
                        String::from("You beat the final ante 3. Run complete."); //I will fix this to add infinite antes but for a mvp terminal this is good
                    return;
                }
                self.target_score = Self::blind_target(self.ante, self.blind_index);
                self.current_score = 0;
                self.hands_left = 4;
                self.discards_left = 3;
                self.last_score = None;
                self.deck.reset_and_shuffle();
                self.hand.clear();
                self.refill_hand();
                self.phase = Phase::Playing;
                self.status_message = format!(
                    "Starting Ante {} Blind {} (Target: {}).",
                    self.ante,
                    self.blind_index + 1,
                    self.target_score
                );
            }
        }
    }
}