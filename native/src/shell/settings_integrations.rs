// the integrations page in settings, discord's status with a live preview of what friends see, plus last.fm and listenbrainz scrobbling

use super::integrations::{accounts, activity, scrobbling_on};
use super::settings::{action_pill, back_button, card_group, light_badge, page_title, row_divider, section_title, slider_row, toggle_row};
use super::settings_prefs::{pref_bool, pref_f32, pref_str, set_pref};
use super::Shell;
use crate::backend::Backend;
use crate::gfx::{Color, Rect};
use crate::theme::{bold, font, TEXT, TEXT_SECONDARY, TEXT_TERTIARY};
use crate::ui::{col, div, icon, id, id_at, image, paint, row, text, El, Painter, Ui};
use crate::widgets::{hover, text_field, TextFieldOpts};
use mochy_core::integrations::discord::DiscordStatus;
use mochy_core::youtube::models::{AlbumRef, ArtistRef, SongItem};
use serde_json::json;

const GREEN: Color = Color::hex(0x4ade80);
const HUB_BG: Color = Color::hex(0x1f1f1f);
// discord's own dark popout colours, so the preview reads like the real thing
const DC_CARD: Color = Color::hex(0x111214);
const DC_TEXT: Color = Color::hex(0xdbdee1);
const DC_MUTED: Color = Color::hex(0xb5bac1);
const DC_BUTTON: Color = Color::hex(0x4e5058);

// the text being typed on these pages, copied from settings when a page opens and written back as it changes
#[derive(Default)]
pub(crate) struct IntegrationsUi {
    pub sub: Option<&'static str>,
    loaded: bool,
    details: String,
    state: String,
    large_text: String,
    client_id: String,
    custom_image: String,
    ytm_link: String,
    lb_token: String,
    lfm_key: String,
    lfm_secret: String,
    pub lastfm_waiting: bool,
    pub lb_checking: bool,
}

impl IntegrationsUi {
    pub fn reset(&mut self) {
        self.sub = None;
        self.loaded = false;
    }
}

pub(super) fn render<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    if !shell.settings_ui.integrations.loaded {
        load_fields(shell);
    }
    if ui.clicked(id("int-back")) {
        shell.settings_ui.integrations.sub = None;
    }
    for (me, sub) in [("int-open-discord", "discord"), ("int-open-lastfm", "lastfm"), ("int-open-lb", "listenbrainz")] {
        if ui.clicked(id(me)) {
            shell.settings_ui.integrations.sub = Some(sub);
        }
    }
    match shell.settings_ui.integrations.sub {
        Some("discord") => discord_page(shell, ui, dirty),
        Some("lastfm") => lastfm_page(shell, ui, dirty),
        Some("listenbrainz") => listenbrainz_page(shell, ui, dirty),
        _ => hub(shell, ui, dirty),
    }
}

fn load_fields(shell: &mut Shell) {
    let s = &shell.settings;
    let f = &mut shell.settings_ui.integrations;
    f.details = pref_str(s, &["integrations", "discord", "details"], "{name}").to_string();
    f.state = pref_str(s, &["integrations", "discord", "state"], "{artist}").to_string();
    f.large_text = pref_str(s, &["integrations", "discord", "largeText"], "{album}").to_string();
    f.client_id = pref_str(s, &["integrations", "discord", "clientId"], "").to_string();
    f.custom_image = pref_str(s, &["integrations", "discord", "customImage"], "").to_string();
    f.lb_token = pref_str(s, &["integrations", "listenbrainz", "token"], "").to_string();
    f.lfm_key = pref_str(s, &["integrations", "lastfm", "key"], "").to_string();
    f.lfm_secret = pref_str(s, &["integrations", "lastfm", "secret"], "").to_string();
    f.loaded = true;
}

fn hub<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let s = &shell.settings;
    let discord_on = pref_bool(s, &["integrations", "discord", "enabled"], true);
    let (discord_line, discord_live) = match (discord_on, shell.backend.discord_status()) {
        (false, _) => ("Apagado".to_string(), false),
        (true, DiscordStatus::Connected) => ("Se muestra en tu perfil".to_string(), true),
        (true, _) if discord_client_missing(shell) => ("Falta el ID de aplicación".to_string(), false),
        (true, _) => ("Esperando a que abras Discord".to_string(), false),
    };
    let lfm_user = pref_str(s, &["integrations", "lastfm", "user"], "").to_string();
    let signed = |user: &str| if user.is_empty() { "Sin conectar".to_string() } else { format!("Conectado como {user}") };

    let scrobble = scrobbling_on(s);
    let at = pref_f32(s, &["integrations", "scrobbleAt"], 0.5).clamp(0.3, 1.0);
    let (r_scrob, f_scrob) = toggle_row(ui, id("int-scrobble"), Some("chart"), "Scrobble", scrobble);
    let (r_at, at_changed) = slider_row(ui, id("int-scrobble-at"), "Hacer scrobble tras", format!("{}%", (at * 100.0).round() as i32), at, 0.3, 1.0, 0.05);
    if f_scrob {
        set_pref(&mut shell.settings, &["integrations", "scrobble"], json!(!scrobble));
        *dirty = true;
    }
    if let Some(v) = at_changed {
        set_pref(&mut shell.settings, &["integrations", "scrobbleAt"], json!(v));
        *dirty = true;
    }
    let mut note = None;
    if let Some(err) = shell.integrations.last_error.clone() {
        note = Some(text(format!("{err} no aceptó el último scrobble. Lo intentará de nuevo con la siguiente canción."), font(12.5, TEXT_SECONDARY)).margin(10.0, 0.0, 0.0, 8.0));
    }

    // SwiftTube: playlists de YouTube Music agregadas con su link de compartir, sin cuenta (así no importa cuál tengas abierta)
    let links = ytm_links(&shell.settings);
    let mut add_now = ui.clicked(id("int-ytm-add"));
    let (link_field, _, submitted) = text_field(
        ui,
        id("int-ytm-link"),
        &mut shell.settings_ui.integrations.ytm_link,
        TextFieldOpts { placeholder: "Pega el link de una playlist de YouTube Music o Spotify", max_len: 400, clearable: true, ..TextFieldOpts::default() },
    );
    add_now |= submitted;
    let mut link_note: Option<&'static str> = None;
    // SwiftTube: un link de Spotify no se sigue como los de YouTube Music, se copia una vez a una playlist propia
    if add_now && crate::backend::spotify_playlist_id(&shell.settings_ui.integrations.ytm_link).is_some() {
        let typed = shell.settings_ui.integrations.ytm_link.trim().to_string();
        shell.settings_ui.integrations.ytm_link.clear();
        shell.backend.spotify_import(typed);
        add_now = false;
    }
    if add_now {
        let typed = shell.settings_ui.integrations.ytm_link.trim().to_string();
        match crate::backend::playlist_id_from_link(&typed) {
            Some(pid) if links.contains(&pid) => link_note = Some("Esa playlist ya está agregada."),
            Some(pid) => {
                let mut next = links.clone();
                next.push(pid);
                set_ytm_links(&mut shell.settings, &next);
                shell.settings_ui.integrations.ytm_link.clear();
                shell.backend.youtube_sync(next);
                *dirty = true;
            }
            None if typed.is_empty() => {}
            None => link_note = Some("Ese link no es de una playlist. En YouTube Music o Spotify abre la playlist, toca Compartir y copia el enlace."),
        }
    }
    if ui.clicked(id("int-ytm-sync")) {
        shell.backend.youtube_sync(ytm_links(&shell.settings));
    }
    let names = crate::backend::ytm_names();
    let links = ytm_links(&shell.settings);
    let mut removed: Option<usize> = None;
    let mut list = col().w_full().gap(6.0).margin(0.0, 0.0, 0.0, 45.0);
    for (i, pid) in links.iter().enumerate() {
        if ui.clicked(id_at("int-ytm-del", i)) {
            removed = Some(i);
        }
        let label = match names.iter().find(|(n, _, _)| n == pid) {
            Some((_, name, count)) => format!("{name} \u{b7} {count} canciones"),
            None => format!("Playlist {}", pid.chars().take(14).collect::<String>()),
        };
        list = list.child(
            row()
                .w_full()
                .gap(10.0)
                .align_center()
                .child(icon("music", 13.0, TEXT_SECONDARY))
                .child(text(label, font(13.0, TEXT).lines(1)).grow(1.0).min_w(0.0))
                .child(action_pill(ui, id_at("int-ytm-del", i), "Quitar", true, false)),
        );
    }
    if let Some(i) = removed {
        let mut next = links.clone();
        next.remove(i);
        set_ytm_links(&mut shell.settings, &next);
        shell.backend.youtube_sync(next);
        *dirty = true;
    }
    let ytm_live = !links.is_empty();
    let ytm = crate::backend::ytm_state();
    let ytm_line = if !ytm.text.is_empty() {
        ytm.text.clone()
    } else if links.is_empty() {
        "Agrega tus playlists con su link de compartir".to_string()
    } else {
        format!("{} playlists agregadas", links.len())
    };
    let ytm_progress = if ytm.total > 0 {
        Some((ytm.done as f32 / ytm.total.max(1) as f32).clamp(0.0, 1.0))
    } else {
        None
    };
    let ytm_card = col()
        .w_full()
        .pad(16.0, 18.0, 16.0, 18.0)
        .gap(12.0)
        .radius(26.0)
        .bg(HUB_BG)
        .child(
            row()
                .w_full()
                .gap(14.0)
                .align_center()
                .child(light_badge("music"))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .child(row().gap(7.0).align_center().child(text("Playlists de YouTube Music", bold(15.5, TEXT))).child_if(ytm_live, || div().size(7.0, 7.0).radius(3.5).bg(GREEN)))
                        .child(text(ytm_line, font(12.5, TEXT_SECONDARY).lines(2)))
                        .child_if(ytm_progress.is_some(), || {
                            let p = ytm_progress.unwrap_or(0.0);
                            div().w_full().h(10.0).margin(4.0, 0.0, 0.0, 0.0).child(super::seekbar::bar(p, p, 4.0, 10.0).w_full().h_full())
                        }),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .align_center()
                .margin(0.0, 0.0, 0.0, 45.0)
                .child(div().grow(1.0).min_w(0.0).child(link_field))
                .child(action_pill(ui, id("int-ytm-add"), "Agregar", false, true)),
        )
        .child_opt(link_note.map(|n| text(n, font(12.0, TEXT_SECONDARY)).margin(0.0, 0.0, 0.0, 45.0)))
        .child_if(!links.is_empty(), || list)
        .child_if(!links.is_empty(), || row().margin(0.0, 0.0, 0.0, 45.0).child(action_pill(ui, id("int-ytm-sync"), "Actualizar playlists", false, false)))
        .child(
            text(
                "Salen en Biblioteca \u{2192} De dispositivos y se actualizan al abrir la app o con el botón. La playlist debe ser pública (u oculta en YouTube Music). Si falta alguna canción, casi siempre es porque la playlist es privada; la idea es que se importen todas.",
                font(12.0, TEXT_TERTIARY),
            )
            .margin(0.0, 0.0, 0.0, 45.0),
        );

    col()
        .w_full()
        .gap(12.0)
        .child(page_title("Integraciones"))
        .child(ytm_card)
        .child(hub_card(ui, "int-open-discord", "share", "Discord", discord_line, discord_live))
        .child(hub_card(ui, "int-open-lastfm", "chart", "Last.fm", signed(&lfm_user), !lfm_user.is_empty()))
        .child(section_title("Scrobbling"))
        .child(card_group().child(r_scrob).child(row_divider()).child(r_at))
        .child_opt(note)
}

// SwiftTube: los ids de las playlists de YouTube Music agregadas por link
pub(crate) fn ytm_links(settings: &mochy_core::library::AppSettings) -> Vec<String> {
    settings
        .prefs
        .pointer("/integrations/youtube/links")
        .and_then(serde_json::Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn set_ytm_links(settings: &mut mochy_core::library::AppSettings, links: &[String]) {
    set_pref(settings, &["integrations", "youtube", "links"], json!(links));
}

fn hub_card<'a>(ui: &mut Ui, me: &'static str, glyph: &'static str, title: &'static str, line: String, live: bool) -> El<'a> {
    let me = id(me);
    let h = hover(ui, me);
    row()
        .id(me)
        .w_full()
        .pad(16.0, 18.0, 16.0, 18.0)
        .gap(14.0)
        .radius(26.0)
        .bg(HUB_BG.lerp(Color::hex(0x2a2a2a), h))
        .child(light_badge(glyph))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(row().gap(7.0).align_center().child(text(title, bold(15.5, TEXT))).child_if(live, || div().size(7.0, 7.0).radius(3.5).bg(GREEN)))
                .child(text(line, font(12.5, TEXT_SECONDARY).lines(1))),
        )
        .child(icon("chevron", 15.0, TEXT_SECONDARY))
}

// SwiftTube lleva su propio ID de aplicación de Discord, así que nunca falta
fn discord_client_missing(_shell: &Shell) -> bool {
    false
}

fn discord_page<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let s = &shell.settings;
    let on = pref_bool(s, &["integrations", "discord", "enabled"], true);
    let hide = pref_bool(s, &["integrations", "discord", "clearOnPause"], false);
    let buttons = pref_bool(s, &["integrations", "discord", "buttons"], true);
    let (r_on, f_on) = toggle_row(ui, id("dc-on"), Some("share"), "Mostrar en mi perfil", on);
    let (r_hide, f_hide) = toggle_row(ui, id("dc-hide"), Some("pause"), "Ocultar al pausar", hide);
    let (r_btn, f_btn) = toggle_row(ui, id("dc-buttons"), Some("link"), "Botón \u{201c}Escuchar en YouTube Music\u{201d}", buttons);
    for (flip, key, was) in [(f_on, "enabled", on), (f_hide, "clearOnPause", hide), (f_btn, "buttons", buttons)] {
        if flip {
            set_pref(&mut shell.settings, &["integrations", "discord", key], json!(!was));
            *dirty = true;
        }
    }

    // la única personalización: una imagen propia en lugar de la portada de la canción
    let (img_field, img_changed, _) = text_field(
        ui,
        id("dc-image"),
        &mut shell.settings_ui.integrations.custom_image,
        TextFieldOpts { placeholder: "https://... (enlace a una imagen .png, .jpg o .gif)", max_len: 400, clearable: true, ..TextFieldOpts::default() },
    );
    if img_changed {
        let v = shell.settings_ui.integrations.custom_image.trim().to_string();
        set_pref(&mut shell.settings, &["integrations", "discord", "customImage"], json!(v));
        *dirty = true;
    }
    let typed = shell.settings_ui.integrations.custom_image.trim().to_string();
    let img_note = if typed.is_empty() {
        "Vacío: se muestra la portada de la canción que suena."
    } else if typed.starts_with("https://") {
        "Se muestra tu imagen en lugar de la portada."
    } else {
        "Discord solo acepta enlaces https://. Sube la imagen (por ejemplo a Discord o Imgur) y pega su enlace."
    };
    let image_card = card_group()
        .pad(14.0, 14.0, 14.0, 14.0)
        .gap(8.0)
        .child(img_field)
        .child(text(img_note, font(12.0, TEXT_SECONDARY)).margin(0.0, 0.0, 0.0, 4.0));

    let preview = discord_preview(shell, ui);
    col()
        .w_full()
        .child(back_button(ui, id("int-back"), "Integraciones"))
        .child(page_title("Discord"))
        .child(preview)
        .child(card_group().margin(14.0, 0.0, 0.0, 0.0).child(r_on).child(row_divider()).child(r_hide).child(row_divider()).child(r_btn))
        .child(section_title("Imagen personalizada"))
        .child(image_card)
        .child(text("Funciona mientras tengas Discord abierto en este equipo (Discord, PTB, Canary o Vesktop).", font(12.0, TEXT_TERTIARY)).margin(10.0, 0.0, 0.0, 6.0))
}

fn chip<'a>(ui: &mut Ui, me: crate::ui::Id, label: &'static str, active: bool) -> El<'a> {
    let h = hover(ui, me);
    row()
        .id(me)
        .px(14.0)
        .py(8.0)
        .radius(999.0)
        .bg(if active { Color::WHITE } else { Color::WHITE.with_alpha(0.09 + 0.07 * h) })
        .child(text(label, bold(13.0, if active { Color::BLACK } else { TEXT })))
}

// what friends see in discord, the playing song or a stand-in, built from the same activity discord is sent
fn discord_preview<'a>(shell: &mut Shell, ui: &mut Ui) -> El<'a> {
    let sample = SongItem {
        id: "dQw4w9WgXcQ".into(),
        title: "Nombre de la canción".into(),
        artists: vec![ArtistRef { name: "Artista".into(), id: None }],
        album: Some(AlbumRef { id: String::new(), name: "Álbum".into() }),
        duration: Some(214),
        thumbnail: String::new(),
        explicit: false,
        music_video_type: None,
        source: None,
    };
    let playing = shell.playing();
    let song = shell.current.clone().unwrap_or(sample);
    let (position, duration) = if shell.current.is_some() { (shell.player.position(), shell.player.duration()) } else { (72.0, 214.0) };
    let a = activity(&shell.settings, &song, position, duration, playing || shell.current.is_none());
    let scale = 2.0;
    let cover = a.large_image.as_deref().and_then(|url| shell.images.get(&shell.backend, url, 80.0, 80.0, scale));
    let heading = if a.kind == 2 { "ESCUCHANDO A SWIFTTUBE" } else { "JUGANDO A SWIFTTUBE" };
    let art = match cover {
        Some(img) => image(img).size(80.0, 80.0).radius(10.0).clip(),
        None => row().size(80.0, 80.0).radius(10.0).center().bg(Color::hex(0x2b2d31)).child(icon("music", 26.0, DC_MUTED)),
    };
    let mut words = col().grow(1.0).min_w(0.0).gap(3.0).justify_center();
    if let Some(d) = a.details.clone() {
        words = words.child(text(d, bold(14.0, DC_TEXT).lines(1)));
    }
    if let Some(s) = a.state.clone() {
        words = words.child(text(s, font(13.0, DC_MUTED).lines(1)));
    }
    if let Some(t) = a.large_text.clone() {
        words = words.child(text(t, font(12.0, DC_MUTED).lines(1)));
    }
    let progress = if a.end_ms.is_some() && duration > 0.0 { (position / duration).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let bar = if a.end_ms.is_some() {
        Some(
            col()
                .w_full()
                .gap(4.0)
                .margin(10.0, 0.0, 0.0, 0.0)
                .child(paint(move |p: &mut Painter<'_>, r: Rect| {
                    p.scene.fill(Rect::new(r.x, r.y, r.w, 4.0), 2.0, DC_BUTTON);
                    p.scene.fill(Rect::new(r.x, r.y, r.w * progress, 4.0), 2.0, Color::WHITE);
                }).w_full().h(4.0))
                .child(row().justify_between().child(text(clock(position), font(11.0, DC_MUTED))).child(text(clock(duration), font(11.0, DC_MUTED)))),
        )
    } else if a.start_ms.is_some() {
        Some(text(format!("{} elapsed", clock(position)), font(12.0, DC_MUTED)).margin(8.0, 0.0, 0.0, 0.0))
    } else {
        None
    };
    let mut card = col()
        .w_full()
        .max_w(420.0)
        .p(16.0)
        .radius(18.0)
        .bg(DC_CARD)
        .stroke(1.0, Color::WHITE.with_alpha(0.06))
        .child(text(heading, bold(11.5, DC_TEXT).tracking(0.04)).margin(0.0, 0.0, 10.0, 0.0))
        .child(row().w_full().gap(12.0).child(art).child(words))
        .child_opt(bar);
    for (i, (label, _)) in a.buttons.iter().enumerate() {
        let me = id_at("dc-preview-btn", i);
        let h = hover(ui, me);
        card = card.child(
            row().id(me).w_full().h(32.0).radius(6.0).center().margin(8.0, 0.0, 0.0, 0.0).bg(DC_BUTTON.lerp(Color::hex(0x6d6f78), h)).child(text(label.clone(), bold(13.0, Color::WHITE))),
        );
    }
    let caption = if shell.current.is_some() { "Vista previa" } else { "Vista previa con una canción de ejemplo" };
    col().w_full().gap(8.0).child(card).child(text(caption, font(12.0, TEXT_TERTIARY)).margin(0.0, 0.0, 0.0, 6.0))
}

fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn lastfm_page<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let user = pref_str(&shell.settings, &["integrations", "lastfm", "user"], "").to_string();
    if ui.clicked(id("lfm-connect")) && !shell.settings_ui.integrations.lastfm_waiting {
        let acc = accounts(&shell.settings);
        shell.settings_ui.integrations.lastfm_waiting = true;
        shell.backend.lastfm_connect(acc.lastfm_key, acc.lastfm_secret);
    }
    if ui.clicked(id("lfm-disconnect")) {
        set_pref(&mut shell.settings, &["integrations", "lastfm", "session"], json!(""));
        set_pref(&mut shell.settings, &["integrations", "lastfm", "user"], json!(""));
        *dirty = true;
    }
    let account = if user.is_empty() {
        let label = if shell.settings_ui.integrations.lastfm_waiting { "Esperándote en el navegador..." } else { "Conectar Last.fm" };
        row().p(12.0).child(action_pill(ui, id("lfm-connect"), label, false, true))
    } else {
        row()
            .w_full()
            .px(14.0)
            .py(12.0)
            .gap(12.0)
            .align_center()
            .child(light_badge("check"))
            .child(text(format!("Conectado como {user}"), bold(14.0, TEXT)).grow(1.0).min_w(0.0))
            .child(action_pill(ui, id("lfm-disconnect"), "Desconectar", true, false))
    };
    let mut keys = card_group().pad(14.0, 14.0, 14.0, 14.0).gap(10.0);
    let built_in = mochy_core::integrations::scrobble::LASTFM_KEY.is_some();
    for (me, slot, key, hint) in [("lfm-key", 0, "key", "Clave API"), ("lfm-secret", 1, "secret", "Secreto compartido")] {
        let value = if slot == 0 { &mut shell.settings_ui.integrations.lfm_key } else { &mut shell.settings_ui.integrations.lfm_secret };
        let placeholder = if built_in { "Incluido" } else { hint };
        let (field, changed, _) = text_field(ui, id(me), value, TextFieldOpts { placeholder, max_len: 64, ..TextFieldOpts::default() });
        if changed {
            let v = value.clone();
            set_pref(&mut shell.settings, &["integrations", "lastfm", key], json!(v));
            *dirty = true;
        }
        keys = keys.child(field);
    }
    col()
        .w_full()
        .child(back_button(ui, id("int-back"), "Integraciones"))
        .child(page_title("Last.fm"))
        .child(card_group().child(account))
        .child(section_title("Tu propia clave API"))
        .child(keys)
}

fn listenbrainz_page<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let user = pref_str(&shell.settings, &["integrations", "listenbrainz", "user"], "").to_string();
    if ui.clicked(id("lb-connect")) && !shell.settings_ui.integrations.lb_checking {
        let token = shell.settings_ui.integrations.lb_token.trim().to_string();
        if token.is_empty() {
            shell.toast("Pega primero tu token de ListenBrainz.".into());
        } else {
            shell.settings_ui.integrations.lb_checking = true;
            shell.backend.listenbrainz_check(token);
        }
    }
    if ui.clicked(id("lb-disconnect")) {
        set_pref(&mut shell.settings, &["integrations", "listenbrainz", "token"], json!(""));
        set_pref(&mut shell.settings, &["integrations", "listenbrainz", "user"], json!(""));
        shell.settings_ui.integrations.lb_token.clear();
        *dirty = true;
    }
    let body = if user.is_empty() {
        let (field, _, submitted) = text_field(ui, id("lb-token"), &mut shell.settings_ui.integrations.lb_token, TextFieldOpts { placeholder: "Token de usuario", max_len: 64, ..TextFieldOpts::default() });
        if submitted && !shell.settings_ui.integrations.lb_checking && !shell.settings_ui.integrations.lb_token.trim().is_empty() {
            shell.settings_ui.integrations.lb_checking = true;
            shell.backend.listenbrainz_check(shell.settings_ui.integrations.lb_token.trim().to_string());
        }
        let label = if shell.settings_ui.integrations.lb_checking { "Comprobando..." } else { "Conectar" };
        card_group().pad(14.0, 14.0, 14.0, 14.0).gap(10.0).child(field).child(row().child(action_pill(ui, id("lb-connect"), label, false, true)))
    } else {
        card_group().child(
            row()
                .w_full()
                .px(14.0)
                .py(12.0)
                .gap(12.0)
                .align_center()
                .child(light_badge("check"))
                .child(text(format!("Conectado como {user}"), bold(14.0, TEXT)).grow(1.0).min_w(0.0))
                .child(action_pill(ui, id("lb-disconnect"), "Desconectar", true, false)),
        )
    };
    col().w_full().child(back_button(ui, id("int-back"), "Integraciones")).child(page_title("ListenBrainz")).child(body)
}

// what the sign-ins answered, saved into settings
pub(super) fn accept(shell: &mut Shell, news: crate::backend::IntegrationNews) {
    use crate::backend::IntegrationNews;
    match news {
        IntegrationNews::LastfmSignedIn { user, session } => {
            shell.settings_ui.integrations.lastfm_waiting = false;
            set_pref(&mut shell.settings, &["integrations", "lastfm", "session"], json!(session));
            set_pref(&mut shell.settings, &["integrations", "lastfm", "user"], json!(user.clone()));
            shell.backend.update_settings(shell.settings.clone());
            shell.toast(format!("Last.fm conectado como {user}."));
        }
        IntegrationNews::LastfmFailed(message) => {
            shell.settings_ui.integrations.lastfm_waiting = false;
            shell.toast(message);
        }
        IntegrationNews::ListenbrainzChecked(result) => {
            shell.settings_ui.integrations.lb_checking = false;
            match result {
                Ok(user) => {
                    let token = shell.settings_ui.integrations.lb_token.trim().to_string();
                    set_pref(&mut shell.settings, &["integrations", "listenbrainz", "token"], json!(token));
                    set_pref(&mut shell.settings, &["integrations", "listenbrainz", "user"], json!(user.clone()));
                    shell.backend.update_settings(shell.settings.clone());
                    shell.toast(format!("ListenBrainz connected as {user}."));
                }
                Err(message) => shell.toast(message),
            }
        }
        IntegrationNews::ScrobbleFailed(site) => shell.integrations.last_error = Some(site),
    }
}

#[allow(dead_code)]
fn _uses(_: &Backend) {}
