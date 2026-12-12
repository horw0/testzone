use ratatui::crossterm::event::{self};

mod user_input;
mod ui;
mod world_map;
mod game;
mod player;
mod location;

use game::{Game};
use user_input::{InputResolver, Input};

fn main() -> std::io::Result<()> {
    let mut game: Game = Game::new();
    let input_resolver: InputResolver = InputResolver::new();   
    game.load_maps(vec![
        "level01.map".to_string(),
        "level02.map".to_string()]
    );
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| ui::draw(frame, &game, 
                &input_resolver))?;

            if event::poll(std::time::Duration::from_millis(150))?
                && let event::Event::Key(key) = event::read()? {
                    game.flush_log();
                    let user_input = input_resolver.resolve(key);
                    match user_input {
                        Some(Input::Quit) => { return Ok(())},
                        Some(Input::Move(dir)) => {
                            game.move_player(dir)
                        },
                        Some(Input::Inventory) => {
                            game.push_log(format!("Inventory contents: {:?}", game.get_player().inventory));
                        }
                        Some(Input::Look) => { game.push_log("Nothing to scan yet.".into());}
                        Some(Input::Talk) => { game.push_log("Noone to talk to yet.".into());}
                        Some(Input::Ability) => {
                            game.push_log("Nothing to do yet.".into());
                            // TODO actions
                        }
                        None => { }
                    }
                }
        }
    })
}