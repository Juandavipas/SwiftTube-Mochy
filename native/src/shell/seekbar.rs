// SwiftTube: la barrita de progreso de cada tema, en la barra de abajo y en el reproductor grande
//
// Mochy: línea crema y café con leche con la chica de pelo claro de perilla.
// Hatsune Miku: segmentos que se encienden en teal hasta la carita de Miku.
// Miku Nakano: degradado azul que se vuelve rosa en la punta, con su chibi de perilla.
// Original: sin cambios (la llama quien la necesite solo si `themed()` es verdadero).

use super::skin;
use crate::gfx::{Color, Fill, Rect};
use crate::theme::{skin as current_skin, Skin};
use crate::ui::{paint, El, Painter};

pub(crate) fn themed() -> bool {
    current_skin() != Skin::Original
}

// la parte dibujada de la barrita; quien la llama pone encima el área de clic y arrastre de siempre
// `knob` es el diámetro de la perilla y `thick` el grosor de la línea
pub(crate) fn bar<'a>(progress: f32, loaded: f32, thick: f32, knob: f32) -> El<'a> {
    let progress = progress.clamp(0.0, 1.0);
    let loaded = loaded.clamp(0.0, 1.0).max(progress);
    let skin_now = current_skin();
    let face = skin::knob();
    paint(move |p: &mut Painter<'_>, r: Rect| {
        let cy = r.y + r.h * 0.5;
        // la línea ocupa el área de clic entera, así el punto que tocas es justo donde queda la perilla
        let _ = knob;
        let x0 = r.x;
        let w = r.w.max(1.0);
        let head = x0 + w * progress;
        let line = Rect::new(x0, cy - thick * 0.5, w, thick);
        match skin_now {
            Skin::Miku => {
                // segmentos de unos 12 px con 3 px de aire, encendidos con un degradado teal a cian
                let n = ((w / 15.0).floor() as usize).max(8);
                let gap = 3.0f32.min(w / n as f32 * 0.3);
                let seg = w / n as f32 - gap;
                let h = (thick + 2.0).max(5.0);
                for i in 0..n {
                    let sx = x0 + i as f32 * (seg + gap);
                    let mid = (i as f32 + 0.5) / n as f32;
                    let color = if mid <= progress {
                        // más brillante cerca de la carita
                        let near = 1.0 - ((progress - mid) * 4.0).clamp(0.0, 1.0);
                        Color::hex(0x1fa89e).lerp(Color::hex(0x4ff0ff), 0.25 + 0.75 * near)
                    } else if mid <= loaded {
                        Color::hex(0x39c5bb).with_alpha(0.30)
                    } else {
                        Color::hex(0x39c5bb).with_alpha(0.12)
                    };
                    p.scene.fill(Rect::new(sx, cy - h * 0.5, seg, h), (h * 0.3).min(2.5), color);
                }
                // un brillo suave detrás de lo encendido
                let lit_w = (head - x0).max(0.0);
                if lit_w > 1.0 {
                    p.scene.soft(Rect::new(x0, cy - h, lit_w, h * 2.0), h, h * 1.2, Color::hex(0x39e6ff).with_alpha(0.16));
                }
            }
            Skin::Nakano => {
                p.scene.fill(line, thick * 0.5, Color::hex(0x6f9cff).with_alpha(0.12));
                p.scene.fill(Rect::new(x0, line.y, w * loaded, thick), thick * 0.5, Color::hex(0x6f9cff).with_alpha(0.26));
                let lit = (head - x0).max(0.0);
                if lit > 0.5 {
                    let fill = Fill::Linear { from: (x0, cy), to: (head, cy), start: Color::hex(0x3d6fe0), end: Color::hex(0xa9c3ff).lerp(Color::hex(0xf2a0b4), 0.45) };
                    p.scene.fill(Rect::new(x0, line.y, lit, thick), thick * 0.5, fill);
                }
            }
            Skin::Mai => {
                // negro/gris del traje de conejita / pelo oscuro de Mai
                p.scene.fill(line, thick * 0.5, Color::hex(0x8a8f99).with_alpha(0.14));
                p.scene.fill(Rect::new(x0, line.y, w * loaded, thick), thick * 0.5, Color::hex(0x8a8f99).with_alpha(0.28));
                let lit = (head - x0).max(0.0);
                if lit > 0.5 {
                    let fill = Fill::Linear { from: (x0, cy), to: (head, cy), start: Color::hex(0x3a3d44), end: Color::hex(0xcfd3da) };
                    p.scene.fill(Rect::new(x0, line.y, lit, thick), thick * 0.5, fill);
                }
            }
            Skin::Marin => {
                // dorado miel del pelo de Marin
                p.scene.fill(line, thick * 0.5, Color::hex(0xf2b038).with_alpha(0.14));
                p.scene.fill(Rect::new(x0, line.y, w * loaded, thick), thick * 0.5, Color::hex(0xf2b038).with_alpha(0.28));
                let lit = (head - x0).max(0.0);
                if lit > 0.5 {
                    let fill = Fill::Linear { from: (x0, cy), to: (head, cy), start: Color::hex(0xc98a24), end: Color::hex(0xffe2a0) };
                    p.scene.fill(Rect::new(x0, line.y, lit, thick), thick * 0.5, fill);
                }
            }
            Skin::Ado => {
                // segmentos azul teal oscuro de Ado (más oscuro que Miku)
                let n = ((w / 15.0).floor() as usize).max(8);
                let gap = 3.0f32.min(w / n as f32 * 0.3);
                let seg = w / n as f32 - gap;
                let h = (thick + 2.0).max(5.0);
                for i in 0..n {
                    let sx = x0 + i as f32 * (seg + gap);
                    let mid = (i as f32 + 0.5) / n as f32;
                    let color = if mid <= progress {
                        let near = 1.0 - ((progress - mid) * 4.0).clamp(0.0, 1.0);
                        Color::hex(0x145a70).lerp(Color::hex(0x4fb6cc), 0.25 + 0.75 * near)
                    } else if mid <= loaded {
                        Color::hex(0x1f7a90).with_alpha(0.30)
                    } else {
                        Color::hex(0x1f7a90).with_alpha(0.12)
                    };
                    p.scene.fill(Rect::new(sx, cy - h * 0.5, seg, h), (h * 0.3).min(2.5), color);
                }
                let lit_w = (head - x0).max(0.0);
                if lit_w > 1.0 {
                    p.scene.soft(Rect::new(x0, cy - h, lit_w, h * 2.0), h, h * 1.2, Color::hex(0x1f7a90).with_alpha(0.18));
                }
            }
            Skin::Custom => {
                p.scene.fill(line, thick * 0.5, crate::theme::custom_accent().with_alpha(0.12));
                p.scene.fill(Rect::new(x0, line.y, w * loaded, thick), thick * 0.5, crate::theme::custom_accent().with_alpha(0.26));
                let lit = (head - x0).max(0.0);
                if lit > 0.5 {
                    p.scene.fill(Rect::new(x0, line.y, lit, thick), thick * 0.5, crate::theme::custom_accent());
                }
            }
            Skin::Mochy | Skin::Original => {
                // Mochy: crema y café con leche, sin el rojo
                p.scene.fill(line, thick * 0.5, Color::WHITE.with_alpha(0.14));
                p.scene.fill(Rect::new(x0, line.y, w * loaded, thick), thick * 0.5, Color::WHITE.with_alpha(0.10));
                let lit = (head - x0).max(0.0);
                if lit > 0.5 {
                    let fill = Fill::Linear { from: (x0, cy), to: (head, cy), start: Color::hex(0xb08a63), end: Color::hex(0xf3e3cf) };
                    p.scene.fill(Rect::new(x0, line.y, lit, thick), thick * 0.5, fill);
                }
            }
        }

        // la perilla: la carita del tema con un aro de su color y un halo
        if let Some(img) = face {
            let ring = match skin_now {
                Skin::Miku => Color::hex(0x39c5bb),
                Skin::Nakano => Color::hex(0xf2a0b4),
                Skin::Mai => Color::hex(0x8a8f99),
                Skin::Marin => Color::hex(0xf2b038),
                Skin::Ado => Color::hex(0x1f7a90),
                Skin::Custom => crate::theme::custom_accent(),
                _ => Color::hex(0xd2b48c),
            };
            let d = knob;
            let k = Rect::new(head - d * 0.5, cy - d * 0.5, d, d);
            p.scene.soft(Rect::new(k.x - d * 0.25, k.y - d * 0.25, d * 1.5, d * 1.5), d * 0.75, d * 0.35, ring.with_alpha(0.35));
            p.scene.fill(Rect::new(k.x - 2.0, k.y - 2.0, d + 4.0, d + 4.0), d * 0.5 + 2.0, ring);
            p.scene.image(img, k, d * 0.5, 1.0);
        }
    })
}

// la etiqueta junto al título: CV01 para Hatsune Miku, 03 para Miku Nakano (la tercera de las quintillizas)
pub(crate) fn badge() -> Option<&'static str> {
    match current_skin() {
        Skin::Miku => Some("CV01"),
        Skin::Nakano => Some("03"),
        _ => None,
    }
}

// los botones del reproductor en el color del tema: el disco de play y el color de los íconos
pub(crate) struct Buttons {
    pub play_disc: Option<Color>,
    pub play_glyph: Color,
    pub glyph: Color,
}

pub(crate) fn buttons() -> Buttons {
    match current_skin() {
        Skin::Miku => Buttons { play_disc: Some(Color::hex(0x39c5bb)), play_glyph: Color::hex(0x04211f), glyph: Color::hex(0xa9f1ec) },
        Skin::Nakano => Buttons { play_disc: Some(Color::hex(0x6f9cff)), play_glyph: Color::hex(0x0b1640), glyph: Color::hex(0xcddcff) },
        Skin::Mochy => Buttons { play_disc: Some(Color::hex(0xd2b48c)), play_glyph: Color::hex(0x2a1d12), glyph: Color::hex(0xf3e3cf) },
        Skin::Original => Buttons { play_disc: None, play_glyph: Color::WHITE, glyph: Color::WHITE },
        // Mai: negro/gris (traje de conejita / pelo oscuro), contraste claro
        Skin::Mai => Buttons { play_disc: Some(Color::hex(0x8a8f99)), play_glyph: Color::hex(0x14161a), glyph: Color::hex(0xd6d9de) },
        // Marin: dorado miel del pelo
        Skin::Marin => Buttons { play_disc: Some(Color::hex(0xf2b038)), play_glyph: Color::hex(0x2a1c08), glyph: Color::hex(0xffe8b8) },
        // Ado: azul teal oscuro del perfil
        Skin::Ado => Buttons { play_disc: Some(Color::hex(0x1f7a90)), play_glyph: Color::hex(0x061a20), glyph: Color::hex(0xb7dbe6) },
        Skin::Custom => { let a = crate::theme::custom_accent(); Buttons { play_disc: Some(a), play_glyph: Color::rgba(0.05,0.05,0.05,1.0), glyph: Color::WHITE } },
    }
}
