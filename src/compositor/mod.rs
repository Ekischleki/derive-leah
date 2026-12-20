use std::collections::BTreeMap;

use ratatui::layout::Size;

use crate::components::UIComponentTrait;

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
    pub fn swap_back(&mut self) {
        let i = self.main_components.len().saturating_sub(1);
        self.main_components.swap(0, i);
    }
}
