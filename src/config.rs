
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub music_dir: String,
    #[serde(default)]
    pub discord_token: Option<String>,
}

pub fn cargar_config() -> io::Result<Config> {
    let directorio = dirs::config_dir()
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Config directory not found.",
            )
        })?
        .join("aero-player");

    fs::create_dir_all(&directorio)?;

    let archivo = directorio.join("config.json");

    if archivo.exists() {
        let contenido = fs::read_to_string(&archivo)?;
        let config: Config = serde_json::from_str(&contenido)
            .map_err(io::Error::other)?;

        if PathBuf::from(&config.music_dir).is_dir() {
            return Ok(config);
        }
    }

    loop{
        print!("\x1B[2J\x1B[H");
        io::stdout().flush()?;
        print!("/Path/to/your/music/folder/: ");
        io::stdout().flush()?;

        let mut ruta = String::new();
        io::stdin().read_line(&mut ruta)?;

        let ruta = ruta.trim();

        if PathBuf::from(ruta).is_dir() {
            let config = Config {
                music_dir: ruta.to_string(),
                discord_token: None,
            };

            let contenido = serde_json::to_string_pretty(&config)
                .map_err(io::Error::other)?;

            fs::write(&archivo, contenido)?;

            return Ok(config);
        }

        println!("The folder does not exist. Please try again.");
    }
}

