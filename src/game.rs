use crate::player::{Player};
use crate::world_map::WorldMap;
use crate::user_input::Directions;

pub struct Game {
    logs: Vec<String>,
    world_map: WorldMap,
    player: Player
}

impl Game {
    pub fn new() -> Self {
        Self {
            logs: Vec::new(),
            world_map: WorldMap::new(),
            player: Player::new(),
        }
    }

    pub fn move_player(&mut self, direction_to: Directions) {
        self.push_log(format!("You traverse further {direction_to:?}"));
        self.world_map.change_location(direction_to);
    }

    pub fn get_worldmap(&self) -> &WorldMap { &self.world_map }

    pub fn load_maps(&mut self, map_list: Vec<String>) {
        for map_name in map_list {
            // TODO: Change to map_id and map_location for map modding
            self.world_map.add_map(map_name.clone(),format!("src/location/data/{}", map_name))
            .unwrap_or_else(|_| panic!("{} missing or malformed", map_name));
        }
    }
    pub fn get_player(&self) -> &Player { &self.player }
    pub fn get_logs(&self) -> &Vec<String> { &self.logs }
    pub fn push_log(&mut self, log: String) { self.logs.push(log); }
    pub fn flush_log(&mut self) { self.logs.clear(); }
}