use super::*;
use engine::Filter;

// Each tab owns its folder view, including its current search and pending scan.
pub struct WindowTabs {
    tabs: Vec<App>,
    active: usize,
    details: bool,
    reveal_tab: bool,
}

impl WindowTabs {
    pub fn new(ctx: Context, root: PathBuf) -> Self {
        Self {
            tabs: vec![App::new(ctx, root)],
            active: 0,
            details: false,
            reveal_tab: false,
        }
    }

    fn new_tab(&mut self, path: PathBuf) {
        let ctx = self.tabs[self.active].ctx.clone();
        self.tabs.push(App::new(ctx, path));
        self.active = self.tabs.len() - 1;
        self.reveal_tab = true;
    }

    fn close_tab(&mut self, index: usize) {
        if self.tabs.len() == 1 {
            return;
        }
        self.tabs.remove(index);
        if index < self.active || self.active == self.tabs.len() {
            self.active -= 1;
        }
        self.reveal_tab = true;
    }

    fn shortcuts(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|i| i.consume_key(Modifiers::CTRL, key));
        if pressed(Key::T) {
            self.new_tab(self.tabs[self.active].root().to_owned());
        }
        if pressed(Key::W) {
            self.close_tab(self.active);
        }
        if pressed(Key::Tab) {
            self.active = (self.active + 1) % self.tabs.len();
            self.reveal_tab = true;
        }
    }

    fn tab_buttons(&mut self, ui: &mut Ui) -> Option<usize> {
        let mut close = None;
        for (index, tab) in self.tabs.iter().enumerate() {
            let active = index == self.active;
            let response = ui
                .add_sized(
                    [131., 28.],
                    Button::selectable(active, shell::short_name(tab.root())).truncate(),
                )
                .on_hover_text(tab.root().display().to_string());
            if response.clicked() {
                self.active = index;
            }
            if response.middle_clicked() {
                close = Some(index);
            }
            if active && self.reveal_tab {
                response.scroll_to_me(Some(Align::Center));
                self.reveal_tab = false;
            }
            if self.tabs.len() > 1 && ui.small_button("×").on_hover_text("Close tab").clicked() {
                close = Some(index);
            }
        }
        close
    }
    fn filter_menu(&mut self, ui: &mut Ui) {
        let tab = &mut self.tabs[self.active];
        let current = tab.query.filter;
        ComboBox::from_id_salt("filter")
            .width(110.)
            .selected_text(current.label())
            .show_ui(ui, |ui| {
                for kind in [
                    Filter::All,
                    Filter::Files,
                    Filter::Folders,
                    Filter::Images,
                    Filter::Documents,
                ] {
                    ui.selectable_value(&mut tab.query.filter, kind, kind.label());
                }
            });
        if current != tab.query.filter {
            tab.submit_query();
        }
    }
    fn toolbar(&mut self, ui: &mut Ui) {
        let mut close = None;
        let mut add = false;
        Frame::new()
            .fill(Color32::from_rgb(231, 238, 247))
            .inner_margin(7.)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().interact_size.y = 28.;
                    let width = ui.available_width() - 270.;
                    ui.allocate_ui(vec2(width, 32.), |ui| {
                        ScrollArea::horizontal()
                            .max_width(width)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    close = self.tab_buttons(ui);
                                });
                            });
                    });
                    add = ui.button(" + ").on_hover_text("New tab (Ctrl+T)").clicked();
                    ui.separator();
                    self.filter_menu(ui);
                    ui.add_enabled_ui(ui.ctx().content_rect().width() >= 900., |ui| {
                        if ui.is_enabled() {
                            ui.toggle_value(&mut self.details, "Details")
                        } else {
                            ui.button("Details")
                        }
                        .on_hover_text("Show item details in wide windows");
                    });
                });
            });
        if let Some(index) = close {
            self.close_tab(index);
        }
        if add {
            self.new_tab(self.tabs[self.active].root().to_owned());
        }
    }

    fn inspector(ui: &mut Ui, tab: &App) {
        Frame::new()
            .fill(Color32::from_rgb(244, 247, 251))
            .inner_margin(14.)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ScrollArea::vertical().id_salt("details").show(ui, |ui| {
                    let item = tab.selected.and_then(|index| tab.rows.get(index));
                    let (area, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 96.), Sense::hover());
                    view::draw_icon(
                        ui.painter(),
                        area.center(),
                        item.is_none_or(|e| e.dir),
                        item.map_or("", |e| e.extension()),
                        3.4,
                    );
                    let path = item.map_or_else(|| tab.root().to_owned(), |e| e.path());
                    ui.add(
                        Label::new(RichText::new(shell::short_name(&path)).strong().size(16.))
                            .wrap(),
                    );
                    ui.separator();
                    if let Some(entry) = item {
                        ui.label(entry.kind());
                        if !entry.dir {
                            ui.label(engine::bytes(entry.size));
                        }
                        ui.add_space(10.);
                        ui.weak("Date modified");
                        ui.label(entry.date());
                    } else {
                        ui.label(item_count(tab.rows.len()));
                        ui.weak("Select an item for details.");
                    }
                    ui.add_space(10.);
                    ui.weak("Location");
                    ui.add(Label::new(path.display().to_string()).wrap());
                    if ui.button("Copy path").clicked() {
                        ui.ctx().copy_text(path.display().to_string());
                    }
                });
            });
    }

    fn draw(&mut self, ui: &mut Ui) {
        ui.painter().rect_filled(ui.max_rect(), 0, Color32::WHITE);
        self.shortcuts(ui);
        self.toolbar(ui);
        let tab = &mut self.tabs[self.active];
        tab.poll();
        let show = self.details && ui.available_width() >= 900.;
        ui.horizontal_top(|ui| {
            let width = ui.available_width() - if show { 228. } else { 0. };
            ui.allocate_ui_with_layout(
                vec2(width, ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.push_id(tab.tab.id, |ui| tab.draw(ui));
                },
            );
            if show {
                ui.vertical(|ui| Self::inspector(ui, tab));
            }
        });
        if let Some(path) = tab.open_tab.take() {
            self.new_tab(path);
            ui.ctx().request_repaint();
        }
    }
}

impl eframe::App for WindowTabs {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_an_earlier_tab_keeps_the_current_search() {
        let root = std::env::temp_dir();
        let mut window = WindowTabs::new(Context::default(), root.clone());
        let cancelled = window.tabs[0].cancel.clone();
        window.new_tab(root);
        window.tabs[1].query.text = "notes".into();
        let id = window.tabs[1].tab.id;
        window.close_tab(0);
        assert!(cancelled.load(std::sync::atomic::Ordering::Relaxed));
        assert_eq!(window.active, 0);
        assert_eq!(window.tabs[0].tab.id, id);
        assert_eq!(window.tabs[0].query.text, "notes");
        window.close_tab(0);
        assert_eq!(window.tabs.len(), 1);
    }

    #[test]
    fn keyboard_shortcuts_switch_between_independent_tabs() {
        let ctx = Context::default();
        let mut window = WindowTabs::new(ctx.clone(), std::env::temp_dir());
        window.tabs[0].query.filter = Filter::Images;
        for (key, expected) in [(Key::T, 1), (Key::Tab, 0), (Key::W, 0)] {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1160., 680.))),
                events: vec![Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::CTRL,
                }],
                ..Default::default()
            };
            let _ = ctx.run_ui(input, |ui| window.draw(ui));
            assert_eq!(window.active, expected);
            if key == Key::Tab {
                assert!(window.tabs[0].query.filter == Filter::Images);
            }
        }
        assert_eq!(window.tabs.len(), 1);
        assert!(window.tabs[0].query.filter == Filter::All);
    }
}
