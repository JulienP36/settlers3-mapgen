mod model;
use crate::{appearance::tr, generation::Generation, relief_view::NATIONS};
use eframe::egui::{self, Ui};
pub(crate) use model::Settings;
use model::{departure_label, geography_label, mirror_label, mode_label, Entry};
use std::{collections::HashSet, path::PathBuf};

enum Edit {
    Save {
        target: Option<String>,
        name: String,
        seed: bool,
    },
    Rename {
        id: String,
        name: String,
    },
    Delete {
        id: String,
        name: String,
    },
    Import {
        filename: String,
        entries: Vec<Entry>,
        renamed: HashSet<String>,
    },
}

pub(crate) struct Configurations {
    path: Option<PathBuf>,
    entries: Vec<Entry>,
    selected: Option<String>,
    active: Option<String>,
    search: String,
    edit: Option<Edit>,
    blocked: bool,
    status: Option<String>,
    error: Option<String>,
}
impl Configurations {
    pub fn load() -> Self {
        let path = model::local_path();
        let result = match &path {
            Some(p) => match std::fs::symlink_metadata(p) {
                Ok(_) => model::read(p),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
                Err(e) => Err(e.to_string()),
            },
            None => Err("Dossier des configurations indisponible.".into()),
        };
        let (entries, error) = match result {
            Ok(entries) => (entries, None),
            Err(error) => (vec![], Some(error)),
        };
        Self {
            path,
            entries,
            selected: None,
            active: None,
            search: String::new(),
            edit: None,
            blocked: error.is_some(),
            status: None,
            error,
        }
    }
    fn commit(&mut self, entries: Vec<Entry>) -> Result<(), String> {
        if self.blocked {
            return Err("Collection locale illisible.".into());
        }
        let path = self.path.as_ref().ok_or("Dossier des configurations indisponible.")?;
        model::write(path, &entries)?;
        self.entries = entries;
        self.error = None;
        Ok(())
    }
    fn entry(&self, id: Option<&str>) -> Option<&Entry> {
        id.and_then(|id| self.entries.iter().find(|entry| entry.id == id))
    }
    pub fn show(&mut self, ui: &mut Ui, generation: &mut Generation) {
        ui.horizontal_wrapped(|ui| {
            ui.heading(tr(ui, "Configurations de génération"));
            if ui
                .add_enabled(
                    !self.blocked && self.edit.is_none() && !generation.busy(),
                    egui::Button::new(tr(ui, "Enregistrer l’actuelle")).fill(ui.visuals().selection.bg_fill),
                )
                .clicked()
            {
                self.edit = Some(Edit::Save {
                    target: None,
                    name: String::new(),
                    seed: false,
                });
                self.error = None;
            }
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if let Some(active) = self.entry(self.active.as_deref()) {
                let saved = active.settings.as_ref().expect("active configuration is loadable");
                let current = generation.configuration(saved.seed.is_some());
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{} {}", tr(ui, "Active :"), active.name));
                    if &current != saved {
                        ui.colored_label(ui.visuals().warn_fg_color, tr(ui, "Modifiée"));
                    } else {
                        ui.weak(tr(ui, "Enregistrée"));
                    }
                });
                let mut changes = Vec::new();
                if current.side != saved.side {
                    changes.push(format!("{} : {} → {}", tr(ui, "Taille"), saved.side, current.side));
                }
                if current.count != saved.count {
                    changes.push(format!("{} : {} → {}", tr(ui, "Joueurs"), saved.count, current.count));
                }
                if current.engine != saved.engine {
                    changes.push(tr(ui, "Mode modifié").to_owned());
                }
                if current.geography != saved.geography {
                    changes.push(tr(ui, "Archétype modifié").to_owned());
                }
                if current.departure != saved.departure {
                    changes.push(tr(ui, "Départs modifiés").to_owned());
                }
                if current.mirror != saved.mirror {
                    changes.push(tr(ui, "Miroir modifié").to_owned());
                }
                if current.nations != saved.nations
                    || current.teams != saved.teams
                    || current.random_team_count != saved.random_team_count
                {
                    changes.push(tr(ui, "Civilisations ou équipes modifiées").to_owned());
                }
                if current.seed != saved.seed {
                    changes.push(tr(ui, "Seed modifié").to_owned());
                }
                if saved.seed.is_none() {
                    changes.push(tr(ui, "Aucun seed mémorisé").to_owned());
                }
                if !changes.is_empty() {
                    ui.small(changes.join(" · "));
                }
            } else {
                ui.weak(tr(ui, "Aucune configuration active"));
            }
        });
        if self.blocked {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr(ui, "Collection locale illisible. Le fichier reste intact."),
            );
        }
        let height = (ui.available_height() - 56.).max(80.);
        egui::ScrollArea::vertical()
            .id_salt("configuration body")
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if let Some(mut edit) = self.edit.take() {
                    let mut accept = false;
                    let mut cancel = false;
                    egui::Frame::group(ui.style()).show(ui, |ui| match &mut edit {
                        Edit::Save { target, name, seed } => {
                            ui.heading(tr(
                                ui,
                                if target.is_some() {
                                    "Remplacer par les réglages actuels"
                                } else {
                                    "Enregistrer les réglages actuels"
                                },
                            ));
                            ui.label(tr(ui, "Nom de la configuration"));
                            ui.add(
                                egui::TextEdit::singleline(name)
                                    .desired_width(f32::INFINITY)
                                    .char_limit(100),
                            );
                            let current = generation.configuration(true);
                            ui.checkbox(
                                seed,
                                format!("{} ({})", tr(ui, "Inclure le seed"), current.seed.unwrap()),
                            );
                            ui.small(tr(ui, "Décoché : la graine en cours sera conservée au chargement."));
                            ui.separator();
                            ui.strong(tr(ui, "Contenu enregistré"));
                            let payload = current.document();
                            ui.label(summary(ui, &payload, payload["archetype"].as_str().unwrap()));
                            ui.label(format!(
                                "{} · {}",
                                tr(ui, departure_label(payload["starts"].as_str().unwrap())),
                                tr(ui, mirror_label(payload["mirror"].as_u64().unwrap()))
                            ));
                            ui.small(tr(ui, "Civilisations et équipes des vingt emplacements."));
                            ui.small(tr(
                                ui,
                                "Les réglages Custom et de relief d’essai seront intégrés après leur portage.",
                            ));
                            if target
                                .as_ref()
                                .and_then(|id| self.entry(Some(id)))
                                .is_some_and(Entry::is_r4)
                            {
                                ui.colored_label(
                                    ui.visuals().warn_fg_color,
                                    tr(
                                        ui,
                                        "Le remplacement substitue les réglages Rust au profil R4 sauvegardé.",
                                    ),
                                );
                            }
                            ui.horizontal(|ui| {
                                cancel = ui.button(tr(ui, "Annuler")).clicked();
                                accept = ui
                                    .add_enabled(
                                        !generation.busy(),
                                        egui::Button::new(tr(
                                            ui,
                                            if target.is_some() { "Remplacer" } else { "Enregistrer" },
                                        ))
                                        .fill(ui.visuals().selection.bg_fill),
                                    )
                                    .clicked();
                            });
                        }
                        Edit::Rename { id: _, name } => {
                            ui.heading(tr(ui, "Renommer la configuration"));
                            ui.add(
                                egui::TextEdit::singleline(name)
                                    .desired_width(f32::INFINITY)
                                    .char_limit(100),
                            );
                            ui.horizontal(|ui| {
                                cancel = ui.button(tr(ui, "Annuler")).clicked();
                                accept = ui.button(tr(ui, "Renommer")).clicked();
                            });
                        }
                        Edit::Delete { id: _, name } => {
                            ui.heading(tr(ui, "Supprimer la configuration"));
                            ui.label(format!("{} « {name} » ?", tr(ui, "Supprimer")));
                            ui.horizontal(|ui| {
                                cancel = ui.button(tr(ui, "Annuler")).clicked();
                                accept = ui.button(tr(ui, "Supprimer")).clicked();
                            });
                        }
                        Edit::Import {
                            filename,
                            entries,
                            renamed,
                        } => {
                            ui.heading(tr(ui, "Importer une collection"));
                            ui.label(&*filename);
                            let ready = entries.iter().filter(|e| e.settings.is_some()).count();
                            ui.small(format!(
                                "{} {} · {} {} · {} {}",
                                entries.len(),
                                tr(ui, "configurations"),
                                ready,
                                tr(ui, "chargeables"),
                                entries.len() - ready,
                                tr(ui, "conservées pour compatibilité")
                            ));
                            egui::ScrollArea::vertical()
                                .id_salt("import preview")
                                .max_height(250.)
                                .show(ui, |ui| {
                                    for e in entries.iter() {
                                        egui::Frame::group(ui.style()).show(ui, |ui| {
                                            ui.strong(&e.name);
                                            if renamed.contains(&e.id) {
                                                ui.small(tr(
                                                    ui,
                                                    "Nom ajusté : configuration du même nom déjà présente",
                                                ));
                                            }
                                            if e.settings.is_none() {
                                                ui.colored_label(
                                                    ui.visuals().warn_fg_color,
                                                    tr(ui, "Paramètres encore indisponibles dans le portage Rust"),
                                                );
                                            } else {
                                                ui.small(summary(ui, &e.payload, &e.geography));
                                            }
                                        });
                                    }
                                });
                            ui.small(tr(ui, "Les réglages importés sont conservés intégralement."));
                            ui.horizontal(|ui| {
                                cancel = ui.button(tr(ui, "Annuler")).clicked();
                                accept = ui.button(format!("{} {}", tr(ui, "Importer"), entries.len())).clicked();
                            });
                        }
                    });
                    if accept {
                        match self.finish_edit(&edit, generation) {
                            Ok(()) => {}
                            Err(error) => {
                                self.error = Some(error);
                                self.edit = Some(edit);
                            }
                        }
                    } else if !cancel {
                        self.edit = Some(edit);
                    } else {
                        self.error = None;
                    }
                }
                if let Some(error) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                if let Some(status) = &self.status {
                    ui.small(status);
                }
                ui.horizontal(|ui| {
                    ui.strong(tr(ui, "Collection locale"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.weak(format!("{} {}", self.entries.len(), tr(ui, "configurations")));
                    });
                });
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text(tr(ui, "Rechercher une configuration…"))
                        .desired_width(f32::INFINITY),
                );
                let search = self.search.to_lowercase();
                let mut load = false;
                egui::ScrollArea::vertical()
                    .id_salt("configurations list")
                    .max_height(162.)
                    .show(ui, |ui| {
                        if self.entries.is_empty() {
                            ui.weak(tr(ui, "Aucune configuration enregistrée."));
                        }
                        for e in self.entries.iter().filter(|e| e.name.to_lowercase().contains(&search)) {
                            let selected = self.selected.as_deref() == Some(e.id.as_str());
                            let active = self.active.as_deref() == Some(e.id.as_str());
                            let color = if selected {
                                ui.visuals().selection.bg_fill
                            } else {
                                ui.visuals().faint_bg_color
                            };
                            let content = egui::Frame::new()
                                .fill(color)
                                .stroke(if selected {
                                    ui.visuals().selection.stroke
                                } else {
                                    ui.visuals().widgets.noninteractive.bg_stroke
                                })
                                .inner_margin(5)
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.spacing_mut().interact_size.y = 18.0;
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.strong(&e.name);
                                        if active {
                                            ui.weak(tr(ui, "Active"));
                                        }
                                        if e.settings.is_none() {
                                            ui.colored_label(ui.visuals().warn_fg_color, tr(ui, "À porter"));
                                        }
                                    });
                                    ui.small(summary(ui, &e.payload, &e.geography));
                                });
                            let response =
                                ui.interact(content.response.rect, ui.id().with(&e.id), egui::Sense::click());
                            if response.clicked() || response.double_clicked() {
                                self.selected = Some(e.id.clone());
                                load = response.double_clicked();
                            }
                        }
                    });
                let editing = self.edit.is_some();
                let selected = self.entry(self.selected.as_deref());
                let loaded = selected.and_then(|e| e.settings.as_ref()).is_some();
                let mut action = None;
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            !editing && loaded && !generation.busy(),
                            egui::Button::new(tr(ui, "Charger")).fill(ui.visuals().selection.bg_fill),
                        )
                        .clicked()
                    {
                        load = true;
                    }
                    if ui
                        .add_enabled(
                            !editing && !self.blocked && !generation.busy() && selected.is_some(),
                            egui::Button::new(tr(ui, "Remplacer…")),
                        )
                        .clicked()
                    {
                        action = Some(0);
                    }
                    if ui
                        .add_enabled(
                            !editing && !self.blocked && selected.is_some(),
                            egui::Button::new(tr(ui, "Renommer…")),
                        )
                        .clicked()
                    {
                        action = Some(1);
                    }
                    if ui
                        .add_enabled(
                            !editing && !self.blocked && selected.is_some(),
                            egui::Button::new(tr(ui, "Supprimer…")),
                        )
                        .clicked()
                    {
                        action = Some(2);
                    }
                });
                if let Some(e) = selected {
                    egui::Frame::group(ui.style()).show(ui, |ui| details(ui, e));
                    if let Some(action) = action {
                        self.edit = Some(match action {
                            0 => Edit::Save {
                                target: Some(e.id.clone()),
                                name: e.name.clone(),
                                seed: e.payload.get("seed").is_some(),
                            },
                            1 => Edit::Rename {
                                id: e.id.clone(),
                                name: e.name.clone(),
                            },
                            _ => Edit::Delete {
                                id: e.id.clone(),
                                name: e.name.clone(),
                            },
                        });
                        self.error = None;
                    }
                }
                if load && !editing && !generation.busy() {
                    if let Some(e) = self.entry(self.selected.as_deref()) {
                        if let Some(settings) = &e.settings {
                            generation.apply_configuration(settings);
                            self.active = Some(e.id.clone());
                            self.status = Some(tr(ui, "Configuration chargée.").to_owned());
                            self.error = None;
                        }
                    }
                }
            });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !self.blocked && self.edit.is_none(),
                    egui::Button::new(tr(ui, "Importer une collection…")),
                )
                .clicked()
            {
                self.error = None;
                match crate::file_dialog::open_collection() {
                    Ok(Some(path)) => match model::read(&path) {
                        Ok(incoming) => {
                            let names = incoming.iter().map(|e| e.name.clone()).collect::<Vec<_>>();
                            let entries = model::merge(&self.entries, incoming);
                            let renamed = entries
                                .iter()
                                .zip(names)
                                .filter_map(|(e, n)| (e.name != n).then_some(e.id.clone()))
                                .collect();
                            self.edit = Some(Edit::Import {
                                filename: path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                                entries,
                                renamed,
                            });
                        }
                        Err(e) => self.error = Some(e),
                    },
                    Ok(None) => {}
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
            if ui
                .add_enabled(
                    !self.entries.is_empty(),
                    egui::Button::new(tr(ui, "Exporter la collection…")),
                )
                .clicked()
            {
                match crate::file_dialog::save_collection() {
                    Ok(Some(path)) => match model::write(&path, &self.entries) {
                        Ok(()) => {
                            self.status = Some(tr(ui, "Collection exportée.").to_owned());
                            self.error = None;
                        }
                        Err(e) => self.error = Some(e),
                    },
                    Ok(None) => {}
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
        });
    }
    fn finish_edit(&mut self, edit: &Edit, generation: &Generation) -> Result<(), String> {
        let mut entries = self.entries.clone();
        match edit {
            Edit::Save { target, name, seed } => {
                let name = model::valid_name(name)?;
                if model::name_exists(&entries, &name, target.as_deref()) {
                    return Err("Ce nom existe déjà.".into());
                }
                let mut entry = Entry::new_native(name, generation.configuration(*seed))?;
                if entry.settings.is_none() {
                    return Err("Combinaison de génération indisponible.".into());
                }
                if let Some(target) = target {
                    entry.id = target.clone();
                    let original = entries
                        .iter_mut()
                        .find(|e| &e.id == target)
                        .ok_or("Configuration introuvable.")?;
                    *original = entry.clone();
                } else {
                    entries.push(entry.clone());
                }
                self.commit(entries)?;
                self.selected = Some(entry.id.clone());
                self.active = Some(entry.id);
            }
            Edit::Rename { id, name } => {
                let name = model::valid_name(name)?;
                if model::name_exists(&entries, &name, Some(id)) {
                    return Err("Ce nom existe déjà.".into());
                }
                entries
                    .iter_mut()
                    .find(|e| &e.id == id)
                    .ok_or("Configuration introuvable.")?
                    .name = name;
                self.commit(entries)?;
            }
            Edit::Delete { id, .. } => {
                entries.retain(|e| &e.id != id);
                self.commit(entries)?;
                if self.active.as_ref() == Some(id) {
                    self.active = None;
                }
                if self.selected.as_ref() == Some(id) {
                    self.selected = None;
                }
            }
            Edit::Import { entries: incoming, .. } => {
                entries.extend(incoming.iter().cloned());
                self.commit(entries)?;
                if let Some(first) = incoming.first() {
                    self.selected = Some(first.id.clone());
                    self.search.clear();
                }
            }
        }
        self.status = None;
        Ok(())
    }
}
fn summary(ui: &Ui, v: &serde_json::Value, geography: &str) -> String {
    format!(
        "{} / {} · {} × {} · {} {}",
        tr(ui, mode_label(v["mode"].as_str().unwrap())),
        tr(ui, geography_label(geography)),
        v["size"],
        v["size"],
        v["players"],
        tr(ui, "joueurs")
    )
}
fn details(ui: &mut Ui, e: &Entry) {
    ui.set_min_width(ui.available_width());
    ui.spacing_mut().interact_size.y = 19.0;
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.strong(&e.name);
    let v = &e.payload;
    ui.label(summary(ui, v, &e.geography));
    egui::Grid::new("configuration details").num_columns(2).show(ui, |ui| {
        ui.weak(tr(ui, "Départs"));
        ui.label(tr(ui, departure_label(v["starts"].as_str().unwrap())));
        ui.end_row();
        ui.weak(tr(ui, "Miroir"));
        ui.label(tr(ui, mirror_label(v["mirror"].as_u64().unwrap())));
        ui.end_row();
        ui.weak(tr(ui, "Seed"));
        if let Some(seed) = v.get("seed") {
            ui.label(seed.to_string());
        } else {
            ui.label(tr(ui, "Conserver le seed actuel"));
        }
        ui.end_row();
        ui.weak(tr(ui, "Nombre d’équipes"));
        ui.label(v["random_team_count"].to_string());
        ui.end_row();
        ui.weak(tr(ui, "Origine"));
        ui.label(if e.is_r4() { "R4 (Python)" } else { "Rust" });
        ui.end_row();
    });
    let count = v["players"].as_u64().unwrap() as usize;
    let nations = v["nations"].as_array().unwrap();
    let teams = v["teams"].as_array().unwrap();
    let random = teams[..count].iter().filter(|x| x.as_i64() == Some(-1)).count();
    ui.small(format!(
        "{} / {} {}",
        random,
        count,
        tr(ui, "joueurs en équipe aléatoire")
    ));
    ui.collapsing(tr(ui, "Civilisations et équipes"), |ui| {
        egui::Grid::new("configuration players").show(ui, |ui| {
            for i in 0..count {
                let nation = nations[i].as_u64().unwrap() as u8;
                ui.label(format!("J{}", i + 1));
                ui.label(tr(ui, NATIONS.iter().find(|(n, _)| *n == nation).unwrap().1));
                ui.label(match teams[i].as_i64().unwrap() {
                    -1 => "?".into(),
                    0 => "—".into(),
                    n => n.to_string(),
                });
                ui.end_row();
            }
        });
    });
    if e.settings.is_none() {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            tr(ui, "Paramètres encore indisponibles dans le portage Rust"),
        );
        ui.small(tr(ui, "Le profil d’origine reste intégralement exportable."));
    } else {
        ui.small(tr(
            ui,
            "Charger applique les réglages. Générer reste une action distincte.",
        ));
    }
}
