//! Profil-Seite (Ben, 27.11.2026): vier Schritte untereinander - Was,
//! Wohin, Wann, gelöschte Dateien. Die Profilauswahl steht links in der
//! Seitenleiste (`profilliste`), nicht mehr in einer eigenen Spalte.
//!
//! Gespeichert wird automatisch, sobald sich das Formular ändert - vorher
//! gab es einen Speichern-Knopf UND ein Schreiben in jedem Bild, was sich
//! widersprach.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use syncie_core::profile::Profile;
use crate::theme;
use syncie_core::sprache::t;

#[derive(Default)]
pub struct SettingsTab {
    profiles: Vec<Profile>,
    selected: Option<usize>,
    form: Profile,
    status: String,
    drive_folders: Vec<(String, String)>,
    drive_auth_rx: Option<mpsc::Receiver<Result<(), String>>>,
    loeschen_fragen: bool,
}

// Ablageort und Laden liegen in syncie-core, damit CLI und GUI dieselbe
// Datei benutzen.
pub use syncie_core::profile::{load_all as load_profiles, profiles_path};

/// "C:\Users\x\Documents\LUNA" -> "Documents\LUNA": der volle Pfad steht im
/// Tooltip, auf dem Chip reichen die letzten zwei Teile.
fn kurz(p: &Path) -> String {
    let teile: Vec<_> = p.components().rev().take(2)
        .map(|c| c.as_os_str().to_string_lossy().trim_end_matches('\\').to_string())
        .collect();
    teile.into_iter().rev().collect::<Vec<_>>().join("\\")
}

/// Karte mit Nummer im Ring und Überschrift (Optik 08.12.2026: Nummer in
/// der Karte, nicht mehr links davor).
fn schritt(ui: &mut egui::Ui, nr: u8, titel: &str, inhalt: impl FnOnce(&mut egui::Ui)) {
    // Breite fest ausrechnen (Kartenrand 2x16 + Linie): aus available_width
    // innerhalb der Karte liefen die Karten rechts hinaus.
    let innen = ui.available_width() - 34.0;
    theme::karte(theme::FLAECHE_1).show(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_width(innen);
            theme::schritt_kopf(ui, nr, titel);
            ui.add_space(8.0);
            inhalt(ui);
        });
    });
    ui.add_space(14.0);
}

/// Einrückung von Unterzeilen: bündig mit dem Ordnernamen neben dem Zeichen.
const NAME_X: f32 = 34.0 + 14.0;

fn leise(text: &str) -> egui::RichText {
    egui::RichText::new(text).size(11.5).color(theme::TEXT_LEISE)
}

impl SettingsTab {
    pub fn load(&mut self) {
        self.profiles = load_profiles();
    }

    fn speichern(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.profiles) {
            let p = profiles_path();
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _ = std::fs::write(&p, json);
        }
    }

    /// Profile in der Seitenleiste. true = ein Profil wurde gewählt oder
    /// angelegt, die App wechselt dann auf diese Seite.
    pub fn profilliste(&mut self, ui: &mut egui::Ui, seite_offen: bool) -> bool {
        let mut gewaehlt = None;
        for (i, p) in self.profiles.iter().enumerate() {
            let (punkt, rechts) = if p.schedule.manual_only {
                (theme::TEXT_LEISE, t("manuell").to_string())
            } else {
                (theme::GUT, format!("{:02}:{:02}", p.schedule.hour, p.schedule.minute))
            };
            let aktiv = seite_offen && self.selected == Some(i);
            if theme::eintrag(ui, aktiv, &p.name, &rechts, Some(punkt), None).clicked() {
                gewaehlt = Some(i);
            }
        }
        if theme::eintrag(ui, false, t("+ Neues Profil"), "", None, None).clicked() {
            self.profiles.push(Profile {
                name: format!("{} {}", t("Profil"), self.profiles.len() + 1), ..Default::default()
            });
            self.speichern();
            gewaehlt = Some(self.profiles.len() - 1);
        }
        match gewaehlt {
            Some(i) => {
                self.selected = Some(i);
                self.form = self.profiles[i].clone();
                self.loeschen_fragen = false;
                true
            }
            None => false,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        if let Some(ref rx) = self.drive_auth_rx {
            if let Ok(result) = rx.try_recv() {
                self.drive_auth_rx = None;
                self.status = match result {
                    Ok(()) => t("Bei Google angemeldet").into(),
                    Err(e) => format!("{}: {e}", t("Fehler")),
                };
            }
        }

        let Some(idx) = self.selected else {
            ui.label(leise(t("Wähle links ein Profil aus oder lege ein neues an.")));
            return;
        };

        self.kopf(ui);
        ui.add_space(14.0);
        self.schritt_was(ui);
        self.schritt_wohin(ui);
        self.schritt_wann(ui);
        schritt(ui, 4, t("Gelöschte Dateien"), |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Slider::new(&mut self.form.retention_months, 1..=12).text(t("Monate")));
            });
            ui.label(leise("In der Quelle gelöschte Dateien bleiben so lange im Papierkorb, \
                            danach sind sie endgültig weg."));
        });
        self.loeschen(ui, idx);

        // Automatisch speichern - nur wenn sich wirklich etwas geändert hat.
        if let Some(i) = self.selected {
            if serde_json::to_string(&self.form).ok() != serde_json::to_string(&self.profiles[i]).ok() {
                self.profiles[i] = self.form.clone();
                self.speichern();
            }
        }
    }

    /// Name als große, direkt bearbeitbare Überschrift; rechts der Status.
    fn kopf(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.form.name)
                .font(egui::FontId::proportional(19.0))
                .text_color(theme::TEXT)
                .frame(false)
                .desired_width(ui.available_width() - 230.0))
                .on_hover_text(t("Name des Profils - zum Ändern hineinklicken"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.status.is_empty() {
                    ui.label(leise(t("automatisch gespeichert")));
                } else {
                    if ui.add(egui::Button::new(leise("×")).frame(false)).clicked() {
                        self.status.clear();
                    }
                    let farbe = if self.status.starts_with(t("Fehler")) { theme::KRITISCH } else { theme::GUT };
                    ui.add(egui::Label::new(
                        egui::RichText::new(&self.status).size(11.5).color(farbe)).truncate());
                }
            });
        });
        let ziel = if self.form.drive_enabled { t("Ziel Google Drive") } else { t("Ziel lokal") };
        ui.label(leise(&format!("{} · {ziel}",
            t("{n} Quell-Ordner").replace("{n}", &self.form.source_paths.len().to_string()))));
    }

    /// Ein Ordner je Zeile: Name, Pfad, rechts der Schalter Spiegeln | Einweg
    /// und ×. Ben, 27.11.2026: als Wort im Chip sah man nicht, dass es ein
    /// Schalter ist.
    fn schritt_was(&mut self, ui: &mut egui::Ui) {
        let quellen = &mut self.form.source_paths;
        let einweg = &mut self.form.einweg;
        let status = &mut self.status;
        schritt(ui, 1, t("Was wird gesichert"), |ui| {
            let mut weg = None;
            let mut umschalten = None;
            let mut unter_weg = None;
            let mut unter_neu = None;
            for (i, sp) in quellen.iter().enumerate() {
                if i > 0 {
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    theme::ordnerzeichen(ui);
                    ui.add_space(NAME_X - 34.0 - ui.spacing().item_spacing.x);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(egui::RichText::new(kurz(sp)).size(15.0).family(theme::fett()).color(theme::TEXT));
                        ui.add(egui::Label::new(egui::RichText::new(sp.display().to_string())
                            .size(12.0).color(theme::TEXT_LEISE)).truncate());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(leise("×")).frame(false))
                            .on_hover_text(t("Ordner entfernen")).clicked()
                        {
                            weg = Some(i);
                        }
                        ui.add_space(6.0);
                        let ist_einweg = einweg.contains(sp);
                        if theme::segment(ui, ist_einweg).is_some_and(|neu| neu != ist_einweg) {
                            umschalten = Some(sp.clone());
                        }
                    });
                });

                // Unterordner als Einweg (Ben, 27.11.2026): der Ordner wird
                // gespiegelt, nur die gewaehlten Unterordner - beliebig viele,
                // beliebig tief - behalten lokal Geloeschtes. Steht der ganze
                // Ordner auf Einweg, ist das schon abgedeckt.
                if einweg.contains(sp) {
                    continue;
                }
                for e in einweg.iter().filter(|e| e.starts_with(sp) && *e != sp) {
                    ui.horizontal(|ui| {
                        ui.add_space(NAME_X);
                        // Gelber Zettel vor jedem Einweg-Unterordner (Vorlage).
                        let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 16.0), egui::Sense::hover());
                        theme::Symbol::Zettel.malen(ui.painter(), r.center(), 14.0, theme::WARNUNG);
                        ui.label(egui::RichText::new(t("Einweg")).size(12.0).family(theme::fett()).color(theme::WARNUNG));
                        let rel = e.strip_prefix(sp).map(|r| r.display().to_string()).unwrap_or_default();
                        ui.label(egui::RichText::new(rel).color(theme::TEXT_2))
                            .on_hover_text(e.display().to_string());
                        if ui.add(egui::Button::new(leise("×")).frame(false))
                            .on_hover_text(t("Unterordner wieder spiegeln")).clicked()
                        {
                            unter_weg = Some(e.clone());
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.add_space(NAME_X);
                    if ui.add(egui::Button::new(
                        egui::RichText::new(t("+ Unterordner als Einweg")).size(12.5).family(theme::fett()).color(theme::WARNUNG))
                        .frame(false))
                        .on_hover_text(t("Ein Unterordner, dessen gelöschte Dateien im Ziel bleiben sollen"))
                        .clicked()
                    {
                        if let Some(p) = rfd::FileDialog::new().set_directory(sp).pick_folder() {
                            if p.starts_with(sp) && p != *sp {
                                unter_neu = Some(p);
                            } else {
                                *status = format!("{}: {}", t("Fehler"), t("{a} liegt nicht unter {b}")
                                    .replace("{a}", &p.display().to_string()).replace("{b}", &sp.display().to_string()));
                            }
                        }
                    }
                });
            }
            if let Some(e) = unter_weg {
                einweg.retain(|x| *x != e);
            }
            if let Some(p) = unter_neu {
                if !einweg.contains(&p) { einweg.push(p); }
            }
            if let Some(i) = weg {
                let p = quellen.remove(i);
                // Mit dem Ordner gehen auch seine Einweg-Unterordner.
                einweg.retain(|e| !e.starts_with(&p));
            }
            if let Some(p) = umschalten {
                if einweg.contains(&p) { einweg.retain(|e| *e != p); } else { einweg.push(p); }
            }

            ui.add_space(8.0);
            let knopf = egui::Button::new(
                egui::RichText::new(t("+ Ordner hinzufügen")).size(14.0).family(theme::fett()).color(theme::SPIEGEL))
                .fill(theme::SPIEGEL.gamma_multiply(0.08))
                .stroke(egui::Stroke::new(1.0_f32, theme::SPIEGEL))
                .corner_radius(10)
                .min_size(egui::vec2(0.0, 36.0));
            if ui.add(knopf).clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                    quellen.push(p);
                }
            }
            ui.add_space(12.0);
            // Legende mit Info-Zeichen links, Text bündig daneben.
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(34.0, 18.0), egui::Sense::hover());
                let m = egui::pos2(r.left() + 9.0, r.center().y);
                ui.painter().circle_stroke(m, 8.0, egui::Stroke::new(1.5_f32, theme::SPIEGEL));
                ui.painter().text(m, egui::Align2::CENTER_CENTER, "i",
                                  egui::FontId::proportional(11.0), theme::SPIEGEL);
                ui.vertical(|ui| {
                    egui::Grid::new("modi").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
                        ui.label(egui::RichText::new(t("Spiegeln")).size(12.5).family(theme::fett()).color(theme::SPIEGEL));
                        ui.label(leise(t("Lokal gelöschte Dateien wandern in den Papierkorb und sind nach der Frist weg.")));
                        ui.end_row();
                        ui.label(egui::RichText::new(t("Einweg")).size(12.5).family(theme::fett()).color(theme::WARNUNG));
                        ui.label(leise(t("Lokal gelöschte Dateien bleiben dauerhaft im Ziel.")));
                        ui.end_row();
                    });
                    ui.add_space(2.0);
                    ui.label(leise(t("Zurück von Einweg auf Spiegeln: beim nächsten Lauf kommt alles, was es lokal nicht mehr gibt, in den Papierkorb.")));
                });
            });
        });
    }

    fn schritt_wohin(&mut self, ui: &mut egui::Ui) {
        let angemeldet = syncie_core::drive_auth::is_authenticated();
        // Die Closure leiht sich Teile von self - deshalb einzeln herausgeholt.
        let form = &mut self.form;
        let status = &mut self.status;
        let ordner = &mut self.drive_folders;
        let auth_rx = &mut self.drive_auth_rx;

        schritt(ui, 2, t("Wohin"), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                let breite = ((ui.available_width() - 16.0) / 2.0).min(300.0);
                let lokal_unter = if form.dest_path.as_os_str().is_empty() {
                    t("Ordner wählen").to_string()
                } else {
                    kurz(&form.dest_path)
                };
                if theme::kachel(ui, !form.drive_enabled, t("Lokal / USB"), &lokal_unter, breite, theme::Symbol::Usb).clicked() {
                    form.drive_enabled = false;
                }
                let drive_unter = if angemeldet { t("angemeldet") } else { t("nicht angemeldet") };
                if theme::kachel(ui, form.drive_enabled, "Google Drive", drive_unter, breite, theme::Symbol::Drive).clicked() {
                    form.drive_enabled = true;
                }
            });
            ui.add_space(12.0);

            if !form.drive_enabled {
                ui.horizontal(|ui| {
                    ui.label(t("Ziel-Ordner:"));
                    let mut dp = form.dest_path.to_string_lossy().to_string();
                    ui.add(egui::TextEdit::singleline(&mut dp).desired_width(ui.available_width() - 90.0));
                    form.dest_path = PathBuf::from(dp);
                    if ui.button(t("Wählen …")).clicked() {
                        if let Some(p) = rfd::FileDialog::new().pick_folder() {
                            form.dest_path = p;
                        }
                    }
                });
                return;
            }

            if angemeldet {
                ui.horizontal(|ui| {
                    ui.label(t("Ordner in Drive:"));
                    if ordner.is_empty() {
                        let text = if form.drive_folder_id.is_empty() { t("keiner gewählt") } else { t("gewählt") };
                        ui.label(egui::RichText::new(text).color(theme::TEXT));
                    } else {
                        egui::ComboBox::from_id_salt("drive_folder")
                            .selected_text(ordner.iter()
                                .find(|(i, _)| *i == form.drive_folder_id)
                                .map(|(_, n)| n.as_str())
                                .unwrap_or(t("— auswählen —")))
                            .show_ui(ui, |ui| {
                                for (id, name) in ordner.iter() {
                                    ui.selectable_value(&mut form.drive_folder_id, id.clone(), name);
                                }
                            });
                    }
                    if ui.button(t("Ordner laden")).clicked() {
                        match syncie_core::dest::drive::list_drive_folders() {
                            Ok(f) => {
                                *status = t("{n} Ordner gefunden").replace("{n}", &f.len().to_string());
                                *ordner = f;
                            }
                            Err(e) => *status = format!("{}: {e}", t("Fehler")),
                        }
                    }
                });
            }

            egui::CollapsingHeader::new(t("Eigene Google-Client-ID"))
                .default_open(!angemeldet)
                .show(ui, |ui| {
                    ui.label(leise(t("Einmalig: console.cloud.google.com → Projekt → Drive API aktivieren → OAuth-Client-ID (Desktop-App).")));
                    egui::Grid::new("client").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                        ui.label("Client-ID");
                        ui.add(egui::TextEdit::singleline(&mut form.drive_client_id).desired_width(320.0));
                        ui.end_row();
                        ui.label("Client-Secret");
                        ui.add(egui::TextEdit::singleline(&mut form.drive_client_secret)
                            .password(true).desired_width(320.0));
                        ui.end_row();
                    });
                    let kann = !form.drive_client_id.is_empty() && auth_rx.is_none();
                    let text = if angemeldet { t("Neu anmelden") } else { t("Mit Google anmelden") };
                    if ui.add_enabled(kann, egui::Button::new(text)).clicked() {
                        let cid = form.drive_client_id.clone();
                        let cs = form.drive_client_secret.clone();
                        let (tx, rx) = mpsc::channel();
                        *auth_rx = Some(rx);
                        std::thread::spawn(move || {
                            let result = syncie_core::drive_auth::start_auth(&cid, &cs)
                                .and_then(|a| syncie_core::drive_auth::save_token(&a, &cid, &cs));
                            let _ = tx.send(result);
                        });
                    }
                });
        });
    }

    fn schritt_wann(&mut self, ui: &mut egui::Ui) {
        let form = &mut self.form;
        let status = &mut self.status;
        schritt(ui, 3, t("Wann"), |ui| {
            let mut geplant = !form.schedule.manual_only;
            ui.checkbox(&mut geplant, t("Nach Zeitplan sichern"));
            form.schedule.manual_only = !geplant;
            if !geplant {
                ui.label(leise(t("Läuft nur, wenn du in der Übersicht auf „Sicherung starten“ klickst.")));
                return;
            }
            ui.horizontal(|ui| {
                let s = &mut form.schedule;
                for (an, tag) in [(&mut s.mon, t("Mo")), (&mut s.tue, t("Di")), (&mut s.wed, t("Mi")),
                                  (&mut s.thu, t("Do")), (&mut s.fri, t("Fr")), (&mut s.sat, t("Sa")),
                                  (&mut s.sun, t("So"))] {
                    if ui.selectable_label(*an, tag).clicked() {
                        *an = !*an;
                    }
                }
                ui.add_space(10.0);
                ui.add(egui::DragValue::new(&mut s.hour).range(0..=23).custom_formatter(|v, _| format!("{v:02}")));
                ui.label(":");
                ui.add(egui::DragValue::new(&mut s.minute).range(0..=59).custom_formatter(|v, _| format!("{v:02}")));
                ui.label(t("Uhr"));
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button(t("In Windows-Aufgabenplanung eintragen")).clicked() {
                    *status = match syncie_core::schedule::register(form) {
                        Ok(msg) => msg,
                        Err(e) => format!("{}: {e}", t("Fehler")),
                    };
                }
                ui.label(leise(t("nach jeder Änderung am Zeitplan")));
            });
        });
    }

    /// Löschen mit Rückfrage - ein Klick allein entfernt kein Profil.
    fn loeschen(&mut self, ui: &mut egui::Ui, idx: usize) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if !self.loeschen_fragen {
                if ui.add(egui::Button::new(egui::RichText::new(t("Profil löschen")).color(theme::KRITISCH))
                    .frame(false)).clicked()
                {
                    self.loeschen_fragen = true;
                }
                return;
            }
            ui.label(egui::RichText::new(t("„{name}“ wirklich löschen?").replace("{name}", &self.form.name)).color(theme::TEXT));
            if ui.add(egui::Button::new(egui::RichText::new(t("Ja, löschen")).color(theme::KRITISCH))
                .stroke(egui::Stroke::new(1.0_f32, theme::KRITISCH))).clicked()
            {
                self.profiles.remove(idx);
                self.speichern();
                self.selected = None;
                self.form = Profile::default();
                self.loeschen_fragen = false;
                self.status = t("Profil gelöscht").into();
            }
            if ui.button(t("Abbrechen")).clicked() {
                self.loeschen_fragen = false;
            }
        });
    }
}
