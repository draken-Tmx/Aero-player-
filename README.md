### Aero Player

 Reproductor de música para terminal desarrollado en Rust. Cuenta con una interfaz interactiva (TUI), reproducción de audio, visualización de espectro, carátulas de álbumes y descarga de música.

<p align="center">
  <img src="assets/screenshots/aero-demo.gif?v=4" width="100%">
</p>

Características

- Interfaz interactiva para terminal.
- Dos interfaces: vertical para Termux y desktop para pantallas anchas.
- Desktop con portada grande, cola compacta y espectro lookas con fisica de spring.
- Control con mouse: click en canciones, tabs y arrastrar la barra para hacer seek.
- Tabs de Queue, Search, YouTube y Downloads.
- Navegacion con flechas y atajos de teclado.
- Auto avance de la cola y aleatorio.
- Transicion suave del tema dinamico entre canciones.
- Reproducción de archivos de audio.
- Biblioteca musical.
- Visualización de espectro de audio.
- Carátulas de álbumes.
- Barra de progreso y duración de pistas.
- Controles de reproducción y pausa.
- Configuración persistente de la biblioteca musical.
- Temas dinámicos.
- Descarga de audio desde YouTube.
- Progreso de descarga en tiempo real.
- Descargador persistente en Python para evitar iniciar el proceso en cada descarga.
- Discord Rich Presence nativo sin login: muestra la cancion, artista, progreso y portada de YouTube en el perfil.(Solo en Pc Nativo) 
- Escuchar musica directamente de Youtube. (Streaming)

## Compatibilidad

| Sistema | Arquitectura | Estado |
|---|---|---|
| Termux (Android) | ARM64 | Probado |
| Debian / Ubuntu | x86_64 / ARM64 | Pendiente de pruebas |
| Arch Linux | x86_64 / ARM64 | Probado |

## Requisitos

- Conexión a internet.
- Git.
- Rust y Cargo.
- Python 3.
- yt-dlp.
- FFmpeg.
- Node.js.
- Entorno compatible con PulseAudio.

El proyecto incluye "requirements.sh", un script que comprueba las dependencias necesarias y permite instalar los paquetes faltantes.

Sistemas contemplados por el script:

- Termux.
- Debian / Ubuntu.
- Arch Linux.

### Modos (pantallas anchas y mouse)

<p align="center">
  <img src="assets/screenshots/desktop.jpg" width="85%">
</p>

En desktop las teclas son:

- Flechas o `i`/`k`: mover la seleccion.
- `Space`: reproducir la seleccion o pausar la cancion actual.
- `j`/`l`: anterior y siguiente.
- `/`: buscar en la biblioteca.
- `s`: buscar en YouTube (con `Space` o `Enter` descarga la seleccion).
- `m`: ir a Downloads y volver.
- `r`: aleatorio, `a`: auto avance.
- Click izquierdo: seleccionar y reproducir, cambiar de tab o mover el seek.
- `h`: Consulta todas las teclas.

Full Mode

<p align="center">
  <img src="assets/screenshots/full.jpg" width="85%">
</p>Compact Mode

<p align="center">
  <img src="assets/screenshots/compact.jpg" width="85%">
</p>Download Mode

<p align="center">
  <img src="assets/screenshots/download.jpg" width="85%">
</p>


### Termux (Android)
``````bash
pkg update
pkg install git
termux-setup-storage

git clone https://github.com/draken-Tmx/Aero-player-.git
cd Aero-player-

chmod +x install.sh
./install.sh
``````
### Debian / Ubuntu
```bash
sudo apt install git

git clone https://github.com/draken-Tmx/Aero-player-.git
cd Aero-player-

chmod +x install.sh
./install.sh
``````
### Arch Linux
```bash
sudo pacman -S git

git clone https://github.com/draken-Tmx/Aero-player-.git
cd Aero-player-

chmod +x install.sh
./install.sh
``````
### Configuración

Aero Player guarda su configuración en:

``~/.config/aero-player/config.json``

La primera vez que se inicia, solicita la ruta de la carpeta de música.

Si necesitás volver a configurar la biblioteca, podés eliminar el archivo:
```bash
rm ~/.config/aero-player/config.json
``````
Al iniciar nuevamente, Aero Player solicitará la ruta otra vez.

### Configuración de cookies de YouTube

Aero Player permite utilizar cookies de YouTube para realizar descargas que requieren autenticación.

Las cookies permiten que "yt-dlp" utilice una sesión de YouTube iniciada en el navegador, sin tener que introducir las credenciales de Google en Aero Player.

1. Iniciar sesión en YouTube

1. Abrí Firefox o Chrome.
2. Entrá en [Youtube](https://www.youtube.com).
3. Iniciá sesión con tu cuenta de Google.
4. Comprobá que YouTube reconoce tu sesión.

2. Exportar las cookies

Para exportar las cookies necesitás una extensión de navegador que permita guardarlas en formato Netscape ("cookies.txt").

Podés buscar una extensión como Get cookies.txt LOCALLY en la tienda oficial de extensiones de tu navegador.

- Chrome:[Chrome Web Store](https://chromewebstore.google.com/)
- Firefox:[FireFox Add-ons](https://addons.mozilla.org/)

Antes de instalar una extensión, comprobá su autor, permisos y reputación. Evitá extensiones desconocidas o que soliciten permisos innecesarios.

## Una vez instalada:

1. Abrí YouTube en la misma sesión donde iniciaste sesión.
2. Utilizá la extensión para exportar las cookies del sitio.
3. Seleccioná el formato "cookies.txt" o Netscape, si ofrece esa opción.
4. Guardá el archivo con el nombre exacto "cookies.txt".

Importante: no compartas este archivo. Contiene datos de sesión que pueden permitir acceder a tu cuenta.

3. Colocar el archivo

Aero Player busca automáticamente "cookies.txt" en una ubicación específica según el sistema operativo.

### Termux (Android)

`~/storage/downloads/cookies.txt`

Si todavía no configuraste el acceso al almacenamiento de Android, ejecutá:

`termux-setup-storage`

Después guardá o copiá el archivo en "~/storage/downloads/".

### Debian / Ubuntu / Arch Linux

~/Downloads/cookies.txt

Si la carpeta no existe, podés crearla:

`mkdir -p ~/Downloads`

4. Comprobar la instalación

Verificá que el archivo exista:

## En Termux:

`ls -lh ~/storage/downloads/cookies.txt`

## En Linux:

`ls -lh ~/Downloads/cookies.txt`

Si el archivo aparece, Aero Player podrá detectarlo al iniciar una descarga.

### InnerTube

Aero Player incorpora un módulo basado en InnerTube, una interfaz utilizada para comunicarse con los servicios internos de YouTube y obtener información sobre los videos y sus formatos disponibles.

Este módulo permite consultar metadatos, identificar formatos de audio y obtener las URL de los flujos de reproducción. A partir de esa información, Aero Player utiliza FFmpeg para procesar y descargar el audio.

Su integración ofrece una alternativa al método tradicional de descarga mediante yt-dlp, ampliando las opciones disponibles y aportando mayor flexibilidad al sistema de descargas.

El módulo fue incorporado gracias a la contribución de [DiegoLeo-commits](https://github.com/DiegoLeo-commits).

5. Seguridad y privacidad

- Nunca publiques "cookies.txt" en GitHub.
- No lo compartas con otras personas.
- No lo envíes por chats ni lo subas a servicios públicos.
- No introduzcas tus credenciales de Google en herramientas de terceros.
- Si sospechás que el archivo fue expuesto, cerrá las sesiones correspondientes desde la configuración de seguridad de tu cuenta de Google.

Aero Player utiliza el archivo localmente y no necesita almacenar tu contraseña de Google.

Si no existe "cookies.txt", el reproductor intentará realizar la descarga sin cookies.


## Uso

Una vez instalado, ejecutá:

`aero-player`

### Actualizaciones

Si instalaste Aero Player mediante `install.sh`, podés actualizarlo ejecutando:

`aero-update`

El actualizador obtiene los cambios del repositorio, comprueba las dependencias, recompila el programa y actualiza los archivos instalados.

### Descargador

Aero Player utiliza `downloader.py` como proceso persistente para gestionar las descargas.

El proceso se inicia junto con el reproductor y permanece disponible para recibir solicitudes. Esto evita tener que iniciar Python e importar yt-dlp desde cero en cada descarga.

### Compilación manual

Para compilar el proyecto:
```bash
cargo build --release
``````

El ejecutable estará disponible en:
```bash
target/release/aero-player
``````
---

## Licencia

Este proyecto está bajo la licencia MIT. Ver el archivo [LICENSE](LICENSE) para más detalles.

Aero Player se encuentra en desarrollo. Se irán incorporando nuevas funciones y mejoras con el tiempo.

draken-Tmx

