#![windows_subsystem = "windows"]
mod backdrop;
mod engine;
mod shell;
#[cfg(test)]
mod tests;
mod view;
mod window;
use window::WindowTabs;

use eframe::egui::*;
use engine::{Query, Rows, Sort};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
};

fn item_count(count: usize) -> String {
    if count == 1 {
        "1 item".into()
    } else {
        format!("{count} items")
    }
}

// Redraw when the worker sends a result. Navigating away can drop the receiver.
fn background<T: Send + 'static>(
    ctx: &Context,
    job: impl FnOnce() -> T + Send + 'static,
) -> Receiver<T> {
    let (tx, rx) = mpsc::channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        if tx.send(job()).is_ok() {
            ctx.request_repaint();
        }
    });
    rx
}

// Keep the receiver while the worker is still running.
fn completed<T>(pending: &mut Option<Receiver<T>>) -> Option<Result<T, mpsc::TryRecvError>> {
    let result = pending.as_ref()?.try_recv();
    if matches!(result, Err(mpsc::TryRecvError::Empty)) {
        return None;
    }
    *pending = None;
    Some(result)
}

struct Tab {
    // Keep scroll and text input state attached to this tab when another closes.
    id: usize,
    path: PathBuf,
    back: Vec<PathBuf>,
    forward: Vec<PathBuf>,
}
impl Tab {
    fn new(path: PathBuf) -> Self {
        static NEXT_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        Self {
            id: NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            path,
            back: vec![],
            forward: vec![],
        }
    }
}

struct App {
    open_tab: Option<PathBuf>,
    places: Vec<(&'static str, PathBuf)>,
    recursive: bool,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ctx: Context,
    tab: Tab,
    address: String,
    query: Query,
    sort: Sort,
    descending: bool,
    entries: Rows,
    rows: Rows,
    pending: Option<Receiver<(Rows, Option<String>)>>,
    error: Option<String>,
    selected: Option<usize>,
    reset_scroll: bool,
}
impl App {
    fn new(ctx: Context, root: PathBuf) -> Self {
        ctx.set_theme(Theme::Light);
        let mut app = Self {
            ctx,
            open_tab: None,
            tab: Tab::new(root),
            places: shell::places(),
            recursive: false,
            cancel: Default::default(),
            address: String::new(),
            query: Query::default(),
            sort: Sort::Name,
            descending: false,
            entries: vec![],
            rows: vec![],
            pending: None,
            error: None,
            selected: None,
            reset_scroll: true,
        };
        app.reload();
        app
    }
    fn root(&self) -> &Path {
        &self.tab.path
    }
    fn reload(&mut self) {
        let path = self.root().to_owned();
        self.address = path.display().to_string();
        self.error = None;
        self.entries.clear();
        self.rows.clear();
        self.selected = None;
        self.reset_scroll = true;
        self.cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
        self.cancel = Default::default();
        let cancel = self.cancel.clone();
        let recursive = self.recursive;
        self.pending = Some(background(&self.ctx, move || {
            engine::read_folder(&path, recursive, &cancel)
        }));
    }
    fn poll(&mut self) {
        if let Some(result) = completed(&mut self.pending) {
            let (entries, error) = result.unwrap_or_else(|_| {
                (
                    vec![],
                    Some("Couldn't load this folder. Press F5 to retry.".into()),
                )
            });
            self.entries = entries;
            if self.sort != Sort::Name || self.descending {
                engine::sort_rows(&mut self.entries, self.sort, self.descending);
            }
            self.error = error;
            self.submit_query();
        }
    }
    fn sort_by(&mut self, column: Sort) {
        let selected = self.selected.and_then(|i| self.rows.get(i)).cloned();
        self.descending = if self.sort == column {
            !self.descending
        } else {
            matches!(column, Sort::Date | Sort::Size)
        };
        self.sort = column;
        engine::sort_rows(&mut self.entries, column, self.descending);
        self.submit_query();
        if let Some(entry) = selected {
            self.selected = self
                .rows
                .iter()
                .position(|row| std::sync::Arc::ptr_eq(row, &entry));
        }
    }
    fn submit_query(&mut self) {
        self.rows = engine::search(&self.entries, &self.query);
        self.selected = None;
        self.reset_scroll = true;
    }
    fn go(&mut self, path: PathBuf) {
        if path != self.root() {
            let tab = &mut self.tab;
            tab.back.push(std::mem::replace(&mut tab.path, path));
            tab.forward.clear();
        }
        self.recursive = false;
        self.query = Query::default();
        self.reload();
    }
    fn history(&mut self, back: bool) {
        let tab = &mut self.tab;
        let (from, to) = if back {
            (&mut tab.back, &mut tab.forward)
        } else {
            (&mut tab.forward, &mut tab.back)
        };
        if let Some(path) = from.pop() {
            to.push(std::mem::replace(&mut tab.path, path));
            self.recursive = false;
            self.query = Query::default();
            self.reload();
        }
    }

    fn open(&mut self, index: usize) {
        if let Some(entry) = self.rows.get(index) {
            if entry.dir {
                self.go(entry.path());
            } else if let Err(message) = shell::open(&entry.path()) {
                self.error = Some(message);
            }
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

fn main() -> eframe::Result {
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(shell::home);
    let root = std::path::absolute(&path).unwrap_or(path);
    eframe::run_native(
        "Finch v0.67",
        native_options(),
        Box::new(move |cc| Ok(Box::new(WindowTabs::new(cc.egui_ctx.clone(), root)))),
    )
}

fn native_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        wgpu_options: backdrop::renderer(),
        dithering: false,
        viewport: ViewportBuilder::default()
            .with_inner_size([1160., 680.])
            .with_min_inner_size([640., 360.]),
        ..Default::default()
    }
}
