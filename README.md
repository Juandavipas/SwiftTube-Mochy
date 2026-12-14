# SwiftTube Mochy

Reproductor de música para Windows — fork personalizado de [Mochy Desktop](https://github.com/ryukeicii/Mochy-Desktop) con temas de anime, interfaz en español y builds optimizados para distintos equipos.

## Demo

<video src="https://github.com/Juandavipas/SwiftTube-Mochy/raw/master/demo.mp4" controls width="100%"></video>

---

## Características

- Temas animados: Hatsune Miku, Ado, Marin Kitagawa, Mai Sakurajima y más
- Interfaz completamente en español
- Renderizado con GPU (DirectX / Vulkan)
- Letras sincronizadas
- Música local y streaming desde YouTube Music
- Versión Lite para PCs de bajos recursos

## Versiones

| Versión | Descripción |
|---------|-------------|
| **SwiftTube** | Versión completa con todos los temas y efectos |
| **SwiftTube Lite** | Versión optimizada para equipos con pocos recursos |

Descarga los ejecutables en [Releases](../../releases).

## Compilar desde fuente

Requiere Rust (edición 2021) y las dependencias de Mochy Desktop.

```sh
# Versión completa
cd native
cargo build --release

# Ver compilar-versiones.bat para los 3 perfiles de build
```

## Créditos

Este proyecto es un fork de **[Mochy Desktop](https://github.com/ryukeicii/Mochy-Desktop)** por ryukeicii.  
Modificaciones y personalización por **[Juandavipas](https://github.com/Juandavipas)**.

## Licencia

GNU General Public License v3.0 — ver [LICENSE](LICENSE).  
Basado en software bajo la misma licencia. Las modificaciones se distribuyen bajo los mismos términos.
