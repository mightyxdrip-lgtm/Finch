use chrono::{DateTime, Local};
use std::{
    ffi::OsString,
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

#[derive(Debug)]
pub struct Entry {
    pub parent: Arc<Path>,
    pub name: OsString,
    folded: String,
    pub dir: bool,
    pub size: u64,
    pub modified: SystemTime,
}

impl Entry {
    fn from_metadata(parent: Arc<Path>, name: OsString, meta: fs::Metadata) -> Self {
        let flags = meta.file_attributes();
        Self {
            parent,
            folded: name.to_string_lossy().to_lowercase(),
            name,
            dir: flags & 0x10 != 0,
            modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            size: meta.len(),
        }
    }
    pub fn path(&self) -> PathBuf {
        self.parent.join(&self.name)
    }
    pub fn extension(&self) -> &str {
        if self.dir {
            return "";
        }
        Path::new(&self.folded)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
    }
    pub fn kind(&self) -> String {
        if self.dir {
            return "Folder".into();
        }
        match self.extension() {
            "" => "File".into(),
            "txt" => "Text document".into(),
            "exe" => "Application".into(),
            "lnk" => "Shortcut".into(),
            "zip" => "ZIP archive".into(),
            "jpg" | "jpeg" => "JPEG image".into(),
            "png" => "PNG image".into(),
            ext => format!("{} file", ext.to_uppercase()),
        }
    }
    pub fn date(&self) -> String {
        DateTime::<Local>::from(self.modified)
            .format("%d %b %Y   %H:%M")
            .to_string()
    }
}

pub fn bytes(n: u64) -> String {
    let mut size = n as f64;
    for unit in ["B", "KB", "MB", "GB", "TB"] {
        if size < 1024.0 || unit == "TB" {
            return if unit == "B" {
                format!("{n} B")
            } else {
                format!("{size:.1} {unit}")
            };
        }
        size /= 1024.0;
    }
    unreachable!()
}

#[derive(Default)]
pub struct Query {
    pub text: String,
}

pub type Rows = Vec<Arc<Entry>>;

pub fn read_folder(folder: &Path) -> (Rows, Option<String>) {
    let mut rows = vec![];
    let mut error = None;
    let parent: Arc<Path> = folder.into();
    let entries = match fs::read_dir(folder) {
        Err(e) => return (rows, Some(e.to_string())),
        Ok(entries) => entries,
    };
    for item in entries {
        let result = item.and_then(|item| Ok((item.file_name(), item.metadata()?)));
        let (name, meta) = match result {
            Ok(v) => v,
            Err(e) => {
                error = Some(e.to_string());
                continue;
            }
        };
        let flags = meta.file_attributes();
        if flags & 6 != 0 {
            continue;
        }
        rows.push(Arc::new(Entry::from_metadata(parent.clone(), name, meta)));
    }
    sort_rows(&mut rows, Sort::Name, false);
    (rows, error)
}

// Filter the current folder in memory so typing doesn't touch the disk.
pub fn search(entries: &Rows, query: &Query) -> Rows {
    let needle = query.text.trim().to_lowercase();
    entries
        .iter()
        .filter(|entry| entry.folded.contains(&needle))
        .cloned()
        .collect()
}
use std::cmp::Ordering;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Name,
    Date,
    Type,
    Size,
}

pub fn sort_rows(rows: &mut [Arc<Entry>], by: Sort, descending: bool) {
    rows.sort_unstable_by(|a, b| {
        b.dir.cmp(&a.dir).then_with(|| {
            let order = match by {
                Sort::Name => Ordering::Equal,
                Sort::Date => a.modified.cmp(&b.modified),
                Sort::Type => a.extension().cmp(b.extension()),
                Sort::Size if !a.dir => a.size.cmp(&b.size),
                Sort::Size => Ordering::Equal,
            }
            .then_with(|| natural(&a.folded, &b.folded))
            .then_with(|| a.name.cmp(&b.name));
            if descending { order.reverse() } else { order }
        })
    });
}
// Compare digit runs by significant length and then digits, without integer overflow.
fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    while !a.is_empty() && !b.is_empty() {
        if a[0].is_ascii_digit() && b[0].is_ascii_digit() {
            let number = |s: &[u8]| {
                let end = s.iter().take_while(|c| c.is_ascii_digit()).count();
                let start = s[..end].iter().take_while(|c| **c == b'0').count();
                (start, end)
            };
            let ((i, j), (k, l)) = (number(a), number(b));
            let ord = (j - i)
                .cmp(&(l - k))
                .then_with(|| a[i..j].cmp(&b[k..l]))
                .then(j.cmp(&l));
            if ord != Ordering::Equal {
                return ord;
            }
            a = &a[j..];
            b = &b[l..];
        } else {
            if a[0] != b[0] {
                return a[0].cmp(&b[0]);
            }
            a = &a[1..];
            b = &b[1..];
        }
    }
    a.len().cmp(&b.len())
}
