use crate::AppState;
use crate::Modo;
use crate::ResultadoYoutube;
use crate::Gota;
use crate::buscar_canciones;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, List, ListItem, Paragraph},
};
use ratatui_image::{StatefulImage, protocol::StatefulProtocol};
use std::time::{Duration, Instant};

pub fn render(f: &mut Frame, state: &mut AppState) {
    let biblioteca = state.biblioteca;
    let mut seleccion = *state.seleccion;
    let mut inicio_lista = *state.inicio_lista;
    let mut alto_biblioteca = *state.alto_biblioteca;
    let color_portada = state.color_portada;
    let nombre_actual = state.nombre_actual.to_string();
    let tiempo_actual = state.tiempo_actual;
    let duracion_total = state.duracion_total;
    let aleatorio = state.aleatorio;
    let automatico = state.automatico;
    let mut portada_estado = state.portada_estado.take();
    let espectro_actual = state.espectro_actual;
    let mut alturas_suaves = std::mem::take(state.alturas_suaves);
    let busqueda_activa = state.busqueda_activa;
    let consulta = state.consulta;
    let seleccion_busqueda = state.seleccion_busqueda;
    let mut gotas = std::mem::take(state.gotas);
    let mut ultimo_frame = *state.ultimo_frame;
    let modo = state.modo;
    let mut logo_estado = state.logo_estado.take();
    let url_descarga = state.url_descarga;
    let estado_descarga = state.estado_descarga;
    let progreso_descarga = state.progreso_descarga;
    let mut nombre_anterior_titulo = std::mem::take(state.nombre_anterior_titulo);
    let mut desplazamiento_titulo = *state.desplazamiento_titulo;
    let mut ultimo_movimiento_titulo = *state.ultimo_movimiento_titulo;
    let buscando_youtube = state.buscando_youtube;
    let consulta_youtube = state.consulta_youtube;
    let resultados_youtube = state.resultados_youtube;
    let seleccion_youtube = state.seleccion_youtube;
    let area = f.area();

    'ui: {

            let mut texto_biblioteca = String::new();

            for (i, cancion) in biblioteca
                .iter()
                .enumerate()
                .skip(inicio_lista)
                
            {
                if i == seleccion {
                    texto_biblioteca.push_str(
                        &format!("> {}\n", cancion)
                    );
                } else {
                    texto_biblioteca.push_str(
                        &format!("  {}\n", cancion)
                    );
                }
            }
            let area=f.area();

            if let Modo::Search = modo {
                let marco = Block::default()
                    .title(" YouTube Search ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color_portada))
                    .style(Style::default().bg(Color::Black));

                let dentro = marco.inner(area);
                f.render_widget(marco, area);

                let secciones = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(3),
                        Constraint::Min(1),
                        Constraint::Length(1),
                    ])
                    .split(dentro);

                let texto_busqueda = if consulta_youtube.is_empty() {
                    "Busca una cancion de internet...".to_string()
                } else {
                    format!("> {}", consulta_youtube)
                };

                let entrada = Paragraph::new(texto_busqueda)
                    .style(Style::default().fg(if consulta_youtube.is_empty() {
                        Color::DarkGray
                    } else {
                        Color::White
                    }))
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(color_portada)),
                    );

                f.render_widget(entrada, secciones[0]);

                let items: Vec<ListItem> = resultados_youtube
                    .iter()
                    .enumerate()
                    .map(|(i, resultado)| {
                        let titulo: String = resultado.titulo.chars().take(58).collect();
                        let autor: String = resultado.autor.chars().take(24).collect();
                        let texto = format!(
                            "{:<60} {:<26} {}",
                            titulo,
                            autor,
                            resultado.duracion
                        );

                        if i == seleccion_youtube {
                            ListItem::new(texto).style(
                                Style::default()
                                    .fg(Color::White)
                                    .bg(Color::Rgb(45, 65, 110))
                                    .add_modifier(Modifier::BOLD),
                            )
                        } else {
                            ListItem::new(texto)
                                .style(Style::default().fg(Color::White))
                        }
                    })
                    .collect();

                let lista = List::new(items).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(color_portada)),
                );

                f.render_widget(lista, secciones[1]);

                let ayuda = if buscando_youtube {
                    "Searching..."
                } else if resultados_youtube.is_empty() {
                    "[Enter] search  [Esc] exit"
                } else {
                    "[Enter] download  [Esc] exit"
                };

                let estado = Paragraph::new(ayuda)
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(Color::Gray));

                f.render_widget(estado, secciones[2]);
                break 'ui;
            }

            if let Modo::Compact = modo {
                let ventana = Block::default()
                    .title(" Aero Player Compact ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color_portada))
                    .style(Style::default().bg(Color::Black));

                let dentro = ventana.inner(area);
                f.render_widget(ventana, area);

                let secciones = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Min(19),
                        Constraint::Length(2),
                        Constraint::Length(3),
                        Constraint::Length(3),
                        Constraint::Min(5),
                    ])
                    .split(dentro);
                    alto_biblioteca = secciones[4]
                        .height
                        .saturating_sub(if busqueda_activa { 5 } else { 2 }).max(1) as usize;


                // PORTADA
                let bloque_portada = Block::default()
                    .title(" NOW PLAYING ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color_portada));

                let area_portada = bloque_portada.inner(secciones[0]);
                f.render_widget(bloque_portada, secciones[0]);

                let segundos_actual = tiempo_actual as u64;
                let segundos_total = duracion_total as u64;

                let tiempo = format!(
                    "{:02}:{:02}",
                    segundos_actual / 60,
                    segundos_actual % 60
                );

                let total = format!(
                    "{:02}:{:02}",
                    segundos_total / 60,
                    segundos_total % 60
                );

                let proporcion = if duracion_total > 0.0 {
                    (tiempo_actual / duracion_total).clamp(0.0, 1.0)
                } else {
                    0.0
                };

                let ancho_barra = (secciones[2].width as usize).saturating_sub(16);
                let llenos = (proporcion * ancho_barra as f64) as usize;

                let barra = format!(
                    "{}{}",
                    "━".repeat(llenos),
                    "─".repeat(ancho_barra.saturating_sub(llenos))
                );

                let progreso = Paragraph::new(format!(
                    "{:<5} {} {:>5}",
                    tiempo,
                    barra,
                    total
                ))
                .alignment(Alignment::Center)
                .style(Style::default().fg(color_portada));

                f.render_widget(progreso, secciones[2]);

                let estado_modos = Paragraph::new(format!(
                    "[r] SHUFFLE: {}  [a] AUTO: {} ",
                    if aleatorio { "ON" } else { "OFF" },
                    if automatico { "ON" } else { "OFF" }
                ))
                .alignment(Alignment::Center)
                .style(Style::default().fg(color_portada));

                f.render_widget(estado_modos, secciones[1]);

                if let Some(portada) = portada_estado.as_mut() {
                    f.render_stateful_widget(
                        StatefulImage::default(),
                        area_portada,
                        portada,
                    );
                }

                // PLAYLIST
                let area_playlist = secciones[4];

                if busqueda_activa {
                    let partes = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([
                            Constraint::Length(3),
                            Constraint::Min(1),
                        ])
                        .split(area_playlist);

                    let barra_busqueda = Paragraph::new(format!("/{}", consulta))
                        .style(
                            Style::default()
                                .fg(Color::White)
                                .bg(Color::Black)
                        )
                        .block(
                            Block::default()
                                .title(" SEARCH ")
                                .borders(Borders::ALL)
                                .border_style(Style::default().fg(color_portada))
                        );

                    f.render_widget(barra_busqueda, partes[0]);

                    let resultados = buscar_canciones(&biblioteca, &consulta);

                    let items: Vec<ListItem> = resultados
                        .iter()
                        .enumerate()
                        .map(|(i, &indice)| {
                            let estilo = if i == seleccion_busqueda {
                                Style::default()
                                    .fg(Color::Black)
                                    .bg(color_portada)
                                    .add_modifier(Modifier::BOLD)
                            } else {
                                Style::default().fg(Color::White)
                            };

                            ListItem::new(format!(" {}", biblioteca[indice]))
                                .style(estilo)
                        })
                        .collect();

                    let lista = List::new(items)
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_style(Style::default().fg(color_portada))
                        );

                    f.render_widget(lista, partes[1]);
                } else {
                    let items_compactos: Vec<ListItem> = biblioteca
                        .iter()
                        .enumerate()
                        .skip(inicio_lista)
                        .map(|(i, cancion)| {
                            let estilo = if i == seleccion {
                                Style::default()
                                    .fg(Color::Black)
                                    .bg(color_portada)
                                    .add_modifier(Modifier::BOLD)
                            } else {
                                Style::default().fg(Color::White)
                            };

                            ListItem::new(format!(" {}", cancion))
                                .style(estilo)
                        })
                        .collect();

                    let playlist = List::new(items_compactos)
                        .block(
                            Block::default()
                                .title(" PLAYLIST ")
                                .borders(Borders::ALL)
                                .border_style(Style::default().fg(color_portada))
                        );

                    f.render_widget(playlist, area_playlist);
                }
                // CONTROLES
                let controles = Paragraph::new(
                    "[j] Previous  [SPACE] Play/Pause  [l] Next [i] Up  [k] Down  [m] Switch mode
                    [/] Search [Esc] Exit search"
                )
                .alignment(Alignment::Center)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(color_portada))
                );

                f.render_widget(controles, secciones[3]);

                break 'ui;
            }

            if let Modo::Download = modo {

                let marco = Block::default()
                    .title(" Aero Player Download")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color_portada))
                    .style(Style::default().bg(Color::Black));

                let dentro = marco.inner(area);
                f.render_widget(marco, area);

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
                    .split(dentro);

                let encabezado = Paragraph::new("AERO")
                    .alignment(Alignment::Center)
                    .style(
                        Style::default()
                            .fg(color_portada)
                            .add_modifier(Modifier::BOLD)
                    );

                let subtitulo = Paragraph::new("M U S I C   O N L Y")
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(color_portada));

                let campo = Paragraph::new(if url_descarga.is_empty() {
                    "Paste URL here..."
                } else {
                    &url_descarga
                })
                .alignment(Alignment::Left)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(color_portada))
                );

                let estado = Paragraph::new(if estado_descarga.is_empty() {
                    "Waiting for URL..."
                } else {
                    &estado_descarga
                })
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::Gray));
                let porcentaje = Paragraph::new(
                    format!("{:.1}%", progreso_descarga)
                )
                .alignment(Alignment::Center)
                .style(Style::default().fg(color_portada));

                let ayuda = Paragraph::new(
                    "[Enter] Confirm  [Esc] exit"
                )
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::DarkGray));

                f.render_widget(encabezado, bloques[1]);

                if let Some(logo) = logo_estado.as_mut() {
                    let area_logo = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([
                            Constraint::Min(0),
                            Constraint::Length(24),
                            Constraint::Min(0),
                        ])
                        .split(bloques[2])[1];

                    f.render_stateful_widget(
                        StatefulImage::default(),
                        area_logo,
                        logo,
                    );
                }
                f.render_widget(subtitulo, bloques[3]);
                f.render_widget(campo, bloques[4]);
                f.render_widget(estado, bloques[5]);
                f.render_widget(porcentaje,bloques[6]);
                f.render_widget(ayuda, bloques[7]);
                break 'ui;
            }

            let ventana = Block::default()
                .title(" Aero Player Full Mode ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(color_portada))
                .style(
                    Style::default()
                        .bg(Color::Black)
                );
            let dentro = ventana.inner(area);
            f.render_widget(ventana, area);

            let secciones = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1),
                    Constraint::Min(8),
                    Constraint::Length(10),
                    Constraint::Length(3),
                    Constraint::Length(1),
                ])
                .split(dentro);
            alto_biblioteca = secciones[2].height.saturating_sub(if busqueda_activa {5} else {2}).max(1) as usize;

            // MENU SUPERIOR

            let menu = Paragraph::new(format!(
                "[r] SHUFFLE: {}  | [a] AUTO: {} ",
                if aleatorio { "ON" } else { "OFF" },
                if automatico { "ON" } else { "OFF" },
            ))
            .style(
                Style::default()
                    .fg(color_portada)
                    .bg(Color::Black)
            )
            .alignment(Alignment::Right);
            f.render_widget(menu, secciones[0]);

            // PANEL CENTRAL

            let paneles = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Length(20),
                    Constraint::Min(0),
                ])
                .split(secciones[1]);

            // BIBLIOTECA
            let area_biblioteca = secciones[2];

            if busqueda_activa {
                let partes = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(3),
                        Constraint::Min(1),
                    ])
                    .split(area_biblioteca);

                let barra_busqueda = Paragraph::new(format!("/{}", consulta))
                    .style(
                        Style::default()
                            .fg(Color::White)
                            .bg(Color::Black)
                    )
                    .block(
                        Block::default()
                            .title(" SEARCH ")
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(color_portada))
                    );

                f.render_widget(barra_busqueda, partes[0]);

                let resultados = buscar_canciones(&biblioteca, &consulta);

                let items: Vec<ListItem> = resultados
                    .iter()
                    .enumerate()
                    .map(|(i, &indice)| {
                        let estilo = if i == seleccion_busqueda {
                            Style::default()
                                .fg(Color::Black)
                                .bg(color_portada)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default()
                                .fg(Color::White)
                                .bg(Color::Black)
                        };

                        ListItem::new(format!("› {}", biblioteca[indice]))
                            .style(estilo)
                    })
                    .collect();

                let lista = List::new(items)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(color_portada))
                    )
                    .style(Style::default().bg(Color::Black));

                f.render_widget(lista, partes[1]);
            } else {
                let bloque_biblioteca = Block::default()
                    .title("Music Library ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color_portada))
                    .style(
                        Style::default()
                            .fg(Color::White)
                            .bg(Color::Black)
                    );

                let items: Vec<ListItem> = biblioteca
                    .iter()
                    .enumerate()
                    .skip(inicio_lista)
                    .map(|(i, cancion)| {
                        if i == seleccion {
                            ListItem::new(format!("› {}", cancion))
                                .style(
                                    Style::default()
                                        .fg(Color::Black)
                                        .bg(color_portada)
                                        .add_modifier(Modifier::BOLD)
                                )
                        } else {
                            ListItem::new(format!("  {}", cancion))
                                .style(
                                    Style::default()
                                        .fg(Color::White)
                                        .bg(Color::Black)
                                )
                        }
                    })
                    .collect();

                let contenido_biblioteca = List::new(items)
                    .block(bloque_biblioteca)
                    .style(Style::default().bg(Color::Black));

                f.render_widget(contenido_biblioteca, area_biblioteca);
            }
            // REPRODUCTOR

            let partes_reproductor = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(14),
                    Constraint::Min(8),
                    Constraint::Length(5),
                ])
                .split(paneles[1]);

            // PORTADA

            let bloque_portada = Block::default()
                .title(" Now Playing ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(color_portada))
                .style(Style::default().bg(Color::Black));

            let area_portada = bloque_portada.inner(partes_reproductor[0]);

            f.render_widget(bloque_portada, partes_reproductor[0]);

            if let Some(portada) = portada_estado.as_mut() {
                f.render_stateful_widget(
                    StatefulImage::default(),
                    area_portada,
                    portada,
                );
            }

            // LLUVIA DIGITAL
            let bloque_lluvia = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(color_portada))
                .style(Style::default().bg(Color::Black));
            let area_lluvia = bloque_lluvia.inner(partes_reproductor[1]);
            f.render_widget(bloque_lluvia, partes_reproductor[1]);
            let ancho = area_lluvia.width;
            let alto = area_lluvia.height;

            if gotas.len() != ancho as usize {
                gotas = (0..ancho)
                    .map(|x| Gota {
                        x,
                        y: -((x as f32 * 7.0) % alto.max(1) as f32),
                        velocidad: 0.4 + ((x * 13 % 12) as f32 / 10.0),
                        longitud: 4 + (x * 9 % 10),
                    })
                    .collect();
            }

            if ultimo_frame.elapsed() >= Duration::from_millis(50) {
                for gota in &mut gotas {
                    gota.y += gota.velocidad;

                    if gota.y - gota.longitud as f32 > alto as f32 {
                        gota.y = -(gota.longitud as f32);
                    }
                }

                ultimo_frame = Instant::now();
            }

            for gota in &gotas {
                for parte in 0..gota.longitud {
                    let fila = gota.y as i32 - parte as i32;

                    if fila >= 0 && fila < alto as i32 {
                        let x = area_lluvia.x + gota.x;
                        let y = area_lluvia.y + fila as u16;

                        let caracter = match (gota.x + fila as u16 + parte) % 17 {
                            0 => 'A',
                            1 => 'E',
                            2 => 'R',
                            3 => 'O',
                            4 => '1',
                            5 => '0',
                            _ => '·',
                        };

                        let estilo = if parte == 0 {
                            Style::default()
                                .fg(Color::White)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default()
                                .fg(color_portada)
                                .add_modifier(Modifier::DIM)
                        };

                        let celda = &mut f.buffer_mut()[(x, y)];
                        celda.set_symbol(&caracter.to_string());
                        celda.set_style(estilo);
                    }
                }
            }
            // INFORMACION Y PROGRESO

            let bloque_info = Block::default()
                .title(" TRACK INFO ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(color_portada))
                .style(Style::default().bg(Color::Black));

            let area_info = bloque_info.inner(partes_reproductor[2]);

            f.render_widget(bloque_info, partes_reproductor[2]);

            let partes_info = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(2),
                    Constraint::Length(1),
                ])
                .split(area_info);
            let ancho_titulo = partes_info[0].width as usize;
            let caracteres_titulo: Vec<char> = nombre_actual.chars().collect();

            if nombre_actual != nombre_anterior_titulo {
                nombre_anterior_titulo.clone_from(&nombre_actual);
                desplazamiento_titulo = 0;
                ultimo_movimiento_titulo = Instant::now();
            }

            let titulo_visible = if caracteres_titulo.len() > ancho_titulo
                && ancho_titulo > 0
            {
                let mut texto_scroll = caracteres_titulo.clone();
                texto_scroll.extend("     ".chars());

                if ultimo_movimiento_titulo.elapsed() >= Duration::from_millis(85) {
                    desplazamiento_titulo =
                        (desplazamiento_titulo + 1) % texto_scroll.len();

                    ultimo_movimiento_titulo = Instant::now();
                }

                (0..ancho_titulo)
                    .map(|i| texto_scroll[(desplazamiento_titulo + i) % texto_scroll.len()])
                    .collect::<String>()
            } else {
                desplazamiento_titulo = 0;
                nombre_actual.clone()
            };

            let informacion = Paragraph::new(vec![
                Line::from(titulo_visible),
                Line::from(" "),
            ])
            .style(Style::default().fg(color_portada))
            .alignment(Alignment::Center);


            f.render_widget(informacion, partes_info[0]);

            let segundos_actual = tiempo_actual as u64;
            let segundos_total = duracion_total as u64;

            let tiempo = format!(
                "{:02}:{:02}",
                segundos_actual / 60,
                segundos_actual % 60
            );

            let total = format!(
                "{:02}:{:02}",
                segundos_total / 60,
                segundos_total % 60
            );

            let ancho_barra = (partes_info[1].width as usize).saturating_sub(16);

            let proporcion = if duracion_total > 0.0 {
                (tiempo_actual / duracion_total).clamp(0.0, 1.0)
            } else {
                0.0
            };

            let llenos = (proporcion * ancho_barra as f64) as usize;

            let barra = format!(
                "{}{}",
                "━".repeat(llenos),
                "─".repeat(ancho_barra.saturating_sub(llenos))
            );

            let texto_progreso = format!(
                "{:<5} {} {:>5}",
                tiempo,
                barra,
                total
            );

            let progreso = Paragraph::new(texto_progreso)
                .style(Style::default().fg(color_portada))
                .alignment(Alignment::Center);

            f.render_widget(progreso, partes_info[1]);

            // VISUALIZADOR 

        let wave = Block::default()
            .title(" AUDIO VISUALIZER ")
            .borders(Borders::ALL)
            .border_style(
                Style::default().fg(color_portada)
            );

        let area_wave = wave.inner(paneles[0]);

        f.render_widget(wave, paneles[0]);

        let cantidad = (area_wave.width as usize / 2).min(32);
        let altura = area_wave.height as usize;

        if !espectro_actual.is_empty() && cantidad > 0 && altura > 0 {
            if alturas_suaves.len() != cantidad {
                alturas_suaves = vec![0.0; cantidad];
            }

            let maximo = espectro_actual
                .iter()
                .skip(1)
                .map(|(_, valor)| valor.abs())
                .fold(0.0_f32, f32::max)
                .max(0.000001);

            let f_min = 35.0_f32;
            let f_max = 16000.0_f32;
            let mut bordes = Vec::with_capacity(cantidad + 1);
            for i in 0..=cantidad {
                let t = i as f32 / cantidad as f32;
                bordes.push(f_min * (f_max / f_min).powf(t));
            }

            for i in 0..cantidad {
                let lo = bordes[i];
                let hi = bordes[i + 1];
                let mut pico = 0.0_f32;
                for (freq, valor) in espectro_actual {
                    if *freq >= lo && *freq < hi {
                        pico = pico.max(valor.abs());
                    }
                }
                let norm = (pico / maximo).clamp(0.0, 1.0);
                let perceptivo = norm.powf(0.35);
                let objetivo = perceptivo * altura as f32;
                let previo = alturas_suaves[i];
                let factor = if objetivo > previo { 0.55 } else { 0.08 };
                alturas_suaves[i] = previo + (objetivo - previo) * factor;
            }

            let total_w = cantidad as u16 * 2;
            let offset = area_wave.width.saturating_sub(total_w) / 2;
            let x0 = area_wave.x + offset;

            let tick = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64
                / 140;

            for i in 0..cantidad {
                let h = (alturas_suaves[i].round() as u16).min(area_wave.height);
                let x = x0 + i as u16 * 2;
                if x >= area_wave.x + area_wave.width {
                    break;
                }
                for y in 0..h {
                    let py = area_wave.y + area_wave.height - 1 - y;
                    let h1 = (x as u64).wrapping_mul(374761393)
                        ^ (py as u64).wrapping_mul(668265263)
                        ^ tick.wrapping_mul(2654435761);
                    let h2 = h1.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    let bit = if (h2 >> 33) & 1 == 0 { "0" } else { "1" };
                    let brillo = if (h2 >> 40) & 3 == 0 {
                        Style::default().fg(color_portada).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(color_portada)
                    };
                    if let Some(cell) = f.buffer_mut().cell_mut((x, py)) {
                        cell.set_symbol(bit);
                        cell.set_style(brillo);
                    }
                    if x + 1 < area_wave.x + area_wave.width {
                        if let Some(cell) = f.buffer_mut().cell_mut((x + 1, py)) {
                            cell.set_symbol(bit);
                            cell.set_style(brillo);
                        }
                    }
                }
            }
        }

            // CONTROLES

            let controles = Paragraph::new(
                "[j] Previous  [k] Down [i]Up  [L] Next  [/] Search  [Esc] Exit search"
            )
            .style(
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Black)
            )
            .alignment(Alignment::Center);

            f.render_widget(controles, secciones[3]);

            // BARRA INFERIOR

            let estado = Paragraph::new(
                "[Q] to quit | [Enter] to select | [Space] to pause | [m] Switch mode | [s] YouTube"
            )
            .style(
                Style::default().fg(Color::Gray)
            );

            f.render_widget(estado, secciones[4]);


    }

    *state.seleccion = seleccion;
    *state.inicio_lista = inicio_lista;
    *state.alto_biblioteca = alto_biblioteca;
    *state.portada_estado = portada_estado;
    *state.alturas_suaves = alturas_suaves;
    *state.gotas = gotas;
    *state.ultimo_frame = ultimo_frame;
    *state.logo_estado = logo_estado;
    *state.nombre_anterior_titulo = nombre_anterior_titulo;
    *state.desplazamiento_titulo = desplazamiento_titulo;
    *state.ultimo_movimiento_titulo = ultimo_movimiento_titulo;
}
