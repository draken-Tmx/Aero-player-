# Aero Player

Reproductor de música para terminal desarrollado en Rust. Cuenta con una interfaz interactiva (TUI), reproducción de audio, visualización de espectro y carátulas de álbumes.

## Características

- Interfaz interactiva para terminal.
- Reproducción de archivos de audio.
- Biblioteca musical.
- Visualización de espectro de audio.
- Carátulas de álbumes.
- Barra de progreso y duración de pistas.
- Controles de reproducción y pausa.
- Configuración persistente de la biblioteca musical.
- Tema dinamico

## Compatibilidad

| Sistema | Arquitectura | Estado |
|---|---|---|
| Termux (Android) | ARM64 | Probado |
| Debian / Ubuntu | x86_64 / ARM64 | Pendiente de pruebas |
| Arch Linux | x86_64 / ARM64 | Probado |

## Requisitos

- Conexión a internet.
- Git.
- Permisos para instalar paquetes.
- Rust y Cargo.
- Entorno compatible con PulseAudio.
- Python 3 y FFmpeg para las descargas con Innertube.

El instalador comprueba e instala las dependencias necesarias.

## Temas dinamicos

<p align="center">
  <img src="assets/screenshots/theme-dark.jpg" width="48%">
  <img src="assets/screenshots/theme-custom.jpg" width="48%">
</p>

## Innertube

`innertube.py` saca el audio sin cookies y lo guarda en mp3 con portada.

```bash
python3 innertube.py "https://youtu.be/..."
```

Para usarlo desde el downloader:

```python
from innertube import descargar
descargar(link, ruta)
```

## Instalación

### Termux (Android)

```bash
pkg update
pkg install git
termux-setup-storage
git clone https://github.com/draken-Tmx/Aero-player-.git
cd aero-player
chmod +x install.sh
./install.sh
``````
## Debian/Ubuntu
```bash
sudo apt install git
git clone https://github.com/draken-Tmx/Aero-player-.git
cd aero-player
chmod +x install.sh
./install.sh
````
## Arch Linux
```bash
sudo pacman -S git
git clone https://github.com/draken-Tmx/Aero-player-.git
cd aero-player
chmod +x install.sh
./install.sh
``````
 ## Configuración

- Aero Player guarda su configuración en:

```~/.config/aero-player/config.json```

Si ingresaste una ruta incorrecta para tu carpeta de música, podés eliminar el archivo de configuración:

```bash

rm ~/.config/aero-player/config.json
``````
- Luego, iniciá Aero Player nuevamente:

```bash
aero-player
```

- El reproductor te volverá a solicitar la ruta de tu carpeta de música.

## USO 

- Una vez instalado, ejecuta:

`aero-player`

- La primera vez Aero-player solicitara la ruta de tu carpeta de musica.
- La configuracion se guarda para siempre.

- Si compilaste mediante `./install.sh` puedes actualizar el programa ejecutando: 

`aero-update`

## Compilacion manual
```bash
cargo build --release
``````

## El ejecutable estara disponible en: 
```bash
target/release/aero-player
``````


- Aero-player se encuentra en desarrollo y con el tiempo se iran agregando mas funciones.


- draken-Tmx
