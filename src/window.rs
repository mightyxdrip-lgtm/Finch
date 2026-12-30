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
            