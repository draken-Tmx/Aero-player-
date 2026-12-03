use psimple::Simple;
use pulse::sample::{Format, Spec};

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread;
use std::time::Duration;
use spectrum_analyzer::scaling::divide_by_N;
use spectrum_analyzer::windows::hann_window;
use spectrum_analyzer::{samples_fft_to_spectrum, FrequencyLimit};

fn cerrar(proceso: &mut Child) {
    let _ = proceso.kill();
    let _ = proceso.wait();
}

pub fn reproducir(
    url: String,
    activo: Arc<AtomicBool>,
    pausado: Arc<AtomicBool>,
    tx_progreso: std::sync::mpsc::Sender<(f64, f64)>,
    tx_fin: std::sync::mpsc::Sender<()>,
    duracion: f64,
    tx_audio: std::sync::mpsc::Sender<Vec<(f32, f32)>>,
) {
    let mut yt = match Command::new("yt-dlp")
        .args([
            "--quiet",
            "--no-warnings",
            "--no-playlist",
            "-f",
            "bestaudio",
            "-o",
            "-",
            &url,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(proceso) => proceso,
        Err(_) => return,
    };

    let stdout_yt = match yt.stdout.take() {
        Some(stdout) => stdout,
        None => {
            cerrar(&mut yt);
            return;
        }
    };

    let mut ffmpeg = match Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            "pipe:0",
            "-vn",
            "-f",
            "s16le",
            "-acodec",
            "pcm_s16le",
            "-ar",
            "48000",
            "-ac",
            "2",
            "pipe:1",
        ])
        .stdin(Stdio::from(stdout_yt))
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(proceso) => proceso,
        Err(_) => {
            cerrar(&mut yt);
            return;
        }
    };

    let spec = Spec {
        format: Format::S16NE,
        channels: 2,
        rate: 48000,
    };

    let audio = match Simple::new(
        None,
        "Aero Player YouTube",
        pulse::stream::Direction::Playback,
        None,
        "YouTube Stream",
        &spec,
        None,
        None,
    ) {
        Ok(audio) => audio,
        Err(_) => {
            cerrar(&mut ffmpeg);
            cerrar(&mut yt);
            return;
        }
    };

    let mut salida = match ffmpeg.stdout.take() {
        Some(salida) => salida,
        None => {
            cerrar(&mut ffmpeg);
            cerrar(&mut yt);
            return;
        }
    };
    let mut muestras_fft: Vec<f32> = Vec::with_capacity(2048);
    let mut buffer = [0u8; 8192];
    let mut bytes_reproducidos: u64 = 0;
    let bytes_por_segundo: u64 = 48000 * 2 * 2;

    let mut termino_normal = false;

    while activo.load(Ordering::Relaxed) {
        if pausado.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(10));
            continue;
        }

        let leidos = match salida.read(&mut buffer) {
            Ok(0) => {
                termino_normal = true;
                break;
            }
            Ok(n) => n,
            Err(_) => break,
        };

        for frame in buffer[..leidos].chunks_exact(4) {
            let izquierda = i16::from_le_bytes([frame[0], frame[1]]);
            let derecha = i16::from_le_bytes([frame[2], frame[3]]);

            let mono = (izquierda as f32 + derecha as f32)
                / 2.0
                / i16::MAX as f32;

            muestras_fft.push(mono);

            if muestras_fft.len() >= 2048 {
                let ventana = hann_window(&muestras_fft[..2048]);

                if let Ok(espectro) = samples_fft_to_spectrum(
                    &ventana,
                    48000,
                    FrequencyLimit::All,
                    Some(&divide_by_N),
                ) {
                    let _ = tx_audio.send(espectro.to_vec());
                }

                muestras_fft.drain(..2048);
            }
        }

    if audio.write(&buffer[..leidos]).is_err() {
        break;
    }

        bytes_reproducidos += leidos as u64;

        let tiempo = bytes_reproducidos as f64 / bytes_por_segundo as f64;

        let _ = tx_progreso.send((tiempo.min(duracion), duracion));
    }

    drop(salida);
    if termino_normal && activo.load(Ordering::Relaxed) {
        let _ = audio.drain();
        let _ = tx_fin.send(());
    }
    drop(audio);

    cerrar(&mut ffmpeg);
    cerrar(&mut yt);
}
pub fn duracion_segundos(texto: &str) -> f64 {
    let partes: Vec<u64> = texto
        .trim()
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap_or_default();

    match partes.as_slice() {
        [segundos] => *segundos as f64,
        [minutos, segundos] => (minutos * 60 + segundos) as f64,
        [horas, minutos, segundos] => (horas * 3600 + minutos * 60 + segundos) as f64,
        _ => 0.0,
    }
}
