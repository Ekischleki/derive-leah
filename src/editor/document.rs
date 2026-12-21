use std::{
    fs::File,
    io::{BufReader, Write},
    path::PathBuf,
    rc::Rc,
    str::FromStr,
};

use lsp_types::{SemanticToken, Uri};
use ratatui::layout::Rect;
use ropey::Rope;

use crate::components::buffer::TruePosition;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FilePath(PathBuf);

pub struct Document {
    pub file: FilePath,
    pub rope: Rope,
    pub semantic_tokens: Option<Rc<Vec<SemanticToken>>>,
    pub menu_information: Option<(String, Rect, TruePosition)>,
}

impl FilePath {
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }
    pub fn path(&self) -> PathBuf {
        self.0.clone()
    }
    pub fn uri(&self) -> anyhow::Result<Uri> {
        Ok(Uri::from_str(&format!("file://{}", self.0.display()))?)
    }
    pub fn as_string(&self) -> String {
        self.0.display().to_string()
    }
}

impl Document {
    pub fn new(file: FilePath) -> anyhow::Result<Self> {
        Ok(Self {
            rope: Rope::from_reader(BufReader::new(File::open(file.path())?))?,
            file,
            semantic_tokens: None,
            menu_information: None,
        })
    }
    pub fn write(&self) -> anyhow::Result<()> {
        let mut file = std::fs::File::create(self.file.path())?;
        file.write_all(self.rope.to_string().as_bytes())?;
        Ok(())
    }
}
