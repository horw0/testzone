use ratatui::crossterm::event::{self};

mod game;
use game::{Game};
mod ui;
mod user_input;
use user_input::InputResolver;
mod player;
mod map;

fn main() -> std::io::Result<()> {
    let mut game: Game = Game::new();
    let input_resolver: InputResolver = InputResolver::new();

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| ui::draw(frame, &game, 
                &input_resolver.actions, &input_resolver.moves))?;

            if event::poll(std::time::Duration::from_millis(150))? {
                if let event::Event::Key(key) = event::read()? {
                    game.flush_log();
                    if input_resolver.handle_input(&mut game, key) {
                        return Ok(())
                    }
                }
            }
        }
    })
}