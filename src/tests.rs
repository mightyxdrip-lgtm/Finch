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
        