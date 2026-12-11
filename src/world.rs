pub struct Stats {
    hp: u32,
    mana: u32,
    strength: u32,
    intelligence: u32,
    agility: u32,
    speed: u32,
    luck: u32,
    level: u32
}

pub struct QuestGiver {
    name: String,
    description: String,
    dialogue: Vec<String>,
    quest_giver: bool,
    Equipment: Vec<Item>,
    stats: Stats
}

pub struct Merchant {
    name: String,
    description: String,
    dialogue: Vec<String>,
    inventory: Vec<Item>
}

pub struct Ennemy {
    name: String,
    description: String,
    Equipment: Vec<Item>,
    Attacks: String,
    stats: Stats
}

pub struct Location {
    name: String,
    description: String,
    quest_givers: Vec<QuestGiver>,
    ennemies: Vec<Ennemy>,
    exits: String
}

pub struct Item {
    name: String,
    description: String,
    obtainable: bool,
    quest_item: bool,
    stats_boost: Stats,
    price: u32
}

pub struct World {
    locations: Vec<Location>,
    quest_givers: Vec<QuestGiver>,
    items: Vec<Item>
}

// Implémenter quêtes (dans Npc ?)
