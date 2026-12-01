use crate::ui_desktop::{acento, MUTED, TEXT};
use crate::AppState;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

fn formato_tiempo(segundos: f64) -> String {
    let total = if segundos.is_finite() && segundos > 0.0 {
        segundos as u64
    } else {
        0
    };
    format!("{:02}:{:02}", total / 60, total % 60)
}

/// Extrae (artista, titulo) de un nombre como
/// "Joji - SLOW DANCING IN THE DARK.K3Qzzggn--s.mp3".
fn parsear_nombre(nombre: &str) -> (String, String) {
    let archivo = nombre.rsplit('/').next().unwrap_or(nombre);
    let sin_extension = match archivo.rfind('.') {
        Some(pos) => &archivo[..pos],
        None => archivo,
    };

    let base = match sin_extension.rfind('.') {
        Some(pos) if sin_extension[pos + 1..].len() == 11 => &sin_extension[..pos],
        _ => sin_extension,
    };

    match base.split_once(" - ") {
        Some((artista, titulo)) if !artista.is_empty() && !titulo.is_empty() => {
            (artista.to_string(), titulo.to_string())
        }
        _ => ("Unknown Artist".to_string(), base.to_string()),
    }
}

fn texto_estado(aleatorio: bool, automatico: bool, acento_color: ratatui::style::Color) -> Line<'static> {
    let on_off = |valor: bool| if valor { "on" } else { "off" };

    Line::from(vec![
        Span::styled("shuffle: ", Style::default().fg(MUTED)),
        Span::styled(
            on_off(aleatorio).to_string(),
            Style::default().fg(acento_color),
        ),
        Span::styled("  auto: ", Style::default().fg(MUTED)),
        Span::styled(
            on_off(automatico).to_string(),
            Style::default().fg(acento_color),
        ),
    ])
}

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let columnas = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(50),
            Constraint::Percentage(25),
        ])
        .split(area);

    let izquierda = Paragraph::new(vec![
        Line::from(Span::styled("[Playing]", Style::default().fg(TEXT))),
        Line::from(Span::styled(
            format!(
                "{} / {}",
                formato_tiempo(state.tiempo_actual),
                formato_tiempo(state.duracion_total)
            ),
            Style::default().fg(MUTED),
        )),
    ]);
    f.render_widget(izquierda, columnas[0]);

    let (artista, titulo) = parsear_nombre(state.nombre_actual);
    let centro = Paragraph::new(vec![
        Line::from(Span::styled(
            titulo,
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("{} - Unknown Album", artista),
            Style::default().fg(MUTED),
        )),
    ])
    .alignment(Alignment::Center);
    f.render_widget(centro, columnas[1]);

    let derecha = Paragraph::new(vec![
        texto_estado(state.aleatorio, state.automatico, acento(state.color_portada)),
        Line::from(""),
    ])
    .alignment(Alignment::Right);
    f.render_widget(derecha, columnas[2]);
}
