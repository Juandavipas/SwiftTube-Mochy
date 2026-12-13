// SwiftTube: el respaldo para que una canción no se salte nunca. Cuando youtube no le da el enlace a la app,
// se le pide a yt-dlp, que se descarga solo la primera vez que hace falta. Si aun así no puede, lo intenta de
// nuevo con tu sesión de YouTube de Firefox (o de Chrome/Edge), como haría el navegador.

use mochy_core::youtube::models::StreamInfo;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

const DOWNLOAD_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";

// donde puede estar: el que ya usaba tu SwiftTube anterior y el propio de esta app
fn candidates() -> Vec<PathBuf> {
    let mut list = Vec::new();
    if let Some(roaming) = dirs_roaming() {
        list.push(roaming.join("SwiftTube").join("bin").join("yt-dlp.exe"));
    }
    if let Some(local) = dirs_local() {
        list.push(local.join("SwiftTube").join("yt-dlp.exe"));
    }
    list
}

fn dirs_roaming() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from)
}

fn dirs_local() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

fn installed() -> Option<PathBuf> {
    candidates().into_iter().find(|p| p.is_file())
}

// lo deja listo, bajándolo de github la primera vez
async fn ensure(http: &reqwest::Client) -> Option<PathBuf> {
    if let Some(found) = installed() {
        return Some(found);
    }
    let target = dirs_local()?.join("SwiftTube").join("yt-dlp.exe");
    std::fs::create_dir_all(target.parent()?).ok()?;
    crate::diag::log("descargando yt-dlp como respaldo de reproducción");
    let answer = http.get(DOWNLOAD_URL).timeout(Duration::from_secs(120)).send().await.ok()?.error_for_status().ok()?;
    let bytes = answer.bytes().await.ok()?;
    if bytes.len() < 1_000_000 {
        return None;
    }
    let partial = target.with_extension("part");
    std::fs::write(&partial, &bytes).ok()?;
    std::fs::rename(&partial, &target).ok()?;
    Some(target)
}

// corre yt-dlp sin abrir una consola y devuelve lo que imprimió
fn run(exe: &PathBuf, video_id: &str, browser: Option<&str>) -> Option<String> {
    let mut cmd = std::process::Command::new(exe);
    cmd.args(["-f", "ba[ext=m4a]/ba[acodec^=opus]/ba", "--no-playlist", "--no-warnings", "--no-progress"]);
    if let Some(b) = browser {
        cmd.args(["--cookies-from-browser", b]);
    }
    cmd.args(["-O", "%(acodec)s\t%(filesize,filesize_approx)s\t%(duration)s\t%(url)s"]);
    cmd.arg(format!("https://music.youtube.com/watch?v={video_id}"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW, así no parpadea una consola
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        crate::diag::log(&format!("yt-dlp no pudo con {video_id} ({}): {}", browser.unwrap_or("sin sesión"), err.lines().last().unwrap_or("")));
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn parse(text: &str) -> Option<StreamInfo> {
    let line = text.lines().map(str::trim).find(|l| l.contains("\thttp"))?;
    let mut parts = line.splitn(4, '\t');
    let acodec = parts.next()?.to_lowercase();
    let size = parts.next()?.trim().parse::<f64>().ok().map(|v| v as u64);
    let duration = parts.next()?.trim().parse::<f64>().ok();
    let url = parts.next()?.trim().to_string();
    let codec = if acodec.starts_with("mp4a") {
        "AAC"
    } else if acodec.contains("opus") {
        "Opus"
    } else {
        return None;
    };
    Some(StreamInfo {
        url,
        proxy_url: String::new(),
        headers: HashMap::new(),
        codec: codec.to_string(),
        sample_rate: None,
        bitrate: None,
        loudness_db: None,
        // sin caducidad: si el enlace se corta, no se le vuelve a pedir a youtube por la vía que ya falló
        expires_at_unix: 0,
        is_hls: false,
        approx_duration: duration,
        format_label: "yt-dlp".to_string(),
        content_length: size,
        mime_type: None,
        patched_init: None,
    })
}

// el enlace de audio por yt-dlp: primero sin sesión y luego con la del navegador
pub(crate) async fn resolve(http: &reqwest::Client, video_id: &str) -> Option<StreamInfo> {
    let exe = ensure(http).await?;
    let id = video_id.to_string();
    tokio::task::spawn_blocking(move || {
        for browser in [None, Some("firefox"), Some("chrome"), Some("edge")] {
            if let Some(info) = run(&exe, &id, browser).and_then(|t| parse(&t)) {
                crate::diag::log(&format!("yt-dlp salvó {id} ({})", browser.unwrap_or("sin sesión")));
                return Some(info);
            }
        }
        None
    })
    .await
    .ok()
    .flatten()
}
