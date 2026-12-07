use ratatui::crossterm::event::{KeyCode, KeyEvent};
use crate::game::{Directions, Action, Move, Game};

pub struct InputResolver {
    pub actions: Vec<Action>,
    pub moves: Vec<Move>,
}

impl InputResolver {
    pub fn new() -> Self {
        Self {
            actions: vec![
                Action { key: 's', label: "scan" },
                Action { key: 'i', label: "inventory" },
                Action { key: 't', label: "talk" },
                Action { key: 'q', label: "quit" },
            ],
            moves: vec![
                Move { key: 'h', direction: Directions::WEST },
                Move { key: 'j', direction: Directions::SOUTH },
                Move { key: 'k', direction: Directions::NORTH },
                Move { key: 'l', direction: Directions::EAST },
            ],
        }
    }
    pub fn handle_input(&self, game: &mut Game, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('q') => return true,
            KeyCode::Char(c) if self.moves.iter().any(|m| m.key == c) => {
                let mv: &Move = self.moves.iter().find(|m| m.key == c).unwrap();
                game.push_log(format!("Moving {:?}", mv.direction));
                // TODO movement across locations
                return false;
            }
            KeyCode::Char(c) if self.actions.iter().any(|a| a.key == c) => {
                let act: &Action = self.actions.iter().find(|a| a.key == c).unwrap();
                game.push_log(format!("Doing: {}", act.label));
                match act {
                    Action { key: 'i', .. } => game.push_log(format!("Inventory contents: {:?}", &game.get_player().inventory)),
                    Action { key: 's', .. } => game.push_log("Nothing to scan yet.".into()),
                    Action { key: 't', .. } => game.push_log("Noone to talk to yet.".into()),
                    _ => game.push_log("Unknown action!".into()),
                    // TODO more actions
                }
                return false;
            }
            _ => { return false }
        }
    }
}