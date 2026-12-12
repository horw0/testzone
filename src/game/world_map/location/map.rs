use core::panic;
use std::fs;

pub struct MapWrapper {
    pub cy: u16,
    pub cx: u16,
    pub map_buffer: Vec<String>,
}

impl MapWrapper {
    pub fn new() -> Self {
        Self { cy: 0, cx: 0, map_buffer: Vec::new() }
    }

    pub fn load_map(&mut self, filepath: &str) -> std::io::Result<()> {
        // TODO: Add returning map id from file
        let buf = fs::read_to_string(format!("src/maps/{filepath}"))
        .unwrap_or_else(|_| panic!("Could not find {}", filepath));
        
        let mut lines = buf.lines();

        let header = lines.next().unwrap();
        let mut it = header.split_whitespace();
        let y: u16 = it.next().unwrap().parse().unwrap();
        let x: u16 = it.next().unwrap().parse().unwrap();

        self.cy = y;
        self.cx = x;
        self.map_buffer = lines.take(y.into()).map(str::to_owned).collect();
        Ok(())
    }

    pub fn render_map(&self) -> String {
        self.map_buffer.join("\n")
    }

    pub fn get_tile(&self, y: usize, x: usize) -> char {
        self.map_buffer[y].as_bytes()[x] as char
    }

    pub fn find_glyph(&self, glyph: char) -> Option<(usize, usize)> {
        for (y, row) in self.map_buffer.iter().enumerate() {
            if let Some(x) = row.find(glyph) {
                return Some((y, x));
            }
        }
        None
    }
}