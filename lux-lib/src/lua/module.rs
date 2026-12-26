use std::{
    collections::HashSet,
    fmt::Display,
    path::{Component, Path, PathBuf},
    str::FromStr,
};

use miette::Diagnostic;
use path_slash::PathBufExt;
use serde::Deserialize;
use thiserror::Error;
use walkdir::WalkDir;

use crate::target::c_dylib_extension;

#[derive(Debug, PartialEq, Eq, Deserialize, Default, Clone, Hash)]
pub struct Module(String);

impl Module {
    pub fn to_lua_path(&self) -> PathBuf {
        self.to_file_path(".lua")
    }

    pub fn to_lua_init_path(&self) -> PathBuf {
        self.to_path_buf().join("init.lua")
    }

    pub fn to_luau_path(&self) -> PathBuf {
        self.to_file_path(".luau")
    }

    pub fn to_luau_init_path(&self) -> PathBuf {
        self.to_path_buf().join("init.luau")
    }

    pub fn to_lib_path(&self) -> PathBuf {
        self.to_file_path(&format!(".{}", c_dylib_extension()))
    }

    fn to_path_buf(&self) -> PathBuf {
        PathBuf::from(self.0.replace('.', std::path::MAIN_SEPARATOR_STR))
    }

    pub(crate) fn to_dir_path(&self) -> PathBuf {
        if let Some((dir, _)) = self.0.rsplit_once('.') {
            Module(dir.to_string())
                .to_path_buf()
                .components()
                .filter_map(|component| match component {
                    Component::Normal(component) => Some(component),
                    _ => None,
                })
                .collect()
        } else {
            PathBuf::new()
        }
    }

    pub(crate) fn to_file_path(&self, extension: &str) -> PathBuf {
        PathBuf::from(self.0.replace('.', std::path::MAIN_SEPARATOR_STR) + extension)
    }

    pub fn from_pathbuf(path: PathBuf) -> Result<Self, ParseError> {
        let extension = path
            .extension()
            .map(|ext| ext.to_string_lossy().to_string())
            .unwrap_or("".into());
        let module = path
            .to_string_lossy()
            .trim_end_matches(format!("init.{extension}").as_str())
            .trim_end_matches(format!(".{extension}").as_str())
            .trim_end_matches(std::path::MAIN_SEPARATOR_STR)
            .replace(std::path::MAIN_SEPARATOR_STR, ".");
        if module.is_empty() {
            Err(ParseError::EmptyModule(path.to_slash_lossy().to_string()))
        } else {
            Ok(Module(module))
        }
    }

    pub fn join(&self, other: &Module) -> Module {
        Module(format!("{}.{}", self.0, other.0))
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub(crate) fn detect(
        root: &Path,
        extensions: &[&str],
        exclude: &HashSet<PathBuf>,
    ) -> Vec<Result<(Self, PathBuf), ParseError>> {
        WalkDir::new(root)
            .into_iter()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_type().is_file())
            .map(|entry| entry.into_path())
            .filter(|path| {
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| extensions.contains(&ext))
                    && !exclude.contains(path)
            })
            .map(|path| {
                let mut relative = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
                if relative
                    .parent()
                    .is_none_or(|parent| parent.as_os_str().is_empty())
                {
                    relative.set_extension("");
                }
                Self::from_pathbuf(relative).map(|module| (module, path))
            })
            .collect()
    }
}

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum ParseError {
    #[error("path '{0}' resulted in an empty Lua module.")]
    EmptyModule(String),
    #[error("cannot parse a Lua module from an empty string")]
    EmptyString,
}

impl FromStr for Module {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Err(ParseError::EmptyString)
        } else {
            Ok(Module(s.into()))
        }
    }
}

impl Display for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
