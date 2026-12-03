use crate::ui_desktop::{acento, borde, panel, MUTED, TEXT};
use crate::AppState;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use ratatui_image::StatefulImage;

pub fn draw(f: &mut Frame, area: Rect, state: &mut AppState) {
    let bloques = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(2),
            Constraint::Length(9),
            Constraint::Length(2),
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(area);

    let titulo = Paragraph::new("AERO").alignment(Alignment::Center).style(
        Style::default()
            .fg(acento(state.color_portada))
            .add_modifier(Modifier::BOLD),
    );
    f.render_widget(titulo, bloques[1]);

    if let Some(logo) = state.logo_estado.as_mut() {
        let area_logo = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Min(0),
                Constraint::Length(24),
                Constraint::Min(0),
            ])
            .split(bloques[2])[1];
        f.render_stateful_widget(StatefulImage::default(), area_logo, logo);
    }

    let subtitulo = Paragraph::new("M U S I C   O N L Y")
        .alignment(Alignment::Center)
        .style(Style::default().fg(acento(state.color_portada)));
    f.render_widget(subtitulo, bloques[3]);

    let campo = Paragraph::new(if state.url_descarga.is_empty() {
        "Paste URL here..."
    } else {
        state.url_descarga
    })
    .style(Style::default().fg(TEXT).bg(panel(state.color_portada)))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(borde(state.color_portada))),
    );
    f.render_widget(campo, bloques[4]);

    let estado = Paragraph::new(if state.estado_descarga.is_empty() {
        "Waiting for URL..."
    } else {
        state.estado_descarga
    })
    .alignment(Alignment::Center)
    .style(Style::default().fg(MUTED));
    f.render_widget(estado, bloques[5]);

    let porcentaje = Paragraph::new(format!("{:.1}%", state.progreso_descarga))
        .alignment(Alignment::Center)
        .style(Style::default().fg(acento(state.color_portada)));
    f.render_widget(porcentaje, bloques[6]);
}
