use super::*;
use std::time::{Duration, Instant};
use std::{fs, thread, time::SystemTime};

struct Fixture(PathBuf);
impl Fixture {
    fn create() -> Self {
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("finch-test-{}-{stamp}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn wait_for_folder(app: &mut App) {
    let deadline = Instant::now() + Duration::from_secs(8);
    while app.pending.is_some() {
        assert!(Instant::now() < deadline);
        app.poll();
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn search_is_local_and_case_insensitive() {
    let f = Fixture::create();
    fs::create_dir(f.0.join("Subfolder")).unwrap();
    fs::write(f.0.join("Résumé.txt"), b"abc").unwrap();
    fs::write(f.0.join("Subfolder/Résumé.txt"), b"x").unwrap();
    let (rows, error) = engine::read_folder(&f.0, false, &Default::default());
    assert!(error.is_none());
    assert_eq!(rows.len(), 2);
    assert!(rows[0].dir);
    let found = engine::search(
        &rows,
        &Query {
            text: "RÉSUMÉ".into(),
            ..Default::default()
        },
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].size, 3);
    assert_eq!(found[0].path(), f.0.join("Résumé.txt"));
}

#[test]
fn open_back_forward_and_bad_path() {
    let f = Fixture::create();
    let folder = f.0.join("Folder");
    fs::create_dir(&folder).unwrap();
    let mut app = App::new(Context::default(), f.0.clone());
    wait_for_folder(&mut app);
    app.open(0);
    wait_for_folder(&mut app);
    assert_eq!(app.root(), folder);
    assert!(app.rows.is_empty());
    app.history(true);
    app.history(false);
    assert_eq!(app.root(), folder);
    app.go(folder.join("missing"));
    wait_for_folder(&mut app);
    assert!(app.error.is_some());
    app.history(true);
    fs::write(folder.join("New.txt"), b"test").unwrap();
    app.reload();
    wait_for_folder(&mut app);
    assert!(app.error.is_none());
    assert_eq!(app.rows.len(), 1);
}

#[test]
#[ignore = "Uses the FinchSample benchmark folder"]
fn large_folder() {
    let mut app = App::new(
        Context::default(),
        std::env::var_os("FINCH_SAMPLE").unwrap().into(),
    );
    app.query.text = "finchprobe".into();
    wait_for_folder(&mut app);
    assert_eq!(app.entries.len(), 5050);
    assert_eq!(app.rows.len(), 100);
    app.query.text.clear();
    app.submit_query();
    assert_eq!(app.rows.len(), 5050);
}

#[test]
fn double_click_opens_the_first_folder() {
    let f = Fixture::create();
    let folder = f.0.join("Music");
    fs::create_dir(&folder).unwrap();
    let ctx = Context::default();
    let mut app = App::new(ctx.clone(), f.0.clone());
    wait_for_folder(&mut app);
    let pos = pos2(235., 124.);
    for frame in 0..5 {
        let mut events = vec![Event::PointerMoved(pos)];
        if frame > 0 {
            events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: frame % 2 == 1,
                modifiers: Modifiers::default(),
            });
        }
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(930., 580.))),
            time: Some(frame as f64 * 0.05),
            events,
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |ui| app.draw(ui));
    }
    assert_eq!(app.root(), folder);
    wait_for_folder(&mut app);
}

#[test]
fn sorting_preserves_selection_and_survives_refresh() {
    let f = Fixture::create();
    fs::create_dir(f.0.join("folder")).unwrap();
    fs::write(f.0.join("File 10.txt"), b"long").unwrap();
    fs::write(f.0.join("File 2.zip"), b"a").unwrap();
    let mut app = App::new(Context::default(), f.0.clone());
    wait_for_folder(&mut app);
    assert!(app.rows[0].dir);
    assert_eq!(app.rows[1].name, "File 2.zip");
    app.query.text = "file".into();
    app.submit_query();
    app.selected = Some(0);
    app.sort_by(Sort::Size);
    assert_eq!(app.rows[0].size, 4);
    assert_eq!(app.selected, Some(1));
    app.sort_by(Sort::Size);
    assert_eq!(app.rows[0].size, 1);
    app.sort_by(Sort::Type);
    assert_eq!(app.rows[0].extension(), "txt");
    app.query.text.clear();
    app.reload();
    wait_for_folder(&mut app);
    assert!(app.rows[0].dir);
    assert_eq!(app.rows[1].extension(), "txt");
    app.sort_by(Sort::Date);
    assert!(app.rows[0].dir);
    assert!(app.rows[1].modified >= app.rows[2].modified);
}

#[test]
fn name_header_reverses_order_on_click() {
    let f = Fixture::create();
    fs::write(f.0.join("a"), b"").unwrap();
    fs::write(f.0.join("b"), b"").unwrap();
    let ctx = Context::default();
    let mut app = App::new(ctx.clone(), f.0.clone());
    wait_for_folder(&mut app);
    let pos = pos2(235., 94.);
    for frame in 0..3 {
        let mut events = vec![Event::PointerMoved(pos)];
        if frame > 0 {
            events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: frame == 1,
                modifiers: Modifiers::default(),
            });
        }
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(930., 580.))),
            time: Some(frame as f64 * 0.05),
            events,
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |ui| app.draw(ui));
    }
    assert_eq!(app.rows[0].name, "b");
}

#[test]
fn subfolder_scope_and_cancellation() {
    let f = Fixture::create();
    fs::create_dir_all(f.0.join("one/two")).unwrap();
    for file in ["copy.txt", "one/copy.txt", "one/two/copy.txt"] {
        fs::write(f.0.join(file), b"x").unwrap();
    }
    let mut app = App::new(Context::default(), f.0.clone());
    app.query.text = "copy".into();
    app.recursive = true;
    app.reload();
    wait_for_folder(&mut app);
    assert_eq!(app.rows.len(), 3);
    assert_eq!(app.rows[2].path(), f.0.join("one/two/copy.txt"));
    let token = app.cancel.clone();
    app.go(f.0.join("one"));
    assert!(token.load(std::sync::atomic::Ordering::Relaxed));
    assert!(engine::read_folder(&f.0, true, &token).0.is_empty());
    wait_for_folder(&mut app);
    assert!(!app.recursive);
    assert_eq!(app.rows.len(), 2);
}

#[test]
#[ignore = "Uses the FinchSample benchmark folder"]
fn recursive_sample() {
    let mut app = App::new(
        Context::default(),
        std::env::var_os("FINCH_SAMPLE").unwrap().into(),
    );
    app.recursive = true;
    app.query.text = "finchprobe".into();
    app.reload();
    wait_for_folder(&mut app);
    assert_eq!(app.rows.len(), 200);
}

#[test]
fn type_filters_work_together_with_name_search() {
    use engine::Filter;
    let f = Fixture::create();
    fs::create_dir(f.0.join("Photo.jpg")).unwrap();
    for name in ["Photo.PNG", "Photo.pdf", "Other.jpg"] {
        fs::write(f.0.join(name), b"").unwrap();
    }
    let (rows, error) = engine::read_folder(&f.0, false, &Default::default());
    assert!(error.is_none());
    for (filter, count) in [
        (Filter::Images, 1),
        (Filter::Folders, 1),
        (Filter::Files, 2),
        (Filter::Documents, 1),
        (Filter::All, 3),
    ] {
        let query = Query {
            text: "photo".into(),
            filter,
        };
        assert_eq!(
            engine::search(&rows, &query).len(),
            count,
            "{}",
            filter.label()
        );
    }
}
