use ratatui::widgets::{Paragraph, Widget};

use crate::components::UIComponentTrait;

pub struct TopBar;

impl UIComponentTrait for TopBar {
    fn redraw(&self, _ctx: &mut crate::Context) -> bool {
        true
    }

    fn is_visible(&self, _ctx: &mut crate::Context) -> bool {
        true
    }

    fn render(
        &self,
        area: ratatui::prelude::Rect,
        buffer: &mut ratatui::prelude::Buffer,
        ctx: &mut crate::Context,
    ) {
        let cur_dir_len = ctx.editor.current_dir.display().to_string().len();
        let str = ctx
            .editor
            .buffers
            .iter()
            .map(|(_, doc)| doc.file.as_string())
            .map(|str| str[cur_dir_len..].to_string())
            .map(|str| format!("..{str}"))
            .collect::<Vec<String>>()
            .join(" | ");

        Paragraph::new(str).render(area, buffer);
    }
}
