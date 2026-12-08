use crate::dashboard::DashboardTab;
use crate::settings::SettingsTab;
use crate::verlauf::VerlaufTab;
use crate::theme;
use syncie_core::sprache::{self, t, Sprache};

pub struct App {
    tab: Tab,
    dashboard: DashboardTab,
    settings: SettingsTab,
    verlauf: VerlaufTab,
    /// Das Aussehen wird EINMAL gesetzt, nicht in jedem Bild neu.
    /// set_visuals in update() baute den Stil 60-mal je Sekunde neu auf.
    stil_gesetzt: bool,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab { Dashboard, Settings, Verlauf, Ueber }

impl Default for App {
    fn default() -> Self {
        let mut app = Self {
            tab: Tab::Dashboard,
            dashboard: DashboardTab::default(),
            settings: SettingsTab::default(),
            verlauf: VerlaufTab::default(),
            stil_gesetzt: false,
        };
        app.settings.load();
        app
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.stil_gesetzt {
            theme::anwenden(ctx);
            self.stil_gesetzt = true;
        }

        theme::hintergrund(ctx);

        // Ben, 27.11.2026: Die Auswahl steht links - Navigation und Profile
        // in einer Seitenleiste, rechts nur der Inhalt. Seit 08.12.2026 ohne
        // eigene Fläche direkt auf dem Hintergrund (Ben: links kachellos, nur
        // rechts Kacheln).
        egui::SidePanel::left("seite")
            .exact_width(232.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 0, top: 12, bottom: 12 }))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(4, 18))
                    .show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.horizontal(|ui| {
                            ui.add_space(6.0);
                            ui.spacing_mut().item_spacing.x = 12.0;
                            // Markenzeichen: leuchtender Ring in der Spiegel-Farbe.
                            let (rect, _) = ui.allocate_exact_size(
                                egui::vec2(34.0, 34.0), egui::Sense::hover());
                            let p = ui.painter();
                            theme::glow(p, rect.center(), 26.0, theme::SPIEGEL.gamma_multiply(0.45));
                            p.circle_filled(rect.center(), 15.0, theme::FLAECHE_0);
                            p.circle_stroke(rect.center(), 12.0, egui::Stroke::new(4.0_f32, theme::SPIEGEL));
                            ui.label(
                                egui::RichText::new("Syncie").size(22.0).family(theme::fett()).color(theme::TEXT));
                        });
                        ui.add_space(22.0);

                        if theme::eintrag(ui, self.tab == Tab::Dashboard, t("Übersicht"), "", None, Some(theme::Zeichen::Uebersicht)).clicked() {
                            self.tab = Tab::Dashboard;
                        }
                        if theme::eintrag(ui, self.tab == Tab::Verlauf, t("Verlauf"), "", None, Some(theme::Zeichen::Verlauf)).clicked() {
                            self.tab = Tab::Verlauf;
                        }
                        ui.add_space(22.0);
                        ui.horizontal(|ui| { ui.add_space(14.0); theme::kopfzeile(ui, t("Profile")); });
                        ui.add_space(4.0);
                        if self.settings.profilliste(ui, self.tab == Tab::Settings) {
                            self.tab = Tab::Settings;
                        }

                        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                            let rechts = concat!("v", env!("CARGO_PKG_VERSION"));
                            if theme::eintrag(ui, self.tab == Tab::Ueber, t("Über Syncie"), rechts, None, None).clicked() {
                                self.tab = Tab::Ueber;
                            }
                            ui.add_space(10.0);
                            // Spendenknopf auf jeder Seite (Ben, 27.11.2026). Ohne
                            // Link grau und ohne Wirkung - der Link kommt in ueber.rs.
                            let url = crate::ueber::SPENDE_URL;
                            let knopf = egui::Button::new(
                                egui::RichText::new(format!("☕  {}", t("Kaffee spendieren"))).size(14.5).family(theme::fett())
                                    .color(if url.is_empty() { theme::TEXT_LEISE } else { theme::FLAECHE_0 }))
                                .fill(if url.is_empty() { theme::FLAECHE_2 } else { theme::WARNUNG })
                                .corner_radius(theme::RUNDUNG)
                                .min_size(egui::vec2(ui.available_width(), 42.0));
                            // Relief unter dem Knopf, Herz rechts darauf (Vorlage).
                            let platz = ui.painter().add(egui::Shape::Noop);
                            let antwort = ui.add_enabled(!url.is_empty(), knopf.fill(egui::Color32::TRANSPARENT))
                                .on_disabled_hover_text(t("Spendenlink folgt"));
                            if !url.is_empty() {
                                ui.painter().set(platz, theme::relief(antwort.rect, theme::RUNDUNG, theme::WARNUNG));
                                theme::Symbol::Herz.malen(ui.painter(),
                                    egui::pos2(antwort.rect.right() - 22.0, antwort.rect.center().y), 16.0, theme::FLAECHE_0);
                            }
                            if antwort.clicked()
                            {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                            }
                            ui.add_space(10.0);
                            // Sprache (Ben, 27.11.2026): DE / EN / ES, gilt sofort.
                            // Feste Hoehe: ui.horizontal war in bottom_up niedriger als
                            // die Knoepfe, die Zeile lag dann am Spendenknopf an.
                            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 34.0),
                                egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                let jetzt = sprache::aktiv();
                                for (s, kurz) in [(Sprache::De, "DE"), (Sprache::En, "EN"), (Sprache::Es, "ES")] {
                                    if theme::pille(ui, jetzt == s, kurz, 46.0).clicked() && jetzt != s {
                                        sprache::waehlen(s);
                                    }
                                }
                            });
                        });
                    });
            });

        egui::CentralPanel::default()
            .frame(
                // Inhaltsbereich als leicht hellere Fläche mit runder Ecke oben
                // links, wie in der Vorlage; darauf liegen die Karten.
                egui::Frame::new()
                    .fill(theme::BUEHNE)
                    .corner_radius(egui::CornerRadius { nw: 22, ne: 0, sw: 0, se: 0 })
                    .outer_margin(egui::Margin { left: 0, right: 0, top: 10, bottom: 0 })
                    .inner_margin(egui::Margin::symmetric(22, 18)),
            )
            .show(ctx, |ui| {
                // Breite VOR der ScrollArea festhalten: sonst merkt sie sich
                // eine einmal zu breite Zeile und alle Karten laufen rechts raus.
                let breite = ui.available_width();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.set_max_width(breite);
                    match self.tab {
                        Tab::Dashboard => self.dashboard.show(ui),
                        Tab::Settings => self.settings.show(ui),
                        Tab::Verlauf => self.verlauf.show(ui),
                        Tab::Ueber => crate::ueber::show(ui),
                    }
                });
            });
    }
}
