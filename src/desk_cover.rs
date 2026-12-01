use crate::ui_desktop::{acento, borde, font_size, panel, MUTED};
use crate::AppState;
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::Style,
    widgets::{Block, Borders, Paragraph},
};
use ratatui_image::{FilterType, Resize, StatefulImage};

pub fn draw(f: &mut Frame, area: Rect, state: &mut AppState) {
    let block = Block::default()
        .borders(Borders::RIGHT)
        .border_style(Style::default().fg(borde(state.color_portada)))
        .style(Style::default().bg(panel(state.color_portada)));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let (cw, ch) = font_size();
    let cell_w = cw.max(1) as f32;
    let cell_h = ch.max(1) as f32;
    let panel_w = inner.width as f32 * cell_w;
    let panel_h = inner.height as f32 * cell_h;
    let aspecto = state.portada_aspecto.max(0.1);
    let mut img_w = panel_w;
    let mut img_h = img_w / aspecto;
    if img_h > panel_h {
        img_h = panel_h;
        img_w = img_h * aspecto;
    }
    let w_cells = ((img_w / cell_w).round() as u16).min(inner.width).max(1);
    let h_cells = ((img_h / cell_h).round() as u16).min(inner.height).max(1);

    let centrada = Rect {
        x: inner.x + inner.width.saturating_sub(w_cells) / 2,
        y: inner.y + inner.height.saturating_sub(h_cells) / 2,
        width: w_cells,
        height: h_cells,
    };

    if let Some(portada) = state.portada_estado.as_mut() {
        f.render_stateful_widget(
            StatefulImage::default().resize(Resize::Fit(Some(FilterType::Lanczos3))),
            centrada,
            portada,
        );
    } else {
        let linea = Rect {
            y: centrada.y + centrada.height / 2,
            height: 1,
            ..centrada
        };
        let aviso = Paragraph::new("no cover")
            .alignment(Alignment::Center)
            .style(Style::default().fg(MUTED).bg(panel(state.color_portada)));
        f.render_widget(aviso, linea);
    }
    let _ = acento(state.color_portada);
}
