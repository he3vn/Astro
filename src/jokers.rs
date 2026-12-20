//This is going to be where i put all the jokers for now i will restrict it and and as needed but yh wont be too much
#[derive(Debug,Clone)]
pub struct Joker {
    pub id:u32,
    pub name:String,
    //Added descriptions
    pub description: &'static str,
    pub cost:u32,
    pub chip_bonus:u32,
    pub mult_bonus:u32,
    pub x_mult_permille:u32,
}
pub fn catalog() -> Vec<Joker> {
    vec![
        Joker{
            id:1,
            name:String::from("Jimbo"),
            description:"THE JOKER ADDS 4 MULT",
            cost:3,
            chip_bonus:0,
            mult_bonus:4,
            x_mult_permille:1000,
        },
        Joker {
            id:2,
            name:String::from("Banner"),
            description:"+30 Chips per discard left",
            cost:5,
            chip_bonus:30,
            mult_bonus:0,
            x_mult_permille:1000,
        },
        Joker {
            id:3,
            name:String::from("Jolly Joker"),
            description:"It gives +8 Mult if u get a pair" //I cant write the code for pair yet im only describing
            cost:3,
            chip_bonus:0,
            mult_bonus:0,
            x_mult_permille:1000,
        },
        Joker {
            id:4,
            name:String::from("Normal Joker"),
            description:"It gives u +4 Mult"
            cost:2,
            chip_bonus:0,
            mult_bonus:0,
            x_mult_permille:1000,
        }
    ]
}
