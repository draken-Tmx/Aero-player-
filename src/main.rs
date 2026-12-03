// IMPORTS
use serde_json::Value;
mod config;
mod desk_bottom;
mod desk_cover;
mod desk_download;
mod desk_search;
mod desk_spectrum;
mod desk_table;
mod desk_tabs;
mod desk_top;
mod desk_youtube;
mod rpc;
mod ui_desktop;
mod ui_draken;
mod youtube_player;
use spectrum_analyzer::scaling::divide_by_N;
use spectrum_analyzer::windows::hann_window;
use spectrum_analyzer::{samples_fft_to_spectrum, FrequencyLimit};
use std::fs;
use std::fs::File;
use std::io;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

use crossterm::{
    event::{
        self, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture, Event, KeyCode,
        MouseButton, MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, BorderType,Borders,Clear, List, ListItem, Paragraph},
    Terminal,
};

use ratatui_image::{picker::Picker, protocol::StatefulProtocol,FilterType,Resize, StatefulImage};

use lofty::{
    file::{AudioFile, TaggedFileExt},
    read_from_path,
};

use symphonia::core::{audio::SampleBuffer, io::MediaSourceStream, probe::Hint};

use symphonia::core::formats::{SeekMode, SeekTo};
use symphonia::core::units::Time;
use symphonia::default::get_probe;

use psimple::Simple;
use pulse::sample::{Format, Spec};
pub struct Gota {
    x: u16,
    y: f32,
    velocidad: f32,
    longitud: u16,
}
#[derive(Clone)]
pub struct ResultadoYoutube {
    pub id: String,
    pub titulo: String,
    pub autor: String,
    pub duracion: String,
    pub miniatura: String,
}

#[derive(Clone, Copy)]
pub enum Modo {
    Full,
    Compact,
    Download,
    Search,
    SearchPlay,
}

fn es_desktop() -> bool {
    if std::env::var_os("TERMUX_VERSION").is_some() {
        return false;
    }
    if let Ok((w, _)) = crossterm::terminal::size() {
        if w < 100 {
            return false;
        }
    }
    true
}

pub struct AppState<'a> {
    pub biblioteca: &'a [String],
    pub seleccion: &'a mut usize,
    pub inicio_lista: &'a mut usize,
    pub alto_biblioteca: &'a mut usize,
    pub color_portada: Color,
    pub nombre_actual: &'a str,
    pub tiempo_actual: f64,
    pub duracion_total: f64,
    pub aleatorio: bool,
    pub automatico: bool,
    pub portada_estado: &'a mut Option<StatefulProtocol>,
    pub portada_desktop: &'a mut Option<StatefulProtocol>,
    pub portada_aspecto: f32,
    pub espectro_actual: &'a [(f32, f32)],
    pub alturas_suaves: &'a mut Vec<f32>,
    pub velocidades_barras: &'a mut Vec<f32>,
    pub busqueda_activa: bool,
    pub consulta: &'a str,
    pub seleccion_busqueda: usize,
    pub gotas: &'a mut Vec<Gota>,
    pub ultimo_frame: &'a mut Instant,
    pub modo: Modo,
    pub mostrar_ayuda: bool,
    pub logo_estado: &'a mut Option<StatefulProtocol>,
    pub url_descarga: &'a str,
    pub estado_descarga: &'a str,
    pub progreso_descarga: f64,
    pub nombre_anterior_titulo: &'a mut String,
    pub desplazamiento_titulo: &'a mut usize,
    pub ultimo_movimiento_titulo: &'a mut Instant,
    pub buscando_youtube: bool,
    pub consulta_youtube: &'a str,
    pub resultados_youtube: &'a [ResultadoYoutube],
    pub seleccion_youtube: usize,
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
    ruta: String,
    activo: Arc<AtomicBool>,
    pausado: Arc<AtomicBool>,
    tx: mpsc::Sender<Vec<(f32, f32)>>,
    tx_progreso: mpsc::Sender<(f64, f64)>,
    tx_fin: mpsc::Sender<()>,
    seek_ms: Arc<AtomicU64>,
) {
    let mut muestras_fft: Vec<f32> = Vec::with_capacity(2048);
    let archivo = match File::open(&ruta) {
        Ok(archivo) => archivo,
        Err(_) => return,
    };

    let mss = MediaSourceStream::new(Box::new(archivo), Default::default());

    let mut hint = Hint::new();
    hint.with_extension("mp3");

    let probed = match get_probe().format(&hint, mss, &Default::default(), &Default::default()) {
        Ok(probed) => probed,
        Err(_) => return,
    };

    let mut formato = probed.format;

    let pista = match formato
        .tracks()
        .iter()
        .find(|pista| pista.codec_params.codec != symphonia::core::codecs::CODEC_TYPE_NULL)
    {
        Some(pista) => pista,
        None => return,
    };

    let id_pista = pista.id;

    let frecuencia = pista.codec_params.sample_rate.unwrap_or(48000);
    let duracion = read_from_path(&ruta)
        .ok()
        .map(|archivo| archivo.properties().duration().as_secs_f64())
        .unwrap_or(0.0);
    let mut muestras_reproducidas: u64 = 0;

    let canales = pista
        .codec_params
        .channels
        .map(|canales| canales.count() as u8)
        .unwrap_or(2);

    let mut decodificador =
        match symphonia::default::get_codecs().make(&pista.codec_params, &Default::default()) {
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
        "Aero Player Full Mode",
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
        while pausado.load(Ordering::Relaxed) && activo.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(10));
        }
        if !activo.load(Ordering::Relaxed) {
            break;
        }
        let objetivo = seek_ms.load(Ordering::Relaxed);
        if objetivo != u64::MAX {
            let segs = objetivo / 1000;
            let frac = (objetivo % 1000) as f64 / 1000.0;
            if formato
                .seek(
                    SeekMode::Accurate,
                    SeekTo::Time {
                        time: Time::new(segs, frac),
                        track_id: Some(id_pista),
                    },
                )
                .is_ok()
            {
                let _ = decodificador.reset();
                muestras_fft.clear();
                muestras_reproducidas = objetivo * frecuencia as u64 / 1000;
            }
            seek_ms.store(u64::MAX, Ordering::Relaxed);
        }
        let paquete = match formato.next_packet() {
            Ok(paquete) => paquete,
            Err(_) => {
                termino_normal = true;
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
            let mono =
                frame.iter().map(|s| *s as f32).sum::<f32>() / frame.len() as f32 / i16::MAX as f32;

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

        if audio.write(bytemuck::cast_slice(buffer.samples())).is_err() {
            break;
        }

        muestras_reproducidas += (buffer.samples().len() / canales as usize) as u64;

        let tiempo_actual = muestras_reproducidas as f64 / frecuencia as f64;

        let _ = tx_progreso.send((tiempo_actual, duracion));
    }

    let _ = audio.drain();
    if termino_normal && activo.load(Ordering::Relaxed) {
        let _ = tx_fin.send(());
    }
    activo.store(false, Ordering::Relaxed);
}

pub fn buscar_canciones(biblioteca: &[String], consulta: &str) -> Vec<usize> {
    let consulta = consulta.to_lowercase();

    biblioteca
        .iter()
        .enumerate()
        .filter(|(_, cancion)| cancion.to_lowercase().contains(&consulta))
        .map(|(indice, _)| indice)
        .collect()
}
fn interpolar_color(inicio: Color, destino: Color, progreso: f64) -> Color {
    let (r1, g1, b1) = match inicio {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::White => (255, 255, 255),
        _ => (255, 255, 255),
    };

    let (r2, g2, b2) = match destino {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::White => (255, 255, 255),
        _ => (255, 255, 255),
    };

    let mezclar = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * progreso).round() as u8;

    Color::Rgb(mezclar(r1, r2), mezclar(g1, g2), mezclar(b1, b2))
}

fn color_lista(color: Color) -> Color {
    let (r, g, b) = match color {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => (255, 255, 255),
    };

    let aclarar = |valor: u8| (valor as f32 + (255.0 - valor as f32) * 0.45) as u8;

    Color::Rgb(aclarar(r), aclarar(g), aclarar(b))
}
fn parse_song(nombre: &str) -> (String, String) {
    let base = nombre.rsplit_once('.').map(|(b, _)| b).unwrap_or(nombre);
    let base = match base.rsplit_once('.') {
        Some((b, id))
            if id.len() == 11
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') =>
        {
            b
        }
        _ => base,
    };
    match base.split_once(" - ") {
        Some((a, t)) => (a.to_string(), t.to_string()),
        None => ("Unknown Artist".to_string(), base.to_string()),
    }
}

fn rpc_update(rpc: &mut rpc::Rpc, nombre: &str, tiempo: f64, duracion: f64, pausado: bool) {
    let (artista, titulo) = parse_song(nombre);
    let cover = rpc::cover_url_for(nombre);
    rpc.set_song(
        &titulo,
        &artista,
        "Unknown Album",
        cover.as_deref(),
        (tiempo * 1000.0) as u64,
        (duracion * 1000.0) as u64,
        !pausado,
    );
}

fn aspecto_panel_desktop() -> f32 {
    let (tc, tr) = crossterm::terminal::size().unwrap_or((200, 40));
    let (fw, fh) = ui_desktop::font_size();
    let ancho = (tc.saturating_sub(2) as f32 * 0.37 * fw.max(1) as f32).max(1.0);
    let alto = ((tr.saturating_sub(8)).max(1) as f32 * fh.max(1) as f32).max(1.0);
    ancho / alto
}

fn recortar_centrado(imagen: image::DynamicImage, aspecto: f32) -> image::DynamicImage {
    let w = imagen.width() as f32;
    let h = imagen.height() as f32;
    if w <= 0.0 || h <= 0.0 {
        return imagen;
    }
    if w / h > aspecto {
        let nuevo_w = (h * aspecto).round().max(1.0) as u32;
        let x = ((w - nuevo_w as f32) / 2.0).round().max(0.0) as u32;
        imagen.crop_imm(x, 0, nuevo_w, h as u32)
    } else {
        let nuevo_h = (w / aspecto).round().max(1.0) as u32;
        let y = ((h - nuevo_h as f32) / 2.0).round().max(0.0) as u32;
        imagen.crop_imm(0, y, w as u32, nuevo_h)
    }
}
fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
fn main() -> io::Result<()> {
    // el tema siempre necesita color, ignorar NO_COLOR
    crossterm::style::Colored::set_ansi_color_disabled(false);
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
            "mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "aiff", "alac", "ape", "mp2",
        ];

        if formatos.contains(&extension.as_str()) {
            biblioteca.push(cancion.file_name().to_string_lossy().to_string());
        }
    }

    biblioteca.sort();

    enable_raw_mode()?;
    execute!(
        io::stdout(),
        EnterAlternateScreen,
        EnableBracketedPaste,
        EnableMouseCapture
    )?;

    let picker = Picker::from_query_stdio().unwrap();
    {
        let (fw, fh) = picker.font_size();
        ui_desktop::set_font_size(fw, fh);
    }

    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    {
        let mut ultimo = (0u16, 0u16);
        let mut estable = Instant::now();
        let inicio = Instant::now();
        loop {
            let tam = crossterm::terminal::size().unwrap_or((0, 0));
            if tam != ultimo {
                ultimo = tam;
                estable = Instant::now();
            }
            if estable.elapsed() >= Duration::from_millis(120)
                || inicio.elapsed() >= Duration::from_millis(500)
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    }

    let mut run = true;
    let mut tecla_pendiente: Option<crossterm::event::KeyEvent> = None;
    let mut arrastre_barra: Option<(u16, u16)> = None;
    let mut modo = Modo::Full;
    let mut modo_anterior = Modo::Full;
    let mut seleccion: usize = 0;
    let mut inicio_lista: usize = 0;
    let mut busqueda_activa = false;
    let mut consulta = String::new();
    let mut seleccion_busqueda: usize = 0;
    let mut consulta_youtube = String::new();
    let mut resultados_youtube: Vec<ResultadoYoutube> = Vec::new();
    let mut seleccion_youtube: usize = 0;
    let mut buscando_youtube = false;
    let mut aleatorio = false;
    let mut automatico = true;
    let mut url_descarga = String::new();
    let mut progreso_descarga = 0.0;
    let mut descargando = false;
    let mut estado_descarga = String::new();
    let mut ruta_cookies: Option<String> = None;
    let mut portada_estado: Option<StatefulProtocol> = None;
    let mut portada_desktop: Option<StatefulProtocol> = None;
    let mut portada_aspecto: f32 = 1.0;
    let mut rpc = rpc::Rpc::new();
    rpc.set_token(configuracion.discord_token.clone());
    rpc.connect();
    let mut color_portada: Color;
    let mut color_inicio = Color::White;
    let mut color_objetivo = Color::White;
    let mut inicio_transicion = Instant::now();
    let duracion_transicion = Duration::from_millis(1800);
    let retraso_transicion = Duration::from_millis(1500);
    let mut logo_estado = image::load_from_memory(include_bytes!("../assets/logo.jpg"))
        .ok()
        .map(|imagen| picker.new_resize_protocol(imagen));
    let mut nombre_actual = String::from("Nothing Playing");
    let mut nombre_anterior_titulo = String::new();
    let mut desplazamiento_titulo: usize = 0;
    let mut ultimo_movimiento_titulo = Instant::now();
    let mut mostrar_ayuda = false;
    let mut audio_activo: Option<Arc<AtomicBool>> = None;
    let mut audio_pausado: Option<Arc<AtomicBool>> = None;
    let mut reproduccion_youtube = false;
    let seek_ms = Arc::new(AtomicU64::new(u64::MAX));
    let (tx, rx) = mpsc::channel::<Vec<(f32, f32)>>();
    let (tx_progreso, rx_progreso) = mpsc::channel::<(f64, f64)>();
    let (tx_fin, rx_fin) = mpsc::channel::<()>();
    let (tx_descarga, rx_descarga) = mpsc::channel::<String>();
    let ruta_downloader = std::env::var("HOME")
        .map(|home| format!("{}/.local/share/aero-player/downloader.py", home))
        .unwrap_or_else(|_| "downloader.py".to_string());
    let mut proceso_downloader = Command::new("python3")
        .arg(&ruta_downloader)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut entrada_downloader = proceso_downloader
        .stdin
        .take()
        .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "No se pudo abrir stdin de Python"))?;
    let salida_downloader = proceso_downloader
        .stdout
        .take()
        .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "No se pudo abrir stdout de Python"))?;
    let tx_downloader = tx_descarga.clone();
    std::thread::spawn(move || {
        let lector = BufReader::new(salida_downloader);

        for linea in lector.lines() {
            if let Ok(linea) = linea {
                let _ = tx_downloader.send(linea);
            }
        }
    });
    let mut tiempo_actual = 0.0;
    let mut duracion_total = 0.0;
    let mut espectro_actual: Vec<(f32, f32)> = Vec::new();
    let mut alturas_suaves: Vec<f32> = Vec::new();
    let mut velocidades_barras: Vec<f32> = Vec::new();
    let mut ultimo_frame_wave = Instant::now();
    let mut alto_biblioteca = 0usize;
    let mut gotas: Vec<Gota> = Vec::new();
    let mut ultimo_frame = Instant::now();

    while run {
        let transcurrido = inicio_transicion.elapsed();
        let progreso = if transcurrido <= retraso_transicion {
            0.0
        } else {
            ((transcurrido - retraso_transicion).as_secs_f64() / duracion_transicion.as_secs_f64())
                .clamp(0.0, 1.0)
        };

        color_portada = interpolar_color(color_inicio, color_objetivo, progreso);

        if progreso >= 1.0 {
            color_portada = color_objetivo;
        }
        while let Ok(espectro) = rx.try_recv() {
            espectro_actual = espectro;
        }
        while let Ok((actual, total)) = rx_progreso.try_recv() {
            tiempo_actual = actual;
            duracion_total = total;
        }
        if tiempo_actual > 0.0 && duracion_total > 0.0 {
            static mut LAST_RPC: f64 = 0.0;
            unsafe {
                if (tiempo_actual - LAST_RPC).abs() > 5.0 {
                    LAST_RPC = tiempo_actual;
                    let pausado = audio_pausado
                        .as_ref()
                        .map(|p| p.load(Ordering::Relaxed))
                        .unwrap_or(false);
                    rpc_update(
                        &mut rpc,
                        &nombre_actual,
                        tiempo_actual,
                        duracion_total,
                        pausado,
                    );
                }
            }
        }
        while let Ok(mensaje) = rx_descarga.try_recv() {
            if let Ok(datos) = serde_json::from_str::<Value>(&mensaje) {
                match datos["tipo"].as_str().unwrap_or("") {
                    "resultados" => {
                        resultados_youtube.clear();
                        if let Some(items) = datos["items"].as_array() {
                            for item in items {
                                resultados_youtube.push(ResultadoYoutube {
                                    id: item["id"].as_str().unwrap_or("").to_string(),
                                    titulo: item["titulo"].as_str().unwrap_or("").to_string(),
                                    autor: item["autor"].as_str().unwrap_or("").to_string(),
                                    duracion: item["duracion"].as_str().unwrap_or("").to_string(),
                                    miniatura: item["miniatura"].as_str().unwrap_or("").to_string(),
                                });
                            }
                        }
                        seleccion_youtube = 0;
                        buscando_youtube = false;
                    }

                    "progreso" => {
                        progreso_descarga = datos["porcentaje"].as_f64().unwrap_or(0.0);
                        estado_descarga = "Downloading..".to_string();
                    }

                    "Completed" => {
                        descargando = false;
                        url_descarga.clear();
                        progreso_descarga = 100.0;
                        let titulo = datos["titulo"].as_str().unwrap_or("Unknown Song");

                        estado_descarga = format!("Downloaded: {}", titulo);

                        if let Ok(canciones) = fs::read_dir(&ruta_musica) {
                            biblioteca.clear();

                            let formatos = [
                                "mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "aiff", "alac",
                                "ape", "mp2",
                            ];

                            for cancion in canciones.flatten() {
                                if !cancion
                                    .file_type()
                                    .map(|tipo| tipo.is_file())
                                    .unwrap_or(false)
                                {
                                    continue;
                                }

                                let ruta = cancion.path();

                                let extension = ruta
                                    .extension()
                                    .and_then(|ext| ext.to_str())
                                    .unwrap_or("")
                                    .to_lowercase();

                                if formatos.contains(&extension.as_str()) {
                                    biblioteca
                                        .push(cancion.file_name().to_string_lossy().to_string());
                                }
                            }

                            biblioteca.sort();
                        }
                    }
                    "error" => {
                        descargando = false;
                        buscando_youtube = false;
                        estado_descarga = datos["mensaje"]
                            .as_str()
                            .unwrap_or("Error de descarga")
                            .to_string();
                    }

                    _ => {}
                }
            }
        }
        if rx_fin.try_recv().is_ok() {
            if reproduccion_youtube {
                reproduccion_youtube = false;
            } else if automatico && !biblioteca.is_empty() {
                seleccion = if aleatorio {
                    siguiente_aleatoria(seleccion, biblioteca.len())
                } else {
                    (seleccion + 1) % biblioteca.len()
                };

                let ruta = format!("{}/{}", ruta_musica, biblioteca[seleccion]);
                nombre_actual = biblioteca[seleccion].clone();

                rpc_update(&mut rpc, &nombre_actual, 0.0, 0.0, false);

                tiempo_actual = 0.0;
                duracion_total = 0.0;

                if let Some(activo) = audio_activo.take() {
                    activo.store(false, Ordering::Relaxed);
                }

                let activo = Arc::new(AtomicBool::new(true));
                let pausado = Arc::new(AtomicBool::new(false));
                let activo_hilo = Arc::clone(&activo);
                let pausado_hilo = Arc::clone(&pausado);
                reproduccion_youtube = false;
                audio_activo = Some(activo);
                audio_pausado = Some(pausado);

                let tx_audio = tx.clone();
                let tx_progreso_audio = tx_progreso.clone();
                let tx_fin_audio = tx_fin.clone();
                let ruta_audio = ruta.clone();
                let seek_audio = Arc::clone(&seek_ms);

                std::thread::spawn(move || {
                    reproducir(
                        ruta_audio,
                        activo_hilo,
                        pausado_hilo,
                        tx_audio,
                        tx_progreso_audio,
                        tx_fin_audio,
                        seek_audio,
                    );
                });

                portada_estado = None;
                portada_desktop = None;

                if let Ok(archivo) = read_from_path(&ruta) {
                    if let Some(tag) = archivo.primary_tag() {
                        if let Some(portada) = tag.pictures().first() {
                            if let Ok(imagen) = image::load_from_memory(portada.data()) {
                                let mut colores = std::collections::HashMap::new();

                                for pixel in imagen.thumbnail(50, 50).to_rgb8().pixels() {
                                    let (r, g, b) = (pixel[0], pixel[1], pixel[2]);
                                    let lum = (r as u32 * 3 + g as u32 * 6 + b as u32) / 10;
                                    if lum < 25 || lum > 235 {
                                        continue;
                                    }
                                    *colores.entry((r, g, b)).or_insert(0usize) += 1;
                                }

                                let elegido = colores
                                    .iter()
                                    .map(|(&(r, g, b), &n)| {
                                        let max = r.max(g).max(b) as f32;
                                        let min = r.min(g).min(b) as f32;
                                        let sat = if max > 0.0 { (max - min) / max } else { 0.0 };
                                        let peso = n as f32 * (0.2 + sat);
                                        ((r, g, b), peso)
                                    })
                                    .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                                    .map(|(c, _)| c);
                                if let Some((r, g, b)) = elegido {
                                    color_inicio = color_portada;
                                    color_objetivo =
                                        ui_desktop::saturar(Color::Rgb(r, g, b), 0.5, 0.55);
                                    inicio_transicion = Instant::now();
                                }

                                portada_aspecto =
                                    imagen.width() as f32 / imagen.height().max(1) as f32;
                                let recortada =
                                    recortar_centrado(imagen.clone(), aspecto_panel_desktop());
                                portada_desktop = Some(picker.new_resize_protocol(recortada));
                                portada_estado = Some(picker.new_resize_protocol(imagen));
                            }
                        }
                    }
                }
            }
        }
        terminal.draw(|f| {
            if es_desktop() {
                let mut state = AppState {
                    biblioteca: &biblioteca,
                    seleccion: &mut seleccion,
                    inicio_lista: &mut inicio_lista,
                    alto_biblioteca: &mut alto_biblioteca,
                    color_portada,
                    nombre_actual: &nombre_actual,
                    tiempo_actual,
                    duracion_total,
                    aleatorio,
                    automatico,
                    portada_estado: &mut portada_estado,
                    portada_desktop: &mut portada_desktop,
                    portada_aspecto,
                    espectro_actual: &espectro_actual,
                    alturas_suaves: &mut alturas_suaves,
                    velocidades_barras: &mut velocidades_barras,
                    busqueda_activa,
                    consulta: &consulta,
                    seleccion_busqueda,
                    gotas: &mut gotas,
                    ultimo_frame: &mut ultimo_frame,
                    modo,
                    mostrar_ayuda,
                    logo_estado: &mut logo_estado,
                    url_descarga: &url_descarga,
                    estado_descarga: &estado_descarga,
                    progreso_descarga,
                    nombre_anterior_titulo: &mut nombre_anterior_titulo,
                    desplazamiento_titulo: &mut desplazamiento_titulo,
                    ultimo_movimiento_titulo: &mut ultimo_movimiento_titulo,
                    buscando_youtube,
                    consulta_youtube: &consulta_youtube,
                    resultados_youtube: &resultados_youtube,
                    seleccion_youtube,
                };
                ui_desktop::render(f, &mut state);
                return;
            }

            let mut texto_biblioteca = String::new();

            for (i, cancion) in biblioteca.iter().enumerate().skip(inicio_lista) {
                if i == seleccion {
                    texto_biblioteca.push_str(&format!("> {}\n", cancion));
                } else {
                    texto_biblioteca.push_str(&format!("  {}\n", cancion));
                }
            }
            let area = f.area();

            if matches!(modo,Modo::Search | Modo::SearchPlay) {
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
                        let texto = format!("{:<60} {:<26} {}", titulo, autor, resultado.duracion);

                        if i == seleccion_youtube {
                            ListItem::new(texto).style(
                                Style::default()
                                    .fg(Color::White)
                                    .bg(Color::Rgb(45, 65, 110))
                                    .add_modifier(Modifier::BOLD),
                            )
                        } else {
                            ListItem::new(texto).style(Style::default().fg(Color::White))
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
                } else if matches!(modo, Modo::SearchPlay) {
                    "[Enter] Play  [Esc] exit"
                } else {
                    "[Enter] download  [Esc] exit"
                };

                let estado = Paragraph::new(ayuda)
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(Color::Gray));

                f.render_widget(estado, secciones[2]);
                return;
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
                        Constraint::Min(14),
                        Constraint::Length(2),
                        Constraint::Length(3),
                        Constraint::Length(3),
                        Constraint::Min(5),
                    ])
                    .split(dentro);
                alto_biblioteca = secciones[4]
                    .height
                    .saturating_sub(if busqueda_activa { 5 } else { 2 })
                    .max(1) as usize;

                // PORTADA
                let alto_portada = 19.min(secciones[0].height);

                let marco_portada = Rect {
                    x: secciones[0].x,
                    y: secciones[0].y,
                    width: secciones[0].width,
                    height: alto_portada,
                };

                let bloque_portada = Block::default()
                    .title(" NOW PLAYING ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color_portada));

                let area_portada = bloque_portada.inner(marco_portada);
                f.render_widget(bloque_portada, marco_portada);
                let segundos_actual = tiempo_actual as u64;
                let segundos_total = duracion_total as u64;

                let tiempo = format!("{:02}:{:02}", segundos_actual / 60, segundos_actual % 60);

                let total = format!("{:02}:{:02}", segundos_total / 60, segundos_total % 60);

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

                let progreso = Paragraph::new(format!("{:<5} {} {:>5}", tiempo, barra, total))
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
                        StatefulImage::default().resize(Resize::Scale(Some(FilterType::Lanczos3))),
                        area_portada,
                        portada,
                    );
                }

                // PLAYLIST
                let area_playlist = secciones[4];

                if busqueda_activa {
                    let partes = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([Constraint::Length(3), Constraint::Min(1)])
                        .split(area_playlist);

                    let barra_busqueda = Paragraph::new(format!("/{}", consulta))
                        .style(Style::default().fg(Color::White).bg(Color::Black))
                        .block(
                            Block::default()
                                .title(" SEARCH ")
                                .borders(Borders::ALL)
                                .border_style(Style::default().fg(color_portada)),
                        );

                    f.render_widget(barra_busqueda, partes[0]);

                    let resultados = buscar_canciones(&biblioteca, &consulta);

                    let items: Vec<ListItem> = resultados
                        .iter()
                        .enumerate()
                        .map(|(i, &indice)| {
                            let estilo = if i == seleccion_busqueda {
                                Style::default()
                                    .fg(Color::White)
                                    .bg(color_portada)
                                    .add_modifier(Modifier::BOLD)
                            } else {
                                Style::default().fg(color_lista(color_portada))
                            };

                            ListItem::new(format!(" {}", biblioteca[indice])).style(estilo)
                        })
                        .collect();

                    let lista = List::new(items).block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(color_portada)),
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
                                    .fg(Color::White)
                                    .bg(color_portada)
                                    .add_modifier(Modifier::BOLD)
                            } else {
                                Style::default().fg(color_lista(color_portada))
                            };

                            ListItem::new(format!(" {}", cancion)).style(estilo)
                        })
                        .collect();

                    let playlist = List::new(items_compactos).block(
                        Block::default()
                            .title(" PLAYLIST ")
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(color_portada)),
                    );

                    f.render_widget(playlist, area_playlist);
                }
                // CONTROLES
                let controles = Paragraph::new(
                    "[j] Previous [SPACE] Play/Pause  [l] Next [i] Up  [k] Down [/] Search [H] Help",
                )
                .alignment(Alignment::Center)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(color_portada)),
                );

                f.render_widget(controles, secciones[3]);

                return;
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
                        Constraint::Length(14),
                        Constraint::Length(2),
                        Constraint::Length(4),
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Min(0),
                    ])
                    .split(dentro);

                let encabezado = Paragraph::new("AERO").alignment(Alignment::Center).style(
                    Style::default()
                        .fg(color_portada)
                        .add_modifier(Modifier::BOLD),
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
                        .border_style(Style::default().fg(color_portada)),
                );

                let estado = Paragraph::new(if estado_descarga.is_empty() {
                    "Waiting for URL..."
                } else {
                    &estado_descarga
                })
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::Gray));
                let porcentaje = Paragraph::new(format!("{:.1}%", progreso_descarga))
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(color_portada));

                let ayuda = Paragraph::new("[Enter] Confirm  [Esc] exit")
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

                    f.render_stateful_widget(StatefulImage::default(), area_logo, logo);
                }
                f.render_widget(subtitulo, bloques[3]);
                f.render_widget(campo, bloques[4]);
                f.render_widget(estado, bloques[5]);
                f.render_widget(porcentaje, bloques[6]);
                f.render_widget(ayuda, bloques[7]);
                return;
            }

            let ventana = Block::default()
                .title(" Aero Player Full Mode ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(color_portada))
                .style(Style::default().bg(Color::Black));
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
            alto_biblioteca = secciones[2]
                .height
                .saturating_sub(if busqueda_activa { 5 } else { 2 })
                .max(1) as usize;

            // MENU SUPERIOR

            let menu = Paragraph::new(format!(
                "[r] SHUFFLE: {}  | [a] AUTO: {} ",
                if aleatorio { "ON" } else { "OFF" },
                if automatico { "ON" } else { "OFF" },
            ))
            .style(Style::default().fg(color_portada).bg(Color::Black))
            .alignment(Alignment::Right);
            f.render_widget(menu, secciones[0]);

            // PANEL CENTRAL

            let paneles = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Length(20), Constraint::Min(0)])
                .split(secciones[1]);

            // BIBLIOTECA
            let area_biblioteca = secciones[2];

            if busqueda_activa {
                let partes = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([Constraint::Length(3), Constraint::Min(1)])
                    .split(area_biblioteca);

                let barra_busqueda = Paragraph::new(format!("/{}", consulta))
                    .style(Style::default().fg(Color::White).bg(Color::Black))
                    .block(
                        Block::default()
                            .title(" SEARCH ")
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(color_portada)),
                    );

                f.render_widget(barra_busqueda, partes[0]);

                let resultados = buscar_canciones(&biblioteca, &consulta);

                let items: Vec<ListItem> = resultados
                    .iter()
                    .enumerate()
                    .map(|(i, &indice)| {
                        let estilo = if i == seleccion_busqueda {
                            Style::default()
                                .fg(Color::White)
                                .bg(color_portada)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(color_lista(color_portada))
                        };

                        ListItem::new(format!("› {}", biblioteca[indice])).style(estilo)
                    })
                    .collect();

                let lista = List::new(items)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(color_portada)),
                    )
                    .style(Style::default().bg(Color::Black));

                f.render_widget(lista, partes[1]);
            } else {
                let bloque_biblioteca = Block::default()
                    .title("Music Library ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color_portada))
                    .style(Style::default().fg(Color::White).bg(Color::Black));

                let items: Vec<ListItem> = biblioteca
                    .iter()
                    .enumerate()
                    .skip(inicio_lista)
                    .map(|(i, cancion)| {
                        if i == seleccion {
                            ListItem::new(format!("› {}", cancion)).style(
                                Style::default()
                                    .fg(Color::White)
                                    .bg(color_portada)
                                    .add_modifier(Modifier::BOLD),
                            )
                        } else {
                            ListItem::new(format!("  {}", cancion))
                                .style(Style::default().fg(color_lista(color_portada)))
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
                f.render_stateful_widget(StatefulImage::default(), area_portada, portada);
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
                .constraints([Constraint::Length(2), Constraint::Length(1)])
                .split(area_info);
            let ancho_titulo = partes_info[0].width as usize;
            let caracteres_titulo: Vec<char> = nombre_actual.chars().collect();

            if nombre_actual != nombre_anterior_titulo {
                nombre_anterior_titulo.clone_from(&nombre_actual);
                desplazamiento_titulo = 0;
                ultimo_movimiento_titulo = Instant::now();
            }

            let titulo_visible = if caracteres_titulo.len() > ancho_titulo && ancho_titulo > 0 {
                let mut texto_scroll = caracteres_titulo.clone();
                texto_scroll.extend("     ".chars());

                if ultimo_movimiento_titulo.elapsed() >= Duration::from_millis(85) {
                    desplazamiento_titulo = (desplazamiento_titulo + 1) % texto_scroll.len();

                    ultimo_movimiento_titulo = Instant::now();
                }

                (0..ancho_titulo)
                    .map(|i| texto_scroll[(desplazamiento_titulo + i) % texto_scroll.len()])
                    .collect::<String>()
            } else {
                desplazamiento_titulo = 0;
                nombre_actual.clone()
            };

            let informacion = Paragraph::new(vec![Line::from(titulo_visible), Line::from(" ")])
                .style(Style::default().fg(color_portada))
                .alignment(Alignment::Center);

            f.render_widget(informacion, partes_info[0]);

            let segundos_actual = tiempo_actual as u64;
            let segundos_total = duracion_total as u64;

            let tiempo = format!("{:02}:{:02}", segundos_actual / 60, segundos_actual % 60);

            let total = format!("{:02}:{:02}", segundos_total / 60, segundos_total % 60);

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

            let texto_progreso = format!("{:<5} {} {:>5}", tiempo, barra, total);

            let progreso = Paragraph::new(texto_progreso)
                .style(Style::default().fg(color_portada))
                .alignment(Alignment::Center);

            f.render_widget(progreso, partes_info[1]);

            // VISUALIZADOR

            let wave = Block::default()
                .title(" AUDIO VISUALIZER ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(color_portada));

            let area_wave = wave.inner(paneles[0]);

            f.render_widget(wave, paneles[0]);

            let cantidad = (area_wave.width as usize / 2).min(32);
            let altura = area_wave.height as usize;
            let mut filas = vec![String::new(); altura];
            if !espectro_actual.is_empty() && cantidad > 0 {
                let ahora = Instant::now();
                let dt = ahora
                    .duration_since(ultimo_frame_wave)
                    .as_secs_f32()
                    .clamp(0.004, 0.08);
                ultimo_frame_wave = ahora;
                if alturas_suaves.len() != cantidad {
                    alturas_suaves = vec![0.0; cantidad];
                    velocidades_barras = vec![0.0; cantidad];
                }
                let maximo = espectro_actual
                    .iter()
                    .map(|(_, valor)| valor.abs())
                    .fold(0.0_f32, f32::max)
                    .max(0.000001);
                let k = 38.0_f32;
                let zeta = 0.62_f32;
                let c = 2.0 * k.sqrt() * zeta;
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
                    let objetivo =
                        ((normalizado * 3.0).sqrt() * altura as f32).clamp(0.0, altura as f32);
                    let aceleracion =
                        k * (objetivo - alturas_suaves[i]) - c * velocidades_barras[i];
                    velocidades_barras[i] += aceleracion * dt;
                    alturas_suaves[i] += velocidades_barras[i] * dt;
                    alturas_suaves[i] = alturas_suaves[i].clamp(0.0, altura as f32);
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

            let controles =
                Paragraph::new("[j] Prev  [k] Down [i] Up  [l] Next  [Space] Play  [/] Search")
                    .style(Style::default().fg(Color::White).bg(Color::Black))
                    .alignment(Alignment::Center);

            f.render_widget(controles, secciones[3]);

            // BARRA INFERIOR

            let estado =
                Paragraph::new("   [Q] to quit | [H] Help | [m] Switch mode | [s] YouTube")
                    .style(Style::default().fg(Color::Gray));

            f.render_widget(estado, secciones[4]);
            if mostrar_ayuda {
                let area = f.area();

                let popup_area = centered_rect(70, 75, area);

                f.render_widget(Clear, popup_area);

                let ayuda = Paragraph::new(
                    "[Q] Quit\n\
                     [M] Switch mode\n\
                     [V] YouTube Player\n\
                     [S] YouTube Search\n\
                     [/] Local Search\n\
                     [I / Up] Previous item\n\
                     [K / Down] Next item\n\
                     [J] Previous track\n\
                     [L] Next track\n\
                     [Space] Play / Pause\n\
                     [A] Auto play\n\
                     [R] Shuffle\n\
                     [H / Esc] Close help"
                )
                .block(
                    Block::default()
                        .title(" Keyboard Shortcuts ")
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(color_portada))
                        .style(Style::default().bg(Color::Black)),
                )
                .style(Style::default().fg(Color::White))
                .alignment(Alignment::Center);

                f.render_widget(ayuda, popup_area);
            }

        })?;

        // TECLAS DE CONTROL

        let evento = if let Some(k) = tecla_pendiente.take() {
            Some(Event::Key(k))
        } else if event::poll(Duration::from_millis(16))? {
            Some(event::read()?)
        } else {
            None
        };
        if let Some(evento) = evento {
            match evento {
                Event::Key(key) => {
                    if mostrar_ayuda {
                        match key.code {
                            KeyCode::Char('h') | KeyCode::Char('H') | KeyCode::Esc => {
                                mostrar_ayuda = false;
                            }
                            _ => {}
                        }
                        continue;
                    }

                    if !busqueda_activa
                        && !matches!(modo, Modo::Search | Modo::SearchPlay)
                        && matches!(key.code, KeyCode::Char('h') | KeyCode::Char('H'))
                    {
                        mostrar_ayuda = true;
                        continue;
                    }
                    if matches!(modo, Modo::Search | Modo::SearchPlay) {
                        match key.code {
                            KeyCode::Enter if matches!(modo,Modo::SearchPlay) && ! resultados_youtube.is_empty() => {
                                if let Some(resultado) = resultados_youtube.get(seleccion_youtube) {
                                    let url = format!("https://youtu.be/{}", resultado.id);
                                    let titulo = resultado.titulo.clone();
                                    let duracion =
                                        youtube_player::duracion_segundos(&resultado.duracion);

                                    if let Some(activo) = audio_activo.take() {
                                        activo.store(false, Ordering::Relaxed);
                                    }

                                    let activo = Arc::new(AtomicBool::new(true));
                                    let pausado = Arc::new(AtomicBool::new(false));

                                    audio_activo = Some(Arc::clone(&activo));
                                    audio_pausado = Some(Arc::clone(&pausado));

                                    reproduccion_youtube = true;
                                    tiempo_actual = 0.0;
                                    duracion_total = duracion;
                                    nombre_actual = titulo.clone();
                                    portada_estado = None;
                                    portada_desktop = None;

                                    color_inicio = color_portada;
                                    color_objetivo = Color::White;
                                    inicio_transicion = Instant::now();

                                    if !resultado.miniatura.is_empty() {
                                        let respuesta = std::process::Command::new("curl")
                                            .args([
                                                "-L",
                                                "-sS",
                                                "--fail",
                                                "--max-time",
                                                "15",
                                                "--",
                                                &resultado.miniatura,
                                            ])
                                            .output();

                                        if let Ok(respuesta) = respuesta {
                                            if respuesta.status.success() {
                                                if let Ok(imagen) = image::load_from_memory(&respuesta.stdout) {
                                                    let mut colores = std::collections::HashMap::new();

                                                    for pixel in imagen.thumbnail(50, 50).to_rgb8().pixels() {
                                                        let (r, g, b) = (pixel[0], pixel[1], pixel[2]);
                                                        let lum = (r as u32 * 3 + g as u32 * 6 + b as u32) / 10;

                                                        if lum < 25 || lum > 235 {
                                                            continue;
                                                        }

                                                        *colores.entry((r, g, b)).or_insert(0usize) += 1;
                                                    }

                                                    let elegido = colores
                                                        .iter()
                                                        .map(|(&(r, g, b), &n)| {
                                                            let max = r.max(g).max(b) as f32;
                                                            let min = r.min(g).min(b) as f32;
                                                            let sat = if max > 0.0 {
                                                                (max - min) / max
                                                            } else {
                                                                0.0
                                                            };

                                                            let peso = n as f32 * (0.2 + sat);
                                                            ((r, g, b), peso)
                                                        })
                                                        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                                                        .map(|(c, _)| c);

                                                    if let Some((r, g, b)) = elegido {
                                                        color_objetivo =
                                                            ui_desktop::saturar(Color::Rgb(r, g, b), 0.5, 0.55);
                                                    }

                                                    portada_aspecto =
                                                        imagen.width() as f32 / imagen.height().max(1) as f32;

                                                    let recortada =
                                                        recortar_centrado(imagen.clone(), aspecto_panel_desktop());

                                                    portada_desktop = Some(picker.new_resize_protocol(recortada));
                                                    portada_estado = Some(picker.new_resize_protocol(imagen));
                                                }
                                            }
                                        }
                                    }

                                    rpc_update(
                                        &mut rpc,
                                        &nombre_actual,
                                        tiempo_actual,
                                        duracion_total,
                                        false,
                                    );

                                    let tx_progreso_audio = tx_progreso.clone();
                                    let tx_fin_audio = tx_fin.clone();
                                    let tx_audio=tx.clone();

                                    std::thread::spawn(move || {
                                        youtube_player::reproducir(
                                            url,
                                            activo,
                                            pausado,
                                            tx_progreso_audio,
                                            tx_fin_audio,
                                            duracion,
                                            tx_audio,
                                        );
                                    });

                                    modo = modo_anterior;
                                }
                            }
                            KeyCode::Char(c) => {
                                consulta_youtube.push(c);
                                resultados_youtube.clear();
                                seleccion_youtube = 0;
                                buscando_youtube = false;
                            }

                            KeyCode::Backspace => {
                                consulta_youtube.pop();
                                resultados_youtube.clear();
                                seleccion_youtube = 0;
                                buscando_youtube = false;
                            }

                            KeyCode::Enter => {
                                if resultados_youtube.is_empty() {
                                    if !consulta_youtube.trim().is_empty() && !buscando_youtube {
                                        buscando_youtube = true;
                                        let solicitud = serde_json::json!({
                                            "accion": "buscar",
                                            "consulta": &consulta_youtube
                                        });

                                        if writeln!(entrada_downloader, "{}", solicitud)
                                            .and_then(|_| entrada_downloader.flush())
                                            .is_err()
                                        {
                                            buscando_youtube = false;
                                        }
                                    }
                                } else if matches!(modo, Modo::Search) {
                                    if let Some(resultado) =
                                        resultados_youtube.get(seleccion_youtube)
                                    {
                                        let url = format!("https://youtu.be/{}", resultado.id);
                                        let solicitud = serde_json::json!({
                                            "url": &url,
                                            "destino": &ruta_musica,
                                            "cookies": &ruta_cookies
                                        });

                                        if writeln!(entrada_downloader, "{}", solicitud)
                                            .and_then(|_| entrada_downloader.flush())
                                            .is_ok()
                                        {
                                            url_descarga = url;
                                            descargando = true;
                                            progreso_descarga = 0.0;
                                            estado_descarga = "Starting download...".to_string();
                                            modo = Modo::Download;
                                        }
                                    }
                                }
                            }
                            KeyCode::Up => {
                                if seleccion_youtube > 0 {
                                    seleccion_youtube -= 1;
                                }
                            }

                            KeyCode::Down => {
                                if seleccion_youtube + 1 < resultados_youtube.len() {
                                    seleccion_youtube += 1;
                                }
                            }

                            KeyCode::Esc => {
                                modo = Modo::Full;
                            }

                            _ => {}
                        }

                        continue;
                    }

                    if busqueda_activa && !matches!(modo, Modo::Download) {
                        if key.code == KeyCode::Enter {
                            let resultados = buscar_canciones(&biblioteca, &consulta);

                            if let Some(&indice) = resultados.get(seleccion_busqueda) {
                                seleccion = indice;
                                inicio_lista = seleccion;
                                busqueda_activa = false;
                                consulta.clear();
                                seleccion_busqueda = 0;
                            } else {
                                continue;
                            }
                        } else {
                            match key.code {
                                KeyCode::Char(c) => {
                                    consulta.push(c);
                                    seleccion_busqueda = 0;
                                }
                                KeyCode::Backspace => {
                                    consulta.pop();
                                    seleccion_busqueda = 0;
                                }
                                KeyCode::Esc => {
                                    busqueda_activa = false;
                                    consulta.clear();
                                    seleccion_busqueda = 0;
                                }
                                KeyCode::Up => {
                                    if seleccion_busqueda > 0 {
                                        seleccion_busqueda -= 1;
                                    }
                                }
                                KeyCode::Down => {
                                    let cantidad = buscar_canciones(&biblioteca, &consulta).len();
                                    if seleccion_busqueda + 1 < cantidad {
                                        seleccion_busqueda += 1;
                                    }
                                }
                                _ => {}
                            }

                            continue;
                        }
                    }
                    match key.code {
                        KeyCode::Char('s') if !matches!(modo, Modo::Download) => {
                            modo = Modo::Search;
                            consulta_youtube.clear();
                            resultados_youtube.clear();
                            seleccion_youtube = 0;
                            buscando_youtube = false;
                        }
                        KeyCode::Char('v') if !matches!(modo, Modo::Download) => {
                            modo_anterior = modo;
                            modo = Modo::SearchPlay;
                            consulta_youtube.clear();
                            resultados_youtube.clear();
                            seleccion_youtube = 0;
                            buscando_youtube = false;
                        }
                        KeyCode::Char('/') if !matches!(modo, Modo::Download) => {
                            busqueda_activa = true;
                            consulta.clear();
                            seleccion_busqueda = 0;
                        }
                        codigo if matches!(modo, Modo::Download) => match codigo {
                            KeyCode::Char(c) => {
                                url_descarga.push(c);
                            }

                            KeyCode::Backspace => {
                                url_descarga.pop();
                            }
                            KeyCode::Enter => {
                                if descargando {
                                    estado_descarga = "Download already in progress.".to_string();
                                } else {
                                    let valida = url::Url::parse(&url_descarga)
                                        .map(|url| {
                                            matches!(url.scheme(), "http" | "https")
                                                && url.host_str().is_some()
                                        })
                                        .unwrap_or(false);

                                    if valida {
                                        descargando = true;
                                        progreso_descarga = 0.0;
                                        estado_descarga = "Starting download...".to_string();
                                        let solicitud = serde_json::json!({
                                            "url": &url_descarga,
                                            "destino": &ruta_musica,
                                            "cookies": &ruta_cookies
                                        });

                                        if let Err(error) =
                                            writeln!(entrada_downloader, "{}", solicitud)
                                                .and_then(|_| entrada_downloader.flush())
                                        {
                                            descargando = false;
                                            estado_descarga =
                                                format!("Failed to send download: {}", error);
                                        }
                                    } else {
                                        estado_descarga = "Invalid URL.".to_string();
                                    }
                                }
                            }
                            KeyCode::Esc => {
                                modo = Modo::Full;
                            }

                            _ => {}
                        },
                        KeyCode::Char('q') => {
                            run = false;
                            if let Some(activo) = audio_activo.take() {
                                activo.store(false, Ordering::Relaxed);
                            }
                        }

                        KeyCode::Char('m') => {
                            if es_desktop() {
                                modo = match modo {
                                    Modo::Download => Modo::Full,
                                    _ => Modo::Download,
                                };
                                let home = std::env::var("HOME").unwrap_or_default();
                                let descargas = if std::env::var_os("TERMUX_VERSION").is_some() {
                                    format!("{home}/storage/downloads")
                                } else {
                                    format!("{home}/Downloads")
                                };
                                let ruta = format!("{descargas}/cookies.txt");
                                ruta_cookies = if std::path::Path::new(&ruta).is_file() {
                                    Some(ruta)
                                } else {
                                    None
                                };
                                continue;
                            }
                            modo = match modo {
                                Modo::Full => Modo::Compact,

                                Modo::Compact => {
                                    let home = std::env::var("HOME").unwrap_or_default();

                                    let descargas = if std::env::var_os("TERMUX_VERSION").is_some()
                                    {
                                        format!("{home}/storage/downloads")
                                    } else {
                                        format!("{home}/Downloads")
                                    };

                                    let ruta = format!("{descargas}/cookies.txt");

                                    ruta_cookies = if std::path::Path::new(&ruta).is_file() {
                                        Some(ruta)
                                    } else {
                                        None
                                    };

                                    Modo::Download
                                }

                                Modo::Download => Modo::Full,
                                Modo::Search => Modo::Full,
                                Modo::SearchPlay => Modo::Full,
                            };
                        }
                        KeyCode::Char('i') | KeyCode::Up => {
                            if seleccion > 0 {
                                seleccion -= 1;

                                if seleccion < inicio_lista {
                                    inicio_lista = seleccion;
                                }
                            }
                        }

                        KeyCode::Char('k') | KeyCode::Down => {
                            if seleccion < biblioteca.len().saturating_sub(1) {
                                seleccion += 1;

                                if seleccion >= inicio_lista + alto_biblioteca {
                                    inicio_lista = seleccion + 1 - alto_biblioteca;
                                }
                            }
                        }

                        KeyCode::Char('a') => {
                            automatico = !automatico;
                        }

                        KeyCode::Char('r') => {
                            aleatorio = !aleatorio;
                        }
                        KeyCode::Char(c) if matches!(modo, Modo::Download) => {
                            url_descarga.push(c);
                        }

                        KeyCode::Char(' ')
                        | KeyCode::Char('j')
                        | KeyCode::Char('J')
                        | KeyCode::Char('l')
                        | KeyCode::Char('L') => {
                            if key.code == KeyCode::Char(' ') {
                                let es_actual = reproduccion_youtube
                                    || (!biblioteca.is_empty()
                                        && biblioteca.get(seleccion).map(|s| s.as_str())
                                            == Some(nombre_actual.as_str()));

                                if es_actual {
                                    if let Some(pausado) = &audio_pausado {
                                        let estado = pausado.load(Ordering::Relaxed);
                                        pausado.store(!estado, Ordering::Relaxed);
                                        rpc_update(
                                            &mut rpc,
                                            &nombre_actual,
                                            tiempo_actual,
                                            duracion_total,
                                            !estado,
                                        );
                                        continue;
                                    }
                                }
                            }

                            if biblioteca.is_empty() {
                                continue;
                            }

                            if matches!(key.code, KeyCode::Char('j') | KeyCode::Char('J')) {
                                seleccion = if seleccion == 0 {
                                    biblioteca.len() - 1
                                } else {
                                    seleccion - 1
                                };
                            }

                            if matches!(key.code, KeyCode::Char('l') | KeyCode::Char('L')) {
                                seleccion = if aleatorio {
                                    siguiente_aleatoria(seleccion, biblioteca.len())
                                } else {
                                    (seleccion + 1) % biblioteca.len()
                                };
                            }

                            if seleccion >= inicio_lista + alto_biblioteca {
                                inicio_lista = seleccion + 1 - alto_biblioteca;
                            } else if seleccion < inicio_lista {
                                inicio_lista = seleccion;
                            }

                            let ruta = format!("{}/{}", ruta_musica, biblioteca[seleccion]);

                            nombre_actual = biblioteca[seleccion].clone();

                            rpc_update(
                                &mut rpc,
                                &nombre_actual,
                                tiempo_actual,
                                duracion_total,
                                false,
                            );

                            if let Some(activo) = audio_activo.take() {
                                activo.store(false, Ordering::Relaxed);
                            }

                            let activo = Arc::new(AtomicBool::new(true));
                            let pausado = Arc::new(AtomicBool::new(false));

                            let pausado_hilo = Arc::clone(&pausado);
                            let activo_hilo = Arc::clone(&activo);
                            reproduccion_youtube = false;
                            audio_pausado = Some(pausado);
                            audio_activo = Some(activo);

                            let ruta_audio = ruta.clone();
                            let tx_audio = tx.clone();
                            let tx_progreso_audio = tx_progreso.clone();
                            let tx_fin_audio = tx_fin.clone();
                            let seek_audio = Arc::clone(&seek_ms);

                            std::thread::spawn(move || {
                                reproducir(
                                    ruta_audio,
                                    activo_hilo,
                                    pausado_hilo,
                                    tx_audio,
                                    tx_progreso_audio,
                                    tx_fin_audio,
                                    seek_audio,
                                );
                            });

                            color_inicio = color_portada;
                            color_objetivo = Color::White;
                            inicio_transicion = Instant::now();
                            portada_estado = None;
                            portada_desktop = None;

                            if let Ok(archivo) = read_from_path(&ruta) {
                                if let Some(tag) = archivo.primary_tag() {
                                    if let Some(portada) = tag.pictures().first() {
                                        if let Ok(imagen) = image::load_from_memory(portada.data())
                                        {
                                            let mut colores = std::collections::HashMap::new();

                                            for pixel in imagen.thumbnail(50, 50).to_rgb8().pixels()
                                            {
                                                let (r, g, b) = (pixel[0], pixel[1], pixel[2]);
                                                let lum =
                                                    (r as u32 * 3 + g as u32 * 6 + b as u32) / 10;
                                                if lum < 25 || lum > 235 {
                                                    continue;
                                                }
                                                *colores.entry((r, g, b)).or_insert(0usize) += 1;
                                            }

                                            let elegido = colores
                                                .iter()
                                                .map(|(&(r, g, b), &n)| {
                                                    let max = r.max(g).max(b) as f32;
                                                    let min = r.min(g).min(b) as f32;
                                                    let sat = if max > 0.0 {
                                                        (max - min) / max
                                                    } else {
                                                        0.0
                                                    };
                                                    let peso = n as f32 * (0.2 + sat);
                                                    ((r, g, b), peso)
                                                })
                                                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                                                .map(|(c, _)| c);
                                            if let Some((r, g, b)) = elegido {
                                                color_inicio = color_portada;
                                                color_objetivo = ui_desktop::saturar(
                                                    Color::Rgb(r, g, b),
                                                    0.5,
                                                    0.55,
                                                );
                                                inicio_transicion = Instant::now();
                                            }

                                            portada_aspecto = imagen.width() as f32
                                                / imagen.height().max(1) as f32;
                                            let recortada = recortar_centrado(
                                                imagen.clone(),
                                                aspecto_panel_desktop(),
                                            );
                                            portada_desktop =
                                                Some(picker.new_resize_protocol(recortada));
                                            portada_estado =
                                                Some(picker.new_resize_protocol(imagen));
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }

                Event::Paste(texto) => {
                    if matches!(modo, Modo::Download) {
                        url_descarga = texto.trim().to_string();
                    }
                }

                Event::Mouse(m) => {
                    if !es_desktop() {
                        continue;
                    }
                    match m.kind {
                        MouseEventKind::ScrollUp => {
                            if !matches!(modo, Modo::Download | Modo::Search) && seleccion > 0 {
                                seleccion -= 1;
                                if seleccion < inicio_lista {
                                    inicio_lista = seleccion;
                                }
                            }
                        }
                        MouseEventKind::ScrollDown => {
                            if !matches!(modo, Modo::Download | Modo::Search)
                                && seleccion + 1 < biblioteca.len()
                            {
                                seleccion += 1;
                                if seleccion >= inicio_lista + alto_biblioteca {
                                    inicio_lista = seleccion + 1 - alto_biblioteca;
                                }
                            }
                        }
                        MouseEventKind::Down(MouseButton::Left) => {
                            if let Some((bx, bw)) = ui_desktop::progreso_en(m.column, m.row) {
                                arrastre_barra = Some((bx, bw));
                                if duracion_total > 0.0 {
                                    let rel =
                                        (m.column.saturating_sub(bx)) as f64 / bw.max(1) as f64;
                                    let rel = rel.clamp(0.0, 1.0);
                                    tiempo_actual = rel * duracion_total;
                                    seek_ms.store(
                                        (rel * duracion_total * 1000.0) as u64,
                                        Ordering::Relaxed,
                                    );
                                }
                            } else if let Some(cual) = ui_desktop::estado_en(m.column, m.row) {
                                if cual == 0 {
                                    aleatorio = !aleatorio;
                                } else {
                                    automatico = !automatico;
                                }
                            } else if let Some(idx) = ui_desktop::tab_en(m.column, m.row) {
                                match idx {
                                    0 => {
                                        modo = Modo::Full;
                                        busqueda_activa = false;
                                    }
                                    1 => {
                                        modo = Modo::Full;
                                        busqueda_activa = true;
                                        consulta.clear();
                                        seleccion_busqueda = 0;
                                    }
                                    2 => {
                                        modo = Modo::Search;
                                        consulta_youtube.clear();
                                        resultados_youtube.clear();
                                        seleccion_youtube = 0;
                                    }
                                    3 => {
                                        modo = Modo::Download;
                                        let home = std::env::var("HOME").unwrap_or_default();
                                        let descargas =
                                            if std::env::var_os("TERMUX_VERSION").is_some() {
                                                format!("{home}/storage/downloads")
                                            } else {
                                                format!("{home}/Downloads")
                                            };
                                        let ruta = format!("{descargas}/cookies.txt");
                                        ruta_cookies = if std::path::Path::new(&ruta).is_file() {
                                            Some(ruta)
                                        } else {
                                            None
                                        };
                                    }
                                    _ => {}
                                }
                            } else if !matches!(modo, Modo::Download | Modo::Search) {
                                if let Some(idx) = ui_desktop::fila_en(m.column, m.row) {
                                    if idx < biblioteca.len() {
                                        seleccion = idx;
                                        if seleccion >= inicio_lista + alto_biblioteca {
                                            inicio_lista = seleccion + 1 - alto_biblioteca;
                                        } else if seleccion < inicio_lista {
                                            inicio_lista = seleccion;
                                        }
                                        tecla_pendiente = Some(crossterm::event::KeyEvent::new(
                                            KeyCode::Char(' '),
                                            crossterm::event::KeyModifiers::NONE,
                                        ));
                                    }
                                }
                            }
                        }
                        MouseEventKind::Drag(MouseButton::Left) => {
                            if let Some((bx, bw)) = arrastre_barra {
                                if duracion_total > 0.0 {
                                    let rel = (m.column.saturating_sub(bx))
                                        .min(bw.saturating_sub(1))
                                        as f64
                                        / bw.max(1) as f64;
                                    let rel = rel.clamp(0.0, 1.0);
                                    tiempo_actual = rel * duracion_total;
                                    seek_ms.store(
                                        (rel * duracion_total * 1000.0) as u64,
                                        Ordering::Relaxed,
                                    );
                                }
                            }
                        }
                        MouseEventKind::Up(MouseButton::Left) => {
                            arrastre_barra = None;
                        }
                        _ => {}
                    }
                }

                _ => {}
            }
        }
    }
    drop(entrada_downloader);
    let _ = proceso_downloader.wait();
    if let Some(activo) = audio_activo {
        activo.store(false, Ordering::Relaxed);
    }

    rpc.clear();
    execute!(io::stdout(), DisableMouseCapture, LeaveAlternateScreen)?;
    disable_raw_mode()?;

    Ok(())
}
