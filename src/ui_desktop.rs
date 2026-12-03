use ratatui::widgets::{Clear, Paragraph};
use crate::AppState;
use crate::Modo;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, BorderType, Borders},
    Frame,
};

pub const TEXT: Color = Color::Rgb(216, 214, 232);
pub const MUTED: Color = Color::Rgb(138, 135, 160);
pub const ACCENT: Color = Color::Rgb(115, 154, 237);

use std::sync::Mutex;

static TABS_HIT: Mutex<Vec<(u16, u16, u16, u16, usize)>> = Mutex::new(Vec::new());
static TABLE_HIT: Mutex<Option<(u16, u16, u16, u16, usize)>> = Mutex::new(None);
static PROGRESS_HIT: Mutex<Option<(u16, u16, u16)>> = Mutex::new(None);
static ESTADO_HIT: Mutex<Vec<(u16, u16, u16, u16, u8)>> = Mutex::new(Vec::new());

pub fn registrar_tabs(hits: Vec<(u16, u16, u16, u16, usize)>) {
    if let Ok(mut g) = TABS_HIT.lock() {
        *g = hits;
    }
}

pub fn tab_en(col: u16, row: u16) -> Option<usize> {
    let g = TABS_HIT.lock().ok()?;
    g.iter()
        .find(|(x0, x1, y0, y1, _)| col >= *x0 && col < *x1 && row >= *y0 && row < *y1)
        .map(|(_, _, _, _, i)| *i)
}

pub fn registrar_tabla(x: u16, y: u16, w: u16, h: u16, inicio: usize) {
    if let Ok(mut g) = TABLE_HIT.lock() {
        *g = Some((x, y, w, h, inicio));
    }
}

pub fn registrar_estado(hits: Vec<(u16, u16, u16, u16, u8)>) {
    if let Ok(mut g) = ESTADO_HIT.lock() {
        *g = hits;
    }
}

pub fn estado_en(col: u16, row: u16) -> Option<u8> {
    let g = ESTADO_HIT.lock().ok()?;
    g.iter()
        .find(|(x0, x1, y0, y1, _)| col >= *x0 && col < *x1 && row >= *y0 && row < *y1)
        .map(|(_, _, _, _, i)| *i)
}

pub fn registrar_progreso(x: u16, y: u16, w: u16) {
    if let Ok(mut g) = PROGRESS_HIT.lock() {
        *g = Some((x, y, w));
    }
}

pub fn progreso_en(col: u16, row: u16) -> Option<(u16, u16)> {
    let g = PROGRESS_HIT.lock().ok()?;
    let (x, y, w) = (*g)?;
    if col >= x && col < x.saturating_add(w) && row == y {
        Some((x, w))
    } else {
        None
    }
}

pub fn fila_en(col: u16, row: u16) -> Option<usize> {
    let g = TABLE_HIT.lock().ok()?;
    let (x, y, w, h, inicio) = (*g)?;
    if col >= x && col < x.saturating_add(w) && row >= y && row < y.saturating_add(h) {
        Some(inicio + (row - y) as usize)
    } else {
        None
    }
}

use std::sync::OnceLock;
static FONT_SIZE: OnceLock<(u16, u16)> = OnceLock::new();

pub fn set_font_size(w: u16, h: u16) {
    let _ = FONT_SIZE.set((w, h));
}

pub fn font_size() -> (u16, u16) {
    *FONT_SIZE.get().unwrap_or(&(8, 16))
}

pub fn escalar(color: Color, objetivo: u8) -> Color {
    match color {
        Color::Rgb(r, g, b) => {
            let max = r.max(g).max(b).max(1) as f32;
            let f = objetivo as f32 / max;
            Color::Rgb(
                ((r as f32 * f).round() as u8).max(1),
                ((g as f32 * f).round() as u8).max(1),
                ((b as f32 * f).round() as u8).max(1),
            )
        }
        _ => Color::Rgb(objetivo, objetivo, objetivo),
    }
}

pub fn fondo(color: Color) -> Color {
    escalar(color, 22)
}

pub fn panel(color: Color) -> Color {
    escalar(color, 32)
}

pub fn panel2(color: Color) -> Color {
    escalar(color, 44)
}

pub fn borde(color: Color) -> Color {
    escalar(color, 88)
}

pub fn rgb_a_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == rf {
        60.0 * (((gf - bf) / d) % 6.0)
    } else if max == gf {
        60.0 * ((bf - rf) / d + 2.0)
    } else {
        60.0 * ((rf - gf) / d + 4.0)
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    (if h < 0.0 { h + 360.0 } else { h }, s, max)
}

pub fn hsv_a_rgb(h: f32, s: f32, v: f32) -> Color {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Color::Rgb(
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

pub fn saturar(color: Color, min_sat: f32, min_val: f32) -> Color {
    match color {
        Color::Rgb(r, g, b) => {
            let (h, s, v) = rgb_a_hsv(r, g, b);
            hsv_a_rgb(h, s.max(min_sat), v.max(min_val))
        }
        _ => color,
    }
}

pub fn mezcla(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    match (a, b) {
        (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) => {
            let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
            Color::Rgb(mix(r1, r2), mix(g1, g2), mix(b1, b2))
        }
        _ => a,
    }
}

pub fn acento(color: Color) -> Color {
    match color {
        Color::Rgb(_, _, _) => escalar(color, 165),
        Color::White => Color::Rgb(216, 214, 232),
        _ => ACCENT,
    }
}

pub fn render(f: &mut Frame, state: &mut AppState) {
    let area = f.area();

    let color = state.color_portada;
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(borde(color)))
        .style(Style::default().bg(fondo(color)));
    let inner = outer.inner(area);
    f.render_widget(outer, area);

    match state.modo {
        Modo::Download => {
            crate::desk_download::draw(f, inner, state);
            return;
        }
        Modo::Search | Modo::SearchPlay => {
            crate::desk_youtube::draw(f, inner, state);
            return;
        }
        _ => {}
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(2),
        ])
        .split(inner);

    crate::desk_top::draw(f, rows[0], state);
    crate::desk_tabs::draw(f, rows[1], state);

    let cols_main = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(37), Constraint::Percentage(63)])
        .split(rows[2]);

    crate::desk_cover::draw(f, cols_main[0], state);

    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(6), Constraint::Min(1)])
        .split(cols_main[1]);

    if state.busqueda_activa {
        crate::desk_search::draw(f, right[0], state);
    } else {
        crate::desk_table::draw(f, right[0], state);
    }
    crate::desk_spectrum::draw(f, right[1], state);

    crate::desk_bottom::draw(f, rows[3], state);

    if state.mostrar_ayuda {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(20),
                Constraint::Percentage(60),
                Constraint::Percentage(20),
            ])
            .split(area);

        let horizontal = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(15),
                Constraint::Percentage(70),
                Constraint::Percentage(15),
            ])
            .split(vertical[1]);

        let popup = horizontal[1];

        f.render_widget(Clear, popup);

        let ayuda = Paragraph::new(
            "[Q] Quit\n\
             [M]     Switch mode\n\
             [I] Up / Previous item\n\
             [K] Down / Next item\n\
             [J]       Previous track\n\
             [L]       Next track\n\
             [Space]   Play / Pause\n\
             [A]       Auto play\n\
             [R]      Shuffle\n\
             [V]       YouTube Player\n\
             [S]      YouTube Download\n\
             [/]       Local Search\n\
             H / Esc Close help"
        )
        .block(
            Block::default()
                .title(" Keyboard Shortcuts ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(ACCENT))
                .style(Style::default().bg(Color::Rgb(15, 15, 22))),
        )
        .style(Style::default().fg(TEXT));

        f.render_widget(ayuda, popup);
    }
}

