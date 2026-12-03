use crate::ui_desktop::{acento, borde, MUTED};
use crate::AppState;
use crate::Modo;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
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
    let mut total: u16 = 0;
    for (i, (nombre, atajo)) in TABS.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("    "));
            total += 4;
        }
        let estilo = if i == activo_idx { activo } else { inactivo };
        let ancho = nombre.chars().count() as u16 + 2;
        spans.push(Span::styled(format!(" {} ", nombre), estilo));
        total += ancho;
        if !atajo.is_empty() {
            let ancho_atajo = atajo.chars().count() as u16 + 2;
            spans.push(Span::styled(format!("[{}]", atajo), tecla));
            total += ancho_atajo;
        }
    }

    let inicio_x = inner.x + inner.width.saturating_sub(total) / 2;
    let mut hits = Vec::with_capacity(TABS.len());
    let mut x = inicio_x;
    for (i, (nombre, atajo)) in TABS.iter().enumerate() {
        if i > 0 {
            x += 4;
        }
        let ancho = nombre.chars().count() as u16 + 2;
        hits.push((x, x + ancho, inner.y, inner.y + inner.height, i));
        x += ancho;
        if !atajo.is_empty() {
            x += atajo.chars().count() as u16 + 2;
        }
    }
    crate::ui_desktop::registrar_tabs(hits);

    f.render_widget(
        Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
        inner,
    );
}
