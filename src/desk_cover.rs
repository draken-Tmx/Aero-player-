use crate::ui_desktop::{borde, panel, MUTED};
use crate::AppState;
use ratatui::{
    layout::{Alignment, Rect},
    style::Style,
    widgets::{Block, Borders, Paragraph},
    Frame,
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

    if let Some(portada) = state.portada_desktop.as_mut() {
        f.render_stateful_widget(
            StatefulImage::default().resize(Resize::Scale(Some(FilterType::Lanczos3))),
            inner,
            portada,
        );
    } else {
        let linea = Rect {
            y: inner.y + inner.height / 2,
            height: 1,
            ..inner
        };
        let aviso = Paragraph::new("no cover")
            .alignment(Alignment::Center)
            .style(Style::default().fg(MUTED).bg(panel(state.color_portada)));
        f.render_widget(aviso, linea);
    }
}
