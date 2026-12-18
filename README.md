<div align="center">

<img src="native/assets/skins/app_logo.webp" alt="SwiftTube Mochy" width="110" />

# SwiftTube Mochy

**Tu música, a tu estilo.**

Reproductor para Windows y Linux, bonito, rápido y en español — con temas de anime y pensado para que solo te preocupes por darle play.

[![Descargar](https://img.shields.io/badge/Descargar-Releases-d2b48c?style=for-the-badge&logo=github&logoColor=white)](https://github.com/Juandavipas/SwiftTube-Mochy/releases)
[![Web](https://img.shields.io/badge/P%C3%A1gina%20web-abrir-f2a0b4?style=for-the-badge&logo=googlechrome&logoColor=white)](https://juandavipas.github.io/SwiftTube-Mochy/)
[![Windows y Linux](https://img.shields.io/badge/Windows%20%26%20Linux-disponible-f2a0b4?style=for-the-badge)]()
[![Licencia](https://img.shields.io/badge/Licencia-GPL%20v3-b0b5bf?style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-GPU%20nativo-d2b48c?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)

</div>

---

## Demo — Usando perfil Ado

https://github.com/user-attachments/assets/8f654fbd-0d83-476d-97e5-111f1b486b3c

---

## Lo que te va a gustar

- 🔗 **Trae tus playlists contigo**: pega el link de una playlist de **YouTube Music** o **Spotify** y SwiftTube la prepara para escucharla. *(La playlist debe ser pública).*
- 📥 **Sin límites**: carga playlists grandes completas, mientras una barrita te muestra el progreso.
- 🎨 **Temas con personalidad**: Hatsune Miku, Ado, Marin Kitagawa, Mai Sakurajima y más.
- ⚡ **Se siente ligero**: renderizado por GPU, letras sincronizadas y música local o en streaming.
- 🇪🇸 **En español**, de principio a fin.

## Ligero de verdad

Hecho en **Rust** y dibujado con la **GPU**, sin arrastrar un navegador entero por dentro.

| | SwiftTube | Spotify para Windows |
|---------|-----------|----------------------|
| RAM en uso (aprox.) | **~60 MB** | ~300–400 MB |
| Motor | Rust + GPU nativo (wgpu) | Chromium + reproductor web |

*Cifras aproximadas con la app abierta; el consumo real depende de tu PC y de lo que tengas abierto.*

## Versiones

| Versión | Para quién |
|---------|-------------|
| **SwiftTube** | La experiencia completa, con todos los temas y efectos |
| **SwiftTube Lite** | Ideal si tu PC es de pocos recursos |

Descarga la tuya en [Releases](https://github.com/Juandavipas/SwiftTube-Mochy/releases).

## Compilar desde fuente

Requiere Rust (edición 2021).

```sh
cd native
cargo build --release
```

## Créditos

Este proyecto es un fork de **[Mochy Desktop](https://github.com/ryukeicii/Mochy-Desktop)** por ryukeicii.  
Modificaciones y personalización por **[Juandavipas](https://github.com/Juandavipas)**.

## Licencia

GNU General Public License v3.0 — ver [LICENSE](LICENSE).  
Basado en software bajo la misma licencia. Las modificaciones se distribuyen bajo los mismos términos.

---

<div align="center">
<sub>¿Buscas la versión original, más ligera y hecha con Rust + Tauri? Prueba <a href="https://github.com/Juandavipas/SwiftTube">SwiftTube</a>.</sub>
</div>
