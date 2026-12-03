use crate::ui_desktop::{acento, escalar, fondo};
use crate::AppState;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::Block,
    Frame,
};
use std::cell::RefCell;
use std::time::Instant;

#[derive(Default)]
struct Spring {
    y: Vec<f32>,
    v: Vec<f32>,
    target: Vec<f32>,
    last: Option<Instant>,
}

thread_local! {
    static SPRING: RefCell<Spring> = RefCell::new(Spring::default());
}

const VBLOQUES: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

fn mezcla(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    match (a, b) {
        (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) => {
            let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
            Color::Rgb(mix(r1, r2), mix(g1, g2), mix(b1, b2))
        }
        _ => a,
    }
}

fn gradiente(t: f32, base: Color) -> Color {
    let t = t.clamp(0.0, 1.0);
    let bajo = escalar(base, 100);
    let medio = acento(base);
    let alto = mezcla(acento(base), Color::Rgb(255, 255, 255), 0.55);
    if t < 0.5 {
        mezcla(bajo, medio, t / 0.5)
    } else {
        mezcla(medio, alto, (t - 0.5) / 0.5)
    }
}

pub fn draw(f: &mut Frame, area: Rect, state: &mut AppState) {
    f.render_widget(
        Block::default().style(Style::default().bg(fondo(state.color_portada))),
        area,
    );

    let base_color = state.color_portada;
    let espectro = state.espectro_actual;
    if espectro.is_empty() {
        return;
    }

    let cantidad = (area.width as usize / 3).min(32);
    let altura = area.height as usize;
    if cantidad == 0 || altura == 0 {
        return;
    }

    let maximo = espectro
        .iter()
        .skip(1)
        .map(|(_, valor)| valor.abs())
        .fold(0.0_f32, f32::max);
    let silencio = maximo < 0.004;
    let maximo = maximo.max(0.000001);

    let mut bordes = Vec::with_capacity(cantidad + 1);
    let f_min = 30.0_f32;
    let f_max = 16000.0_f32;
    for i in 0..=cantidad {
        let t = i as f32 / cantidad as f32;
        bordes.push(f_min * (f_max / f_min).powf(t));
    }

    SPRING.with(|cell| {
        let mut st = cell.borrow_mut();
        let ahora = Instant::now();
        let dt = st
            .last
            .map(|l| ahora.duration_since(l).as_secs_f32())
            .unwrap_or(0.016)
            .clamp(0.004, 0.08);
        st.last = Some(ahora);

        if st.y.len() != cantidad {
            st.y = vec![0.0; cantidad];
            st.v = vec![0.0; cantidad];
            st.target = vec![0.0; cantidad];
        }

        let alpha = (-dt / 0.085).exp();
        for i in 0..cantidad {
            let lo = bordes[i];
            let hi = bordes[i + 1];
            let mut pico = 0.0_f32;
            for (freq, valor) in espectro {
                if *freq >= lo && *freq < hi {
                    pico = pico.max(valor.abs());
                }
            }
            let norm = (pico / maximo).clamp(0.0, 1.0);
            let perceptivo = if silencio { 0.0 } else { norm.powf(0.35) };
            let raw = if perceptivo < 0.03 { 0.0 } else { perceptivo };
            st.target[i] = alpha * st.target[i] + (1.0 - alpha) * raw;
        }

        let flow_k = 0.18f32;
        let mut flowed = vec![0.0f32; cantidad];
        for i in 0..cantidad {
            let cur = st.target[i];
            let left = if i > 0 { st.target[i - 1] } else { cur };
            let right = if i + 1 < cantidad {
                st.target[i + 1]
            } else {
                cur
            };
            flowed[i] = (cur + flow_k * (left + right - 2.0 * cur)).clamp(0.0, 1.0);
        }

        let k = 38.0f32;
        let zeta = 0.62f32;
        let c = 2.0 * k.sqrt() * zeta;
        for i in 0..cantidad {
            let a = k * (flowed[i] - st.y[i]) - c * st.v[i];
            st.v[i] += a * dt;
            st.y[i] = (st.y[i] + st.v[i] * dt).clamp(0.0, 1.0);
        }

        let per = 3u16;
        let total_w = cantidad as u16 * per;
        let x0 = area.x + area.width.saturating_sub(total_w) / 2;

        for i in 0..cantidad {
            let x = x0 + i as u16 * per;
            if x + 1 >= area.x + area.width {
                break;
            }
            let alto_f = st.y[i] * altura as f32;
            let llenas = alto_f.floor() as u16;
            let frac = alto_f - llenas as f32;

            for fila in 0..altura as u16 {
                let py = area.y + area.height - 1 - fila;
                let nivel = if fila < llenas {
                    8
                } else if fila == llenas && frac > 0.0 {
                    (frac * 8.0 + 0.5).floor().clamp(0.0, 8.0) as usize
                } else {
                    0
                };
                if nivel == 0 {
                    continue;
                }
                let simbolo = VBLOQUES[nivel];
                let color = gradiente(fila as f32 / (altura - 1).max(1) as f32, base_color);
                for dx in 0..2u16 {
                    if let Some(cell) = f.buffer_mut().cell_mut((x + dx, py)) {
                        cell.set_symbol(&simbolo.to_string());
                        cell.set_fg(color);
                    }
                }
            }
        }
    });
}
