// SwiftTube: tu cuenta de YouTube Music, tomada de la sesión que ya tienes abierta en Firefox.
// No se escribe ninguna contraseña en la app: se leen las cookies de youtube.com del perfil de Firefox
// (una copia, para no tocar el archivo que Firefox está usando) y con ellas se firman las peticiones,
// igual que hace music.youtube.com en el navegador.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const ORIGIN: &str = "https://music.youtube.com";

// las cookies de youtube.com como cabecera "nombre=valor; ...", del perfil de Firefox usado más recientemente
pub fn firefox_cookies() -> Result<String, String> {
    let profiles = firefox_profiles_dir().ok_or("No se encontró Firefox en este equipo.")?;
    let db = newest_cookie_db(&profiles).ok_or("No se encontró el perfil de Firefox.")?;
    let cookies = read_youtube_cookies(&db)?;
    if sapisid(&cookies).is_none() {
        return Err("No hay sesión de YouTube en Firefox. Abre music.youtube.com en Firefox, inicia sesión y vuelve a intentarlo.".into());
    }
    Ok(cookies)
}

fn firefox_profiles_dir() -> Option<PathBuf> {
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from).or_else(dirs::config_dir)?;
    let dir = roaming.join("Mozilla").join("Firefox").join("Profiles");
    dir.is_dir().then_some(dir)
}

// el perfil cuyo cookies.sqlite cambió por última vez es el que se está usando
fn newest_cookie_db(profiles: &Path) -> Option<PathBuf> {
    std::fs::read_dir(profiles)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path().join("cookies.sqlite"))
        .filter(|p| p.is_file())
        .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
}

fn read_youtube_cookies(db: &Path) -> Result<String, String> {
    // se copia junto con su diario (-wal), porque Firefox mantiene el original abierto
    let tmp = std::env::temp_dir().join(format!("swifttube-cookies-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|_| "No se pudo preparar la lectura de la sesión.".to_string())?;
    let copy = tmp.join("cookies.sqlite");
    std::fs::copy(db, &copy).map_err(|_| "No se pudo leer la sesión de Firefox.".to_string())?;
    for side in ["cookies.sqlite-wal", "cookies.sqlite-shm"] {
        let from = db.with_file_name(side);
        if from.is_file() {
            let _ = std::fs::copy(&from, tmp.join(side));
        }
    }
    let result = (|| -> Result<String, String> {
        let conn = rusqlite::Connection::open(&copy).map_err(|_| "No se pudo abrir la sesión de Firefox.".to_string())?;
        let mut stmt = conn
            .prepare("SELECT name, value FROM moz_cookies WHERE host LIKE '%youtube.com' OR host LIKE '%google.com' ORDER BY lastAccessed")
            .map_err(|_| "La sesión de Firefox tiene un formato inesperado.".to_string())?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|_| "No se pudo leer la sesión de Firefox.".to_string())?;
        // la última por nombre gana, así una cookie de youtube.com pisa a la de google.com con el mismo nombre
        let mut pairs: Vec<(String, String)> = Vec::new();
        for (name, value) in rows.flatten() {
            if let Some(slot) = pairs.iter_mut().find(|(n, _)| *n == name) {
                slot.1 = value;
            } else {
                pairs.push((name, value));
            }
        }
        Ok(pairs.into_iter().map(|(n, v)| format!("{n}={v}")).collect::<Vec<_>>().join("; "))
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

// el valor de SAPISID (o su versión segura), que es con lo que se firma cada petición
pub fn sapisid(cookies: &str) -> Option<String> {
    let mut secure = None;
    for part in cookies.split(';') {
        let Some((name, value)) = part.trim().split_once('=') else { continue };
        match name {
            "SAPISID" => return Some(value.to_string()),
            "__Secure-3PAPISID" => secure = Some(value.to_string()),
            _ => {}
        }
    }
    secure
}

// la cabecera Authorization que pide youtube para una cuenta: SAPISIDHASH <segundos>_<sha1>
pub fn authorization(cookies: &str) -> Option<String> {
    let id = sapisid(cookies)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let digest = ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, format!("{now} {id} {ORIGIN}").as_bytes());
    let hex: String = digest.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    Some(format!("SAPISIDHASH {now}_{hex}"))
}
