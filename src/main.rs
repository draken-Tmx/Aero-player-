
// IMPORTS
mod config;
use std::sync::mpsc;
use std::time::{Duration,Instant};
use spectrum_analyzer::{
    samples_fft_to_spectrum,
    FrequencyLimit,
};
use spectrum_analyzer::windows::hann_window;
use spectrum_analyzer::scaling::divide_by_N;
use std::fs;
use std::fs::File;
use std::io;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{
        enable_raw_mode,
        disable_raw_mode,
        EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    widgets::{Block, Borders, Paragraph,List,ListItem},
    layout::{Layout, Direction, Constraint, Alignment},
    style::{Style, Color,Modifier},
    text::{Line},
};

use ratatui_image::{
    picker::Picker,
    StatefulImage,
    protocol::StatefulProtocol,
};

use lofty::{read_from_path, file::{TaggedFileExt,AudioFile}};

use symphonia::core::{
    audio::SampleBuffer,
    io::MediaSourceStream,
    probe::Hint,
};

use symphonia::default::get_probe;

use psimple::Simple;
use pulse::sample::{Format, Spec};

struct Gota {
    x: u16,
    y: f32,
    velocidad: f32,
    longitud: u16,
}

//REPRODUCCION
fn siguiente_aleatoria(actual: usize, total: usize) -> usize {
    use rand::Rng;

    if total <= 1 {
        return actual;
    }

    let mut rng = rand::rng();
    let mut siguiente = rng.random_range(0..total);

    while siguiente == actual {
        siguiente = rng.random_range(0..total);
    }

    siguiente
}
fn reproducir(
    ruta:String,
    activo:Arc<AtomicBool>,
    pausado:Arc<AtomicBool>,
    tx:mpsc::Sender<Vec<(f32,f32)>>,
    tx_progreso: mpsc::Sender<(f64, f64)>,
    tx_fin: mpsc::Sender<()>,
){
    let mut muestras_fft: Vec<f32> = Vec::with_capacity(2048);
    let archivo=match File::open(&ruta){
        Ok(archivo)=>archivo,
        Err(_)=>return,

    };

    let mss = MediaSourceStream::new(
        Box::new(archivo),
        Default::default(),
    );

    let mut hint = Hint::new();
    hint.with_extension("mp3");

    let probed = match get_probe().format(
        &hint,
        mss,
        &Default::default(),
        &Default::default(),
    ) {
        Ok(probed) => probed,
        Err(_) => return,
    };

    let mut formato = probed.format;

    let pista = match formato
        .tracks()
        .iter()
        .find(|pista| {
            pista.codec_params.codec
                != symphonia::core::codecs::CODEC_TYPE_NULL
        })
    {
        Some(pista) => pista,
        None => return,
    };

    let id_pista = pista.id;

    let frecuencia = pista
        .codec_params
        .sample_rate
        .unwrap_or(48000);
    let duracion=read_from_path(&ruta)
        .ok()
        .map(|archivo|{
          archivo.properties().duration().as_secs_f64()
        })
        .unwrap_or(0.0);
    let mut muestras_reproducidas: u64=0; 

    let canales = pista
        .codec_params
        .channels
        .map(|canales| canales.count() as u8)
        .unwrap_or(2);

    let mut decodificador = match symphonia::default::get_codecs()
        .make(&pista.codec_params, &Default::default())
    {
        Ok(decodificador) => decodificador,
        Err(_) => return,
    };

    let spec = Spec {
        format: Format::S16NE,
        channels: canales,
        rate: frecuencia,
    };

    let audio = match Simple::new(
        None,
        "Aero Player",
        pulse::stream::Direction::Playback,
        None,
        "PlayBack",
        &spec,
        None,
        None,
    ) {
        Ok(audio) => audio,
        Err(_) => return,
    };
    let mut termino_normal = false;
    while activo.load(Ordering::Relaxed) {
        while pausado.load(Ordering::Relaxed)
            && activo.load(Ordering::Relaxed)
        {
            std::thread::sleep(Duration::from_millis(10));
        }
        if !activo.load(Ordering::Relaxed){
            break;
        }
        let paquete = match formato.next_packet() {
            Ok(paquete) => paquete,
            Err(_) => {
                termino_normal=true;
                break;
            }
        };

        if paquete.track_id() != id_pista {
            continue;
        }

        let audio_decodificado = match decodificador.decode(&paquete) {
            Ok(audio) => audio,
            Err(_) => continue,
        };

        let mut buffer = SampleBuffer::<i16>::new(
            audio_decodificado.capacity() as u64,
            *audio_decodificado.spec(),
        );

        buffer.copy_interleaved_ref(audio_decodificado);

        for frame in buffer.samples().chunks(canales as usize) {
            let mono = frame.iter()
                .map(|s| *s as f32)
                .sum::<f32>() / frame.len() as f32 / i16::MAX as f32;

            muestras_fft.push(mono);
        }

        if muestras_fft.len() >= 2048 {
            let ventana = hann_window(&muestras_fft[..2048]);

            if let Ok(espectro) = samples_fft_to_spectrum(
                &ventana,
                frecuencia,
                FrequencyLimit::All,
                Some(&divide_by_N),
            ) {
                let _ = tx.send(espectro.to_vec());
            }

            muestras_fft.drain(..2048);
        }

        if audio
            .write(bytemuck::cast_slice(buffer.samples()))
            .is_err()
        {
            break;
        }

        muestras_reproducidas +=
            (buffer.samples().len() / canales as usize) as u64;

        let tiempo_actual =
            muestras_reproducidas as f64 / frecuencia as f64;

        let _ = tx_progreso.send((tiempo_actual, duracion));
            }

    let _ = audio.drain();
    if termino_normal && activo.load(Ordering::Relaxed){
        let _=tx_fin.send(());
    }
    activo.store(false, Ordering::Relaxed);
}



fn main() -> io::Result<()> {
    let configuracion = config::cargar_config()?;
    let ruta_musica = configuracion.music_dir;
    let canciones = fs::read_dir(&ruta_musica)?;
    let mut biblioteca: Vec<String> = Vec::new();

    for cancion in canciones {
    let cancion = cancion?;

    if !cancion.file_type()?.is_file() {
        continue;
    }

    let ruta = cancion.path();

    let extension = ruta
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();

    let formatos = [
        "mp3", "flac", "wav", "ogg",
        "opus", "m4a", "aac", "aiff",
        "alac", "ape", "mp2",
    ];

    if formatos.contains(&extension.as_str()) {
        biblioteca.push(
            cancion.file_name().to_string_lossy().to_string()
        );
    }
}

    biblioteca.sort();

    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;

    let picker = Picker::from_query_stdio().unwrap();

    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut run = true;
    let mut seleccion: usize = 0;
    let mut inicio_lista: usize = 0;
    let mut aleatorio = false;
    let mut automatico = false;

    let mut portada_estado: Option<StatefulProtocol> = None;
    let mut color_portada = Color::White;

    let mut nombre_actual = String::from("Nothing Playing");
    let mut nombre_anterior_titulo = String::new();
    let mut desplazamiento_titulo: usize = 0;
    let mut ultimo_movimiento_titulo = Instant::now();

    let mut audio_activo: Option<Arc<AtomicBool>> = None;
    let mut audio_pausado: Option<Arc<AtomicBool>> = None;
    let (tx, rx) = mpsc::channel::<Vec<(f32, f32)>>();
    let (tx_progreso, rx_progreso) = mpsc::channel::<(f64, f64)>();
    let (tx_fin, rx_fin) = mpsc::channel::<()>();
    let mut tiempo_actual = 0.0;
    let mut duracion_total = 0.0;
    let mut espectro_actual: Vec<(f32, f32)> = Vec::new();
    let mut alturas_suaves: Vec<f32> = Vec::new();
    let mut alto_biblioteca = 0usize;
    let mut gotas: Vec<Gota> = Vec::new();
    let mut ultimo_frame = Instant::now();

    while run {
        while let Ok(espectro) = rx.try_recv() {

            espectro_actual = espectro;
        }
        while let Ok((actual,total))=rx_progreso.try_recv(){
            tiempo_actual=actual;
            duracion_total=total;
        }
            if rx_fin.try_recv().is_ok() && automatico && !biblioteca.is_empty() {
              seleccion = if aleatorio{
                 siguiente_aleatoria(seleccion,biblioteca.len())
            }else{
               (seleccion + 1) % biblioteca.len()
            };

            let ruta = format!("{}/{}", ruta_musica, biblioteca[seleccion]);
            nombre_actual = biblioteca[seleccion].clone();

            tiempo_actual = 0.0;
            duracion_total = 0.0;

            if let Some(activo) = audio_activo.take() {
                activo.store(false, Ordering::Relaxed);
            }

            audio_pausado = None;

            let activo = Arc::new(AtomicBool::new(true));
            let pausado = Arc::new(AtomicBool::new(false));

            let activo_hilo = Arc::clone(&activo);
            let pausado_hilo = Arc::clone(&pausado);

            audio_activo = Some(activo);
            audio_pausado = Some(pausado);

            let tx_audio = tx.clone();
            let tx_progreso_audio = tx_progreso.clone();
            let tx_fin_audio = tx_fin.clone();
            let ruta_audio = ruta.clone();

            std::thread::spawn(move || {
                reproducir(
                    ruta_audio,
                    activo_hilo,
                    pausado_hilo,
                    tx_audio,
                    tx_progreso_audio,
                    tx_fin_audio,
                );
            });

            portada_estado = None;

            if let Ok(archivo) = read_from_path(&ruta) {
                if let Some(tag) = archivo.primary_tag() {
                    if let Some(portada) = tag.pictures().first() {
                        if let Ok(imagen) = image::load_from_memory(portada.data()) {
                            let mut colores = std::collections::HashMap::new();

                            for pixel in imagen.thumbnail(50, 50).to_rgb8().pixels() {
                                let color = (pixel[0], pixel[1], pixel[2]);
                                *colores.entry(color).or_insert(0usize) += 1;
                            }

                            if let Some((&(r, g, b), _)) = colores.iter().max_by_key(|(_, cantidad)| *cantidad) {
                                color_portada = Color::Rgb(r, g, b);
                            }

                            portada_estado = Some(picker.new_resize_protocol(imagen));
                        }
                    }
                }
            }
        }
        
        terminal.draw(|f| {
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

            let area = f.area();

            let ventana = Block::default()
                .title(" Aero Player ")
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
            alto_biblioteca = secciones[2].height.saturating_sub(2) as usize;

            // MENU SUPERIOR

            let menu = Paragraph::new(format!(
                "SHUFFLE: {}  |  AUTO: {} ",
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
                .style(
                    Style::default()
                        .bg(Color::Black)
                );

            f.render_widget(contenido_biblioteca, secciones[2]);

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
                Line::from("AERO PLAYER  |  Now Playing"),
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

        let niveles = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];

        let cantidad = (area_wave.width as usize / 2).min(32);
        let altura = area_wave.height as usize;

        let mut filas = vec![String::new(); altura];

        if !espectro_actual.is_empty() && cantidad > 0 {
            if alturas_suaves.len() != cantidad {
                alturas_suaves = vec![0.0; cantidad];
            }

            let maximo = espectro_actual
                .iter()
                .map(|(_, valor)| valor.abs())
                .fold(0.0_f32, f32::max)
                .max(0.000001);

            for i in 0..cantidad {
                let inicio = i * espectro_actual.len() / cantidad;
                let fin = ((i + 1) * espectro_actual.len() / cantidad)
                    .max(inicio + 1)
                    .min(espectro_actual.len());

                let pico = espectro_actual[inicio..fin]
                    .iter()
                    .map(|(_, valor)| valor.abs())
                    .fold(0.0_f32, f32::max);

                let normalizado = (pico / maximo).clamp(0.0, 1.0);

                let objetivo = ((normalizado * 3.0).sqrt() * altura as f32)
                   .clamp(0.0, altura as f32);

                alturas_suaves[i] =
                    alturas_suaves[i] * 0.65 + objetivo * 0.35;
            }

            for fila in 0..altura {
                for nivel in &alturas_suaves {
                    let alto = nivel.round() as usize;

                    if fila >= altura.saturating_sub(alto) {
                        filas[fila].push_str("█ ");
                    } else {
                        filas[fila].push_str("  ");
                    }
                }
            }
        }
        let visualizador = Paragraph::new(filas.join("\n"))
            .style(Style::default().fg(color_portada))
            .alignment(Alignment::Center);

        f.render_widget(visualizador, area_wave);

            // CONTROLES

            let controles = Paragraph::new(
                "J=> Previous K=> Down i=> Up L=> Next R=> Shuffle A=> Auto"
            )
            .style(
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Black)
            )
            .alignment(Alignment::Left);

            f.render_widget(controles, secciones[3]);

            // BARRA INFERIOR

            let estado = Paragraph::new(
                " Controls  | [Q] to quit | [Enter] to select | [Space] to pause"
            )
            .style(
                Style::default().fg(Color::Gray)
            );

            f.render_widget(estado, secciones[4]);

        })?;

        // TECLAS DE CONTROL

        if event::poll(Duration::from_millis(30))? {
            if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => {
                    run = false;

                    if let Some(activo) = audio_activo.take() {
                        activo.store(false, Ordering::Relaxed);
                    }
                }

                // SUBIR

                KeyCode::Char('i') => {
                    if seleccion > 0 {
                        seleccion -= 1;

                        if seleccion < inicio_lista {
                            inicio_lista = seleccion;
                        }
                    }
                }

                // BAJAR

                KeyCode::Char('k') => {
                    if seleccion < biblioteca.len().saturating_sub(1) {
                        seleccion += 1;

                        if seleccion >= inicio_lista + alto_biblioteca {
                            inicio_lista = seleccion +1 -alto_biblioteca;
                        }
                    }
                }

                // PAUSAR
                KeyCode::Char(' ')=>{
                        if let Some(pausado)=&audio_pausado{
                            let estado=pausado.load(Ordering::Relaxed);
                            pausado.store(!estado,Ordering::Relaxed);
                        }
                }

                KeyCode::Char('a')=>{
                        automatico=!automatico;
                }


                KeyCode::Char('r')=>{
                        aleatorio=!aleatorio;
                }


                KeyCode::Enter | KeyCode::Char('j') | KeyCode::Char('l') | KeyCode::Char('L') => {
                        if biblioteca.is_empty() {
                        continue;
                        }
                        // ANTERIOR
                        match key.code {
                            KeyCode::Char('j') => {
                                 if seleccion == 0 {
                                     seleccion = biblioteca.len() - 1;
                                 } else {
                                     seleccion -= 1;
                                 }

                                 if seleccion < inicio_lista {
                                     inicio_lista = seleccion;
                                 }else if seleccion>=inicio_lista+10{
                                    inicio_lista=seleccion.saturating_sub(9);
                                 }
                            }
                            // SIGUIENTE
                            KeyCode::Char('l') | KeyCode::Char('L') => {
                                seleccion = if aleatorio{
                                    siguiente_aleatoria(seleccion,biblioteca.len())
                                }else{
                                   (seleccion+1)%biblioteca.len()
                                };

                                if seleccion >=inicio_lista+ alto_biblioteca{
                                    inicio_lista = seleccion+1-alto_biblioteca;
                                } else if seleccion >= inicio_lista + 10 {
                                    inicio_lista = seleccion - 9;
                                }
                            }

                            _ => {}
                        }

                    let ruta = format!(
                        "{}/{}",
                        ruta_musica,
                        biblioteca[seleccion]
                        
                    );
                    nombre_actual=biblioteca[seleccion].clone();

                    // DETENER CANCIÓN ANTERIOR

                    if let Some(activo) = audio_activo.take() {
                        activo.store(false, Ordering::Relaxed);
                    }
                    audio_pausado=None;

                    // INICIAR NUEVA REPRODUCCIÓN

                    let activo = Arc::new(AtomicBool::new(true));
                    let pausado = Arc::new(AtomicBool::new(false));
                    let pausado_hilo = Arc::clone(&pausado);
                    audio_pausado = Some(pausado);
                    let activo_hilo = Arc::clone(&activo);

                    audio_activo = Some(activo);
                    let ruta_audio=ruta.clone();
                    let tx_audio=tx.clone();
                    let tx_progreso_audio=tx_progreso.clone();
                    let tx_fin_audio = tx_fin.clone();


                    std::thread::spawn(move || {
                        reproducir(ruta_audio,activo_hilo, pausado_hilo,tx_audio,tx_progreso_audio,tx_fin_audio);
                    });

                    // CARGAR PORTADA

                    color_portada = Color::White;

                    if let Ok(archivo) = read_from_path(&ruta) {
                        if let Some(tag) = archivo.primary_tag() {
                            if let Some(portada) = tag.pictures().first() {
                                if let Ok(imagen) = image::load_from_memory(portada.data()) {
                                    let mut colores = std::collections::HashMap::new();

                                    for pixel in imagen.thumbnail(50, 50).to_rgb8().pixels() {
                                        let color = (pixel[0], pixel[1], pixel[2]);
                                        *colores.entry(color).or_insert(0usize) += 1;
                                    }

                                    if let Some((&(r, g, b), _)) =
                                        colores.iter().max_by_key(|(_, cantidad)| *cantidad)
                                    {
                                        color_portada = Color::Rgb(r, g, b);
                                    }

                                    portada_estado = Some(
                                        picker.new_resize_protocol(imagen)
                                    );
                                }
                            }
                        }
                    }
                }

                _ => {}
            }
        }

        }
    }

    


    if let Some(activo) = audio_activo {
        activo.store(false, Ordering::Relaxed);
    }

    execute!(io::stdout(), LeaveAlternateScreen)?;
    disable_raw_mode()?;

    Ok(())
}

