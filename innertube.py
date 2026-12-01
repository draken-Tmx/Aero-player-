
import json
import re
import subprocess
import tempfile
import urllib.request
from pathlib import Path

UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:140.0) Gecko/20100101 Firefox/140.0"
API = "https://music.youtube.com/youtubei/v1/player?prettyPrint=false"

CLIENTES = [
    (
        "101",
        "1.02",
        {
            "clientName": "VISIONOS",
            "clientVersion": "1.02",
            "osName": "visionOS",
            "osVersion": "26.5.23O471",
            "deviceMake": "Apple",
            "deviceModel": "RealityDevice17,1",
        },
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15",
    ),
    (
        "28",
        "1.65.10",
        {
            "clientName": "ANDROID_VR",
            "clientVersion": "1.65.10",
            "osName": "Android",
            "osVersion": "12L",
            "deviceMake": "Oculus",
            "deviceModel": "Quest 3",
            "androidSdkVersion": "32",
        },
        "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip",
    ),
]

_visitante = ""


def visitante():
    global _visitante
    if not _visitante:
        req = urllib.request.Request(
            "https://www.youtube.com/",
            headers={"User-Agent": UA, "Accept-Language": "en-US,en;q=0.9"},
        )
        html = urllib.request.urlopen(req, timeout=20).read().decode(errors="ignore")
        m = re.search(r'"visitorData":"([^"]+)"', html)
        _visitante = m.group(1) if m else ""
    return _visitante


def video_id(texto):
    if re.fullmatch(r"[A-Za-z0-9_-]{11}", texto):
        return texto
    m = re.search(r"(?:v=|/shorts/|youtu\.be/|/embed/)([A-Za-z0-9_-]{11})", texto)
    return m.group(1) if m else ""


def player(video):
    global _visitante
    for cid, ver, ctx, ua in CLIENTES:
        for intento in range(2):
            vd = visitante()
            cliente = dict(ctx)
            cliente.update({"hl": "en", "gl": "US"})
            if vd:
                cliente["visitorData"] = vd
            body = {
                "context": {"client": cliente},
                "videoId": video,
                "contentCheckOk": True,
                "racyCheckOk": True,
            }
            headers = {
                "Content-Type": "application/json",
                "X-YouTube-Client-Name": cid,
                "X-YouTube-Client-Version": ver,
                "User-Agent": ua,
                "Origin": "https://music.youtube.com",
                "X-Origin": "https://music.youtube.com",
                "Referer": "https://music.youtube.com/",
                "Accept-Language": "en-US,en;q=0.9",
            }
            if vd:
                headers["X-Goog-Visitor-Id"] = vd
            try:
                req = urllib.request.Request(
                    API,
                    data=json.dumps(body).encode(),
                    headers=headers,
                )
                data = json.load(urllib.request.urlopen(req, timeout=20))
            except Exception:
                data = {}
            estado = data.get("playabilityStatus", {}).get("status")
            formatos = [
                f
                for f in data.get("streamingData", {}).get("adaptiveFormats", [])
                if f.get("mimeType", "").startswith("audio/") and f.get("url")
            ]
            if estado == "OK" and formatos:
                return data, max(formatos, key=lambda f: f.get("bitrate", 0))
            if estado in ("LOGIN_REQUIRED", "ERROR", None) and intento == 0:
                _visitante = ""
                continue
            break
    return {}, {}


def info(texto):
    video = video_id(texto)
    if not video:
        return None
    data, formato = player(video)
    if not data:
        return None
    detalles = data.get("videoDetails", {})
    miniaturas = detalles.get("thumbnail", {}).get("thumbnails", [])
    return {
        "id": video,
        "titulo": detalles.get("title", ""),
        "autor": detalles.get("author", ""),
        "duracion": int(detalles.get("lengthSeconds", 0)),
        "miniatura": miniaturas[-1]["url"] if miniaturas else "",
        "url": formato.get("url", ""),
        "bitrate": formato.get("bitrate", 0),
    }


def buscar(texto, limite=10):
    vd = visitante()
    body = {
        "context": {
            "client": {
                "clientName": "WEB",
                "clientVersion": "2.20260708.00.00",
                "hl": "en",
                "gl": "US",
                "visitorData": vd,
            }
        },
        "query": texto,
    }
    headers = {
        "Content-Type": "application/json",
        "X-YouTube-Client-Name": "1",
        "X-YouTube-Client-Version": "2.20260708.00.00",
        "User-Agent": UA,
        "Origin": "https://www.youtube.com",
        "X-Origin": "https://www.youtube.com",
        "Referer": "https://www.youtube.com/",
        "X-Goog-Visitor-Id": vd,
        "Accept-Language": "en-US,en;q=0.9",
    }
    req = urllib.request.Request(
        "https://www.youtube.com/youtubei/v1/search?prettyPrint=false",
        data=json.dumps(body).encode(),
        headers=headers,
    )
    data = json.load(urllib.request.urlopen(req, timeout=20))
    secciones = (
        data.get("contents", {})
        .get("twoColumnSearchResultsRenderer", {})
        .get("primaryContents", {})
        .get("sectionListRenderer", {})
        .get("contents", [])
    )
    resultados = []
    for seccion in secciones:
        for item in seccion.get("itemSectionRenderer", {}).get("contents", []):
            video = item.get("videoRenderer")
            if not video:
                continue
            miniaturas = video.get("thumbnail", {}).get("thumbnails", [])
            resultados.append(
                {
                    "id": video.get("videoId", ""),
                    "titulo": (video.get("title", {}).get("runs") or [{}])[0].get("text", ""),
                    "autor": (video.get("ownerText", {}).get("runs") or [{}])[0].get("text", ""),
                    "duracion": video.get("lengthText", {}).get("simpleText", ""),
                    "miniatura": miniaturas[-1]["url"] if miniaturas else "",
                }
            )
            if len(resultados) >= limite:
                return resultados
    return resultados


def descargar(texto, carpeta, calidad="0",progreso=None):
    datos = info(texto)
    if not datos:
        raise RuntimeError("no se pudo resolver el video")
    carpeta = Path(carpeta)
    carpeta.mkdir(parents=True, exist_ok=True)
    titulo = re.sub(r'[\\/:*?"<>|]', "", datos["titulo"]).strip() or datos["id"]
    salida = carpeta / f"{titulo}.{datos['id']}.mp3"
    with tempfile.TemporaryDirectory() as tmp:
        portada = Path(tmp) / "cover.jpg"
        try:
            req = urllib.request.Request(
                datos["miniatura"],
                headers={"User-Agent": UA},
            )
            portada.write_bytes(urllib.request.urlopen(req, timeout=20).read())
        except Exception:
            portada = None
        cmd = ["ffmpeg", "-y", "-loglevel", "error", "-i", datos["url"]]
        if portada:
            cmd += ["-i", str(portada)]
        cmd += [
            "-map", "0:a:0",
            "-c:a", "libmp3lame",
        ]
        if calidad == "0":
            cmd += ["-q:a", "0"]
        else:
            cmd += ["-b:a", calidad]
        cmd += [
            "-metadata", f"title={datos['titulo']}",
            "-metadata", f"artist={datos['autor']}",
            "-metadata", f"comment=https://youtu.be/{datos['id']}",
        ]
        if portada:
            cmd += [
                "-map", "1:v:0",
                "-c:v", "mjpeg",
                "-disposition:v:0", "attached_pic",
                "-metadata:s:v", "title=Album cover",
                "-metadata:s:v", "comment=Cover (front)",
            ]
        cmd += ["-progress", "pipe:1", "-nostats"]
        cmd += [str(salida)]

        proceso = subprocess.Popen(
            cmd,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            bufsize=1,
        )
        for linea in proceso.stdout:
            clave, _, valor = linea.strip().partition("=")
            if clave== "out_time_us" and progreso:
                try:
                    segundos = int(valor) / 1_000_000
                    porcentaje = min(99.0, segundos / datos["duracion"] * 100)
                    progreso(porcentaje)
                except (ValueError, ZeroDivisionError, KeyError):
                    pass
        proceso.wait()
        if proceso.returncode != 0:
            raise RuntimeError("Error al procesar el audio con FFmpeg")
    return salida


if __name__ == "__main__":
    import sys

    if len(sys.argv) < 2:
        print("uso: innertube.py <url> [carpeta]")
    else:
        carpeta = sys.argv[2] if len(sys.argv) > 2 else Path.cwd()
        print(descargar(sys.argv[1], carpeta))



