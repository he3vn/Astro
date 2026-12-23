//This is going to be where i put all the jokers for now i will restrict it and and as needed but yh wont be too much
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JokerRarity {
    Common,
    Uncommon,
    Rare,
}

#[derive(Debug, Clone)]
pub struct Joker {
    pub id: u32,
    pub name: String,
    //Added descriptions
    pub description: String,
    pub rarity: JokerRarity,
    pub cost: u32,
    pub chip_bonus: u32,
    pub mult_bonus: u32,
    pub discard_chip_bonus: u32,
    pub discard_mult_bonus: u32,
    pub pair_mult_bonus: u32,
    pub x_mult_permille: u32,
}

impl Joker {
    pub fn sell_value(&self) -> u32 {
        (self.cost / 2).max(1)
    }
}

pub fn find_by_id(id: u32) -> Option<Joker> {
    catalog().into_iter().find(|j| j.id == id)
}

pub fn catalog() -> Vec<Joker> {
    vec![
        Joker {
            id: 1,
            name: String::from("Jimbo"),
            description: String::from("THE JOKER ADDS 4 MULT"),
            rarity: JokerRarity::Common,
            cost: 3,
            chip_bonus: 0,
            mult_bonus: 4,
            discard_chip_bonus: 0,
            discard_mult_bonus: 0,
            pair_mult_bonus: 0,
            x_mult_permille: 1000,
        },
        Joker {
            id: 2,
            name: String::from("Banner"),
            description: String::from("+30 Chips per discard left"),
            rarity: JokerRarity::Rare,
            cost: 5,
            chip_bonus: 0,
            mult_bonus: 0,
            discard_chip_bonus: 30,
            discard_mult_bonus: 0,
            pair_mult_bonus: 0,
            x_mult_permille: 1000,
        },
        Joker {
            id: 3,
            name: String::from("Jolly Joker"),
            description: String::from("It gives +8 Mult if u get a pair"), //I cant write the code for pair yet im only describing
            rarity: JokerRarity::Uncommon,
            cost: 3,
            chip_bonus: 0,
            mult_bonus: 0,
            discard_chip_bonus: 0,
            discard_mult_bonus: 0,
            pair_mult_bonus: 8,
            x_mult_permille: 1000,
        },
        Joker {
            id: 4,
            name: String::from("Normal Joker"),
            description: String::from("It gives u +4 Mult"),
            rarity: JokerRarity::Common,
            cost: 2,
            chip_bonus: 0,
            mult_bonus: 4,
            discard_chip_bonus: 0,
            discard_mult_bonus: 0,
            pair_mult_bonus: 0,
            x_mult_permille: 1000,
        },
        Joker {
            id: 5,
            name: String::from("Mystic Summit"),
            description: String::from("+15 Mult when 0 discards left"),
            rarity: JokerRarity::Common,
            cost: 5,
            chip_bonus: 0,
            mult_bonus: 0,
            discard_chip_bonus: 0,
            discard_mult_bonus: 15,
            pair_mult_bonus: 0,
            x_mult_permille: 1000,
        },
        Joker {
            id: 6,
            name: String::from("The Duo"),
            description: String::from("x2 Mult if hand has a Pair"),
            rarity: JokerRarity::Rare,
            cost: 7,
            chip_bonus: 0,
            mult_bonus: 0,
            discard_chip_bonus: 0,
            discard_mult_bonus: 0,
            pair_mult_bonus: 0,
            x_mult_permille: 2000,
        },
        Joker {
            id: 7,
            name: String::from("Blue Joker"),
            description: String::from("+50 Chips"),
            rarity: JokerRarity::Common,
            cost: 4,
            chip_bonus: 50,
            mult_bonus: 0,
            discard_chip_bonus: 0,
            discard_mult_bonus: 0,
            pair_mult_bonus: 0,
            x_mult_permille: 1000,
        },
    ]
}