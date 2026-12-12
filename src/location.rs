mod map;
use map::MapWrapper;

pub struct Location {
    // TODO: Location should hold reference like (Direction : Location id)
    name: String,
    map_buffer: MapWrapper,
    location_id: usize
}

impl Location {
    pub fn new(location_name: String, map_filename: &str, id: usize) -> Option<Self> {
        let mut temp_map: MapWrapper = MapWrapper::new();
        // TODO: Add location id into the map header in files
        let res: Result<(), std::io::Error> = temp_map.load_map(map_filename);
        match res {
            Err(_) => { None }
            Ok(_) => {
                Some(Self {
                    name: location_name,
                    map_buffer: temp_map,
                    location_id: id
                })
            }
        }
    }
    pub fn map_borders(&self) -> (u16, u16) { (self.map_buffer.cy, self.map_buffer.cx) }
    pub fn get_map_render(&self) -> String { self.map_buffer.render_map() }
}