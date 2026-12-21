use ratatui::layout::Position;
use ropey::Rope;

use crate::{Context, components::buffer::TextBuffer, editor::Cursor};

impl TextBuffer {
    pub fn cursor_up(&mut self, _rope: &Rope) {
        self.true_cursor.y = self.true_cursor.y.saturating_sub(1);
    }

    pub fn cursor_down(&mut self, rope: &Rope) {
        self.true_cursor.y = (self.true_cursor.y + 1).min(rope.len_lines().saturating_sub(1));
    }
    pub fn cursor_left(&mut self, _rope: &Rope) {
        self.true_cursor.x = self.true_cursor.y.saturating_sub(1);
        self.extend = self.true_cursor.x;
    }
    pub fn cursor_right(&mut self, rope: &Rope) {
        self.true_cursor.x =
            (self.true_cursor.x + 1).min(rope.line(self.true_cursor.y).len_chars() - 1);
        self.extend = self.true_cursor.x;
    }

    pub fn cursor_extend(&mut self, rope: &Rope) {
        self.extend = rope.get_line(self.true_cursor.y).unwrap().len_chars() - 1;
    }

    pub fn set_line<'a, 'b>(&'a mut self, line: &'b str, rope: &Rope) {
        if line != "0" {
            self.true_cursor.y = line
                .parse::<usize>()
                .unwrap()
                .saturating_sub(1)
                .min(rope.len_lines() - 1);
            self.true_cursor.x = 0;
        }
    }

    pub fn handle_scroll(&mut self) {
        if self.true_cursor.y < self.scroll.y {
            self.scroll.y = self.true_cursor.y;
        }
        if let Some(last_rect) = self.last_rect.get() {
            if self.true_cursor.y > (self.scroll.y + last_rect.height as usize - 1) {
                self.scroll.y = self.true_cursor.y - last_rect.height as usize + 1;
            }
        }
    }
    pub(crate) fn update_show_cursor(&mut self) {
        self.show_cursor = Position {
            x: (self.true_cursor.x.min(self.extend) - self.scroll.x) as u16,
            y: (self.true_cursor.y - self.scroll.y) as u16,
        }
    }

    pub(crate) fn update_app_cursor<'a, 'b>(&'a self, ctx: &'b mut Context) {
        if let Some(last_rect) = self.last_rect.get() {
            ctx.editor.cursor = Some(Cursor {
                position: self.show_cursor,
                rect: last_rect,
                scroll: self.scroll.y,
            });
        }
    }

    pub(crate) fn update_cursor(&mut self, ctx: &mut Context) {
        let rope = self.get_rope(ctx).unwrap();
        self.handle_scroll();
        self.cursor_extend(rope);
        self.update_show_cursor();
        self.update_app_cursor(ctx);
    }
}
