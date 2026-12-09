use crate::game::{Game, Move, Action};

use ratatui::{
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, game: &Game, actions: &[Action], moves: &[Move]) {
    let (map_h, map_w) = game.get_map_constrains();
    // left column
    let [left, right] = Layout::horizontal([
        Constraint::Length(map_w + 2),
        Constraint::Min(0),
    ])
    .areas(frame.area());

    // left column: map on top, actions/moves stacked below
    let [map_area, actions_area, moves_area] = Layout::vertical([
        Constraint::Length(map_h + 2),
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
    let text: String = game.get_current_location().get_map_render();
    // TODO: Make canvas?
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
