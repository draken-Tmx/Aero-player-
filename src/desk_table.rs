use crate::ui_desktop::{acento, borde, MUTED, TEXT};
use crate::AppState;
use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    text::Text,
    widgets::{
        Block, Borders, Cell, Row, Scrollbar, ScrollbarOrientation, ScrollbarState, Table,
        TableState,
    },
    Frame,
};

fn es_video_id(s: &str) -> bool {
    s.len() == 11
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn quitar_video_id(nombre: &mut String) {
    let recortado = nombre.trim_end();
    if let Some(cierre) = recortado.chars().last() {
        if cierre == ']' || cierre == ')' {
            let apertura = if cierre == ']' { '[' } else { '(' };
            if let Some(pos) = recortado.rfind(apertura) {
                let interior = &recortado[pos + apertura.len_utf8()..recortado.len() - 1];
                if es_video_id(interior) {
                    let mut base = recortado[..pos].to_string();
                    base.truncate(base.trim_end().len());
                    *nombre = base;
                    return;
                }
            }
        }
    }

    if let Some(candidato) = recortado.get(recortado.len().saturating_sub(11)..) {
        if es_video_id(candidato) {
            let mut base = recortado[..recortado.len() - 11].to_string();
            base.truncate(base.trim_end().len());
            *nombre = base;
        }
    }
}

fn parsear(nombre: &str) -> (String, String) {
    let sin_extension = match nombre.rsplit_once('.') {
        Some((base, ext)) if !base.is_empty() && !ext.is_empty() => base,
        _ => nombre,
    };
    let mut base = sin_extension.trim().to_string();
    quitar_video_id(&mut base);

    match base.split_once(" - ") {
        Some((artista, titulo)) => (artista.trim().to_string(), titulo.trim().to_string()),
        None => ("Unknown Artist".to_string(), base.trim().to_string()),
    }
}

pub fn draw(f: &mut Frame, area: Rect, state: &mut AppState) {
    if area.width < 2 || area.height == 0 {
        return;
    }

    let alto = area.height.saturating_sub(2).max(1) as usize;
    *state.alto_biblioteca = alto;
    crate::ui_desktop::registrar_tabla(
        area.x,
        area.y + 1,
        area.width.saturating_sub(1),
        alto as u16,
        *state.inicio_lista,
    );

    let inicio = (*state.inicio_lista).min(state.biblioteca.len());
    let seleccion = *state.seleccion;

    let filas: Vec<Row> = state
        .biblioteca
        .iter()
        .skip(inicio)
        .take(alto)
        .map(|nombre| {
            let (artista, titulo) = parsear(nombre);
            Row::new(vec![
                Cell::from(artista),
                Cell::from(titulo),
                Cell::from(Text::from("Unknown Album").style(Style::default().fg(MUTED))),
                Cell::from(""),
            ])
            .style(Style::default().fg(TEXT))
        })
        .collect();

    let encabezado = Row::new(vec![
        Cell::from("Artist"),
        Cell::from("Title"),
        Cell::from("Album"),
        Cell::from("Len"),
    ])
    .style(Style::default().fg(MUTED).add_modifier(Modifier::BOLD));

    let tabla = Table::new(
        filas,
        [
            Constraint::Percentage(22),
            Constraint::Percentage(32),
            Constraint::Percentage(36),
            Constraint::Percentage(10),
        ],
    )
    .header(encabezado)
    .column_spacing(1)
    .row_highlight_style(
        Style::default()
            .bg(acento(state.color_portada))
            .fg(Color::Black)
            .add_modifier(Modifier::BOLD),
    )
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(borde(state.color_portada))),
    );

    let indice = seleccion.saturating_sub(inicio);
    let seleccionado = (indice < alto).then_some(indice);
    let mut tabla_estado = TableState::default().with_selected(seleccionado);

    let area_tabla = Rect {
        width: area.width.saturating_sub(1),
        ..area
    };
    f.render_stateful_widget(tabla, area_tabla, &mut tabla_estado);

    let largo = state.biblioteca.len().saturating_sub(1);
    let mut barra_estado = ScrollbarState::new(largo).position(seleccion.min(largo));
    let barra = Scrollbar::default()
        .orientation(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("▲"))
        .end_symbol(Some("▼"))
        .track_symbol(Some("│"))
        .thumb_symbol("█")
        .track_style(Style::default().fg(borde(state.color_portada)))
        .thumb_style(Style::default().fg(acento(state.color_portada)));
    let area_barra = Rect {
        x: area.x + area.width - 1,
        width: 1,
        ..area
    };
    f.render_stateful_widget(barra, area_barra, &mut barra_estado);
}
