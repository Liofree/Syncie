//! Farben und Bausteine der Oberfläche (Ben, 05.08.2026).
//!
//! Alles an EINER Stelle: vorher standen Farbwerte als Literale in den
//! Knöpfen verstreut (`Color32::from_rgb(40,120,200)`, `Color32::YELLOW`),
//! und jede neue Ansicht erfand ihre eigenen.
//!
//! Aussehen seit 08.12.2026 (Ben: Vorlage „dunkles Blau, Glas-Karten,
//! Glow"): Nachtblau mit Verlauf und Lichtschein im Hintergrund, Karten
//! halbdurchsichtig mit hellem Rand. Die Statusfarben stehen NIE allein —
//! immer mit Wort daneben.

use egui::Color32;

/// Fenstergrund (oben/unten des Verlaufs), Klapplisten und Menüs.
pub const FLAECHE_0: Color32 = Color32::from_rgb(0x06, 0x0c, 0x1c);
const GRUND_OBEN: Color32 = Color32::from_rgb(0x0b, 0x16, 0x34);
/// Inhaltsbereich rechts: kaum heller als der Grund (vormultipliert).
pub const BUEHNE: Color32 = Color32::from_rgba_premultiplied(0x08, 0x10, 0x24, 0x70);
/// Glas-Karte: Blau, zu ~65 % deckend (vormultipliert).
pub const FLAECHE_1: Color32 = Color32::from_rgba_premultiplied(0x0e, 0x17, 0x2c, 0xa8);
/// Erhöht: Knöpfe, Eingabefelder.
pub const FLAECHE_2: Color32 = Color32::from_rgb(0x15, 0x20, 0x3a);
/// Heller Glasrand (vormultipliert).
pub const LINIE: Color32 = Color32::from_rgba_premultiplied(0x1c, 0x2c, 0x4c, 0x60);

pub const TEXT: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
pub const TEXT_2: Color32 = Color32::from_rgb(0xc8, 0xd2, 0xe6);
pub const TEXT_LEISE: Color32 = Color32::from_rgb(0x84, 0x93, 0xb2);

/// Farbe der Sicherung — Statuspunkt, Knopf, Balken, Fensterzeichen.
pub const SPIEGEL: Color32 = Color32::from_rgb(0x2f, 0x8c, 0xff);

pub const GUT: Color32 = Color32::from_rgb(0x22, 0xc5, 0x5e);
/// Markiert Einweg-Ordner (Ausnahme vom Spiegeln).
pub const WARNUNG: Color32 = Color32::from_rgb(0xfa, 0xb2, 0x19);
pub const KRITISCH: Color32 = Color32::from_rgb(0xe0, 0x4a, 0x4a);

pub const RUNDUNG: u8 = 12;

/// Lichtschein in der Spiegel-Farbe hinter aktiven Flächen.
pub fn schein(staerke: f32) -> egui::Shadow {
    egui::Shadow { offset: [0, 0], blur: 24, spread: 2, color: SPIEGEL.gamma_multiply(staerke) }
}

/// Heller Leuchtrand aktiver Flächen (Vorlage: Kante heller als die Fläche).
pub const LICHT: Color32 = Color32::from_rgb(0x7c, 0xc0, 0xff);

/// Halbfette Schrift für Titel und Knöpfe. `.strong()` macht in egui nur
/// die Farbe heller, nicht die Schrift dicker.
pub fn fett() -> egui::FontFamily {
    egui::FontFamily::Name("fett".into())
}

/// Beim Erzeugen des Fensters setzen (main.rs): set_fonts wirkt erst ab dem
/// naechsten Bild, im ersten waere „fett" sonst unbekannt.
/// Segoe UI wie in der Vorlage (Ben, 08.12.2026), aus dem Windows-Ordner
/// geladen. Fehlt die Datei, bleibt die eingebaute Schrift - die Familie
/// „fett" muss es trotzdem geben, sonst bricht egui beim ersten Text ab.
pub fn schriften(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    let standard = f.families[&egui::FontFamily::Proportional].clone();
    let mut fett_liste = standard.clone();
    let ordner = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    for (name, datei) in [("segoe", "segoeui.ttf"), ("segoe-sb", "seguisb.ttf")] {
        if let Ok(daten) = std::fs::read(format!(r"{ordner}\Fonts\{datei}")) {
            f.font_data.insert(name.into(), std::sync::Arc::new(egui::FontData::from_owned(daten)));
            if name == "segoe" {
                f.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, name.into());
            } else {
                fett_liste.insert(0, name.into());
            }
        }
    }
    f.families.insert(fett(), fett_liste);
    ctx.set_fonts(f);
}

/// Grundeinstellung des Fensters. Einmal beim Start gesetzt.
pub fn anwenden(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    // Die Panels sind durchsichtig - darunter liegt `hintergrund`.
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = FLAECHE_0;
    visuals.window_stroke = egui::Stroke::new(1.0_f32, LINIE);
    visuals.extreme_bg_color = FLAECHE_0;
    visuals.override_text_color = Some(TEXT_2);
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, LINIE);
    for w in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered,
              &mut visuals.widgets.active, &mut visuals.widgets.open] {
        w.corner_radius = egui::CornerRadius::same(8);
    }
    // Feiner Rand: ohne ihn verschwinden Knöpfe auf der Glas-Karte.
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, LINIE);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, SPIEGEL.gamma_multiply(0.6));
    visuals.widgets.inactive.bg_fill = FLAECHE_2;
    visuals.widgets.inactive.weak_bg_fill = FLAECHE_2;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x1d, 0x2c, 0x4e);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x1d, 0x2c, 0x4e);
    visuals.widgets.active.bg_fill = Color32::from_rgb(0x24, 0x36, 0x5e);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0x24, 0x36, 0x5e);
    visuals.selection.bg_fill = SPIEGEL;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, TEXT);
    // Keine Linie links neben eingerueckten Bereichen.
    visuals.indent_has_left_vline = false;
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    // Ben: keine Scrollbalken ausser im Notfall - der Balken schwebt und
    // erscheint nur beim Scrollen oder wenn die Maus darueber ist.
    style.spacing.scroll = egui::style::ScrollStyle {
        dormant_handle_opacity: 0.0,
        dormant_background_opacity: 0.0,
        ..egui::style::ScrollStyle::floating()
    };
    ctx.set_style(style);
}

/// Weicher Lichtfleck: Mitte `farbe`, zum Rand hin durchsichtig.
pub fn glow(p: &egui::Painter, mitte: egui::Pos2, radius: f32, farbe: Color32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(mitte, farbe);
    const N: u32 = 64;
    for i in 0..=N {
        let w = i as f32 / N as f32 * std::f32::consts::TAU;
        m.colored_vertex(mitte + radius * egui::vec2(w.cos(), w.sin()), Color32::TRANSPARENT);
    }
    for i in 1..=N {
        m.add_triangle(0, i, i + 1);
    }
    p.add(m);
}

/// Fenstergrund: Nachtblau-Verlauf mit zwei Lichtscheinen. Jedes Bild
/// auf die Hintergrundebene, unter alle Panels.
pub fn hintergrund(ctx: &egui::Context) {
    let r = ctx.screen_rect();
    let p = ctx.layer_painter(egui::LayerId::background());
    let mut m = egui::Mesh::default();
    for (ecke, farbe) in [(r.left_top(), GRUND_OBEN), (r.right_top(), GRUND_OBEN),
                          (r.right_bottom(), FLAECHE_0), (r.left_bottom(), FLAECHE_0)] {
        m.colored_vertex(ecke, farbe);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(m);
    glow(&p, r.left_bottom() + egui::vec2(20.0, -20.0), 460.0, SPIEGEL.gamma_multiply(0.32));
    glow(&p, r.right_top() + egui::vec2(-60.0, -40.0), 380.0, SPIEGEL.gamma_multiply(0.12));
    glow(&p, r.right_bottom(), 300.0, SPIEGEL.gamma_multiply(0.10));

    // Leuchtende Wellenbögen wie in der Vorlage (Ben, 08.12.2026): unten
    // links steil aus der Ecke, unten rechts flach am Rand, oben rechts
    // schwach. Lage in Anteilen der Fenstergröße, damit sie mitwachsen.
    let (w, h) = (r.width(), r.height());
    let at = |x: f32, y: f32| r.min + egui::vec2(x * w, y * h);
    let boegen: [([egui::Pos2; 4], f32); 6] = [
        ([at(0.0, 0.58), at(0.10, 0.80), at(0.22, 0.95), at(0.42, 1.02)], 1.0),
        ([at(0.0, 0.66), at(0.08, 0.84), at(0.18, 0.96), at(0.34, 1.02)], 0.7),
        ([at(0.0, 0.74), at(0.06, 0.88), at(0.14, 0.97), at(0.26, 1.01)], 0.45),
        ([at(0.30, 1.01), at(0.55, 0.94), at(0.80, 0.90), at(1.0, 0.86)], 0.8),
        ([at(0.45, 1.01), at(0.68, 0.97), at(0.86, 0.94), at(1.0, 0.92)], 0.5),
        ([at(0.55, 0.0), at(0.70, 0.04), at(0.86, 0.06), at(1.0, 0.03)], 0.35),
    ];
    for (punkte, staerke) in boegen {
        // Drei Lagen: breiter Schein, mittlerer Saum, heller Kern.
        for (breite, deckung, farbe) in [(16.0_f32, 0.08, SPIEGEL), (5.0, 0.22, SPIEGEL), (1.6, 0.85, LICHT)] {
            p.add(egui::epaint::CubicBezierShape::from_points_stroke(
                punkte, false, Color32::TRANSPARENT,
                egui::Stroke::new(breite, farbe.gamma_multiply(deckung * staerke))));
        }
    }
}

/// Nummer im leuchtenden Ring (Schritte der Profilseite).
pub fn nummer(ui: &mut egui::Ui, nr: u8) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
    let p = ui.painter();
    glow(p, rect.center(), 24.0, SPIEGEL.gamma_multiply(0.55));
    p.circle(rect.center(), 13.0, FLAECHE_0, egui::Stroke::new(2.0_f32, LICHT));
    p.text(rect.center(), egui::Align2::CENTER_CENTER, nr.to_string(),
           egui::FontId::new(13.0, fett()), TEXT);
}

/// Kleiner Kippschalter-Knopf (Sprache): aktiv blau gefüllt.
pub fn pille(ui: &mut egui::Ui, an: bool, text: &str, breite: f32) -> egui::Response {
    let knopf = egui::Button::new(egui::RichText::new(text).size(13.0).family(fett())
            .color(if an { TEXT } else { TEXT_2 }))
        .fill(if an { SPIEGEL } else { FLAECHE_2 })
        .stroke(egui::Stroke::new(1.0_f32, if an { SPIEGEL } else { LINIE }))
        .corner_radius(9)
        .min_size(egui::vec2(breite, 34.0));
    ui.add(knopf)
}

/// Ordnerzeichen links neben einem Quell-Ordner (rein gezeichnet).
pub fn ordnerzeichen(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
    let p = ui.painter();
    let k = egui::Rect::from_min_size(rect.min + egui::vec2(2.0, 8.0), egui::vec2(30.0, 22.0));
    // Reiter oben links, dann der Körper in zwei Blautönen.
    p.rect_filled(egui::Rect::from_min_size(k.min - egui::vec2(0.0, 3.0), egui::vec2(13.0, 6.0)),
                  2.0, Color32::from_rgb(0x1f, 0x6f, 0xd8));
    p.rect_filled(k, 4.0, Color32::from_rgb(0x1f, 0x6f, 0xd8));
    p.rect_filled(egui::Rect::from_min_max(k.min + egui::vec2(0.0, 5.0), k.max), 4.0, SPIEGEL);
}

/// Kleine Überschrift über einem Abschnitt oder einer Kennzahl.
pub fn kopfzeile(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text.to_uppercase())
            .size(10.5)
            .family(fett())
            .color(TEXT_LEISE),
    );
}

/// Überschrift einer Schritt-Karte: Nummer im Ring, daneben der Titel.
pub fn schritt_kopf(ui: &mut egui::Ui, nr: u8, titel: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        nummer(ui, nr);
        ui.label(egui::RichText::new(titel.to_uppercase()).size(13.0).family(fett()).color(TEXT));
    });
}

/// Rahmen für eine Karte — eine Stelle, damit alle gleich aussehen.
pub fn karte(fuellung: Color32) -> egui::Frame {
    egui::Frame::new()
        .fill(fuellung)
        .stroke(egui::Stroke::new(1.0_f32, LINIE))
        .corner_radius(RUNDUNG)
        .shadow(schein(0.10))
        .inner_margin(egui::Margin::symmetric(16, 14))
}

/// Geteilter Balken: links Spiegel, rechts Archiv.
///
/// Kennzahl: Wert groß, Einheit klein, Beschriftung darüber.
///
/// Titel und Fußzeile werden bei zu wenig Platz GEKÜRZT statt umgebrochen.
/// Ein Umbruch würde die Spalte höher machen als ihre Nachbarn - und genau
/// dieses ungleiche Wachsen ließ die Kennzahlen vorher versetzt stehen.
pub fn kennzahl(ui: &mut egui::Ui, titel: &str, wert: &str, einheit: &str, fuss: Option<(Color32, &str)>) {
    ui.vertical(|ui| {
        ui.add(
            egui::Label::new(
                egui::RichText::new(titel.to_uppercase()).size(10.0).family(fett()).color(TEXT_LEISE),
            )
            .truncate(),
        );
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(egui::RichText::new(wert).size(21.0).family(fett()).color(TEXT));
            if !einheit.is_empty() {
                ui.label(egui::RichText::new(einheit).size(11.0).color(TEXT_LEISE));
            }
        });
        // Immer eine Zeile, auch wenn leer - sonst sind die Spalten
        // unterschiedlich hoch.
        let (farbe, text) = fuss.unwrap_or((TEXT_LEISE, " "));
        ui.add(
            egui::Label::new(egui::RichText::new(text).size(11.0).color(farbe)).truncate(),
        );
    });
}

/// Zeile in der Seitenleiste: Punkt, Text, rechts leise Zusatzangabe.
/// Selbst gezeichnet, damit Auswahl und Hover zur Karte passen und der
/// Text links bündig steht (SelectableLabel zentriert ihn).
pub fn eintrag(ui: &mut egui::Ui, aktiv: bool, text: &str, rechts: &str,
               punkt: Option<Color32>, zeichen: Option<Zeichen>) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 38.0), egui::Sense::click());
    // Fuer Screenreader (und Bedienung per UI-Automation): Name + Zustand.
    resp.widget_info(|| egui::WidgetInfo::selected(
        egui::WidgetType::SelectableLabel, true, aktiv, text));
    let p = ui.painter();
    if aktiv {
        p.add(schein(0.6).as_shape(rect, 10));
        p.rect(rect, 10.0, SPIEGEL, egui::Stroke::new(1.0_f32, LICHT), egui::StrokeKind::Inside);
    } else if resp.hovered() {
        p.rect_filled(rect, 10.0, FLAECHE_2);
    }
    let y = rect.center().y;
    let mut x = rect.left() + 14.0;
    if let Some(z) = zeichen {
        z.malen(p, egui::pos2(x + 8.0, y), if aktiv { TEXT } else { LICHT });
        x += 28.0;
    }
    if let Some(f) = punkt {
        p.circle_filled(egui::pos2(x + 4.0, y), 4.0, f);
        x += 17.0;
    }
    // Pfeil nur am gewaehlten Profil (Vorlage).
    let rechts_x = if aktiv && punkt.is_some() {
        let m = egui::pos2(rect.right() - 14.0, y);
        let s = egui::Stroke::new(1.6_f32, TEXT);
        p.line_segment([m + egui::vec2(-3.0, -5.0), m + egui::vec2(2.0, 0.0)], s);
        p.line_segment([m + egui::vec2(2.0, 0.0), m + egui::vec2(-3.0, 5.0)], s);
        rect.right() - 26.0
    } else {
        rect.right() - 12.0
    };
    // ponytail: lange Namen laufen in die Zusatzangabe, kuerzen falls das stoert
    p.text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, text,
           egui::FontId::proportional(15.5), if aktiv { TEXT } else { TEXT_2 });
    if !rechts.is_empty() {
        p.text(egui::pos2(rechts_x, y), egui::Align2::RIGHT_CENTER, rechts,
               egui::FontId::proportional(12.0), if aktiv { TEXT_2 } else { TEXT_LEISE });
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Gezeichnete Symbole der Seitenleiste (keine Schriftzeichen - die
/// fehlen je nach Schrift).
#[derive(Clone, Copy)]
pub enum Zeichen { Uebersicht, Verlauf }

impl Zeichen {
    fn malen(self, p: &egui::Painter, m: egui::Pos2, farbe: Color32) {
        let s = egui::Stroke::new(1.6_f32, farbe);
        match self {
            // Uhr: Kreis mit Zeiger.
            Zeichen::Uebersicht => {
                p.circle_stroke(m, 7.5, s);
                p.line_segment([m, m + egui::vec2(0.0, -4.5)], s);
                p.line_segment([m, m + egui::vec2(3.5, 2.0)], s);
            }
            // Balken auf einer Grundlinie.
            Zeichen::Verlauf => {
                let b = m.y + 7.0;
                p.line_segment([egui::pos2(m.x - 8.0, b), egui::pos2(m.x + 8.0, b)], s);
                for (dx, h) in [(-5.0, 5.0), (-1.0, 10.0), (3.0, 7.0), (7.0, 12.0)] {
                    p.line_segment([egui::pos2(m.x + dx, b - 1.5), egui::pos2(m.x + dx, b - h)], s);
                }
            }
        }
    }
}

/// Auswahlkachel (Ziel des Profils): Titel und eine leise Zeile darunter.
/// `breite`: die Kacheln teilen sich die Zeile, die Seite rechnet sie aus.
pub fn kachel(ui: &mut egui::Ui, aktiv: bool, titel: &str, unter: &str, breite: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(breite, 68.0), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(
        egui::WidgetType::SelectableLabel, true, aktiv, titel));
    let p = ui.painter();
    let (fuellung, rand) = if aktiv {
        p.add(schein(0.55).as_shape(rect, 12));
        (Color32::from_rgb(0x0d, 0x24, 0x52), LICHT)
    } else if resp.hovered() {
        (FLAECHE_2, LINIE)
    } else {
        (FLAECHE_0, LINIE)
    };
    p.rect(rect, 12.0, fuellung, egui::Stroke::new(if aktiv { 1.5_f32 } else { 1.0 }, rand),
           egui::StrokeKind::Inside);
    let x = rect.left() + 20.0;
    p.text(egui::pos2(x, rect.center().y - 9.0), egui::Align2::LEFT_CENTER, titel,
           egui::FontId::new(16.0, fett()), TEXT);
    p.text(egui::pos2(x, rect.center().y + 12.0), egui::Align2::LEFT_CENTER, unter,
           egui::FontId::proportional(12.0), if aktiv { TEXT_2 } else { TEXT_LEISE });
    if aktiv {
        // Haken im Kreis rechts - gezeichnet, kein Schriftzeichen.
        let m = egui::pos2(rect.right() - 26.0, rect.center().y);
        p.circle_filled(m, 11.0, SPIEGEL);
        let s = egui::Stroke::new(2.0_f32, TEXT);
        p.line_segment([m + egui::vec2(-5.0, 0.0), m + egui::vec2(-1.5, 3.5)], s);
        p.line_segment([m + egui::vec2(-1.5, 3.5), m + egui::vec2(5.0, -3.5)], s);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Schalter „Spiegeln | Einweg" als zwei Knöpfe (Ben, 27.11.2026; Optik
/// 08.12.2026). Liefert die neue Wahl (true = Einweg), wenn ein Knopf
/// angeklickt wurde.
pub fn segment(ui: &mut egui::Ui, einweg: bool) -> Option<bool> {
    let mut wahl = None;
    // Feste Breite und eigene Richtung: in einer right_to_left-Zeile
    // nahm der Bereich sonst die ganze Restbreite ein.
    ui.allocate_ui_with_layout(egui::vec2(196.0, 36.0),
                               egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (wert, text, farbe) in [(false, syncie_core::sprache::t("Spiegeln"), SPIEGEL),
                                    (true, syncie_core::sprache::t("Einweg"), WARNUNG)] {
            let an = einweg == wert;
            let schrift = if !an { TEXT_2 } else if wert { FLAECHE_0 } else { TEXT };
            let knopf = egui::Button::new(egui::RichText::new(text).size(13.0).color(schrift).family(fett()))
                .fill(if an { farbe } else { FLAECHE_2 })
                .stroke(egui::Stroke::new(1.0_f32, if !an { LINIE } else if wert { farbe } else { LICHT }))
                .corner_radius(10)
                .min_size(egui::vec2(94.0, 36.0));
            // Platz fuer den Schein VOR dem Knopf reservieren, sonst liegt er darueber.
            let platz = ui.painter().add(egui::Shape::Noop);
            let antwort = ui.add(knopf);
            if an && !wert {
                ui.painter().set(platz, schein(0.5).as_shape(antwort.rect, 10));
            }
            if antwort.clicked() {
                wahl = Some(wert);
            }
        }
    });
    wahl
}
