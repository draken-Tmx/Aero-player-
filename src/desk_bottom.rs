use crate::ui_desktop::{acento, panel2, MUTED};
use crate::AppState;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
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

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let fila = Rect {
        height: 1,
        ..area
    };
    let columnas = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(0), Constraint::Length(14)])
        .split(fila);

    let ancho = columnas[0].width;
    let ratio = if state.duracion_total.is_finite() && state.duracion_total > 0.0 {
        (state.tiempo_actual / state.duracion_total).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let lleno = ((ratio * ancho as f64).round() as u16).min(ancho);
    let vacio = ancho - lleno;

    let mut tramos = Vec::with_capacity(2);
    if lleno > 0 {
        tramos.push(Span::styled(
            "━".repeat(lleno as usize),
            Style::default().fg(acento(state.color_portada)),
        ));
    }
    if vacio > 0 {
        tramos.push(Span::styled(
            "─".repeat(vacio as usize),
            Style::default().fg(panel2(state.color_portada)),
        ));
    }

    f.render_widget(Paragraph::new(Line::from(tramos)), columnas[0]);

    let marca = (ratio * ancho.saturating_sub(1) as f64).round() as u16;
    if let Some(cell) = f
        .buffer_mut()
        .cell_mut((columnas[0].x + marca, columnas[0].y))
    {
        cell.set_symbol("●");
        cell.set_fg(acento(state.color_portada));
    }
    crate::ui_desktop::registrar_progreso(columnas[0].x, columnas[0].y, ancho);

    let tiempos = format!(
        "{} / {}",
        formato_tiempo(state.tiempo_actual),
        formato_tiempo(state.duracion_total)
    );
    f.render_widget(
        Paragraph::new(tiempos)
            .alignment(Alignment::Right)
            .style(Style::default().fg(MUTED)),
        columnas[1],
    );
}
