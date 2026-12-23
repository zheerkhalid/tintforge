//! Review changes, History, Profiles, and Settings and tools.

use super::app::{App, Dialog, Page};
use super::preview::{self, Pics};
use super::theme::{self, pal, semibold, Icon};
use super::widgets;
use crate::engine::{self, Change};
use crate::model::{show_snap, takes_effect, Refresh};
use crate::prefs::ThemeChoice;
use eframe::egui::{self, vec2, Align, Frame, Layout, Margin, RichText, Sense, Stroke, Ui};

pub fn review(app: &mut App, ui: &mut Ui) {
    let p = pal(ui);
    let n = app.staged.len();
    if n == 0 {
        widgets::page_header(ui, "Review changes", "Nothing is staged.", |_| {});
        widgets::empty_state(ui, Icon::REVIEW, "No changes waiting", "Pick a new value on any option card. It waits here until you apply it, so you can look at everything first.");
        return;
    }
    let all: Vec<&Change> = app.plans.values().filter_map(|r| r.as_ref().ok()).flatten().collect();
    let values = all.len();
    let admin = engine::admin_count(&all.iter().map(|c| (*c).clone()).collect::<Vec<_>>());
    let ids: Vec<String> = app.catalog.iter().filter(|s| app.staged.contains_key(s.id)).map(|s| s.id.to_string()).collect();
    let explorer = ids.iter().filter(|id| app.setting(id).is_some_and(|s| s.refresh.contains(&Refresh::Explorer))).count();
    let signout = ids.iter().filter(|id| app.setting(id).is_some_and(|s| s.refresh.contains(&Refresh::SignOut))).count();
    let mut apply = false;
    widgets::page_header(ui, &format!("Review {n} change{}", if n == 1 { "" } else { "s" }), &format!("{values} value{} will be written. Nothing has changed yet.", if values == 1 { "" } else { "s" }), |ui| {
        let label = Icon::CHECK.with(&format!("Apply {n} change{}", if n == 1 { "" } else { "s" }));
        let r = widgets::primary_button(ui, &label, !app.demo && values > 0);
        let r = if app.demo { r.on_disabled_hover_text("Demo: nothing is changed on this PC") } else { r };
        if r.clicked() {
            apply = true;
        }
        if widgets::button(ui, "Discard all").clicked() {
            app.staged.clear();
            app.replan();
        }
    });
    ui.horizontal_wrapped(|ui| {
        widgets::badge(ui, &format!("{n} option{}", if n == 1 { "" } else { "s" }), p.accent);
        if explorer > 0 {
            widgets::badge(ui, &format!("{explorer} after an Explorer restart"), p.info);
        }
        if signout > 0 {
            widgets::badge(ui, &format!("{signout} after signing out"), p.info);
        }
        if admin > 0 {
            widgets::badge(ui, &format!("{admin} need administrator rights"), if app.sys.is_admin() { p.ok } else { p.danger });
        }
    });
    ui.add_space(6.0);
    widgets::note(ui, Icon::SHIELD, p.ok, "Before anything is written, TintForge reads and saves every current value. Each change can then be undone on its own in History, or all at once with \"Restore everything I changed\".");
    if admin > 0 && !app.sys.is_admin() {
        ui.add_space(4.0);
        widgets::note(ui, Icon::WARNING, p.warn, "Some changes are sign-in screen policies for every account and need administrator rights. They will fail unless you restart TintForge as administrator (Settings and tools). The other changes work without it.");
    }
    ui.add_space(8.0);
    let mut remove = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for id in &ids {
            let Some(s) = app.setting(id).cloned() else { continue };
            let key = app.staged.get(id).cloned().unwrap_or_default();
            let from = app.current.get(s.id).map(|c| c.label.clone()).unwrap_or_default();
            let to = engine::label_for(&s, &key);
            let plan = app.plans.get(id).cloned();
            widgets::card(ui, |ui| {
                ui.horizontal_top(|ui| {
                    // After preview.
                    let size = vec2(176.0, 110.0);
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    let m = app.mock_staged();
                    let wp = app.picture(ui.ctx(), m.k("desktop.wallpaper"));
                    let lk = app.picture(ui.ctx(), m.k("lock.picture"));
                    preview::draw(ui.painter(), rect, s.scene, &m, &Pics { wallpaper: wp.as_ref(), lock: lk.as_ref() }, s.id);
                    ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0_f32, p.border), egui::StrokeKind::Outside);
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(s.title).font(semibold(15.0)));
                            widgets::tag(ui, s.category.title());
                            if s.risk != crate::model::Risk::Low {
                                widgets::badge(ui, s.risk.label(), p.warn);
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&from).color(p.muted));
                            ui.label(RichText::new("→").color(p.faint));
                            ui.label(RichText::new(&to).font(semibold(14.0)).color(p.text));
                            ui.label(RichText::new(format!("· {}", takes_effect(&s.refresh))).size(12.0).color(p.faint));
                        });
                        match &plan {
                            Some(Ok(changes)) if !changes.is_empty() => {
                                Frame::new().fill(p.hover).corner_radius(8).inner_margin(Margin::same(8)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    for c in changes {
                                        ui.label(RichText::new(c.target.describe()).monospace().size(11.5).color(p.muted));
                                        ui.label(RichText::new(format!("  − {}", show_snap(&c.before))).monospace().size(11.5).color(p.danger));
                                        ui.label(RichText::new(format!("  + {}", show_snap(&c.after))).monospace().size(11.5).color(p.ok));
                                    }
                                });
                            }
                            Some(Ok(_)) => {
                                ui.label(RichText::new("Already set that way; nothing will be written.").color(p.muted));
                            }
                            Some(Err(e)) => {
                                ui.label(RichText::new(e).color(p.danger));
                            }
                            None => {}
                        }
                        if !s.note.is_empty() {
                            ui.label(RichText::new(s.note).size(12.0).color(p.warn));
                        }
                        ui.horizontal(|ui| {
                            if ui.small_button("Remove from this list").clicked() {
                                remove = Some(id.clone());
                            }
                            if ui.small_button("Show the option").clicked() {
                                app.selected = Some(s.id);
                                app.page = Page::Cat(s.category);
                            }
                        });
                    });
                });
            });
            ui.add_space(8.0);
        }
        ui.add_space(30.0);
    });
    if let Some(id) = remove {
        app.unstage(&id);
    }
    if apply {
        app.apply_staged(ui.ctx());
    }
}

pub fn history(app: &mut App, ui: &mut Ui) {
    let p = pal(ui);
    let active = app.journal.latest_active().len();
    widgets::page_header(ui, "History", "Everything TintForge changed, with the value it replaced. Undo one change, one apply, or everything.", |ui| {
        let r = widgets::primary_button(ui, &Icon::UNDO.with("Restore everything I changed"), active > 0 && !app.demo);
        let r = if app.demo { r.on_disabled_hover_text("Demo: nothing is changed on this PC") } else { r };
        if r.clicked() {
            app.dialog = Some(Dialog::RestoreAll);
        }
    });
    if app.journal.batches.is_empty() {
        widgets::empty_state(ui, Icon::HISTORY, "Nothing changed yet", "When you apply changes, each one shows up here with the value it replaced.");
        return;
    }
    let mut undo: Option<(Vec<u64>, &'static str)> = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for b in app.journal.batches.iter().rev() {
            let entries = app.journal.entries_of_batch(b.id);
            let open: Vec<u64> = app.journal.ids_of_batch(b.id);
            widgets::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&b.label).font(semibold(15.0)));
                    ui.label(RichText::new(crate::winapi::local_time_text(b.time)).color(p.faint));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if open.is_empty() {
                            widgets::badge(ui, "Undone", p.faint);
                        } else if ui.add_enabled(!app.demo, egui::Button::new(Icon::UNDO.with("Undo this apply")).corner_radius(8)).clicked() {
                            undo = Some((open.clone(), "undone"));
                        }
                    });
                });
                ui.add_space(4.0);
                // One row per option in this batch.
                let mut seen: Vec<&str> = Vec::new();
                for e in &entries {
                    if seen.contains(&e.setting.as_str()) {
                        continue;
                    }
                    seen.push(&e.setting);
                    let group: Vec<_> = entries.iter().filter(|x| x.setting == e.setting).collect();
                    let done = group.iter().all(|x| x.undone);
                    ui.horizontal(|ui| {
                        let title = RichText::new(&e.title).color(if done { p.faint } else { p.text });
                        ui.label(if done { title.strikethrough() } else { title });
                        if !e.from.is_empty() || !e.to.is_empty() {
                            ui.label(RichText::new(format!("{}  →  {}", e.from, e.to)).color(p.muted));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if done {
                                ui.label(RichText::new("undone").size(12.0).color(p.faint));
                            } else if ui.add_enabled(!app.demo, egui::Button::new(Icon::UNDO.with("Undo")).small()).on_hover_text("Put back the value it replaced").clicked() {
                                let ids = app.journal.ids_of_setting_in_batch(b.id, &e.setting);
                                undo = Some((ids, "undone"));
                            }
                        });
                    });
                    egui::CollapsingHeader::new(RichText::new(format!("{} value{}", group.len(), if group.len() == 1 { "" } else { "s" })).size(12.0).color(p.faint)).id_salt(("h", b.id, e.id)).show(ui, |ui| {
                        for x in &group {
                            ui.label(RichText::new(x.target.describe()).monospace().size(11.5).color(p.muted));
                            ui.label(RichText::new(format!("  was {}   set to {}", show_snap(&x.before), show_snap(&x.after))).monospace().size(11.5));
                        }
                    });
                }
            });
            ui.add_space(8.0);
        }
        ui.add_space(30.0);
    });
    if let Some((ids, what)) = undo {
        app.undo_ids(ui.ctx(), &ids, what);
    }
}

pub fn profiles(app: &mut App, ui: &mut Ui) {
    let p = pal(ui);
    widgets::page_header(ui, "Profiles", "Starting points, and your own look saved to a file. Loading a profile only stages its changes for review.", |_| {});
    let mut presets = crate::profile::presets();
    presets.push(crate::profile::windows_defaults(&app.catalog, app.build));
    let mut stage: Option<crate::profile::Profile> = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        widgets::section(ui, "Built-in");
        for pr in &presets {
            let (changes, _) = engine::plan_many(app.sys.as_ref(), &app.catalog, &pr.wanted());
            let options: std::collections::BTreeSet<&str> = changes.iter().map(|c| c.setting.as_str()).collect();
            widgets::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width(ui.available_width() - 220.0);
                        ui.label(RichText::new(&pr.name).font(semibold(15.5)));
                        ui.label(RichText::new(&pr.description).color(p.muted));
                        let names: Vec<&str> = options.iter().filter_map(|id| app.setting(id).map(|s| s.title)).collect();
                        let text = if names.is_empty() { "Already in place on this PC.".to_string() } else { format!("Changes here: {}", names.join(", ")) };
                        ui.add(egui::Label::new(RichText::new(text).size(12.0).color(p.faint)).wrap());
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let n = options.len();
                        if widgets::primary_button(ui, &format!("Stage {n} change{}", if n == 1 { "" } else { "s" }), n > 0).clicked() {
                            stage = Some(pr.clone());
                        }
                    });
                });
            });
            ui.add_space(8.0);
        }
        ui.add_space(6.0);
        widgets::section(ui, "Your own");
        widgets::card(ui, |ui| {
            widgets::setting_row(ui, "Save my look to a file", "Every option as it is now, in a small JSON file you can keep or load on another PC. Pictures are left out unless you tick the box.", |ui| {
                let r = widgets::button_enabled(ui, &Icon::EXPORT.with("Save…"), !app.demo).on_disabled_hover_text("Demo: no files are written");
                if r.clicked() {
                    let include = ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new("export-pics")).unwrap_or(false));
                    if let Some(path) = rfd::FileDialog::new().set_title("Save the profile").set_file_name("My look.tintforge.json").add_filter("TintForge profile", &["json"]).save_file() {
                        let prof = crate::profile::export(app.sys.as_ref(), &app.catalog, "My look", include);
                        match crate::paths::write_atomic(&path, prof.to_json().as_bytes()) {
                            Ok(()) => app.toast(ui.ctx(), format!("Saved {} options.", prof.options.len()), false),
                            Err(e) => app.toast(ui.ctx(), format!("Could not save: {e}"), true),
                        }
                    }
                }
                let mut include = ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new("export-pics")).unwrap_or(false));
                if ui.checkbox(&mut include, "Include pictures").changed() {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("export-pics"), include));
                }
            });
            ui.separator();
            widgets::setting_row(ui, "Load a profile", "Stages the profile's changes for review. Options this version of Windows does not have are skipped and listed.", |ui| {
                if widgets::button(ui, &Icon::IMPORT.with("Load…")).clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_title("Load a profile").add_filter("TintForge profile", &["json"]).pick_file() {
                        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| crate::profile::Profile::from_json(&t)) {
                            Ok(pr) => stage = Some(pr),
                            Err(e) => app.toast(ui.ctx(), e, true),
                        }
                    }
                }
            });
        });
        ui.add_space(30.0);
    });
    if let Some(pr) = stage {
        let mut skipped = Vec::new();
        let mut n = 0;
        for (id, key) in pr.wanted() {
            let Some(s) = app.setting(&id).cloned() else {
                skipped.push(format!("{id}: not known to this TintForge"));
                continue;
            };
            match engine::plan(app.sys.as_ref(), &s, &key) {
                Ok(c) if c.is_empty() => {}
                Ok(_) => {
                    app.staged.insert(id, key);
                    n += 1;
                }
                Err(e) => skipped.push(format!("{}: {e}", s.title)),
            }
        }
        app.replan();
        if !skipped.is_empty() {
            app.dialog = Some(Dialog::Message { title: format!("{n} change{} staged; {} skipped", if n == 1 { "" } else { "s" }, skipped.len()), text: skipped.join("\n") });
        }
        if n > 0 {
            app.page = Page::Review;
        } else if skipped.is_empty() {
            app.toast(ui.ctx(), "Everything in this profile is already in place.", false);
        }
    }
}

pub fn settings(app: &mut App, ui: &mut Ui) {
    let p = pal(ui);
    widgets::page_header(ui, "Settings and tools", "TintForge's own look, and a few tools.", |_| {});
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        widgets::card(ui, |ui| {
            widgets::section(ui, "TintForge's look");
            widgets::setting_row(ui, "Theme", if theme::high_contrast() { "Windows High Contrast is on, so TintForge uses its colours." } else { "Follow Windows, or always light or dark." }, |ui| {
                for (c, l) in [(ThemeChoice::Dark, "Dark"), (ThemeChoice::Light, "Light"), (ThemeChoice::System, "Follow Windows")] {
                    if ui.selectable_label(app.prefs.theme == c, l).clicked() {
                        app.prefs.theme = c;
                        theme::apply_choice(ui.ctx(), c);
                        app.save_prefs();
                    }
                }
            });
            widgets::setting_row(ui, "Small previews on every card", "Turn off to make the list shorter; the big preview on the right stays.", |ui| {
                if ui.checkbox(&mut app.prefs.card_previews, "").changed() {
                    app.save_prefs();
                }
            });
        });
        ui.add_space(10.0);
        widgets::card(ui, |ui| {
            widgets::section(ui, "Tools");
            widgets::setting_row(ui, "Restart Explorer", "Makes taskbar, Start, desktop and context menu changes show. Open File Explorer windows close.", |ui| {
                if widgets::button_enabled(ui, &Icon::RESTART.with("Restart Explorer"), !app.demo && !app.sandboxed).clicked() {
                    app.dialog = Some(Dialog::RestartExplorer);
                }
            });
            widgets::setting_row(ui, "Refresh the icon cache", "When icons show blank or old pictures. Runs Windows' own ie4uinit.exe -show; nothing is deleted.", |ui| {
                if widgets::button_enabled(ui, &Icon::REFRESH.with("Refresh icons"), !app.demo && !app.sandboxed).clicked() {
                    match crate::winapi::rebuild_icon_cache() {
                        Ok(()) => app.toast(ui.ctx(), "Windows was asked to refresh its icons.", false),
                        Err(e) => app.toast(ui.ctx(), e, true),
                    }
                }
            });
            let admin = app.sys.is_admin();
            widgets::setting_row(ui, "Administrator rights", if admin { "TintForge runs as administrator, so the two sign-in screen policies can be changed." } else { "Only the two sign-in screen policies need them. Everything else works for your account alone." }, |ui| {
                if !admin && widgets::button_enabled(ui, &Icon::SHIELD.with("Restart as administrator"), !app.demo && !app.sandboxed).clicked() {
                    // What is staged goes along to the new window.
                    app.carry_staged(&crate::paths::data_dir());
                    match crate::winapi::relaunch_as_admin() {
                        Ok(()) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                        Err(e) => app.toast(ui.ctx(), e, true),
                    }
                }
                if admin {
                    widgets::badge(ui, "Administrator", p.ok);
                }
            });
            widgets::setting_row(ui, "Data folder", "History (with every replaced value), settings and copies of replaced pictures.", |ui| {
                if widgets::button_enabled(ui, &Icon::FOLDER.with("Open"), !app.demo).clicked() {
                    let dir = crate::paths::data_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    crate::winapi::open(&dir.to_string_lossy());
                }
            });
            widgets::setting_row(ui, "Read the values again", "If you changed something in Windows Settings while TintForge was open.", |ui| {
                if widgets::button(ui, &Icon::REFRESH.with("Refresh")).clicked() {
                    app.read_current();
                    app.toast(ui.ctx(), "Read every option again.", false);
                }
            });
        });
        ui.add_space(10.0);
        widgets::card(ui, |ui| {
            widgets::section(ui, "About");
            ui.label(RichText::new(format!("TintForge {}", env!("CARGO_PKG_VERSION"))).font(semibold(15.0)));
            widgets::para(ui, "TintForge changes only values that Windows itself reads (your account's registry settings and two sign-in policies) and uses Windows' own functions to apply them. It never injects code into Explorer or other programs, never patches system files and never replaces the shell, so a Windows update cannot leave a half-patched system behind.");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.hyperlink_to("zheer.dev", "https://zheer.dev");
                ui.label("·");
                ui.hyperlink_to("Source on GitHub", "https://github.com/zheerkhalid/tintforge");
                ui.label(RichText::new("· MIT licence · Made by Zheer Khalid").color(p.faint));
            });
        });
        ui.add_space(30.0);
    });
}
