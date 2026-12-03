#![allow(dead_code)] // this line prevents compiler warnings

enum Species { Crab, Octopus, Fish, Clam }
enum PoisonType { Acidic, Painful, Lethal }
enum Size { Big, Small }

// Claw has additional information about number of claws and size
// Poison has additional information about the type of poison
enum Weapon {
    Claw(i32, Size),
    Poison(PoisonType),
    None
}

struct SeaCreature {
    species: Species,
    name: String,
    arms: i32,
    legs: i32,
    weapon: Weapon,
}

fn main() {
    let ferris = SeaCreature {
        species: Species::Crab,
        name: String::from("Ferris"),
        arms: 2,
        legs: 4,
        weapon: Weapon::Claw(2, Size::Small),
    };

    match ferris.weapon {
        // number of claws and size is bound to the variables num_claws and size
        Weapon::Claw(num_claws,size) => {
            let size_description = match size {
                Size::Big => "big",
                Size::Small => "small"
            };
            println!("ferris is a crab with {} {} claws", num_claws, size_description)
        },
        _ => println!("ferris is a crab with some other weapon")
    }
}
