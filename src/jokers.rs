#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum JokerRarity {
    Common,
    Uncommon,
    Rare,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum JokerTrigger {
    Independent,
    OnScored,
    OnDiscard,
    EndOfRound,
}
#[derive(Debug,Clone)]
pub struct Joker {
    pub id:u32,
    pub name:String,
    pub description:String,
    pub rarity:JokerRarity,
    pub trigger:JokerTrigger,
    pub cost:u32,
    pub chip_bonus:u32,
    pub mult_bonus:u32,
    pub discard_mult_bonus:u32,
    pub x_mult_permille:u32,
    pub scaling_chips:u32,
    pub scaling_mult:u32,
}
impl Joker {
    pub fn sell_value(&self) -> u32 {
        (self.cost / 2).max(1)
    }
    pub fn effective_x_mult(&self) -> u32 {
        if self.x_mult_permille == 0 {
            1000
        } else {
            self.x_mult_permille
        }
    }
    pub fn total_chips(&self) -> u32 {
        self.chip_bonus.saturating_add(self.scaling_chips)
    }
    pub fn total_mult(&self,discards_left:u32) -> u32 {
        self.mult_bonus
            .saturating_add(self.scaling_mult)
            .saturating_add(discards_left.saturating_mul(self.discard_mult_bonus))
    }
    pub fn bump_scaling(&mut self,chips:u32,mult:u32) {
        self.scaling_chips=self.scaling_chips.saturating_add(chips);
        self.scaling_mult=self.scaling_mult.saturating_add(mult);
    }
}
pub fn find_by_id(id:u32)->Option<Joker> {
    catalog().into_iter().find(|j| j.id == id)
}
pub fn rarity_pool(rarity:JokerRarity)->Vec<Joker> {
    catalog().into_iter().filter(|j| j.rarity == rarity).collect()
}
pub fn shop_slot_for_seed(seed:u64,ante:u32,blind_index:u32,slot:usize) -> Joker {
    let items=catalog();
    let idx=(seed as usize
        + ante as usize * 7
        + blind_index as usize * 3
        + slot)
        % items.len();
    items[idx].clone()
}
pub fn catalog() -> Vec<Joker> {
    vec![
        Joker{
            id:1,
            name:String::from("Jimbo"),
            description:String::from("THE JOKER ADDS 4 MULT"),
            rarity:JokerRarity::Common,
            trigger:JokerTrigger::Independent,
            cost:3,
            chip_bonus:0,
            mult_bonus:4,
            discard_mult_bonus:0,
            x_mult_permille:1000,
            scaling_chips:0,
            scaling_mult:0,
        },
        Joker {
            id:2,
            name:String::from("Banner"),
            description:String::from("+30 Chips per discard left"),
            rarity:JokerRarity::Rare,
            trigger:JokerTrigger::OnDiscard,
            cost:5,
            chip_bonus:30,
            mult_bonus:0,
            discard_mult_bonus:1,
            x_mult_permille:1000,
            scaling_chips:0,
            scaling_mult:0,
        },
        Joker {
            id:3,
            name:String::from("Jolly Joker"),
            description:String::from("It gives +8 Mult if u get a pair"),
            rarity:JokerRarity::Uncommon,
            trigger:JokerTrigger::OnScored,
            cost:3,
            chip_bonus:0,
            mult_bonus:8,
            discard_mult_bonus:0,
            x_mult_permille:1000,
            scaling_chips:0,
            scaling_mult:0,
        },
        Joker {
            id:4,
            name:String::from("Normal Joker"),
            description:String::from("It gives u +4 Mult"),
            rarity:JokerRarity::Common,
            trigger:JokerTrigger::Independent,
            cost:2,
            chip_bonus:0,
            mult_bonus:4,
            discard_mult_bonus:0,
            x_mult_permille:1000,
            scaling_chips:0,
            scaling_mult:0,
        },
        Joker {
            id:5,
            name:String::from("Astro Joker"),
            description:String::from("+25 Chips and +2 Mult each round"),
            rarity:JokerRarity::Rare,
            trigger:JokerTrigger::EndOfRound,
            cost:7,
            chip_bonus:25,
            mult_bonus:2,
            discard_mult_bonus:0,
            x_mult_permille:1250,
            scaling_chips:10,
            scaling_mult:1,
        }
    ]
}