mod world;
use crate::world::{Dic, Item, Attack, Quest, Npc, Location, World};
use serde_json::Value;
use std::path::Path;
use std::fs;
use std::collections::HashMap;

fn open_file(filepath: &str) -> Value {
    let filepath = format!("data/{filepath}.json");
    let json_file_path = Path::new(&filepath);

    let content = fs::read_to_string(json_file_path)
        .expect(&format!("{filepath} : fichier inaccessible."));

    let data: Value = serde_json::from_str(&content)
        .expect(&format!("{filepath} : format invalide."));

    return data;
}

fn parse_items() -> Dic<Item>{
	let mut items: Dic<Item> = HashMap::new();
	let data = open_file("items");

	return items;
}

fn parse_attacks() -> Dic<Attack>{
	let mut attacks: Dic<Attack> = HashMap::new();
	let data = open_file("attacks");

	return attacks;
}

fn parse_quests() -> Dic<Quest>{
	let mut quests: Dic<Quest> = HashMap::new();
	let data = open_file("quests");

	return quests;
}

fn parse_npcs(world: &World) -> Dic<Npc>{
	let mut npcs: Dic<Npc> = HashMap::new();
	let data = open_file("npcs");

	return npcs;
}

fn parse_locations(world: &World) -> Dic<Location>{
	let mut locations: Dic<Location> = HashMap::new();
	let data = open_file("locations");

	return locations;
}

pub fn file_parsing() -> World {
	let mut world_data = World::default();
	world_data.items = parse_items();
	world_data.attacks = parse_attacks();
	world_data.quests = parse_quests();
	world_data.npcs = parse_npcs(&world_data);
	world_data.locations = parse_locations(&world_data);
	return world_data;
}

fn main() {
	let _x = file_parsing();
}
