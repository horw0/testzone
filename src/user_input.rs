use ratatui::crossterm::event::{KeyCode, KeyEvent};

#[derive(Debug, Copy, Clone)]
pub enum Directions {
    West, South, North, East
}

#[derive(Debug, Copy, Clone)]
pub enum Input {
    Move(Directions), Look, Talk, Inventory, Ability, Quit
}

impl Input {
    pub fn label(&self) -> &'static str {
        match self {
            Input::Move(Directions::West) => "Move west",
            Input::Move(Directions::South) => "Move south",
            Input::Move(Directions::North) => "Move north",
            Input::Move(Directions::East) => "Move east",
            Input::Look => "look",
            Input::Ability => "do",
            Input::Talk => "talk",
            Input::Inventory => "inventory",
            Input::Quit => "quit",
        }
    }
}

pub struct InputResolver {
    bindings: Vec<(char, Input)>,
}

impl InputResolver {
    pub fn new() -> Self {
        let bindings = vec![
            ('h', Input::Move(Directions::West)),
            ('j', Input::Move(Directions::South)),
            ('k', Input::Move(Directions::North)),
            ('l', Input::Move(Directions::East)),
            ('s', Input::Look),
            ('a', Input::Ability),
            ('i', Input::Inventory),
            ('t', Input::Talk),
            ('q', Input::Quit),
        ];
        Self { bindings }
    }

    pub fn actions(&self) -> impl Iterator<Item = (char, &'static str)> + '_ {
        self.bindings.iter().filter_map(|(k, i)| match i {
            Input::Move(_) => None,
            _ => Some((*k, i.label())),
        })
    }

    pub fn moves(&self) -> impl Iterator<Item = (char, Directions)> + '_ {
        self.bindings.iter().filter_map(|(k, i)| match i {
            Input::Move(d) => Some((*k, *d)),
            _ => None,
        })
    }

    pub fn resolve(&self, key: KeyEvent) -> Option<Input> {
        match key.code {
            KeyCode::Char(c) => self.bindings
                .iter()
                .find(|(k, _)| *k == c)
                .map(|(_, input)| *input),
            _ => None,
        }
    }
}
