use super::*;
use engine::bytes;

impl App {
    fn navigation(&mut self, ui: &mut Ui) {
        let keys = ui.input(|i| i.modifiers);
        let key = |k| self.ctx.input(|i| i.key_pressed(k));
        let focus_search = keys.command && key(Key::F);
        let focus_path = keys.command && key(Key::L);
        let escape = key(Key::Escape);
        let refresh = key(Key::F5);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.tab.back.is_empty(), Button::new("Back"))
                .clicked()
            {
                self.history(true);
            }
            if ui
                .add_enabled(!self.tab.forward.is_empty(), Button::new("Forward"))
                .clicked()
            {
                self.history(false);
            }
            if ui
                .add_enabled(self.root().parent().is_some(), Button::new("Up"))
                .clicked()
                && let Some(parent) = self.root().parent()
            {
                self.go(parent.to_owned());
            }
            if ui.button("Home").clicked() {
                self.go(shell::home());
            }
            if ui.button("Refresh").clicked() || refresh {
                self.reload();
            }
            let field =
                ui.add(TextEdit::singleline(&mut self.address).desired_width(f32::INFINITY));
            if focus_path {
                select_text(&field, self.address.chars().count());
            }
            if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                let path = self.root().join(self.address.trim().trim_matches('"'));
                self.go(std::path::absolute(&path).unwrap_or(path));
            } else if escape {
                self.address = self.root().display().to_string();
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.add_sized(
                [ui.available_width() - 305., 26.],
                Label::new(RichText::new(shell::short_name(self.root())).heading())
                    .truncate()
                    .halign(Align::Min),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let clear = ui
                    .add_enabled(!self.query.text.is_empty(), Button::new("Clear"))
                    .clicked();
                let search = ui.add(
                    TextEdit::singleline(&mut self.query.text)
                        .hint_text("Search this folder")
                        .desired_width(220.),
                );
                if focus_search {
                    select_text(&search, self.query.text.chars().count());
                }
                if clear || escape {
                    self.query.text.clear();
                }
                if clear || escape || search.changed() {
                    self.submit_query();
                }
            });
        });
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        Frame::new()
            .fill(Color32::WHITE)
            .inner_margin(12.)
            .show(ui, |ui| {
                ui.spacing_mut().interact_size.y = 26.;
                ui.visuals_mut().extreme_bg_color = Color32::from_rgb(241, 244, 248);
                self.navigation(ui);
                if let Some(message) = &self.error {
                    ui.colored_label(Color32::DARK_RED, message);
                }
                ui.add_space(5.);
                self.items(ui);
                ui.separator();
                let count = item_count(self.rows.len());
                let status = if self.pending.is_some() {
                    "Reading folder…".into()
                } else if !self.query.text.is_empty() {
                    format!("{count} matching “{}”", self.query.text)
                } else {
                    count
                };
                ui.add(Label::new(RichText::new(status).weak()).truncate());
            });
    }

    fn items(&mut self, ui: &mut Ui) {
        let width = ui.available_width() - 16.;
        let name_width = width - 361.;
        let (head, _) = ui.allocate_exact_size(vec2(width, 28.), Sense::hover());
        ui.painter()
            .rect_filled(head, 3, Color32::from_rgb(239, 242, 246));
        let columns = [
            (8., name_width - 8.),
            (name_width, 158.),
            (name_width + 158., 123.),
            (name_width + 281., 80.),
        ];
        let text = |p: &Painter, r: Rect, col: usize, value: &str, color: Color32| {
            let (left, w) = columns[col];
            let area = Rect::from_min_size(r.min + vec2(left, 0.), vec2(w - 10., r.height()));
            let mut job =
                text::LayoutJob::simple_singleline(value.into(), FontId::proportional(14.), color);
            job.wrap.max_width = area.width();
            job.wrap.max_rows = 1;
            job.wrap.break_anywhere = true;
            let galley = p.fonts_mut(|fonts| fonts.layout_job(job));
            p.galley(
                area.left_center() - vec2(0., galley.size().y / 2.),
                galley,
                color,
            );
        };
        let muted = Color32::from_gray(85);
        let headers = [
            (Sort::Name, "Name"),
            (Sort::Date, "Date modified"),
            (Sort::Type, "Type"),
            (Sort::Size, "Size"),
        ];
        for (col, (sort, title)) in headers.into_iter().enumerate() {
            let (left, w) = columns[col];
            let area = Rect::from_min_size(head.min + vec2(left, 0.), vec2(w, head.height()));
            let response = ui
                .interact(area, ui.scope_id().with(("sort", col)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if response.hovered() {
                ui.painter()
                    .rect_filled(area, 3, Color32::from_rgb(220, 232, 245));
            }
            if response.clicked() {
                self.sort_by(sort);
                ui.ctx().request_repaint();
            }
            if self.sort == sort {
                let blue = Color32::from_rgb(19, 89, 155);
                text(ui.painter(), head, col, title, blue);
                let mid = area.right_center() - vec2(16., 0.);
                let dy = if self.descending { 2. } else { -2. };
                ui.painter().line_segment(
                    [mid + vec2(-4., -dy), mid + vec2(0., dy)],
                    Stroke::new(1.5, blue),
                );
                ui.painter().line_segment(
                    [mid + vec2(0., dy), mid + vec2(4., -dy)],
                    Stroke::new(1.5, blue),
                );
            } else {
                text(ui.painter(), head, col, title, muted);
            }
        }
        let height = (ui.available_height() - 34.).max(32.);
        let mut list = ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(height);
        if std::mem::take(&mut self.reset_scroll) {
            list = list.vertical_scroll_offset(0.);
        }
        let mut open = None;
        if self.rows.is_empty() {
            let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            if self.pending.is_none() && self.error.is_none() {
                let msg = if self.query.text.is_empty() {
                    "This folder is empty"
                } else {
                    "No matching items"
                };
                ui.painter().text(
                    area.center(),
                    Align2::CENTER_CENTER,
                    msg,
                    FontId::proportional(15.),
                    muted,
                );
            }
            return;
        }
        list.show_rows(ui, 26., self.rows.len(), |ui, range| {
            for index in range {
                let entry = &self.rows[index];
                let (row, response) = ui.allocate_exact_size(vec2(width, 26.), Sense::click());
                if response.clicked() {
                    self.selected = Some(index);
                }
                if response.double_clicked() {
                    open = Some(index);
                }
                let p = ui.painter();
                if self.selected == Some(index) {
                    p.rect_filled(row, 2, Color32::from_rgb(210, 233, 255));
                } else if response.hovered() {
                    p.rect_filled(row, 2, Color32::from_gray(244));
                }
                let color = if entry.dir {
                    Color32::from_rgb(19, 89, 155)
                } else {
                    Color32::from_gray(30)
                };
                text(p, row, 0, &entry.name.to_string_lossy(), color);
                text(p, row, 1, &entry.date(), muted);
                text(p, row, 2, &entry.kind(), muted);
                if !entry.dir {
                    text(p, row, 3, &bytes(entry.size), muted);
                }
                response.on_hover_ui(|ui| {
                    ui.label(entry.path().display().to_string());
                });
            }
        });
        if let Some(index) = open {
            self.open(index);
        }
    }
}

fn select_text(response: &Response, len: usize) {
    response.request_focus();
    if let Some(mut state) = TextEdit::load_state(&response.ctx, response.id) {
        state.cursor.set_char_range(Some(text::CCursorRange::two(
            text::CCursor::new(0),
            text::CCursor::new(len),
        )));
        state.store(&response.ctx, response.id);
    }
}
