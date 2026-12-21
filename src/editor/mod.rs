use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufReader, Read},
    path::PathBuf,
};

use kanal::Sender;
use ratatui::layout::{Position, Rect};
use ropey::Rope;

use crate::{
    components::bottombar::BottomBarTask,
    editor::document::{Document, FilePath},
    keys::{KeyMap, Mode},
    lsp_server::EditorRequest,
};

mod document;
mod mode;

#[derive(PartialEq, PartialOrd, Eq, Ord, Clone, Copy)]
pub struct DocumentId(usize);

pub struct LspConnection {
    pub name: String,
    pub sender: Sender<EditorRequest>,
}

#[derive(Clone, Copy)]
pub struct Cursor {
    pub position: Position,
    pub rect: Rect,
    pub scroll: usize,
}

pub struct Editor {
    pub buffers: BTreeMap<DocumentId, Document>,
    pub lsp_connections: Vec<LspConnection>,
    pub key_map: KeyMap,
    pub bartask: BottomBarTask,
    pub cursor: Option<Cursor>,
    pub current_dir: PathBuf,
    pub mode: Mode,
    pub quit: bool,
}

impl Editor {
    pub fn new() -> anyhow::Result<Self> {
        let mut file = File::open("keys.toml")?;
        let mut text = String::new();
        file.read_to_string(&mut text)?;
        Ok(Self {
            buffers: BTreeMap::new(),
            lsp_connections: vec![],
            key_map: KeyMap::load(text)?,
            bartask: BottomBarTask::Display,
            mode: Mode::Normal,
            current_dir: std::env::current_dir()?,
            cursor: None,
            quit: false,
        })
    }
    pub fn add_doc(&mut self, path: PathBuf) -> anyhow::Result<DocumentId> {
        let id = DocumentId(self.buffers.len());
        self.buffers.insert(
            id,
            Document {
                rope: Rope::from_reader(BufReader::new(File::open(path.clone())?))?,
                file: FilePath::new(path),
                semantic_tokens: None,
                menu_information: None,
            },
        );
        Ok(id)
    }
    pub fn write(&mut self) -> anyhow::Result<()> {
        for (_, doc) in self.buffers.iter() {
            doc.write()?;
        }
        Ok(())
    }
}
