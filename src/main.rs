mod world;
use crate::world::{Dic, Item, Attack, Quest, Npc, Location, World};
use serde_json::Value;
use serde_json;
use std::path::Path;
use std::fs;

fn open_file(filepath: &str) -> Value {
    let filepath = format!("data/{filepath}.json");
    let json_file_path = Path::new(&filepath);

    let content = match fs::read_to_string(json_file_path) {
            Ok(value) => value,
            Err(_) => {println!("{}", &format!("{filepath} : fichier inaccessible."));
                       std::process::exit(1);
                   },
        };

    let data: Value = serde_json::from_str(&content)
        .expect(&format!("{filepath} : format invalide."));

    return data;
}

fn parse_items() -> Dic<Item> {
    let data = open_file("items");
    let items: Dic<Item> = serde_json::from_value(data).unwrap();
    return items;
}

fn parse_attacks() -> Dic<Attack>{
	let data = open_file("attacks");
	let attacks: Dic<Attack> = serde_json::from_value(data).unwrap();
	return attacks;
}

fn parse_quests() -> Dic<Quest>{
	let data = open_file("quests");
	let quests: Dic<Quest> = serde_json::from_value(data).unwrap();
	return quests;
}

fn parse_npcs() -> Dic<Npc>{
	let data = open_file("npcs");
	let npcs: Dic<Npc> = serde_json::from_value(data).unwrap();
	return npcs;
}

fn parse_locations(_world: &World) -> Dic<Location>{
	let data = open_file("locations");
	let locations: Dic<Location> = serde_json::from_value(data).unwrap();
	return locations;
}

pub fn file_parsing() -> World {
	let mut world_data = World::default();
	world_data.items = parse_items();
	world_data.attacks = parse_attacks();
	world_data.quests = parse_quests();
	world_data.npcs = parse_npcs();
	world_data.locations = parse_locations(&world_data);
	return world_data;
}

fn main() {
	let mut _x = file_parsing();
}
