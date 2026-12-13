// the settings modal, a rounded card over a dim scrim with a category sidebar and live search on the left and card groups on the right, and on a phone a full screen page under the tabs

use super::devices;
use super::settings_integrations::{self, IntegrationsUi};
use super::settings_prefs::{
    animated_covers_enabled, animations_enabled, autoplay_enabled, background_restriction_enabled, blur_enabled, blur_quality, build_eq_settings,
    canvas_background_enabled, canvas_high_quality, element_blur_enabled, eq_gains, high_bloom_enabled, pref_bool, pref_f32, pref_str,
    romanize_enabled, search_matches, set_eq_gains, set_pref, yt_video_enabled, Category, EQ_LABELS, EQ_PRESETS,
};
use super::transition_picture;
use super::Shell;
use crate::audio::eq::curve_db;
use crate::backend::format_bytes;
use crate::gfx::{BlurQuality, Color, Rect, Scene, TextSystem};
use crate::theme::{bold, font, TEXT, TEXT_SECONDARY};
use crate::ui::{col, div, icon, id, id_at, paint, row, text, El, Id, Painter, Ui};
use crate::widgets::{bounce, hover, slider, text_field, toggle_switch, TextFieldOpts};
use mochy_core::library::AppSettings;
use serde_json::json;

// the modal's colours
const MODAL_BG: Color = Color::hex(0x151515);
const CARD_BG: Color = Color::hex(0x1f1f1f);
const BADGE_BG: Color = Color::hex(0xe8e8ea);
const BADGE_INK: Color = Color::hex(0x111111);
const CLOSE_BG: Color = Color::hex(0x4e4e4e);
const DANGER: Color = Color::hex(0xff8a80);
const GREEN: Color = Color::hex(0x4ade80);

pub(crate) struct SettingsUi {
    pub open: bool,
    pub category: Category,
    pub search: String,
    pub audio_lab_sub: Option<&'static str>,
    pub devices: devices::DevicesUi,
    pub integrations: IntegrationsUi,
    // typing saves a moment after the last key, so each letter isn't a write to disk
    save_at: Option<f32>,
    // on a phone the list of categories shows first and a tap opens one, and once settings cover the screen the page under them rests
    pub phone_page: bool,
    pub phone_covers: bool,
}

impl Default for SettingsUi {
    fn default() -> Self {
        Self {
            open: false,
            category: Category::AudioLab,
            search: String::new(),
            audio_lab_sub: None,
            devices: devices::DevicesUi::default(),
            integrations: IntegrationsUi::default(),
            save_at: None,
            phone_page: false,
            phone_covers: false,
        }
    }
}

impl SettingsUi {
    pub(crate) fn open_at(&mut self, cat: Category, backend: &crate::backend::Backend) {
        self.open = true;
        self.category = cat;
        self.phone_page = true;
        self.audio_lab_sub = None;
        self.devices.reset_sub();
        self.integrations.reset();
        backend.storage_stats();
        backend.link_state();
    }

    pub(crate) fn close(&mut self, backend: &crate::backend::Backend) {
        if self.devices.is_pairing() {
            backend.link_close_pairing();
        }
        self.open = false;
        self.devices.reset_sub();
        self.integrations.reset();
    }
}

pub(super) fn draw(shell: &mut Shell, ui: &mut Ui, scene: &mut Scene, text_system: &mut TextSystem, w: f32, h: f32) {
    // handle scrim / close clicks from previous frame before computing open animation
    if shell.settings_ui.open && (ui.clicked(id("sp-close")) || ui.clicked(id("sp-scrim"))) {
        shell.settings_ui.close(&shell.backend);
        ui.blur();
    }

    if ui.clicked(id("sp-phone-back")) {
        shell.settings_ui.phone_page = false;
    }
    save_if_due(shell, ui);

    let anim = animations_enabled(&shell.settings);
    let dur = if !anim {
        0.0
    } else if shell.settings_ui.open {
        0.48
    } else {
        0.32
    };
    let open = ui.flag(id("settings-modal"), shell.settings_ui.open, dur);
    if open <= 0.001 {
        shell.settings_ui.phone_covers = false;
        return;
    }
    nav_clicks(shell, ui);
    if shell.phone {
        draw_phone(shell, ui, scene, text_system, w, h, open);
        return;
    }

    let full = Rect::new(0.0, 0.0, w, h);
    scene.fill(full, 0.0, Color::BLACK.with_alpha(0.60 * open));
    // scrim captures pointer clicks outside the card
    ui.render(scene, text_system, div().id(id("sp-scrim")).w_full().h_full(), full);

    let card_w = (w - 48.0).min(980.0).max(580.0);
    let card_h = (h - 56.0).min(720.0).max(460.0);
    let card_rect = Rect::new((w - card_w) * 0.5, (h - card_h) * 0.5, card_w, card_h);

    let mut dirty_settings = false;
    let mut reset_defaults = false;
    let sidebar_w = (card_w * 0.30).clamp(240.0, 306.0);
    let sidebar = build_sidebar(shell, ui, sidebar_w, (44.0, 16.0, 0.0, 22.0));
    let right = build_right_pane(shell, ui, &mut dirty_settings, &mut reset_defaults, (64.0, 44.0, 48.0, 40.0), None);
    apply_changes(shell, ui, dirty_settings, reset_defaults);

    let close_id = id("sp-close");
    let ch = hover(ui, close_id);
    let cs = bounce(ui, close_id, 1.06, 0.90);
    let close_btn = row()
        .id(close_id)
        .size(42.0, 42.0)
        .radius(21.0)
        .center()
        .bg(Color::rgba(CLOSE_BG.r + 0.08 * ch, CLOSE_BG.g + 0.08 * ch, CLOSE_BG.b + 0.08 * ch, 0.95))
        .scale(cs)
        .child(icon("close", 15.0, Color::WHITE))
        .absolute(Some(22.0), Some(24.0), None, None);

    // the card takes its own clicks, so a press on its background never reaches the dim behind it and closes everything
    let card = row()
        .id(id("sp-card"))
        .w_full()
        .h_full()
        .radius(44.0)
        .bg(MODAL_BG)
        .stroke(1.0, Color::WHITE.with_alpha(0.08))
        .shadow(28.0, 90.0, Color::BLACK.with_alpha(0.55 * open))
        .clip()
        .opacity(open)
        .scale(0.96 + 0.04 * open)
        .offset(0.0, 18.0 * (1.0 - open))
        .child(sidebar)
        .child(div().w(1.0).h_full().no_shrink().bg(Color::WHITE.with_alpha(0.11)))
        .child(right)
        .child(close_btn);

    ui.render(scene, text_system, card, card_rect);
}

// a change still waiting to be saved goes to disk once its moment has passed or the settings close, before anything can return early
fn save_if_due(shell: &mut Shell, ui: &mut Ui) {
    let now = ui.time();
    if shell.settings_ui.save_at.is_some_and(|at| now >= at || !shell.settings_ui.open) {
        shell.settings_ui.save_at = None;
        shell.backend.update_settings(shell.settings.clone());
    } else if shell.settings_ui.save_at.is_some() {
        ui.keep_moving();
    }
}

// a category or a search result picked in the sidebar, which on a phone also opens its page
fn nav_clicks(shell: &mut Shell, ui: &mut Ui) {
    if !shell.settings_ui.open {
        return;
    }
    let prev_cat = shell.settings_ui.category;
    for (idx, cat) in Category::ALL.iter().enumerate() {
        if ui.clicked(id_at("sp-cat", idx)) {
            if prev_cat == Category::Devices && *cat != Category::Devices && shell.settings_ui.devices.is_pairing() {
                shell.backend.link_close_pairing();
            }
            shell.settings_ui.category = *cat;
            shell.settings_ui.phone_page = true;
            shell.settings_ui.audio_lab_sub = None;
            shell.settings_ui.devices.reset_sub();
            shell.settings_ui.integrations.reset();
            if *cat == Category::Storage {
                shell.backend.storage_stats();
            } else if *cat == Category::Devices {
                shell.backend.link_state();
            }
        }
    }
    // search result clicks jump straight into the matching category/subpage
    let hits = search_matches(&shell.settings_ui.search);
    for (idx, hit) in hits.iter().enumerate() {
        if ui.clicked(id_at("sp-hit", idx)) {
            shell.settings_ui.category = hit.cat;
            shell.settings_ui.phone_page = true;
            shell.settings_ui.audio_lab_sub = hit.sub.filter(|_| hit.cat == Category::AudioLab);
            shell.settings_ui.integrations.reset();
            shell.settings_ui.integrations.sub = hit.sub.filter(|_| hit.cat == Category::Integrations);
            shell.settings_ui.search.clear();
            ui.blur();
        }
    }
}

// changes apply at once and reach the disk a moment after the last one, and a reset puts every setting back first
fn apply_changes(shell: &mut Shell, ui: &Ui, mut dirty: bool, reset: bool) {
    if reset {
        #[cfg(target_os = "linux")]
        let was_top_bar = crate::shell::settings_prefs::top_bar_controls_enabled(&shell.settings);
        shell.settings = AppSettings::default();
        #[cfg(target_os = "linux")]
        if was_top_bar {
            shell.set_top_bar_controls(false);
        }
        dirty = true;
        shell.toast("Todos los ajustes volvieron a los valores por defecto.".into());
    }
    if dirty {
        shell.apply_settings();
        shell.settings_ui.save_at = Some(ui.time() + 0.6);
    }
}

// on a phone settings fill the screen under the tabs, the categories first and a category's page after a tap
fn draw_phone(shell: &mut Shell, ui: &mut Ui, scene: &mut Scene, text_system: &mut TextSystem, w: f32, h: f32, open: f32) {
    let (mut dirty, mut reset) = (false, false);
    let top = shell.insets.top + 10.0;
    let body = if shell.settings_ui.phone_page {
        let back = back_button(ui, id("sp-phone-back"), "Ajustes");
        build_right_pane(shell, ui, &mut dirty, &mut reset, (top, 18.0, 40.0, 18.0), Some(back))
    } else {
        build_sidebar(shell, ui, w, (top + 6.0, 18.0, 0.0, 18.0))
    };
    apply_changes(shell, ui, dirty, reset);
    let page = col().id(id("sp-card")).w_full().h_full().bg(Color::BLACK).opacity(open).offset(0.0, 24.0 * (1.0 - open)).child(body);
    ui.render(scene, text_system, page, Rect::new(0.0, 0.0, w, h));
    shell.settings_ui.phone_covers = open >= 0.999;
}

fn build_sidebar<'a>(shell: &mut Shell, ui: &mut Ui, width: f32, pad: (f32, f32, f32, f32)) -> El<'a> {
    let (search_el, _, _) = text_field(
        ui,
        id("sp-search"),
        &mut shell.settings_ui.search,
        TextFieldOpts {
            placeholder: "Buscar en ajustes",
            max_len: 48,
            icon: Some("search"),
            clearable: true,
            height: 38.0,
            radius: 19.0,
            font_size: 13.0,
            ..TextFieldOpts::default()
        },
    );

    let mut list = col().scroll_y(id("sp-list-scroll")).grow(1.0).min_h(0.0).gap(4.0).pad(12.0, 0.0, 22.0, 0.0);
    let query = shell.settings_ui.search.trim();
    if !query.is_empty() {
        let hits = search_matches(query);
        if hits.is_empty() {
            list = list.child(text("Ningún ajuste coincide.", font(13.0, TEXT_SECONDARY)).margin(10.0, 0.0, 0.0, 10.0));
        } else {
            for (idx, hit) in hits.into_iter().enumerate() {
                let me = id_at("sp-hit", idx);
                let h = hover(ui, me);
                list = list.child(
                    col()
                        .id(me)
                        .w_full()
                        .pad(10.0, 14.0, 10.0, 14.0)
                        .radius(16.0)
                        .gap(2.0)
                        .bg(Color::WHITE.with_alpha(0.06 + 0.08 * h))
                        .child(text(hit.title, bold(13.5, TEXT).lines(1)))
                        .child(text(hit.cat.label(), font(11.5, TEXT_SECONDARY).lines(1))),
                );
            }
        }
    } else {
        for (idx, cat) in Category::ALL.iter().enumerate() {
            let me = id_at("sp-cat", idx);
            // a phone's list only leads somewhere, so nothing in it stays lit
            let active = !shell.phone && shell.settings_ui.category == *cat;
            let h = hover(ui, me);
            let bg = if active {
                Color::WHITE.with_alpha(0.16)
            } else {
                Color::WHITE.with_alpha(0.07 * h)
            };
            let badge = row()
                .size(34.0, 34.0)
                .radius(17.0)
                .center()
                .no_shrink()
                .bg(Color::WHITE.with_alpha(if active { 0.16 } else { 0.08 }))
                .child(icon(cat.icon(), 16.0, Color::WHITE.with_alpha(if active { 1.0 } else { 0.82 })));
            let mut item = row()
                .id(me)
                .w_full()
                .min_h(52.0)
                .px(12.0)
                .py(8.0)
                .gap(12.0)
                .radius(20.0)
                .bg(bg)
                .child(badge)
                .child(text(cat.label(), bold(14.5, Color::WHITE.with_alpha(if active { 1.0 } else { 0.88 })).lines(1)).grow(1.0).min_w(0.0))
                .child_if(shell.phone, || icon("chevron", 12.0, Color::WHITE.with_alpha(0.4)));
            // the gap before storage
            if *cat == Category::Storage {
                item = item.margin(14.0, 0.0, 0.0, 0.0);
            }
            list = list.child(item);
        }
    }

    col()
        .w(width)
        .h_full()
        .no_shrink()
        .pad(pad.0, pad.1, pad.2, pad.3)
        .child(text("Ajustes", bold(34.0, TEXT).tracking(-0.03)).margin(0.0, 0.0, 16.0, 6.0))
        .child(search_el)
        .child(list)
}

fn build_right_pane<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool, reset_defaults: &mut bool, pad: (f32, f32, f32, f32), head: Option<El<'a>>) -> El<'a> {
    let scroll_id = id_at("sp-pane", shell.settings_ui.category as usize);
    let body = match shell.settings_ui.category {
        Category::AudioLab => render_audio_lab(shell, ui, dirty),
        Category::Playback => render_playback(shell, ui, dirty),
        Category::NowPlaying => render_now_playing(shell, ui, dirty),
        Category::Behavior => render_behavior(shell, ui, dirty),
        Category::Appearance => render_appearance(shell, ui, dirty),
        Category::Storage => render_storage(shell, ui),
        Category::Devices => devices::render(shell, ui, dirty),
        Category::Integrations => settings_integrations::render(shell, ui, dirty),
        Category::Modules => super::settings_modules::render(shell, ui),
        Category::Profiles => super::profiles::settings_page(shell, ui),
        Category::Local => render_local(shell, ui, dirty),
        Category::Advanced => render_advanced(shell, ui, dirty, reset_defaults),
        Category::Experimental => render_experimental(shell, ui),
    };
    // while a phone is steered, these same settings win on it too, so a line up top says so
    let body = match shell.steering_remote_name().filter(|_| shell.steer.is_some()) {
        Some(phone) => col()
            .w_full()
            .child(text(format!("Mientras controlas {phone}, lo que cambies aquí también cambia allí."), font(13.0, TEXT_SECONDARY).line_height(1.4)).margin(0.0, 0.0, 14.0, 6.0))
            .child(body),
        None => body,
    };
    col().scroll_y(scroll_id).grow(1.0).min_w(0.0).h_full().pad(pad.0, pad.1, pad.2, pad.3).child_opt(head).child(body)
}

// shared helpers for section titles, card groups and rows
pub(super) fn section_title<'a>(label: &'static str) -> El<'a> {
    text(label, bold(12.5, TEXT_SECONDARY).tracking(0.01)).margin(18.0, 0.0, 8.0, 8.0)
}

pub(super) fn page_title<'a>(label: &'static str) -> El<'a> {
    text(label, bold(26.0, TEXT).tracking(-0.025)).margin(0.0, 0.0, 14.0, 4.0)
}

pub(super) fn card_group<'a>() -> El<'a> {
    col().w_full().radius(26.0).bg(CARD_BG).pad(6.0, 6.0, 6.0, 6.0).gap(2.0)
}

pub(super) fn row_divider<'a>() -> El<'a> {
    div().w_full().h(1.0).px(16.0).child(div().w_full().h(1.0).bg(Color::WHITE.with_alpha(0.05)))
}

pub(super) fn light_badge<'a>(icon_name: &'static str) -> El<'a> {
    row()
        .size(34.0, 34.0)
        .radius(17.0)
        .center()
        .no_shrink()
        .bg(BADGE_BG)
        .child(icon(icon_name, 16.0, BADGE_INK))
}

pub(super) fn back_button<'a>(ui: &mut Ui, me: Id, label: &'static str) -> El<'a> {
    let h = hover(ui, me);
    row()
        .id(me)
        .self_start()
        .gap(6.0)
        .px(12.0)
        .py(7.0)
        .radius(999.0)
        .bg(Color::WHITE.with_alpha(0.07 + 0.08 * h))
        .margin(0.0, 0.0, 14.0, 0.0)
        .child(icon("arrowLeft", 14.0, TEXT))
        .child(text(label, bold(13.0, TEXT)))
}

pub(super) fn toggle_row<'a>(
    ui: &mut Ui,
    me: Id,
    icon_name: Option<&'static str>,
    title: &'static str,
    on: bool,
) -> (El<'a>, bool) {
    toggle_row_inner(ui, me, icon_name, title, None, on)
}

#[cfg(target_os = "linux")]
pub(super) fn toggle_row_note<'a>(
    ui: &mut Ui,
    me: Id,
    icon_name: Option<&'static str>,
    title: &'static str,
    note: (&'static str, Color),
    on: bool,
) -> (El<'a>, bool) {
    toggle_row_inner(ui, me, icon_name, title, Some(note), on)
}

fn toggle_row_inner<'a>(
    ui: &mut Ui,
    me: Id,
    icon_name: Option<&'static str>,
    title: &'static str,
    note: Option<(&'static str, Color)>,
    on: bool,
) -> (El<'a>, bool) {
    let flipped = ui.clicked(me);
    let h = hover(ui, me);
    let copy = match note {
        Some((msg, color)) => col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .child(text(title, bold(14.0, TEXT)))
            .child(text(msg, font(11.5, color).lines(2))),
        None => col().grow(1.0).min_w(0.0).child(text(title, bold(14.0, TEXT))),
    };
    let mut r = row()
        .id(me)
        .w_full()
        .min_h(52.0)
        .px(14.0)
        .py(10.0)
        .gap(13.0)
        .radius(20.0)
        .bg(Color::WHITE.with_alpha(0.05 * h));
    if let Some(ic) = icon_name {
        r = r.child(light_badge(ic));
    }
    r = r.child(copy).child(toggle_switch(ui, me, on));
    (r, flipped)
}

pub(super) fn action_pill<'a>(ui: &mut Ui, me: Id, label: impl Into<std::borrow::Cow<'a, str>>, danger: bool, solid: bool) -> El<'a> {
    let h = hover(ui, me);
    let s = bounce(ui, me, 1.02, 0.96);
    let (bg, fg) = if solid {
        (Color::WHITE.with_alpha(0.92 + 0.08 * h), Color::BLACK)
    } else if danger {
        (Color::rgba(1.0, 0.35, 0.35, 0.14 + 0.08 * h), DANGER)
    } else {
        (Color::WHITE.with_alpha(0.09 + 0.08 * h), TEXT)
    };
    row()
        .id(me)
        .px(16.0)
        .py(10.0)
        .radius(14.0)
        .center()
        .bg(bg)
        .scale(s)
        .child(text(label, bold(13.0, fg)))
}

pub(super) fn slider_row<'a>(
    ui: &mut Ui,
    me: Id,
    title: impl Into<std::borrow::Cow<'a, str>>,
    val_label: String,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
) -> (El<'a>, Option<f32>) {
    let (sl, changed) = slider(ui, me, value, min, max, step);
    let head = row()
        .w_full()
        .justify_between()
        .align_center()
        .child(text(title, bold(14.0, TEXT)))
        .child(
            row()
                .px(10.0)
                .py(3.0)
                .radius(999.0)
                .bg(Color::WHITE.with_alpha(0.09))
                .child(text(val_label, bold(12.0, TEXT))),
        );
    let block = col().w_full().px(14.0).py(10.0).gap(6.0).child(head).child(sl);
    (block, changed)
}

// audio lab, with the hub, the equalizer and audio quality

fn render_audio_lab<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    if ui.clicked(id("alab-back")) {
        shell.settings_ui.audio_lab_sub = None;
    }
    if ui.clicked(id("alab-open-eq")) {
        shell.settings_ui.audio_lab_sub = Some("eq");
    }
    if ui.clicked(id("alab-open-quality")) {
        shell.settings_ui.audio_lab_sub = Some("quality");
    }

    match shell.settings_ui.audio_lab_sub {
        Some("eq") => render_equalizer(shell, ui, dirty),
        Some("quality") => render_audio_quality(shell, ui, dirty),
        _ => {
            let eq = build_eq_settings(&shell.settings);
            let eq_on = eq.enabled;
            let eq_h = hover(ui, id("alab-open-eq"));
            let q_h = hover(ui, id("alab-open-quality"));
            let quality_label = match shell.settings.audio_quality.as_str() {
                "high" => "Alta",
                "low" => "Baja",
                _ => "Auto",
            };

            let mini_graph = paint(move |p: &mut Painter<'_>, r: Rect| draw_eq_curve(p, r, &eq, false))
                .w(78.0)
                .h(34.0)
                .no_shrink();

            let eq_card = row()
                .id(id("alab-open-eq"))
                .w_full()
                .pad(16.0, 18.0, 16.0, 18.0)
                .gap(14.0)
                .radius(26.0)
                .bg(Color::rgba(31.0 / 255.0 + 0.04 * eq_h, 31.0 / 255.0 + 0.04 * eq_h, 31.0 / 255.0 + 0.04 * eq_h, 1.0))
                .child(light_badge("volume"))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .child(
                            row()
                                .gap(7.0)
                                .align_center()
                                .child(text("Ecualizador", bold(15.5, TEXT)))
                                .child_if(eq_on, || div().size(7.0, 7.0).radius(3.5).bg(GREEN)),
                        )
                        .child(text(if eq_on { "Activo" } else { "Apagado" }, font(12.5, TEXT_SECONDARY))),
                )
                .child(mini_graph)
                .child(icon("chevron", 15.0, TEXT_SECONDARY));

            let q_card = row()
                .id(id("alab-open-quality"))
                .w_full()
                .pad(16.0, 18.0, 16.0, 18.0)
                .gap(14.0)
                .radius(26.0)
                .bg(Color::rgba(31.0 / 255.0 + 0.04 * q_h, 31.0 / 255.0 + 0.04 * q_h, 31.0 / 255.0 + 0.04 * q_h, 1.0))
                .child(light_badge("sparkles"))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .child(text("Calidad de audio", bold(15.5, TEXT)))
                        .child(text(quality_label, font(12.5, TEXT_SECONDARY))),
                )
                .child(icon("chevron", 15.0, TEXT_SECONDARY));

            col().w_full().gap(12.0).child(page_title("Laboratorio de audio")).child(eq_card).child(q_card)
        }
    }
}

fn render_equalizer<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let enabled = pref_bool(&shell.settings, &["audioLab", "eq", "enabled"], false);
    let auto_preamp = pref_bool(&shell.settings, &["audioLab", "eq", "autoPreamp"], true);
    let preamp = pref_f32(&shell.settings, &["audioLab", "eq", "preamp"], 0.0);
    let preset_id = pref_str(&shell.settings, &["audioLab", "eq", "presetId"], "flat").to_string();
    let mut gains = eq_gains(&shell.settings);

    let (master_row, flip_master) = toggle_row(ui, id("eq-master"), Some("volume"), "Activar ecualizador", enabled);
    if flip_master {
        set_pref(&mut shell.settings, &["audioLab", "eq", "enabled"], json!(!enabled));
        *dirty = true;
    }

    // preset chips
    let mut presets_row = row().w_full().wrap().gap(7.0).margin(10.0, 0.0, 12.0, 0.0);
    for (idx, preset) in EQ_PRESETS.iter().enumerate() {
        let me = id_at("eq-preset", idx);
        if ui.clicked(me) {
            gains = preset.gains;
            set_eq_gains(&mut shell.settings, gains, preset.id);
            set_pref(&mut shell.settings, &["audioLab", "eq", "enabled"], json!(true));
            *dirty = true;
        }
        let active = preset_id == preset.id;
        let h = hover(ui, me);
        presets_row = presets_row.child(
            row()
                .id(me)
                .px(13.0)
                .py(7.0)
                .radius(999.0)
                .bg(if active { Color::WHITE } else { Color::WHITE.with_alpha(0.09 + 0.07 * h) })
                .child(text(preset.name, bold(12.5, if active { Color::BLACK } else { TEXT }))),
        );
    }

    let eq_preview = build_eq_settings(&shell.settings);
    let graph = div()
        .w_full()
        .h(132.0)
        .radius(22.0)
        .bg(Color::hex(0x111113))
        .stroke(1.0, Color::WHITE.with_alpha(0.06))
        .p(12.0)
        .child(paint(move |p: &mut Painter<'_>, r: Rect| draw_eq_curve(p, r, &eq_preview, true)).w_full().h_full());

    // 6 band sliders
    let mut bands_card = card_group();
    for i in 0..6 {
        let me = id_at("eq-band", i);
        let (sl, changed) = slider(ui, me, gains[i], -12.0, 12.0, 0.5);
        if let Some(v) = changed {
            gains[i] = v;
            set_eq_gains(&mut shell.settings, gains, "custom");
            *dirty = true;
        }
        let db_str = format!("{:+.1} dB", gains[i]);
        bands_card = bands_card.child(
            row()
                .w_full()
                .px(14.0)
                .py(5.0)
                .gap(12.0)
                .align_center()
                .child(text(format!("{} Hz", EQ_LABELS[i]), bold(12.5, TEXT_SECONDARY)).w(54.0).no_shrink())
                .child(div().grow(1.0).min_w(0.0).child(sl))
                .child(text(db_str, bold(12.0, TEXT)).w(56.0).no_shrink()),
        );
    }

    let (auto_row, flip_auto) = toggle_row(ui, id("eq-auto-pre"), None, "Preamplificación automática", auto_preamp);
    if flip_auto {
        set_pref(&mut shell.settings, &["audioLab", "eq", "autoPreamp"], json!(!auto_preamp));
        *dirty = true;
    }
    let (pre_row, pre_changed) = slider_row(
        ui,
        id("eq-preamp"),
        "Preamplificación",
        format!("{:+.1} dB", preamp),
        preamp,
        -12.0,
        12.0,
        0.5,
    );
    if let Some(v) = pre_changed {
        set_pref(&mut shell.settings, &["audioLab", "eq", "preamp"], json!(v));
        *dirty = true;
    }
    if ui.clicked(id("eq-reset")) {
        set_eq_gains(&mut shell.settings, [0.0; 6], "flat");
        set_pref(&mut shell.settings, &["audioLab", "eq", "preamp"], json!(0.0));
        *dirty = true;
    }

    col()
        .w_full()
        .child(back_button(ui, id("alab-back"), "Laboratorio de audio"))
        .child(page_title("Ecualizador"))
        .child(card_group().child(master_row))
        .child(presets_row)
        .child(graph.margin(0.0, 0.0, 12.0, 0.0))
        .child(bands_card)
        .child(section_title("Margen"))
        .child(card_group().child(auto_row).child(row_divider()).child(pre_row))
        .child(row().margin(12.0, 0.0, 0.0, 0.0).child(action_pill(ui, id("eq-reset"), "Volver a plano", false, false)))
}

fn draw_eq_curve(p: &mut Painter<'_>, r: Rect, eq: &crate::audio::eq::EqSettings, detailed: bool) {
    // subtle 0 dB center line
    let mid_y = r.y + r.h * 0.5;
    p.scene.fill(Rect::new(r.x, mid_y, r.w, 1.0), 0.0, Color::WHITE.with_alpha(if detailed { 0.12 } else { 0.10 }));
    if detailed {
        for frac in [0.25, 0.75] {
            p.scene.fill(Rect::new(r.x, r.y + r.h * frac, r.w, 1.0), 0.0, Color::WHITE.with_alpha(0.05));
        }
    }
    let samples = if detailed { 140 } else { 44 };
    let color = if eq.enabled { Color::WHITE } else { Color::WHITE.with_alpha(0.38) };
    let dot_r = if detailed { 1.6 } else { 1.15 };
    let step_w = (r.w / (samples - 1) as f32) + 0.8;
    for i in 0..samples {
        let u = i as f32 / (samples - 1) as f32;
        let freq = 20.0 * (1000.0f32).powf(u);
        let db = if eq.enabled {
            curve_db(&crate::audio::eq::EqSettings { preamp_db: 0.0, ..eq.clone() }, freq, 48_000.0).clamp(-13.0, 13.0)
        } else {
            0.0
        };
        let x = r.x + u * r.w;
        let y = mid_y - (db / 14.0) * (r.h * 0.45);
        if detailed && db.abs() > 0.2 {
            let (top, h) = if y < mid_y { (y, mid_y - y) } else { (mid_y, y - mid_y) };
            p.scene.fill(Rect::new(x - step_w * 0.5, top, step_w, h), 0.0, color.with_alpha(0.09));
        }
        p.scene.fill(Rect::new(x - dot_r, y - dot_r, step_w.max(dot_r * 2.0), dot_r * 2.0), dot_r, color);
    }
}

fn render_audio_quality<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let opts = [("auto", "Auto"), ("high", "Alta"), ("low", "Baja")];
    let mut group = card_group();
    for (idx, (val, title)) in opts.iter().enumerate() {
        let me = id_at("aq-opt", idx);
        if ui.clicked(me) {
            shell.settings.audio_quality = (*val).to_string();
            shell.settings.high_quality_audio = *val != "low";
            *dirty = true;
        }
        let active = shell.settings.audio_quality == *val;
        let h = hover(ui, me);
        if idx > 0 {
            group = group.child(row_divider());
        }
        group = group.child(
            row()
                .id(me)
                .w_full()
                .min_h(52.0)
                .px(16.0)
                .py(12.0)
                .gap(12.0)
                .radius(20.0)
                .bg(Color::WHITE.with_alpha(if active { 0.08 } else { 0.04 * h }))
                .child(text(*title, bold(14.0, TEXT)).grow(1.0).min_w(0.0))
                .child(
                    div()
                        .size(18.0, 18.0)
                        .radius(9.0)
                        .stroke(2.0, if active { Color::WHITE } else { Color::WHITE.with_alpha(0.3) })
                        .center()
                        .child_if(active, || div().size(8.0, 8.0).radius(4.0).bg(Color::WHITE)),
                ),
        );
    }
    col().w_full().child(back_button(ui, id("alab-back"), "Laboratorio de audio")).child(page_title("Calidad de audio")).child(group)
}

// playback

fn render_playback<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let pause_mute = pref_bool(&shell.settings, &["playback", "pauseOnMute"], false);
    let remember = pref_bool(&shell.settings, &["playback", "rememberState"], true);
    let keep_shuffle = pref_bool(&shell.settings, &["playback", "persistentShuffle"], false);
    let skip_silence = pref_bool(&shell.settings, &["playback", "skipSilence"], false);
    let no_auto_skip = pref_bool(&shell.settings, &["playback", "disableAutoSkip"], false);
    let timeout = pref_f32(&shell.settings, &["playback", "skipTimeoutSecs"], 12.0);

    let (r_norm, f_norm) = toggle_row(ui, id("pb-norm"), Some("volume"), "Igualar volumen entre canciones", shell.settings.normalize_volume);
    let (r_mute, f_mute) = toggle_row(ui, id("pb-mute"), Some("mute"), "Pausar al silenciar", pause_mute);
    let (r_rem, f_rem) = toggle_row(ui, id("pb-rem"), Some("clock"), "Recordar el último estado", remember);
    let (r_shuf, f_shuf) = toggle_row(ui, id("pb-shuf"), Some("shuffle"), "Mantener aleatorio", keep_shuffle);
    let (r_sil, f_sil) = toggle_row(ui, id("pb-sil"), Some("next"), "Saltar silencios", skip_silence);
    let (r_fail, f_fail) = toggle_row(ui, id("pb-fail"), Some("pause"), "No saltar si falla", no_auto_skip);
    let (r_to, to_changed) = slider_row(ui, id("pb-timeout"), "Tiempo antes de saltar", format!("{}s", timeout as i32), timeout, 5.0, 30.0, 1.0);
    let autoplay = autoplay_enabled(&shell.settings);
    let (r_auto, f_auto) = toggle_row(ui, id("pb-autoplay"), Some("radio"), "Reproducción automática", autoplay);
    if f_auto {
        set_pref(&mut shell.settings, &["playback", "autoplay"], json!(!autoplay));
        *dirty = true;
    }
    let transition = transition_section(shell, ui, dirty);

    if f_norm {
        shell.settings.normalize_volume = !shell.settings.normalize_volume;
        *dirty = true;
    }
    if f_mute {
        set_pref(&mut shell.settings, &["playback", "pauseOnMute"], json!(!pause_mute));
        *dirty = true;
    }
    if f_rem {
        set_pref(&mut shell.settings, &["playback", "rememberState"], json!(!remember));
        *dirty = true;
    }
    if f_shuf {
        set_pref(&mut shell.settings, &["playback", "persistentShuffle"], json!(!keep_shuffle));
        *dirty = true;
    }
    if f_sil {
        set_pref(&mut shell.settings, &["playback", "skipSilence"], json!(!skip_silence));
        *dirty = true;
    }
    if f_fail {
        set_pref(&mut shell.settings, &["playback", "disableAutoSkip"], json!(!no_auto_skip));
        *dirty = true;
    }
    if let Some(v) = to_changed {
        set_pref(&mut shell.settings, &["playback", "skipTimeoutSecs"], json!(v));
        *dirty = true;
    }

    col()
        .w_full()
        .child(page_title("Reproducción"))
        .child(card_group().child(r_auto).child(row_divider()).child(r_norm).child(row_divider()).child(r_mute).child(row_divider()).child(r_rem).child(row_divider()).child(r_shuf))
        .child(section_title("Transición"))
        .child(transition)
        .child(section_title("Saltos y recuperación"))
        .child(card_group().child(r_sil).child(row_divider()).child(r_fail).child(row_divider()).child(r_to))
}

// gapless or crossfade, each a card with the phone's picture of how the songs meet, and the fade's length under it
fn transition_section<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let mode = pref_str(&shell.settings, &["playback", "transition"], "gapless").to_string();
    let secs = pref_f32(&shell.settings, &["playback", "crossfadeSecs"], 6.0).clamp(1.0, 12.0);
    let modes = [("gapless", "Sin pausas", 0.04), ("crossfade", "Fundido entre canciones", 0.18 + 0.62 * (secs - 1.0) / 11.0)];
    let mut cards = row().w_full().gap(10.0);
    for (i, (key, label, overlap)) in modes.iter().enumerate() {
        let me = id_at("pb-transition", i);
        if ui.clicked(me) && mode != *key {
            set_pref(&mut shell.settings, &["playback", "transition"], json!(key));
            *dirty = true;
        }
        let picked = mode == *key;
        let h = hover(ui, me);
        let lit = ui.flag(crate::ui::sub(me, 3), picked, 0.3);
        let picture = transition_picture::picture(ui, me, *overlap, picked && *key == "crossfade").w_full().h(64.0);
        cards = cards.child(
            col()
                .id(me)
                .grow(1.0)
                .min_w(0.0)
                .p(14.0)
                .gap(10.0)
                .radius(24.0)
                .bg(CARD_BG.lerp(Color::hex(0x2a2a2a), h.max(lit * 0.6)))
                .stroke(1.5, Color::WHITE.with_alpha(0.5 * lit))
                .child(picture)
                .child(row().justify_between().align_center().child(text(*label, bold(14.0, TEXT))).child_if(picked, || icon("check", 15.0, TEXT))),
        );
    }
    let mut block = col().w_full().gap(10.0).child(cards);
    if mode == "crossfade" {
        let (r_len, len_changed) = slider_row(ui, id("pb-xfade"), "Duración", format!("{}s", secs.round() as i32), secs, 1.0, 12.0, 1.0);
        if let Some(v) = len_changed {
            set_pref(&mut shell.settings, &["playback", "crossfadeSecs"], json!(v));
            *dirty = true;
        }
        block = block.child(card_group().child(r_len));
    }
    block
}

// now playing

fn render_now_playing<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let size = (shell.settings.lyrics_size as f32).clamp(0.8, 1.35);
    let high_bloom = high_bloom_enabled(&shell.settings);
    let romanize = romanize_enabled(&shell.settings);
    // the switch shows what was picked, and data saver can still keep covers still without flipping it
    let anim_covers = pref_bool(&shell.settings, &["nowPlaying", "animatedCovers"], true);

    let (r_size, size_changed) = slider_row(
        ui,
        id("np-ly-size"),
        "Tamaño de la letra",
        format!("{}%", (size * 100.0).round() as i32),
        size,
        0.8,
        1.35,
        0.05,
    );
    let offset_s = (shell.settings.lyrics_offset_ms as f32 / 1000.0).clamp(-5.0, 5.0);
    let offset_label = if shell.settings.lyrics_offset_ms == 0 {
        "0.00s".to_string()
    } else {
        format!("{:+.2}s", offset_s)
    };
    let (r_offset, offset_changed) = slider_row(ui, id("np-ly-offset"), "Desfase de la letra", offset_label, offset_s, -5.0, 5.0, 0.05);
    let (r_rom, f_rom) = toggle_row(ui, id("np-ly-rom"), Some("lyrics"), "Romanizar letras", romanize);
    let (r_blur, f_blur) = toggle_row(ui, id("np-ly-blur"), Some("expand"), "Desenfoque por distancia", shell.settings.lyrics_blur);
    let (r_bloom, f_bloom) = toggle_row(ui, id("np-ly-bloom"), Some("sparkles"), "Brillo en alta calidad", high_bloom);
    let (r_cov, f_cov) = toggle_row(ui, id("np-anim-cov"), Some("album"), "Portadas animadas de Apple Music", anim_covers);
    let hq_cov = pref_bool(&shell.settings, &["nowPlaying", "canvasBestQuality"], true);
    let (r_hq, f_hq) = toggle_row(ui, id("np-anim-hq"), Some("expand"), "Portadas animadas en alta calidad", hq_cov);
    let yt_vid = pref_bool(&shell.settings, &["nowPlaying", "ytVideoBackground"], false);
    let (r_yt, f_yt) = toggle_row(ui, id("np-yt-vid"), Some("play"), "Video de YouTube de fondo", yt_vid);
    let canvas_bg = canvas_background_enabled(&shell.settings);
    let (r_cbg, f_cbg) = toggle_row(ui, id("np-canvas-bg"), Some("sparkles"), "Mostrarlo también detrás del reproductor", canvas_bg);
    if f_cbg {
        set_pref(&mut shell.settings, &["nowPlaying", "canvasBackground"], json!(!canvas_bg));
        *dirty = true;
    }
    if let Some(v) = size_changed {
        shell.settings.lyrics_size = v as f64;
        *dirty = true;
    }
    if let Some(v) = offset_changed {
        shell.settings.lyrics_offset_ms = (v * 1000.0).round() as i32;
        *dirty = true;
    }
    if f_rom {
        set_pref(&mut shell.settings, &["nowPlaying", "romanizeLyrics"], json!(!romanize));
        *dirty = true;
    }
    if f_blur {
        shell.settings.lyrics_blur = !shell.settings.lyrics_blur;
        *dirty = true;
    }
    if f_bloom {
        set_pref(&mut shell.settings, &["nowPlaying", "lyricsHighBloom"], json!(!high_bloom));
        shell.settings.lyrics_glow = !high_bloom;
        *dirty = true;
    }
    if f_cov {
        set_pref(&mut shell.settings, &["nowPlaying", "animatedCovers"], json!(!anim_covers));
        *dirty = true;
    }
    if f_hq {
        set_pref(&mut shell.settings, &["nowPlaying", "canvasBestQuality"], json!(!hq_cov));
        *dirty = true;
    }
    if f_yt {
        set_pref(&mut shell.settings, &["nowPlaying", "ytVideoBackground"], json!(!yt_vid));
        *dirty = true;
    }
    if (f_cov || f_hq) && animated_covers_enabled(&shell.settings) {
        let hq = canvas_high_quality(&shell.settings);
        if let Some(song) = shell.current.clone() {
            shell.backend.canvas(song, hq);
        }
        if let Some((aid, url)) = shell.artist.as_ref().and_then(|a| Some((a.id.clone(), a.video()?.to_string()))) {
            shell.backend.artist_clip(&aid, &url, hq);
        }
        if let Some(page) = shell.route.as_ref() {
            if let Some(Ok(col_data)) = &page.loaded {
                let key = format!("{:?}", page.opened.id);
                let is_album = matches!(page.opened.id, crate::backend::CollectionId::Album(_));
                if is_album {
                    shell.backend.collection_canvas(key, col_data.title.clone(), col_data.subtitle.clone(), is_album, col_data.songs.first().cloned(), hq);
                }
            }
        }
    }
    if (f_yt || f_hq) && yt_video_enabled(&shell.settings) {
        if let Some(song) = shell.current.clone() {
            shell.backend.video_stream(song, canvas_high_quality(&shell.settings));
        }
    }

    col()
        .w_full()
        .child(page_title("Reproduciendo ahora"))
        .child(section_title("Letra"))
        .child(
            card_group()
                .child(r_size)
                .child(row_divider())
                .child(r_offset)
                .child(row_divider())
                .child(r_rom)
                .child(row_divider())
                .child(r_blur)
                .child(row_divider())
                .child(r_bloom),
        )
        .child(section_title("Portadas"))
        .child(
            card_group()
                .child(r_cov)
                .child_if(anim_covers, row_divider)
                .child_if(anim_covers, || r_hq)
                .child(row_divider())
                .child(r_yt)
                .child_if(anim_covers || yt_vid, row_divider)
                .child_if(anim_covers || yt_vid, || r_cbg),
        )
}

// app behaviour

fn render_behavior<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let data_saver = pref_bool(&shell.settings, &["behavior", "dataSaver"], false);
    let bg_restrict = background_restriction_enabled(&shell.settings);

    let (r_data, f_data) = toggle_row(ui, id("bh-saver"), Some("download"), "Ahorro de datos", data_saver);
    let (r_bg, f_bg) = toggle_row(ui, id("bh-bg-restrict"), Some("clock"), "Ahorro en segundo plano", bg_restrict);
    let (r_exp, f_exp) = toggle_row(ui, id("bh-exp"), Some("close"), "Ocultar canciones explícitas en Inicio", shell.settings.hide_explicit);

    if f_data {
        set_pref(&mut shell.settings, &["behavior", "dataSaver"], json!(!data_saver));
        *dirty = true;
    }
    if f_bg {
        set_pref(&mut shell.settings, &["behavior", "backgroundRestriction"], json!(!bg_restrict));
        *dirty = true;
    }
    if f_exp {
        shell.settings.hide_explicit = !shell.settings.hide_explicit;
        *dirty = true;
    }

    let group = card_group().child(r_data).child(row_divider()).child(r_bg).child(row_divider()).child(r_exp);
    #[cfg(target_os = "linux")]
    let group = tray_rows(shell, ui, dirty, group);

    col()
        .w_full()
        .child(page_title("Comportamiento"))
        .child(group)
}

// keep playing in the tray, and the gnome top bar buttons when gnome is the desktop
#[cfg(target_os = "linux")]
fn tray_rows<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool, group: El<'a>) -> El<'a> {
    let close_to_tray = crate::shell::settings_prefs::close_to_tray_enabled(&shell.settings);
    let (r_tray, f_tray) = toggle_row(ui, id("bh-tray"), Some("winMin"), "Seguir sonando en la bandeja al cerrar", close_to_tray);
    if f_tray {
        set_pref(&mut shell.settings, &["behavior", "closeToTray"], json!(!close_to_tray));
        *dirty = true;
    }
    let group = group.child(row_divider()).child(r_tray);
    if !crate::gnome_panel::is_gnome_session() {
        return group;
    }
    let top_bar = crate::shell::settings_prefs::top_bar_controls_enabled(&shell.settings);
    let note = if top_bar && shell.top_bar_extension_active() {
        ("Activo en tu barra superior de GNOME", GREEN)
    } else if top_bar {
        ("Instalado. Cierra sesión y vuelve a entrar una vez para que GNOME lo cargue.", Color::hex(0xfbbf24))
    } else {
        ("Muestra Mochy, Anterior, Play/Pausa y Siguiente en la barra superior", TEXT_SECONDARY)
    };
    let (r_bar, f_bar) = toggle_row_note(ui, id("bh-topbar"), Some("play"), "Mostrar controles en la barra superior (GNOME)", note, top_bar);
    if f_bar {
        let next = !top_bar;
        set_pref(&mut shell.settings, &["behavior", "topBarControls"], json!(next));
        shell.set_top_bar_controls(next);
        *dirty = true;
    }
    group.child(row_divider()).child(r_bar)
}

// customisation

fn render_appearance<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let cover_r = pref_f32(&shell.settings, &["appearance", "coverRadius"], 14.0).clamp(0.0, 24.0);
    let blur = blur_enabled(&shell.settings);
    let el_blur = element_blur_enabled(&shell.settings);
    let anim = animations_enabled(&shell.settings);

    // SwiftTube: theme picker and the dancing miku switch, first thing on the page
    let r_skin = skin_row(shell, ui, dirty);
    let dancer = pref_bool(&shell.settings, &["appearance", "dancer"], true);
    let (r_dancer, f_dancer) = toggle_row(ui, id("ap-dancer"), Some("music"), "Personaje bailando sobre la letra", dancer);
    if f_dancer {
        set_pref(&mut shell.settings, &["appearance", "dancer"], json!(!dancer));
        *dirty = true;
    }

    let (_r_rad, rad_changed) = slider_row(ui, id("ap-rad"), "Redondeo de portadas", format!("{} px", cover_r.round() as i32), cover_r, 0.0, 24.0, 2.0);
    let (r_hero, f_hero) = toggle_row(ui, id("ap-hero"), Some("home"), "Avance automático del carrusel de Inicio", shell.settings.hero_auto_turn);
    let (r_amb, f_amb) = toggle_row(ui, id("ap-amb"), Some("sparkles"), "Fondo ambiental animado", shell.settings.animated_backgrounds);
    let (r_blur, f_blur) = toggle_row(ui, id("ap-blur"), Some("expand"), "Desenfoque", blur);
    let r_bq = blur_quality_row(shell, ui, dirty);
    let (r_eb, f_eb) = toggle_row(ui, id("ap-eb"), Some("lyrics"), "Desenfoque suave en letra y secciones", el_blur);
    let (r_anim, f_anim) = toggle_row(ui, id("ap-anim"), Some("play"), "Animaciones", anim);

    if let Some(v) = rad_changed {
        set_pref(&mut shell.settings, &["appearance", "coverRadius"], json!(v));
        *dirty = true;
    }
    if f_hero {
        shell.settings.hero_auto_turn = !shell.settings.hero_auto_turn;
        *dirty = true;
    }
    if f_amb {
        shell.settings.animated_backgrounds = !shell.settings.animated_backgrounds;
        *dirty = true;
    }
    if f_blur {
        set_pref(&mut shell.settings, &["appearance", "blur"], json!(!blur));
        *dirty = true;
    }
    if f_eb {
        set_pref(&mut shell.settings, &["appearance", "elementBlur"], json!(!el_blur));
        *dirty = true;
    }
    if f_anim {
        set_pref(&mut shell.settings, &["appearance", "animations"], json!(!anim));
        *dirty = true;
    }

    col()
        .w_full()
        .child(page_title("Personalización"))
        .child(section_title("Tema"))
        .child(card_group().child(r_skin).child(row_divider()).child(r_dancer))
        .child(card_group().child(r_hero).child(row_divider()).child(r_amb))
        .child(section_title("Efectos y movimiento"))
        .child(card_group().child(r_blur).child(row_divider()).child(r_bq).child(row_divider()).child(r_eb).child(row_divider()).child(r_anim))
}

// SwiftTube: Mochy, Hatsune Miku or Original, with a line saying what the picked one looks like
fn skin_row<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    use crate::theme::Skin;
    let current = Skin::from_key(pref_str(&shell.settings, &["appearance", "skin"], "mochy"));
    let mut pills = row().gap(6.0);
    for (idx, skin) in Skin::ALL.into_iter().enumerate() {
        let me = id_at("ap-skin", idx);
        if ui.clicked(me) && skin != current {
            set_pref(&mut shell.settings, &["appearance", "skin"], json!(skin.key()));
            crate::theme::set_skin(skin);
            *dirty = true;
        }
        pills = pills.child(action_pill(ui, me, skin.label(), false, skin == current));
    }
    let note = match current {
        Skin::Mochy => "Café con leche, con la Miku original y su barrita",
        Skin::Miku => "Menús teal, Miku a 60 fps, barrita CV01 y caritas chibi",
        Skin::Nakano => "Azul y rosa, su chibi con audífonos bailando y su barrita",
        Skin::Original => "Negro plano como YouTube Music \u{b7} mejor rendimiento",
        Skin::Mai => "Negro/gris de Mai Sakurajima (traje de conejita), barrita y botones en su tono",
        Skin::Marin => "Dorado miel de Marin Kitagawa, su chibi bailando y barrita en su color",
        Skin::Ado => "Azul teal oscuro de Ado (color de perfil), animación completa y barrita en segmentos",
        Skin::Custom => "Tu personaje: sube tu GIF y foto en Personalización",
    };
    let copy = col().grow(1.0).min_w(0.0).gap(3.0).child(text("Tema", bold(14.0, TEXT))).child(text(note, font(12.5, TEXT_SECONDARY)));
    // cuatro temas no caben al lado del texto: las pastillas van debajo y bajan de línea si hace falta
    col()
        .w_full()
        .px(14.0)
        .py(12.0)
        .gap(12.0)
        .child(row().w_full().gap(13.0).align_center().child(light_badge("sparkles")).child(copy))
        .child(pills.wrap().margin(0.0, 0.0, 0.0, 45.0))
        .child_if(current == Skin::Custom, || custom_skin_row(shell, ui, dirty))
}

// sección del tema personalizado: campos para la ruta del GIF dancer y la foto del perfil
fn custom_skin_row<'a>(shell: &mut Shell, ui: &mut Ui, _dirty: &mut bool) -> El<'a> {
    use crate::theme::{TEXT, TEXT_SECONDARY};
    use mochy_core::profiles::base_dir;

    let dancer_id = id("cs-dancer");
    let chibi_id  = id("cs-chibi");
    let pick_dancer = id("cs-pick-dancer");
    let pick_chibi  = id("cs-pick-chibi");
    let clear_dancer = id("cs-clear-dancer");
    let clear_chibi  = id("cs-clear-chibi");
    let save = id("cs-save");

    let base = base_dir();
    let dancer_path = base.join("custom_dancer");
    let chibi_path  = base.join("custom_chibi");
    let dancer_hint = ["gif","webp","png","jpg","jpeg"].iter()
        .find(|e| dancer_path.with_extension(e).exists())
        .map(|e| dancer_path.with_extension(e).to_string_lossy().into_owned())
        .unwrap_or_else(|| "(sin GIF) — se usará el default".into());
    let chibi_hint = ["jpg","jpeg","png","webp","gif"].iter()
        .find(|e| chibi_path.with_extension(e).exists())
        .map(|e| chibi_path.with_extension(e).to_string_lossy().into_owned())
        .unwrap_or_else(|| "(sin foto) — se usará la default".into());

    // abrir selector de archivos nativo
    if ui.clicked(pick_dancer) {
        if let Some(p) = pick_file("GIF o imagen (bailarín)", &["gif","webp","png","jpg","jpeg"]) {
            shell.custom_dancer_path = Some(p);
        }
    }
    if ui.clicked(pick_chibi) {
        if let Some(p) = pick_file("Imagen (foto de la barrita)", &["jpg","jpeg","png","webp","gif"]) {
            shell.custom_chibi_path = Some(p);
        }
    }
    // quitar archivos guardados
    if ui.clicked(clear_dancer) {
        for e in ["gif","webp","png","jpg","jpeg"] { let _ = std::fs::remove_file(base.join(format!("custom_dancer.{e}"))); }
        shell.custom_dancer_path = None;
        shell.toast("GIF quitado. Reinicia la app para aplicar.".into());
    }
    if ui.clicked(clear_chibi) {
        for e in ["jpg","jpeg","png","webp","gif"] { let _ = std::fs::remove_file(base.join(format!("custom_chibi.{e}"))); }
        shell.custom_chibi_path = None;
        shell.toast("Foto quitada. Reinicia la app para aplicar.".into());
    }

    let dancer_field = shell.custom_dancer_path.get_or_insert_with(String::new);
    let (df, _, _) = text_field(ui, dancer_id, dancer_field, TextFieldOpts { placeholder: "Ruta del GIF (bailarín arriba)", max_len: 512, ..Default::default() });
    let chibi_field = shell.custom_chibi_path.get_or_insert_with(String::new);
    let (cf, _, _) = text_field(ui, chibi_id, chibi_field, TextFieldOpts { placeholder: "Ruta de la foto (barrita)", max_len: 512, ..Default::default() });

    if ui.clicked(save) {
        let mut saved = false;
        if let Some(src) = shell.custom_dancer_path.as_deref().filter(|s| !s.trim().is_empty()) {
            let src = std::path::Path::new(src.trim());
            if src.exists() {
                let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("gif");
                let _ = std::fs::copy(src, base.join(format!("custom_dancer.{ext}")));
                saved = true;
            }
        }
        if let Some(src) = shell.custom_chibi_path.as_deref().filter(|s| !s.trim().is_empty()) {
            let src = std::path::Path::new(src.trim());
            if src.exists() {
                let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("jpg");
                let _ = std::fs::copy(src, base.join(format!("custom_chibi.{ext}")));
                saved = true;
            }
        }
        if saved {
            shell.toast("Guardado. Reinicia la app para ver el personaje.".into());
        } else {
            shell.toast("No se encontró el archivo. Revisa la ruta.".into());
        }
    }

    card_group()
        .pad(14.0, 14.0, 14.0, 14.0)
        .gap(10.0)
        .child(text("Mi personaje", bold(13.5, TEXT)))
        .child(text("El GIF baila arriba. La foto va en la barrita.", font(11.5, TEXT_SECONDARY)))
        .child(text(format!("GIF bailarín actual: {dancer_hint}"), font(11.5, TEXT_SECONDARY)))
        .child(df)
        .child(row().gap(8.0).child(action_pill(ui, pick_dancer, "Elegir GIF…", false, false)).child(action_pill(ui, clear_dancer, "Quitar GIF", false, false)))
        .child(text(format!("Foto de la barrita actual: {chibi_hint}"), font(11.5, TEXT_SECONDARY)))
        .child(cf)
        .child(row().gap(8.0).child(action_pill(ui, pick_chibi, "Elegir foto…", false, false)).child(action_pill(ui, clear_chibi, "Quitar foto", false, false)))
        .child(action_pill(ui, save, "Guardar", false, true))
}

fn pick_file(title: &str, exts: &[&str]) -> Option<String> {
    let mut dialog = rfd::FileDialog::new().set_title(title);
    dialog = dialog.add_filter("Imagen", exts);
    dialog.pick_file().map(|p| p.to_string_lossy().into_owned())
}

// three pills for how sharp blurs are, with a line under saying what the picked one costs
fn blur_quality_row<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool) -> El<'a> {
    let opts = [(BlurQuality::UltraLow, "ultraLow", "Ultra baja"), (BlurQuality::Low, "low", "Baja"), (BlurQuality::High, "high", "Alta")];
    let current = blur_quality(&shell.settings);
    let mut pills = row().gap(6.0);
    for (idx, (quality, value, label)) in opts.into_iter().enumerate() {
        let me = id_at("ap-bq", idx);
        if ui.clicked(me) && quality != current {
            set_pref(&mut shell.settings, &["appearance", "blurQuality"], json!(value));
            *dirty = true;
        }
        pills = pills.child(action_pill(ui, me, label, false, quality == current));
    }
    let note = match current {
        BlurQuality::UltraLow => "para equipos modestos",
        BlurQuality::Low => "desenfoques bonitos",
        BlurQuality::High => "el más bonito",
    };
    let copy = col().grow(1.0).min_w(0.0).gap(3.0).child(text("Calidad del desenfoque", bold(14.0, TEXT))).child(text(note, font(12.5, TEXT_SECONDARY)));
    row().w_full().min_h(52.0).px(14.0).py(10.0).gap(13.0).child(light_badge("sparkles")).child(copy).child(pills)
}

// storage

fn render_storage<'a>(shell: &mut Shell, ui: &mut Ui) -> El<'a> {
    if ui.clicked(id("st-clear")) {
        shell.backend.clear_cache();
    }
    if ui.clicked(id("st-export")) {
        shell.backend.export_user_data();
    }
    if ui.clicked(id("st-import")) {
        shell.backend.import_user_data();
    }
    let st = shell.storage;
    let stat_box = |label: &'static str, value: String| {
        col()
            .grow(1.0)
            .min_w(0.0)
            .p(16.0)
            .radius(22.0)
            .bg(CARD_BG)
            .gap(4.0)
            .child(text(label, font(12.0, TEXT_SECONDARY)))
            .child(text(value, bold(20.0, TEXT)))
    };

    let stats_row = row()
        .w_full()
        .gap(10.0)
        .child(stat_box("Biblioteca", format_bytes(st.library_bytes)))
        .child(stat_box("Audio local", format_bytes(st.local_bytes)))
        .child(stat_box("Portadas de playlists", format_bytes(st.covers_bytes)));

    col()
        .w_full()
        .child(page_title("Almacenamiento"))
        .child(stats_row)
        .child(section_title("Mantenimiento y copias"))
        .child(
            card_group().pad(14.0, 14.0, 14.0, 14.0).gap(10.0).child(
                row()
                    .w_full()
                    .wrap()
                    .gap(10.0)
                    .child(action_pill(ui, id("st-clear"), "Borrar caché", false, false))
                    .child(action_pill(ui, id("st-export"), "Exportar copia (.json)", false, false))
                    .child(action_pill(ui, id("st-import"), "Importar copia (.json)", false, false)),
            ),
        )
}

// local music

fn render_local<'a>(shell: &mut Shell, ui: &mut Ui, _dirty: &mut bool) -> El<'a> {
    if ui.clicked(id("loc-add")) {
        shell.backend.pick_music_folder();
    }
    if ui.clicked(id("loc-files")) {
        shell.backend.pick_local_files();
    }
    if ui.clicked(id("loc-scan-os")) {
        shell.backend.scan_os_local();
    }
    if ui.clicked(id("loc-rescan")) {
        shell.backend.rescan_local();
    }
    let mut remove_folder = None;
    for (idx, folder) in shell.settings.shared_folders.iter().enumerate() {
        if ui.clicked(id_at("loc-rm", idx)) {
            remove_folder = Some(folder.clone());
        }
    }
    if let Some(folder) = remove_folder {
        shell.backend.remove_local_folder(folder);
    }
    let mut remove_file = None;
    for (idx, file) in shell.settings.local_files.iter().enumerate() {
        if ui.clicked(id_at("loc-file-rm", idx)) {
            remove_file = Some(file.clone());
        }
    }
    if let Some(file) = remove_file {
        shell.backend.remove_local_file(file);
    }

    let mut list = card_group();
    if shell.settings.shared_folders.is_empty() {
        list = list.child(text("Sin carpetas: las canciones suenan desde el disco sin copiarse", font(13.0, TEXT_SECONDARY)).p(14.0));
    } else {
        for (idx, folder) in shell.settings.shared_folders.iter().enumerate() {
            if idx > 0 {
                list = list.child(row_divider());
            }
            list = list.child(
                row()
                    .w_full()
                    .px(14.0)
                    .py(10.0)
                    .gap(10.0)
                    .child(light_badge("folder"))
                    .child(text(folder.clone(), font(13.0, TEXT).lines(1)).grow(1.0).min_w(0.0))
                    .child(action_pill(ui, id_at("loc-rm", idx), "Remove", true, false)),
            );
        }
    }

    let mut out = col()
        .w_full()
        .child(page_title("Música local"))
        .child(
            row()
                .w_full()
                .wrap()
                .gap(10.0)
                .margin(0.0, 0.0, 14.0, 0.0)
                .child(action_pill(ui, id("loc-add"), "Añadir carpeta", false, true))
                .child(action_pill(ui, id("loc-files"), "Importar canciones", false, false))
                .child(action_pill(ui, id("loc-scan-os"), "Buscar en todo el equipo", false, false))
                .child(action_pill(ui, id("loc-rescan"), "Volver a escanear", false, false)),
        )
        .child(section_title("Carpetas vigiladas"))
        .child(list);

    if !shell.settings.local_files.is_empty() {
        let mut files = card_group();
        for (idx, file) in shell.settings.local_files.iter().enumerate() {
            if idx > 0 {
                files = files.child(row_divider());
            }
            let name = std::path::Path::new(file)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(file.as_str())
                .to_string();
            files = files.child(
                row()
                    .w_full()
                    .px(14.0)
                    .py(10.0)
                    .gap(10.0)
                    .child(light_badge("music"))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(text(name, font(13.0, TEXT).lines(1)))
                            .child(text(file.clone(), font(11.0, TEXT_SECONDARY).lines(1))),
                    )
                    .child(action_pill(ui, id_at("loc-file-rm", idx), "Remove", true, false)),
            );
        }
        out = out.child(section_title("Archivos importados")).child(files);
    }
    out
}

// advanced

fn render_advanced<'a>(shell: &mut Shell, ui: &mut Ui, dirty: &mut bool, reset_defaults: &mut bool) -> El<'a> {
    let providers = shell.settings.provider_metas();

    // handle provider reorder / enable clicks
    for (idx, p) in providers.iter().enumerate() {
        if ui.clicked(id_at("prov-up", idx)) && idx > 0 {
            let mut order: Vec<String> = providers.iter().map(|m| m.id.clone()).collect();
            order.swap(idx, idx - 1);
            shell.settings.lyrics_provider_order = order;
            *dirty = true;
        }
        if ui.clicked(id_at("prov-dn", idx)) && idx + 1 < providers.len() {
            let mut order: Vec<String> = providers.iter().map(|m| m.id.clone()).collect();
            order.swap(idx, idx + 1);
            shell.settings.lyrics_provider_order = order;
            *dirty = true;
        }
        if ui.clicked(id_at("prov-tog", idx)) {
            if p.enabled {
                if !shell.settings.lyrics_providers_disabled.contains(&p.id) {
                    shell.settings.lyrics_providers_disabled.push(p.id.clone());
                }
            } else {
                shell.settings.lyrics_providers_disabled.retain(|x| x != &p.id);
            }
            *dirty = true;
        }
    }

    let providers = shell.settings.provider_metas();
    let mut prov_group = card_group();
    for (idx, p) in providers.iter().enumerate() {
        if idx > 0 {
            prov_group = prov_group.child(row_divider());
        }
        let btn = |ui: &mut Ui, me: Id, sym: &'static str, disabled: bool| {
            let h = if disabled { 0.0 } else { hover(ui, me) };
            row()
                .id(me)
                .size(28.0, 28.0)
                .radius(8.0)
                .center()
                .bg(Color::WHITE.with_alpha(if disabled { 0.03 } else { 0.08 + 0.08 * h }))
                .child(text(sym, bold(13.0, Color::WHITE.with_alpha(if disabled { 0.25 } else { 0.9 }))))
        };
        let info = col().grow(1.0).min_w(0.0).child(text(format!("{}. {}", idx + 1, p.display_name), bold(13.5, TEXT)));
        let tog_id = id_at("prov-tog", idx);
        prov_group = prov_group.child(
            row()
                .w_full()
                .px(14.0)
                .py(9.0)
                .gap(8.0)
                .child(info)
                .child(btn(ui, id_at("prov-up", idx), "↑", idx == 0))
                .child(btn(ui, id_at("prov-dn", idx), "↓", idx + 1 >= providers.len()))
                .child(div().id(tog_id).child(toggle_switch(ui, tog_id, p.enabled))),
        );
    }

    // the phone's override lyrics sorting, off lets the source with the most features win and on lets this order decide
    let order_first = pref_bool(&shell.settings, &["nowPlaying", "lyricsOrderOverride"], false);
    let (r_order, f_order) = toggle_row(ui, id("adv-lyrics-order"), Some("list"), "Usar mi orden de fuentes", order_first);
    if f_order {
        set_pref(&mut shell.settings, &["nowPlaying", "lyricsOrderOverride"], json!(!order_first));
        *dirty = true;
    }
    let show_toast = pref_bool(&shell.settings, &["advanced", "showStreamSourceToast"], false);
    let (r_toast, f_toast) = toggle_row(ui, id("adv-toast"), None, "Mostrar de dónde suena cada canción", show_toast);
    if f_toast {
        set_pref(&mut shell.settings, &["advanced", "showStreamSourceToast"], json!(!show_toast));
        *dirty = true;
    }
    if ui.clicked(id("adv-reset")) {
        *reset_defaults = true;
    }

    col()
        .w_full()
        .child(page_title("Avanzado"))
        .child(crate::shell::update::section(shell, ui, dirty))
        .child(section_title("Fuentes de letra"))
        .child(card_group().child(r_order))
        .child_if(order_first, || prov_group.margin(10.0, 0.0, 0.0, 0.0))
        .child(section_title("Diagnóstico"))
        .child(
            card_group()
                .child(r_toast)
                .child(row_divider())
                .child(row().p(12.0).child(action_pill(ui, id("adv-reset"), "Restablecer todos los ajustes", true, false))),
        )
}

// experimental

fn render_experimental<'a>(shell: &mut Shell, ui: &mut Ui) -> El<'a> {
    if ui.clicked(id("exp-onboarding")) {
        shell.settings_ui.close(&shell.backend);
        shell.launch_onboarding();
    }

    let row_el = row()
        .w_full()
        .min_h(56.0)
        .px(14.0)
        .py(10.0)
        .gap(13.0)
        .radius(20.0)
        .align_center()
        .child(light_badge("mochy"))
        .child(text("Bienvenida inicial", bold(14.0, TEXT)).grow(1.0).min_w(0.0))
        .child(action_pill(ui, id("exp-onboarding"), "Launch", false, true));

    col()
        .w_full()
        .child(page_title("Experimental"))
        .child(section_title("Onboarding"))
        .child(card_group().child(row_el))
}
