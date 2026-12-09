use std::io::{Error, ErrorKind};

use crate::player::{Player};
use crate::location::Location;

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
pub struct Game {
    logs: Vec<String>,
    locations: Vec<Location>,
    current_location: usize,
    player: Player
}

impl Game {
    pub fn new() -> Self {
        Self {
            logs: Vec::new(),
            locations: Vec::new(),
            player: Player::new(),
            current_location: 0
        }
    }
    pub fn add_map(&mut self, loc_name: String, path_to_map: String) -> std::io::Result<()> {
        let temp_location: Option<Location> = Location::new(loc_name, &path_to_map);
        match temp_location {
            Some(loc) => { self.locations.push(loc); Ok(())}
            None => {
                Err(Error::new(ErrorKind::InvalidInput, format!("There is no such map as {path_to_map}!")))
            }
        }
        
    }
    pub fn select_location(&mut self, id: usize) -> std::io::Result<()> {
        if id < self.locations.len() {
            self.current_location = id;
            Ok(())
        }
        else {
            Err(Error::new(ErrorKind::InvalidInput, format!("Location ID {id} is out of bounds! (len: {})", self.locations.len())))
        }
    }
    pub fn get_locations(&self) -> &Vec<Location> { &self.locations }
    pub fn get_current_location(&self) -> &Location { &self.locations[self.current_location] }
    pub fn get_map_constrains(&self) -> (u16, u16) { self.get_current_location().map_borders() }
    pub fn get_player(&self) -> &Player { &self.player }
    pub fn get_logs(&self) -> &Vec<String> { &self.logs }
    pub fn push_log(&mut self, log: String) { self.logs.push(log); }
    pub fn flush_log(&mut self) { self.logs.clear(); }
}