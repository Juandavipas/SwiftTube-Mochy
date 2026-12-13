// things outside mochy that follow what's playing, discord's status and the scrobble sites

pub mod discord;
pub mod scrobble;

// opens a link in the person's own browser
pub fn open_in_browser(url: &str) -> bool {
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let result = {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: abrir un enlace no debe abrir ni parpadear una consola de cmd
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd").args(["/C", "start", "", url]).creation_flags(CREATE_NO_WINDOW).spawn()
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let result = std::process::Command::new("xdg-open").arg(url).spawn();
    result.is_ok()
}
