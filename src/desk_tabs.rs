use crate::ui_desktop::{acento, borde, MUTED};
use crate::AppState;
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

const TABS: [&str; 8] = [
    "Queue",
    "Directories",
    "Artists",
    "Album Artists",
    "Albums",
    "Genre",
    "Playlists",
    "Search",
];

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let block = Block::default()
        .borders(Borders::BOTTOM)
        .border_style(Style::default().fg(borde(state.color_portada)));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let activo = Style::default()
        .bg(acento(state.color_portada))
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);
    let inactivo = Style::default().fg(MUTED);

    let mut spans = Vec::with_capacity(TABS.len() * 2);
    for (i, tab) in TABS.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("    "));
        }
        let style = if i == 0 { activo } else { inactivo };
        spans.push(Span::styled(format!(" {tab} "), style));
    }

    let paragraph = Paragraph::new(Line::from(spans)).alignment(Alignment::Center);
    f.render_widget(paragraph, inner);
}
