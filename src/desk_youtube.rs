use crate::ui_desktop::{acento, borde, panel, MUTED, TEXT};
use crate::{AppState, Modo};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let es_player = matches!(state.modo, Modo::SearchPlay);

    let partes = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(area);

    let titulo = if es_player {
        " youtube player "
    } else {
        " youtube download "
    };

    let entrada = Paragraph::new(state.consulta_youtube)
        .style(Style::default().fg(TEXT).bg(panel(state.color_portada)))
        .block(
            Block::default()
                .title(titulo)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(borde(state.color_portada))),
        );

    f.render_widget(entrada, partes[0]);

    let estado = if state.buscando_youtube {
        "searching..."
    } else if es_player {
        "[Enter] search  [Space] play  [Esc] exit"
    } else {
        "[Enter] search  [Enter] download  [Esc] exit"
    };

    f.render_widget(
        Paragraph::new(estado).style(Style::default().fg(MUTED)),
        partes[1],
    );

    let items: Vec<ListItem> = state
        .resultados_youtube
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let estilo = if i == state.seleccion_youtube {
                Style::default()
                    .bg(acento(state.color_portada))
                    .fg(Color::Black)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(TEXT)
            };

            ListItem::new(format!(" {} - {} [{}]", r.titulo, r.autor, r.duracion)).style(estilo)
        })
        .collect();

    let lista = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(borde(state.color_portada))),
    );

    f.render_widget(lista, partes[2]);
}
