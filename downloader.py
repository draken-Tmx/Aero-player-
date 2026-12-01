import json
import sys
import os
import yt_dlp
from innertube import descargar as descargar_innertube
from innertube import buscar as buscar_innertube


def emitir(tipo, **datos):
    print(json.dumps({"tipo": tipo, **datos}), flush=True)


def get_cookies(ruta):
    if ruta and os.path.isfile(ruta):
        return ruta
    return None


def descargar(url, destino, ruta_cookies):
    os.makedirs(destino, exist_ok=True)

    try:
        def progreso_inner(porcentaje):
            emitir("progreso", porcentaje=porcentaje)
        salida = descargar_innertube(url, destino, progreso=progreso_inner)
        titulo = os.path.basename(str(salida)).rsplit(".", 2)[0]

        emitir("progreso", porcentaje=100)
        emitir("Completed", titulo=titulo or "Unknown Song")
        return

    except Exception:
        pass

    def progreso(datos):
        if datos["status"] == "downloading":
            descargado = datos.get("downloaded_bytes", 0)
            total = datos.get("total_bytes") or datos.get("total_bytes_estimate")

            if total:
                porcentaje = (descargado / total) * 100
                emitir("progreso", porcentaje=porcentaje)

    opciones = {
        "format": "bestaudio/best",
        "noplaylist": True,
        "outtmpl": os.path.join(destino, "%(title)s.%(id)s.%(ext)s"),
        "quiet": True,
        "noprogress": True,
        "no_warnings": True,
        "writethumbnail": True,
        "postprocessors": [
            {
                "key": "FFmpegExtractAudio",
                "preferredcodec": "mp3",
                "preferredquality": "0"
            },
            {
                "key": "FFmpegThumbnailsConvertor",
                "format": "jpg"
            },
            {"key": "EmbedThumbnail"},
            {"key": "FFmpegMetadata"}
        ],
        "js_runtimes": {"node": {}},
        "remote_components": ["ejs:github"],
        "progress_hooks": [progreso],
    }

    cookies = get_cookies(ruta_cookies)
    if cookies:
        opciones["cookiefile"] = cookies

    with yt_dlp.YoutubeDL(opciones) as ydl:
        info = ydl.extract_info(url, download=True)

    emitir("Completed", titulo=info.get("title", "Unknown Song"))


def buscar(consulta):
    try:
        resultados = buscar_innertube(consulta)
        emitir("resultados", items=resultados)
    except Exception as error:
        emitir("error", mensaje=str(error))


def main():
    emitir("Done")

    for linea in sys.stdin:
        try:
            solicitud = json.loads(linea)
            if solicitud.get("accion") == "buscar":
                buscar(solicitud["consulta"])
                continue
            url = solicitud["url"]
            destino = solicitud["destino"]
            ruta_cookies = solicitud.get("cookies")

            descargar(url, destino, ruta_cookies)

        except Exception as error:
            emitir("error", mensaje=str(error))


if __name__ == "__main__":
    main()
