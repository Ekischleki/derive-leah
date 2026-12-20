use crate::{App, components::finder::Finder};

impl App {
    pub fn search(&mut self) {
        self.compositor.add(
            crate::compositor::ComponentPosition::Floating,
            Finder::new(),
        );
    }
}
