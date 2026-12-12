pub struct Player {
    //pub pos: (usize, usize),
    pub inventory: Vec<String>
    //pub state: State
}

impl Player {
    pub fn new() -> Self {
        Self {
            //pos: (15,15),
            inventory: Vec::new()
            //state: State::WANDERING
        }
    }
    //pub fn get_pos(&self) -> (usize, usize) { self.pos.clone() }
    //pub fn set_pos(&mut self, pos: (usize, usize)) { self.pos = pos }
    //pub fn is_fighting(&self) -> bool { self.state == State::COMBAT }
    //pub fn set_state(&mut self, to_state: State) { self.state = to_state }
}