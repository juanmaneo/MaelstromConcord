use std::collections::HashSet;
use std::ffi::OsStr;
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::environment::{MbkLibrarySettings, candidate_path};
use super::util::{InternedName, namealloc};

/// Attribute group used by Alliance catalog membership checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MbkCatalogKind {
    /// `C` — logical cell.
    Cell,
    /// `G` — GDS cell.
    Gds,
    /// `F` — feed cell.
    Feed,
    /// `D` — cell marked for deletion.
    Delete,
}

/// Parsed Alliance `CATAL` entries, grouped by catalog attribute.
///
/// Entries are interned with Alliance `namealloc`. Membership queries use exact spelling, as
/// Alliance's `bsearch` does; callers should pass canonical lowercase names.
#[derive(Clone, Debug, Default)]
pub struct MbkCatalog {
    cells: HashSet<InternedName>,
    gds_cells: HashSet<InternedName>,
    feed_cells: HashSet<InternedName>,
    deleted_cells: HashSet<InternedName>,
}

impl MbkCatalog {
    /// Loads the working catalog followed by each read-only catalog.
    ///
    /// Alliance uses `MbkLibrarySettings::catalog_name` in the working library but always looks
    /// for the literal `CATAL` filename in read-only libraries. Missing or unopenable catalog
    /// files are ignored. The returned value is an owned snapshot rather than Alliance's
    /// process-global, load-once tables.
    pub fn from_library_settings(libraries: &MbkLibrarySettings) -> Result<Self, MbkCatalogError> {
        let mut catalog = Self::default();
        let mut paths = Vec::with_capacity(libraries.catalog_libraries.len() + 1);
        paths.push(candidate_path(
            &libraries.work_library,
            &libraries.catalog_name,
            None,
            None,
        ));
        paths.extend(
            libraries
                .catalog_libraries
                .iter()
                .map(|directory| candidate_path(directory, OsStr::new("CATAL"), None, None)),
        );

        for path in paths {
            let Ok(mut file) = File::open(&path) else {
                continue;
            };
            let mut contents = Vec::new();
            file.read_to_end(&mut contents)
                .map_err(|error| MbkCatalogError::read_error(path.clone(), error))?;
            parse_catalog_file(&path, &contents, &mut catalog)?;
        }
        Ok(catalog)
    }

    /// Checks exact-name membership in one catalog attribute group.
    #[must_use]
    pub fn contains(&self, kind: MbkCatalogKind, name: &str) -> bool {
        let c_name = name.split('\0').next().unwrap_or_default();
        match kind {
            MbkCatalogKind::Cell => self.cells.contains(c_name),
            MbkCatalogKind::Gds => self.gds_cells.contains(c_name),
            MbkCatalogKind::Feed => self.feed_cells.contains(c_name),
            MbkCatalogKind::Delete => self.deleted_cells.contains(c_name),
        }
    }

    fn insert(&mut self, kind: MbkCatalogKind, name: &str) {
        let name = namealloc(name);
        let entries = match kind {
            MbkCatalogKind::Cell => &mut self.cells,
            MbkCatalogKind::Gds => &mut self.gds_cells,
            MbkCatalogKind::Feed => &mut self.feed_cells,
            MbkCatalogKind::Delete => &mut self.deleted_cells,
        };
        entries.insert(name);
    }
}

/// Catalog file parse or read failure.
#[derive(Debug)]
pub struct MbkCatalogError {
    /// Catalog file where the failure occurred.
    pub path: PathBuf,
    /// One-based record number, matching Alliance's catalog scan count.
    pub record: usize,
    /// Description of the malformed record or read error.
    pub message: String,
}

impl MbkCatalogError {
    fn new(path: &Path, record: usize, message: impl Into<String>) -> Self {
        Self {
            path: path.to_owned(),
            record,
            message: message.into(),
        }
    }

    fn read_error(path: PathBuf, error: std::io::Error) -> Self {
        Self {
            path,
            record: 1,
            message: format!("could not read catalog: {error}"),
        }
    }
}

impl fmt::Display for MbkCatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}: catalog record {}: {}",
            self.path.display(),
            self.record,
            self.message
        )
    }
}

impl std::error::Error for MbkCatalogError {}

fn parse_catalog_file(
    path: &Path,
    contents: &[u8],
    catalog: &mut MbkCatalog,
) -> Result<(), MbkCatalogError> {
    let mut offset = 0;
    let mut record = 0;
    loop {
        skip_whitespace(contents, &mut offset);
        if offset == contents.len() {
            return Ok(());
        }
        record += 1;

        let name_start = offset;
        while offset < contents.len() && !contents[offset].is_ascii_whitespace() {
            offset += 1;
        }
        let name_bytes = &contents[name_start..offset];
        skip_whitespace(contents, &mut offset);
        let Some(&attribute) = contents.get(offset) else {
            return Err(MbkCatalogError::new(
                path,
                record,
                "catalog entry is missing its attribute",
            ));
        };
        offset += 1;

        let name_bytes = name_bytes
            .split(|byte| *byte == 0)
            .next()
            .unwrap_or_default();
        let name = std::str::from_utf8(name_bytes)
            .map_err(|_| MbkCatalogError::new(path, record, "catalog name is not valid UTF-8"))?;
        let kind = match attribute.to_ascii_uppercase() {
            b'C' => MbkCatalogKind::Cell,
            b'G' => MbkCatalogKind::Gds,
            b'F' => MbkCatalogKind::Feed,
            b'D' => MbkCatalogKind::Delete,
            _ => {
                return Err(MbkCatalogError::new(
                    path,
                    record,
                    format!("unknown catalog attribute {:?}", char::from(attribute)),
                ));
            }
        };
        catalog.insert(kind, name);
    }
}

fn skip_whitespace(contents: &[u8], offset: &mut usize) {
    while contents.get(*offset).is_some_and(u8::is_ascii_whitespace) {
        *offset += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::{MbkCatalog, MbkCatalogKind};
    use crate::concord::mbk::environment::MbkLibrarySettings;
    use std::ffi::OsString;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TemporaryDirectory(PathBuf);

    impl TemporaryDirectory {
        fn new() -> Self {
            static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(1);
            let path = std::env::temp_dir().join(format!(
                "maelstrom-concord-catalog-{}-{}",
                std::process::id(),
                NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&path).expect("create unique temporary directory");
            Self(path)
        }

        fn path(&self) -> &PathBuf {
            &self.0
        }
    }

    impl Drop for TemporaryDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn catalog_loads_working_custom_name_and_read_only_catal_attributes() {
        let temporary = TemporaryDirectory::new();
        let work = temporary.path().join("work");
        let first_library = temporary.path().join("first");
        let second_library = temporary.path().join("second");
        std::fs::create_dir(&work).expect("create work library");
        std::fs::create_dir(&first_library).expect("create first library");
        std::fs::create_dir(&second_library).expect("create second library");
        std::fs::write(work.join("CELLS"), b"Core C\nSupply g\nFeed f\nDelete d\n")
            .expect("write custom working catalog");
        std::fs::write(first_library.join("CATAL"), b"Std G\n")
            .expect("write first read-only catalog");
        std::fs::write(second_library.join("CATAL"), b"other C\n")
            .expect("write second read-only catalog");
        let libraries = MbkLibrarySettings {
            work_library: work,
            catalog_libraries: vec![first_library, second_library],
            catalog_name: OsString::from("CELLS"),
        };

        let catalog = MbkCatalog::from_library_settings(&libraries).expect("load catalog");
        assert!(catalog.contains(MbkCatalogKind::Cell, "core"));
        assert!(catalog.contains(MbkCatalogKind::Cell, "other"));
        assert!(!catalog.contains(MbkCatalogKind::Cell, "CORE"));
        assert!(catalog.contains(MbkCatalogKind::Gds, "std"));
        assert!(catalog.contains(MbkCatalogKind::Feed, "feed"));
        assert!(catalog.contains(MbkCatalogKind::Delete, "delete"));
        assert!(!catalog.contains(MbkCatalogKind::Cell, "supply"));
    }

    #[test]
    fn catalog_ignores_missing_files_and_reports_malformed_records() {
        let temporary = TemporaryDirectory::new();
        let libraries = MbkLibrarySettings {
            work_library: temporary.path().join("work"),
            catalog_libraries: Vec::new(),
            catalog_name: OsString::from("CATAL"),
        };
        let empty = MbkCatalog::from_library_settings(&libraries).expect("ignore missing file");
        assert!(!empty.contains(MbkCatalogKind::Cell, "anything"));

        std::fs::create_dir(&libraries.work_library).expect("create work library");
        std::fs::write(libraries.work_library.join("CATAL"), b"").expect("write empty catalog");
        let empty = MbkCatalog::from_library_settings(&libraries)
            .expect("empty catalog contains no records");
        assert!(!empty.contains(MbkCatalogKind::Cell, "anything"));

        std::fs::write(libraries.work_library.join("CATAL"), b"cell X\n")
            .expect("write invalid catalog");
        let error = MbkCatalog::from_library_settings(&libraries)
            .expect_err("unknown attribute should be reported");
        assert_eq!(error.record, 1);
        assert!(error.message.contains("unknown catalog attribute"));

        std::fs::write(libraries.work_library.join("CATAL"), b"cell")
            .expect("write incomplete catalog");
        let error = MbkCatalog::from_library_settings(&libraries)
            .expect_err("missing attribute should be reported");
        assert_eq!(error.record, 1);
        assert!(error.message.contains("missing its attribute"));
    }
}
