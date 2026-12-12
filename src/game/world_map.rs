use std::io::{Error, ErrorKind};
use crate::user_input::Directions;

mod location;
use location::Location;

pub struct WorldMap {
    locations: Vec<Location>,
    current_location: usize,
}

impl WorldMap {
    pub fn new() -> Self {
        Self {
            locations: Vec::new(),
            current_location: 0
        }
    }
    pub fn render_current_map(&self) -> String {
        self.get_current_location().get_map_render()
    }
    pub fn add_map(&mut self, loc_name: String, path_to_map: String) -> std::io::Result<()> {
        let temp_location: Option<Location> = Location::new(loc_name, &path_to_map, self.locations.len() + 1);
        match temp_location {
            Some(loc) => { self.locations.push(loc); Ok(())}
            None => {
                Err(Error::new(ErrorKind::InvalidInput, format!("There is no such map as {path_to_map}!")))
            }
        }
        
    }
    pub fn change_location(&mut self, move_direction: Directions) {
        // TODO: Take id from (Direction : map_id) binding from current_location, move to id
    }
    //pub fn get_locations(&self) -> &Vec<Location> { &self.locations }
    pub fn get_current_location(&self) -> &Location { &self.locations[self.current_location] }
    pub fn get_map_constrains(&self) -> (u16, u16) { self.get_current_location().map_borders() }
}