use std::{any::Any, collections::BTreeMap};

use ratatui::layout::Size;

use crate::{
    components::{UIComponentTrait, buffer::TextBuffer},
    editor::document::FilePath,
};

mod input_processing;
mod rendering;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ComponentPosition {
    TopBar,
    BottomBar,
    Leftpanel,
    Rightpanel,
    Floating,
    Main,
}

pub struct Compositor {
    components: BTreeMap<ComponentPosition, Box<dyn UIComponentTrait>>,
    main_components: Vec<Box<dyn UIComponentTrait>>,
    pub size: Size,
}

impl Compositor {
    pub fn new(size: Size) -> Self {
        Self {
            components: BTreeMap::new(),
            main_components: Vec::new(),
            size,
        }
    }
    pub fn add(&mut self, position: ComponentPosition, component: impl UIComponentTrait) {
        let component = Box::new(component);
        match position {
            ComponentPosition::Main => self.main_components.insert(0, component),
            _ => {
                let _ = self.components.insert(position, component);
            }
        }
    }
    pub fn remove_main(&mut self, index: usize) {
        self.main_components.remove(index);
    }
    pub fn swap_back(&mut self) {
        let i = self.main_components.len().saturating_sub(1);
        self.main_components.swap(0, i);
    }
    pub fn get_buffer_id(&self) -> Option<(usize, FilePath)> {
        for (i, comp) in self.main_components.iter().enumerate() {
            let any_ref: &dyn Any = comp.as_ref();
            if let Some(tb) = any_ref.downcast_ref::<TextBuffer>() {
                return Some((i, tb.file()));
            }
        }
        None
    }
}
