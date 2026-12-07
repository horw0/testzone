use crate::player::{Player};
//use crate::map;

#[derive(Debug, Copy, Clone)]
pub enum Directions {
    WEST, SOUTH, NORTH, EAST
}

pub struct Move {
    pub key: char,
    pub direction: Directions
}

pub struct Action {
    pub key: char,
    pub label: &'static str,
}

// #[derive(PartialEq)]
// pub enum State {
//     WANDERING, COMBAT
// }

// pub struct Location {
//     pub name: String,
//     pub id: usize
// }

// TODO: Location list
pub struct Game {
    logs: Vec<String>,
    //locations: Vec<Location>,
    player: Player
}

impl Game {
    pub fn new() -> Self {
        Self {
            logs: Vec::new(),
            //locations: Vec::new(),
            player: Player::new()
        }
    }
    //pub fn get_locations(&self) -> &Vec<Location> { &self.locations }
    // pub fn get_map(&self) -> &Vec<Vec<char>> { &self.map }
    pub fn get_player(&self) -> &Player { &self.player }
    pub fn get_logs(&self) -> &Vec<String> { &self.logs }
    pub fn push_log(&mut self, log: String) { self.logs.push(log); }
    pub fn flush_log(&mut self) { self.logs.clear(); }
}