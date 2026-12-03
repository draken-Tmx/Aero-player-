use crate::ui_desktop::{acento, hsv_a_rgb, mezcla, panel2, rgb_a_hsv, MUTED, TEXT};
use crate::AppState;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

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

fn texto_estado(
    aleatorio: bool,
    automatico: bool,
    acento_color: ratatui::style::Color,
) -> Line<'static> {
    let on_off = |valor: bool| if valor { "on" } else { "off" };

    Line::from(vec![
        Span::styled("shuffle: ", Style::default().fg(MUTED)),
        Span::styled(
            on_off(aleatorio).to_string(),
            Style::default().fg(acento_color),
        ),
        Span::styled(" [r]", Style::default().fg(MUTED)),
        Span::styled("   auto: ", Style::default().fg(MUTED)),
        Span::styled(
            on_off(automatico).to_string(),
            Style::default().fg(acento_color),
        ),
        Span::styled(" [a]", Style::default().fg(MUTED)),
    ])
}

fn logo(state: &AppState, ancho: u16) -> Vec<Line<'static>> {
    let texto = "ＡＥＲＯ　ＰＬＡＹＥＲ";
    let chars: Vec<char> = texto.chars().collect();
    let n = chars.len().max(1);
    let base = acento(state.color_portada);
    let (h, s, _v) = rgb_a_hsv(
        match base {
            Color::Rgb(r, _, _) => r,
            _ => 115,
        },
        match base {
            Color::Rgb(_, g, _) => g,
            _ => 154,
        },
        match base {
            Color::Rgb(_, _, b) => b,
            _ => 237,
        },
    );
    let ahora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as f32 / 1000.0)
        .unwrap_or(0.0);
    let celdas = n as u16 * 2;
    let huecos = (n as u16).saturating_sub(1).max(1);
    let espacio = (ancho.saturating_sub(celdas) / huecos).min(4);
    let ancho_total = celdas + espacio * (n as u16 - 1);
    let margen = ancho.saturating_sub(ancho_total) / 2;

    let mut spans: Vec<Span> = Vec::new();
    if margen > 0 {
        spans.push(Span::raw(" ".repeat(margen as usize)));
    }
    let fase = ((ahora * 6.0) % 1.6) - 0.3;
    for (i, ch) in chars.iter().enumerate() {
        if i > 0 && espacio > 0 {
            spans.push(Span::raw(" ".repeat(espacio as usize)));
        }
        let t = i as f32 / n as f32;
        let dist = (t - fase).abs();
        let brillo = (1.0 - dist * 4.0).clamp(0.0, 1.0);
        let onda = ((t * 14.0 - ahora * 12.0).sin() * 0.5 + 0.5).powi(2);
        let giro = ((t - 0.5) * 35.0) + ((ahora * 18.0).sin() * 15.0);
        let hue = (h + giro).rem_euclid(360.0);
        let sat = (s + 0.2).min(1.0);
        let val = (0.55 + 0.2 * onda + 0.3 * brillo).clamp(0.5, 1.0);
        let mut color = hsv_a_rgb(hue, sat, val);
        let chispa = ((ahora * 25.0) as i64 + i as i64 * 13)
            .wrapping_mul(2654435761)
            .unsigned_abs()
            % 11;
        if chispa == 0 {
            color = Color::Rgb(255, 255, 255);
        }
        spans.push(Span::styled(
            ch.to_string(),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ));
    }

    let mut linea_decor = Vec::new();
    let total = ancho as usize;
    for i in 0..total {
        let t = i as f32 / total.max(1) as f32;
        let barrido = ((t * 1.6 - ahora * 3.0).rem_euclid(1.0) - 0.5).abs();
        let b = (1.0 - barrido * 2.6).clamp(0.0, 1.0);
        let pulso = ((ahora * 9.0 + t * 12.0).sin() * 0.5 + 0.5) * 0.35;
        let c = mezcla(
            panel2(state.color_portada),
            base,
            (b + pulso).clamp(0.0, 1.0),
        );
        linea_decor.push(Span::styled("─", Style::default().fg(c)));
    }

    vec![Line::from(spans), Line::from(linea_decor)]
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

    let izquierda = Paragraph::new(logo(state, columnas[0].width));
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

    let linea_estado = texto_estado(
        state.aleatorio,
        state.automatico,
        acento(state.color_portada),
    );
    let ancho_estado: u16 = linea_estado
        .spans
        .iter()
        .map(|sp| sp.content.chars().count() as u16)
        .sum();
    let inicio_x = columnas[2].x + columnas[2].width.saturating_sub(ancho_estado);
    let fila_estado = columnas[2].y;

    let corte = inicio_x + 16;
    let hits = vec![
        (inicio_x, corte, fila_estado, fila_estado + 1, 0u8),
        (
            corte,
            inicio_x + ancho_estado,
            fila_estado,
            fila_estado + 1,
            1u8,
        ),
    ];
    crate::ui_desktop::registrar_estado(hits);

    let derecha = Paragraph::new(vec![linea_estado, Line::from("")]).alignment(Alignment::Right);
    f.render_widget(derecha, columnas[2]);
}
