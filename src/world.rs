use serde::Deserialize;
use std::collections::HashMap;

pub type Dic<T> = HashMap<String, T>;

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct ItemStats {
	pub level: u32,
	pub experience: u32,
    pub hp: i32,
    pub mana: i32,
    pub strength: i32,
    pub intelligence: i32,
    pub agility: i32,
    pub speed: i32,
    pub luck: i32
}

pub struct Stats {
	pub level: u32,
	pub experience: u32,
    pub hp: i32,
    pub mana: i32,
    pub strength: i32,
    pub intelligence: i32,
    pub agility: i32,
    pub speed: i32,
    pub luck: i32
}

pub struct Equipment {
	pub head: Option<String>,
	pub torso: Option<String>,
	pub right_hand: Option<String>,
	pub left_hand: Option<String>,
	pub legs: Option<String>,
	pub feet: Option<String>
}

pub struct Player {
	pub name: String,
    pub equipment: Vec<Item>,
    pub attacks: Vec<Attack>,
    pub quests: Vec<Quest>,
    pub stats: Stats
}

pub struct Item {
    pub name: String,
    pub description: String,
    pub obtainable: bool,
    pub quest_item: bool,
    pub consumable: bool,
    pub stats_boost: ItemStats,
    pub price: u32
}

pub struct Quest {			//Trouver un bon moyen de les implémenter
	pub name: String,
	pub description: String,
	pub min_level: u32
}

pub struct Attack {			//Sophistiquer l'implémentation
	pub name: String,
	pub description: String,
	pub damages: u32
}

pub struct Npc {
    pub name: String,
    pub description: String,
    pub dialogue: Vec<String>,
    pub quest_giver: bool,
	pub merchant: bool,
	pub enemy: bool, 
    pub equipment: Equipment,
    pub inventory: Vec<Item>,
    pub attacks: Vec<Attack>,
    pub quests: Vec<Quest>,
    pub stats: Stats
}

pub struct Location {
    pub name: String,
    pub description: String,
    pub hidden: bool,
    pub npcs: Vec<Npc>,
    pub items: Vec<Item>,
    pub exits: Vec<Location>
}

#[derive(Default)]
pub struct World {
    pub items: Dic<Item>,
    pub attacks: Dic<Attack>,
    pub quests: Dic<Quest>, //A remplacer par Vec<Quest>
    pub npcs: Dic<Npc>,
    pub locations: Dic<Location>,
    pub players: Dic<Player> //A remplacer par Vec<Player>
}

// Implémenter quêtes (dans Npc ?)
