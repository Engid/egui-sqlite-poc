use eframe::egui;

use crate::db::{Database, Todo};

pub struct TodoApp {
    db: Database,
    todos: Vec<Todo>,
    input: String,
    status: Option<String>,
}

impl TodoApp {
    pub fn new(db: Database) -> Self {
        let todos = db.list().unwrap_or_default();
        Self {
            db,
            todos,
            input: String::new(),
            status: None,
        }
    }

    fn refresh(&mut self) {
        match self.db.list() {
            Ok(t) => {
                self.todos = t;
                self.status = None;
            }
            Err(e) => self.status = Some(format!("DB error: {e}")),
        }
    }
}

impl eframe::App for TodoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // ── header ─────────────────────────────────────────────
            ui.heading("✅ Todos (egui + rusqlite)");
            match self.db.count() {
                Ok((done, total)) => {
                    ui.label(format!("{done}/{total} completed"));
                }
                Err(_) => {}
            }
            ui.separator();

            // ── input row ──────────────────────────────────────────
            let mut submitted = false;
            ui.horizontal(|ui| {
                let te = ui.text_edit_singleline(&mut self.input);
                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submitted = true;
                }
                if ui.button("Add").clicked() {
                    submitted = true;
                }
            });

            if submitted && !self.input.trim().is_empty() {
                match self.db.add(self.input.trim()) {
                    Ok(_) => {
                        self.input.clear();
                        self.refresh();
                    }
                    Err(e) => self.status = Some(format!("Insert failed: {e}")),
                }
            }

            // ── error banner ───────────────────────────────────────
            if let Some(msg) = &self.status {
                ui.colored_label(egui::Color32::from_rgb(255, 80, 80), msg);
            }

            ui.separator();

            // ── todo list ──────────────────────────────────────────
            egui::ScrollArea::vertical().show(ui, |ui| {
                // Collect actions first, then mutate — avoids borrow issues
                // with immediate-mode iteration.
                let mut toggle_id: Option<i64> = None;
                let mut delete_id: Option<i64> = None;

                for todo in &self.todos {
                    ui.horizontal(|ui| {
                        // checkbox
                        let mut done = todo.completed;
                        if ui.checkbox(&mut done, "").changed() {
                            toggle_id = Some(todo.id);
                        }
                        // title (strikethrough if done)
                        let text = if todo.completed {
                            egui::RichText::new(&todo.title)
                                .strikethrough()
                                .color(egui::Color32::GRAY)
                        } else {
                            egui::RichText::new(&todo.title)
                        };
                        ui.label(text);
                        // spacer pushes delete button to the right
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui.small_button("🗑").clicked() {
                                    delete_id = Some(todo.id);
                                }
                            },
                        );
                    });
                }

                // apply mutations
                if let Some(id) = toggle_id {
                    let _ = self.db.toggle(id);
                    self.refresh();
                }
                if let Some(id) = delete_id {
                    let _ = self.db.delete(id);
                    self.refresh();
                }
            });
        });
    }
}
