// SwiftTube: youtube music answers in english (the parsers rely on it), so its shelf and section titles are put in spanish only when drawn

use std::borrow::Cow;

const EXACT: &[(&str, &str)] = &[
    ("quick picks", "Selección rápida"),
    ("listen again", "Volver a escuchar"),
    ("mixed for you", "Mixes para ti"),
    ("your mixes", "Tus mixes"),
    ("recommended music videos", "Videos musicales recomendados"),
    ("music videos for you", "Videos musicales para ti"),
    ("trending", "Tendencias"),
    ("trending now", "Tendencias"),
    ("albums for you", "Álbumes para ti"),
    ("recommended albums", "Álbumes recomendados"),
    ("forgotten favorites", "Favoritos olvidados"),
    ("forgotten favourites", "Favoritos olvidados"),
    ("covers and remixes", "Covers y remixes"),
    ("long listening", "Para escuchar largo rato"),
    ("new releases", "Lanzamientos"),
    ("new albums & singles", "Nuevos álbumes y sencillos"),
    ("new albums and singles", "Nuevos álbumes y sencillos"),
    ("today's biggest hits", "Los éxitos de hoy"),
    ("charts", "Listas de éxitos"),
    ("top charts", "Listas de éxitos"),
    ("from your library", "De tu biblioteca"),
    ("from the community", "De la comunidad"),
    ("live performances", "Presentaciones en vivo"),
    ("speed dial", "Acceso rápido"),
    ("moods & genres", "Estados de ánimo y géneros"),
    ("moods and genres", "Estados de ánimo y géneros"),
    ("top songs", "Canciones populares"),
    ("songs", "Canciones"),
    ("albums", "Álbumes"),
    ("singles", "Sencillos"),
    ("singles & eps", "Sencillos y EP"),
    ("singles and eps", "Sencillos y EP"),
    ("videos", "Videos"),
    ("artists", "Artistas"),
    ("playlists", "Playlists"),
    ("featured on", "Aparece en"),
    ("fans might also like", "A los fans también les gusta"),
    ("fans also like", "A los fans también les gusta"),
    ("latest release", "Último lanzamiento"),
    ("top result", "Mejor resultado"),
    ("community playlists", "Playlists de la comunidad"),
    ("featured playlists", "Playlists destacadas"),
    ("episodes", "Episodios"),
    ("podcasts", "Podcasts"),
    ("profiles", "Perfiles"),
    ("about", "Acerca de"),
    ("recently played", "Escuchado recientemente"),
    ("music for you", "Música para ti"),
    ("energy boosters", "Para subir la energía"),
    ("feel good", "Buen ánimo"),
    ("relax", "Relajarse"),
    ("workout", "Entrenar"),
    ("focus", "Concentración"),
    ("party", "Fiesta"),
    ("romance", "Romance"),
    ("sleep", "Dormir"),
    ("commute", "De camino"),
    ("sad", "Triste"),
];

const PREFIXES: &[(&str, &str)] = &[
    ("more from ", "Más de "),
    ("similar to ", "Similar a "),
    ("because you listened to ", "Porque escuchaste "),
    ("because you like ", "Porque te gusta "),
    ("from ", "De "),
];

// the spanish title for a youtube shelf, or the title itself when there's no match
pub fn yt(title: &str) -> Cow<'_, str> {
    let t = title.trim();
    let lower = t.to_lowercase();
    if let Some((_, es)) = EXACT.iter().find(|(en, _)| *en == lower) {
        return Cow::Borrowed(es);
    }
    for (en, es) in PREFIXES {
        if lower.starts_with(en) && t.len() > en.len() && t.is_char_boundary(en.len()) {
            return Cow::Owned(format!("{es}{}", &t[en.len()..]));
        }
    }
    Cow::Borrowed(title)
}
