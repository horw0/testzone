mod map;
use map::MapWrapper;

pub struct Location {
    name: String,
    map_buffer: MapWrapper,
}
impl Location {
    pub fn new(location_name: String, map_filename: &str) -> Option<Self> {
        let mut temp_map: MapWrapper = MapWrapper::new();
        let res: Result<(), std::io::Error> = temp_map.load_map(map_filename);
        match res {
            Err(_) => { None }
            Ok(_) => {
                Some(Self {
                    name: location_name,
                    map_buffer: temp_map
                })
            }
        }
    }
    pub fn map_borders(&self) -> (u16, u16) { (self.map_buffer.cy, self.map_buffer.cx) }
    pub fn get_map_render(&self) -> String { self.map_buffer.render_map() }
}