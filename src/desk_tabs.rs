use crate::ui_desktop::{acento, borde, MUTED};
use crate::AppState;
use crate::Modo;
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

const TABS: [(&str, &str); 4] = [
    ("Queue", ""),
    ("Search", "/"),
    ("YouTube", "s"),
    ("Downloads", "m"),
];

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let block = Block::default()
        .borders(Borders::BOTTOM)
        .border_style(Style::default().fg(borde(state.color_portada)));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let activo_idx = if matches!(state.modo, Modo::Download) {
        3
    } else if matches!(state.modo, Modo::Search) {
        2
    } else if state.busqueda_activa {
        1
    } else {
        0
    };

    let activo = Style::default()
        .bg(acento(state.color_portada))
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);
    let inactivo = Style::default().fg(MUTED);
    let tecla = Style::default().fg(acento(state.color_portada));

    let mut spans = Vec::with_capacity(TABS.len() * 3);
    for (i, (nombre, atajo)) in TABS.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("    "));
        }
        let estilo = if i == activo_idx { activo } else { inactivo };
        spans.push(Span::styled(format!(" {} ", nombre), estilo));
        if !atajo.is_empty() {
            spans.push(Span::styled(format!("[{}]", atajo), tecla));
        }
    }

    f.render_widget(
        Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
        inner,
    );
}
