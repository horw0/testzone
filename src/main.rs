use ratatui::crossterm::event::{self};

mod user_input;
mod ui;
mod game;
mod player;
mod location;

use game::{Game};
use user_input::InputResolver;

fn load_maps(map_list: Vec<String>, game: &mut Game) {
    for map_name in map_list {
        // TODO: Change to map_id and map_location for map modding
        game.add_map(map_name.clone(),format!("src/location/data/{}", map_name))
        .unwrap_or_else(|_| panic!("{} missing or malformed", map_name));
    }
}

fn main() -> std::io::Result<()> {
    let mut game: Game = Game::new();
    load_maps(vec!["level01.map".to_string(), "level02.map".to_string()], &mut game);
    let input_resolver: InputResolver = InputResolver::new();

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| ui::draw(frame, &game, 
                &input_resolver.actions, &input_resolver.moves))?;

            if event::poll(std::time::Duration::from_millis(150))?
                && let event::Event::Key(key) = event::read()? {
                    game.flush_log();
                    if input_resolver.handle_input(&mut game, key) {
                        return Ok(())
                    }
                }
        }
    })
}