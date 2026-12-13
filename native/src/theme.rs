// the app's colours and measurements in one place, so every screen uses the same numbers

// the whole palette is here even where nothing native uses a colour yet
#![allow(dead_code)]

use crate::gfx::{Color, TextStyle, Weight};

// SwiftTube: los fondos y superficies siguen el tema (Mochy y Original quedan como siempre)
#[allow(non_snake_case)]
pub fn BG() -> Color {
    match skin() {
        Skin::Miku => Color::hex(0x03101a),
        Skin::Nakano => Color::hex(0x060a1c),
        // negro profundo, como el traje de conejita de Mai
        Skin::Mai => Color::hex(0x08090c),
        // castaño miel muy oscuro (pelo dorado de Marin)
        Skin::Marin => Color::hex(0x15100a),
        // azul teal oscuro de Ado (perfil)
        Skin::Ado => Color::hex(0x041216),
        Skin::Custom => Color::BLACK,
        _ => Color::BLACK,
    }
}
pub const PANEL: Color = Color::hex(0x111113);
pub const SURFACE: Color = Color::hex(0x1d1d20);
pub const SWITCH_ON: Color = Color::hex(0x2c2c2c);
pub const TEXT: Color = Color::WHITE;
pub const TEXT_SECONDARY: Color = Color::WHITE.with_alpha(0.64);
pub const TEXT_TERTIARY: Color = Color::WHITE.with_alpha(0.38);
pub const ACCENT_MOCHY: Color = Color::hex(0xff5c8a);

// --- SwiftTube: tres temas, elegidos en Personalización y guardados en prefs.appearance.skin ---
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skin {
    // el aspecto normal de mochy, con la miku original bailando
    Mochy,
    // acento teal, miku teal a 60 fps y caritas chibi de miku
    Miku,
    // azul y rosa de Miku Nakano, con su chibi de audífonos
    Nakano,
    // negro plano como youtube music, sin el fondo animado de la portada: el de mejor rendimiento
    Original,
    // azul pizarra de Mai Sakurajima
    Mai,
    // rosa de Marin Kitagawa, con su chibi bailando
    Marin,
    // teal oscuro de Ado, con su chibi animada
    Ado,
    // personalizado: GIF propio como bailarín y foto propia en la barrita
    Custom,
}

impl Skin {
    pub const ALL: [Skin; 8] = [Skin::Mochy, Skin::Miku, Skin::Nakano, Skin::Original, Skin::Mai, Skin::Marin, Skin::Ado, Skin::Custom];

    pub fn key(self) -> &'static str {
        match self {
            Skin::Mochy => "mochy",
            Skin::Miku => "miku",
            Skin::Nakano => "nakano",
            Skin::Original => "original",
            Skin::Mai => "mai",
            Skin::Marin => "marin",
            Skin::Ado => "ado",
            Skin::Custom => "custom",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Skin::Mochy => "SwiftTube",
            Skin::Miku => "Hatsune Miku",
            Skin::Nakano => "Miku Nakano",
            Skin::Original => "Original",
            Skin::Mai => "Mai Sakurajima",
            Skin::Marin => "Marin Kitagawa",
            Skin::Ado => "Ado",
            Skin::Custom => "Mi personaje",
        }
    }

    pub fn from_key(s: &str) -> Skin {
        match s {
            "miku" => Skin::Miku,
            "nakano" => Skin::Nakano,
            "original" => Skin::Original,
            "mai" => Skin::Mai,
            "marin" => Skin::Marin,
            "ado" => Skin::Ado,
            "custom" => Skin::Custom,
            _ => Skin::Mochy,
        }
    }

    pub fn accent(self) -> Color {
        match self {
            // café con leche, el aura de la Miku del tema Mochy
            Skin::Mochy => Color::hex(0xd2b48c),
            Skin::Miku => Color::hex(0x39c5bb),
            Skin::Nakano => Color::hex(0x6f9cff),
            Skin::Original => Color::hex(0xff0033),
            // negro/gris oscuro del traje de conejita y pelo de Mai
            Skin::Mai => Color::hex(0x8a8f99),
            // dorado miel del pelo de Marin
            Skin::Marin => Color::hex(0xf2b038),
            // azul teal oscuro de Ado (color de perfil), más oscuro que Miku
            Skin::Ado => Color::hex(0x1f7a90),
            // personalizado: color guardado en prefs, por defecto blanco neutro
            Skin::Custom => custom_accent(),
        }
    }
}

static SKIN: AtomicU8 = AtomicU8::new(0);

pub fn skin() -> Skin {
    match SKIN.load(Ordering::Relaxed) {
        1 => Skin::Miku,
        2 => Skin::Original,
        3 => Skin::Nakano,
        4 => Skin::Mai,
        5 => Skin::Marin,
        6 => Skin::Ado,
        7 => Skin::Custom,
        _ => Skin::Mochy,
    }
}

pub fn set_skin(s: Skin) {
    let v = match s {
        Skin::Mochy => 0,
        Skin::Miku => 1,
        Skin::Original => 2,
        Skin::Nakano => 3,
        Skin::Mai => 4,
        Skin::Marin => 5,
        Skin::Ado => 6,
        Skin::Custom => 7,
    };
    SKIN.store(v, Ordering::Relaxed);
}

// el color de acento del tema activo
pub fn accent() -> Color {
    skin().accent()
}

// css blur(28px) saturate(180%), and 48 is that same blur in android's radius units
pub const GLASS_BLUR: f32 = 48.0;
pub const GLASS_SATURATION: f32 = 1.8;
pub const GLASS_TINT: Color = Color::rgba(20.0 / 255.0, 20.0 / 255.0, 22.0 / 255.0, 0.72);

pub const RAIL_X: f32 = 10.0;
pub const RAIL_W: f32 = 52.0;
pub const CONTENT_X: f32 = 88.0;
pub const CONTENT_X_RAIL_HIDDEN: f32 = 52.0;
pub const RIGHT_PANE_W: f32 = 340.0;
pub const GUTTER: f32 = 32.0;

// the quick hover and colour fades
pub const HOVER: f32 = 0.16;

// body text is inter semibold at 13px, and every other size scales from it
pub fn font(size: f32, color: Color) -> TextStyle {
    TextStyle::new(size, Weight::SemiBold, color)
}

pub fn bold(size: f32, color: Color) -> TextStyle {
    TextStyle::new(size, Weight::Bold, color)
}

// el segundo color del tema: rosa en Hatsune Miku (sus coletas y el CV01) y en Miku Nakano (su pelo)
pub fn accent2() -> Color {
    match skin() {
        Skin::Miku => Color::hex(0xe12885),
        Skin::Nakano => Color::hex(0xf2a0b4),
        Skin::Original => Color::hex(0xff0033),
        Skin::Mochy => Color::hex(0xf3e3cf),
        Skin::Mai => Color::hex(0xc5c8ce),
        Skin::Marin => Color::hex(0xffe2a0),
        Skin::Ado => Color::hex(0x6fc6d8),
        Skin::Custom => custom_accent(),
    }
}

// color de acento del tema personalizado, guardado como RRGGBB en un AtomicU32
static CUSTOM_ACCENT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0xd2b48c);

pub fn custom_accent() -> Color {
    Color::hex(CUSTOM_ACCENT.load(Ordering::Relaxed))
}

pub fn set_custom_accent(hex: u32) {
    CUSTOM_ACCENT.store(hex, Ordering::Relaxed);
}

// los grises de menús, tarjetas y paneles teñidos con el color del tema; el blanco y los colores vivos no se tocan
pub fn tint(c: Color) -> Color {
    let (mul, add) = match skin() {
        Skin::Miku => ([0.62, 1.06, 1.16], [0.0, 0.012, 0.03]),
        Skin::Nakano => ([0.80, 0.86, 1.30], [0.008, 0.0, 0.04]),
        // Mai: negro/gris frío (traje de conejita / pelo oscuro), sutil
        Skin::Mai => ([0.88, 0.90, 0.96], [0.004, 0.004, 0.008]),
        // Marin: dorado miel (pelo)
        Skin::Marin => ([1.14, 1.0, 0.78], [0.03, 0.018, 0.004]),
        // Ado: azul teal del perfil
        Skin::Ado => ([0.74, 0.96, 1.10], [0.0, 0.012, 0.028]),
        Skin::Custom => { let a = custom_accent(); return Color::rgba(c.r * 0.8 + a.r * 0.2, c.g * 0.8 + a.g * 0.2, c.b * 0.8 + a.b * 0.2, c.a); }
        _ => return c,
    };
    let hi = c.r.max(c.g).max(c.b);
    let lo = c.r.min(c.g).min(c.b);
    // solo grises oscuros y medios (no texto blanco ni colores de verdad)
    if hi - lo > 0.05 || hi > 0.62 {
        return c;
    }
    let l = (c.r + c.g + c.b) / 3.0;
    Color::rgba(
        (l * mul[0] + add[0]).clamp(0.0, 1.0),
        (l * mul[1] + add[1]).clamp(0.0, 1.0),
        (l * mul[2] + add[2]).clamp(0.0, 1.0),
        c.a,
    )
}

// el relleno de barras y deslizadores
pub fn fill() -> Color {
    match skin() {
        Skin::Miku | Skin::Nakano | Skin::Mai | Skin::Marin | Skin::Ado | Skin::Custom => accent(),
        _ => Color::WHITE,
    }
}

// el interruptor encendido: pista y perilla
pub fn switch_track_on() -> Color {
    match skin() {
        Skin::Miku | Skin::Nakano | Skin::Mai | Skin::Marin | Skin::Ado | Skin::Custom => accent(),
        _ => Color::rgba(245.0 / 255.0, 245.0 / 255.0, 247.0 / 255.0, 1.0),
    }
}

pub fn switch_knob_on() -> Color {
    match skin() {
        Skin::Miku => Color::hex(0x04211f),
        Skin::Nakano => Color::hex(0x0b1640),
        Skin::Mai => Color::hex(0x14161a),
        Skin::Marin => Color::hex(0x2a1c08),
        Skin::Ado => Color::hex(0x041318),
        Skin::Custom => Color::rgba(0.05, 0.05, 0.05, 1.0),
        _ => Color::rgba(10.0 / 255.0, 10.0 / 255.0, 12.0 / 255.0, 1.0),
    }
}
