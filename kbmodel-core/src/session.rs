//! The data seam: everything an analysis caller needs from storage,
//! loaded once, owned here, with IO failures as results instead of
//! panics.
//!
//! [`Session::load`] takes a *resolved* data directory — the caller
//! decides where data lives (the REPL passes `static/` relative to the
//! working directory; a packaged GUI resolves its install directory
//! instead), so nothing in core reaches into the process's CWD.
//!
//! Two adapters feed the same analysis module: the filesystem through
//! [`Session::load`], and in-memory fixtures through
//! [`Session::in_memory`] — tests and embedders skip the filesystem
//! entirely.

use crate::data_dir::DataFetch;
use crate::language_data::LanguageData;
use crate::layout::layout::Layout;
use std::collections::HashMap;
use std::fs::{
    read_dir,
    read_to_string,
};
use std::path::{
    Path,
    PathBuf,
};

/// Everything the analysis path needs from storage, loaded once.
#[derive(Debug)]
pub struct Session
{
    /// Corpus frequencies for the loaded language.
    pub language_data: LanguageData,

    /// Every layout in the language's directory, keyed by file stem.
    pub layouts: HashMap<String, Layout>,

    /// The layout the caller is working on — the state a remapping
    /// front-end mutates while the app is open.
    active: Option<String>,
}

/// Why a session could not be loaded, or an operation on it failed.
/// IO failures carry the path that failed, so a caller can report
/// exactly what was missing.
#[derive(Debug)]
pub enum SessionError
{
    /// A path could not be read.
    Io
    {
        path: PathBuf,
        source: std::io::Error,
    },

    /// A file was read but did not deserialize.
    Json
    {
        path: PathBuf,
        source: serde_json::Error,
    },

    /// No layout is stored under this name.
    UnknownLayout(String),
}

impl std::fmt::Display for SessionError
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        match self
        {
            | Self::Io { path, source } =>
            {
                write!(f, "could not read {}: {source}", path.display())
            },
            | Self::Json { path, source } =>
            {
                write!(f, "could not parse {}: {source}", path.display())
            },
            | Self::UnknownLayout(name) => write!(f, "unknown layout \"{name}\""),
        }
    }
}

impl std::error::Error for SessionError
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)>
    {
        match self
        {
            | Self::Io { source, .. } => Some(source),
            | Self::Json { source, .. } => Some(source),
            | Self::UnknownLayout(_) => None,
        }
    }
}

impl Session
{
    /// Load layouts and language data once from a resolved data
    /// directory: `<data_dir>/layouts/<language>/*.txt` for the
    /// layouts, `<data_dir>/language_data/<language>.json` for the
    /// corpus. The language name is matched case-insensitively.
    pub fn load(data_dir: &Path, language: &str) -> Result<Self, SessionError>
    {
        let language = language.to_lowercase();

        let layouts_dir = data_dir.join("layouts").join(language.as_str());

        let language_path = data_dir
            .join("language_data")
            .join(format!("{}.json", language.as_str()));

        let mut layouts = HashMap::new();

        for entry in read_dir(&layouts_dir).map_err(|source| {
            SessionError::Io {
                path: layouts_dir.clone(),
                source,
            }
        })?
        {
            let entry = entry.map_err(|source| {
                SessionError::Io {
                    path: layouts_dir.clone(),
                    source,
                }
            })?;

            let path = entry.path();

            if path.extension().and_then(|e| e.to_str()) != Some("txt")
            {
                continue;
            }

            // A layout is keyed by its file stem; a name that is not
            // valid UTF-8 cannot be a key, so such an entry is skipped
            // rather than killing the whole load.
            let Some(name) = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .map(str::to_string)
            else
            {
                continue;
            };

            let contents = read_to_string(&path).map_err(|source| {
                SessionError::Io {
                    path: path.clone(),
                    source,
                }
            })?;

            layouts.insert(name, DataFetch::parse_layout(contents.as_str()));
        }

        let contents = read_to_string(&language_path).map_err(|source| {
            SessionError::Io {
                path: language_path.clone(),
                source,
            }
        })?;

        let language_data = serde_json::from_str(contents.as_str()).map_err(|source| {
            SessionError::Json {
                path: language_path,
                source,
            }
        })?;

        Ok(Self {
            language_data,
            layouts,
            active: None,
        })
    }

    /// Build a session from data already in memory — the fixture
    /// adapter: tests and embedders skip the filesystem entirely.
    pub fn in_memory(language_data: LanguageData, layouts: HashMap<String, Layout>) -> Self
    {
        Self {
            language_data,
            layouts,
            active: None,
        }
    }

    /// The layout stored under `name`, if any.
    pub fn layout(&self, name: &str) -> Option<&Layout>
    {
        self.layouts.get(name)
    }

    /// Make `name` the active layout — the one a remapping front-end
    /// edits. Fails with [`SessionError::UnknownLayout`] (leaving the
    /// previous active layout in place) if there is no such layout.
    pub fn set_active(&mut self, name: &str) -> Result<(), SessionError>
    {
        if self.layouts.contains_key(name)
        {
            self.active = Some(name.to_string());

            Ok(())
        }
        else
        {
            Err(SessionError::UnknownLayout(name.to_string()))
        }
    }

    /// The active layout, once one has been set.
    pub fn active(&self) -> Option<&Layout>
    {
        self.active
            .as_deref()
            .and_then(|name| self.layouts.get(name))
    }
}
