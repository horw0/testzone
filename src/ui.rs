use crate::game::{Game, Move, Action};
//use crate::map;

use ratatui::{
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

const MAP_W: u16 = 30;
const MAP_H: u16 = 30;


pub fn draw(frame: &mut Frame, game: &Game, actions: &[Action], moves: &[Move]) {
    // left column
    let [left, right] = Layout::horizontal([
        Constraint::Length(MAP_W + 2),
        Constraint::Min(0),
    ])
    .areas(frame.area());

    // left column: map on top, actions/moves stacked below
    let [map_area, actions_area, moves_area] = Layout::vertical([
        Constraint::Length(MAP_H + 2),
        Constraint::Length(2 + actions.len() as u16),
        Constraint::Min(0),
    ])
    .areas(left);

    // right column: logs on top, rest reserved for the future
    let [log_area, _spare] = Layout::vertical([
        Constraint::Percentage(70),
        Constraint::Fill(1),
    ])
    .areas(right);

    draw_map(frame, game, map_area);
    draw_actions(frame, actions, actions_area);
    draw_moves(frame, moves, moves_area);
    draw_logs(frame, game, log_area);
}

fn draw_map(frame: &mut Frame, game: &Game, area: Rect) {
    // let text: String = game.get_map()
    //     .iter()
    //     .map(|row| row.iter().collect::<String>())
    //     .collect::<Vec<_>>()
    //     .join("\n");
    let text: String = "TODO!".into();
    // TODO: New map render
    frame.render_widget(
        Paragraph::new(text)
            .block(Block::default().borders(Borders::ALL).title("Map")),
        area,
    );
}

fn draw_actions(frame: &mut Frame, actions: &[Action], area: Rect) {
    let lines: String = actions
        .iter()
        .map(|a| format!("[{}] {}", a.key, a.label))
        .collect::<Vec<_>>()
        .join("\n");

    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL).title("Actions")),
        area,
    );
}

fn draw_moves(frame: &mut Frame, moves: &[Move], area: Rect) {
    let lines: String = moves
        .iter()
        .map(|m| format!("[{}] {:?}", m.key, m.direction))
        .collect::<Vec<_>>()
        .join("\n");

    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL).title("Movement")),
        area,
    );
}

fn draw_logs(frame: &mut Frame, game: &Game, area: Rect) {
    let lines: Vec<Line> = game.get_logs()
        .iter()
        .map(|l| Line::from(l.as_str()))
        .collect();

    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL).title("Logs")),
        area,
    );
}
