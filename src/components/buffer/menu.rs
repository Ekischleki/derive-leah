use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Stylize},
    text::{Line, Text},
    widgets::{Block, Clear, Paragraph, Widget},
};

use crate::components::buffer::TextBuffer;

const MODERN_INFO_BOX: bool = true;

impl TextBuffer {
    pub fn render_menu_internal(&self, mut area: Rect, buffer: &mut Buffer, menu_info: String) {
        let bg_block = if MODERN_INFO_BOX {
            area.height += 2;
            area.width += 2;
            Block::bordered().border_type(ratatui::widgets::BorderType::Rounded)
        } else {
            Block::new().bg(Color::Black)
        };
        Clear.render(area, buffer);

        Paragraph::new(Text::from(
            menu_info.split('\n').map(Line::from).collect::<Vec<Line>>(),
        ))
        .block(bg_block)
        .render(area, buffer);
    }
}
