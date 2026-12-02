use std::{path::Path, sync::LazyLock};

use exiftool::{ExifTool, ExifToolError};

use crate::models::metadata::{Metadata, changes::MetadataChanges};

/// Sandboxed path inside flatpak
static EXIFTOOL_PATH: &str = "/app/exiftool";

static EXIFTOOL_PATH_ERROR: &str = "Should be able to create an ExifTool path";

static EXIFTOOL: LazyLock<ExifTool> = LazyLock::new(|| {
    ExifTool::with_executable(Path::new(EXIFTOOL_PATH)).expect(EXIFTOOL_PATH_ERROR)
});

// TODO: maybe refactor to PathBuf
pub struct ExifService<'a> {
    path: &'a Path,
}

impl<'a> ExifService<'a> {
    pub fn new(path: &'a str) -> Self {
        Self {
            path: Path::new(path),
        }
    }

    /// Returns all the metadata fields
    pub fn read_all(&self) -> Result<Metadata, ExifToolError> {
        // EXIFTOOL.read_metadata(self.path, &["-n"])
        EXIFTOOL.read_metadata(self.path, &[])
    }

    pub fn apply(&self, changes: &MetadataChanges) -> Result<(), ExifToolError> {
        // Implementation details borrowed from `write_tag`

        // Vec<String> first to avoid lifetime issues
        let mut args: Vec<String> = Vec::new();

        for change in changes.entries() {
            let (tag, value) = change;
            args.push(format!("-{tag}={value}"));
        }

        // Convert to Vec<&str> because is what `execute_raw` expects
        let mut args: Vec<&str> = args.iter().map(String::as_str).collect();

        args.push("-overwrite_original");
        let path = self.path.to_string_lossy();
        args.push(path.as_ref());

        EXIFTOOL.execute_raw(&args)?;

        Ok(())
    }
}
