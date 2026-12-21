use std::{
    cell::Cell,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use crossterm::event::KeyCode;
use ignore::{WalkBuilder, WalkState};
use nucleo::{Config, Nucleo, Utf32String};
use ratatui::{
    layout::{Constraint, Direction, Layout, Position, Spacing},
    style::{Color::Black, Stylize},
    symbols::merge::MergeStrategy,
    widgets::{Block, List, ListItem, Paragraph, Widget},
};

use crate::{components::UIComponentTrait, editor::Cursor};

pub struct Finder {
    string: String,
    snapshot: Cell<Vec<String>>,
    matcher: Nucleo<String>,
    cancel_walk: Arc<AtomicBool>,
    selected: usize,
    visible: bool,
    cursor: usize,
}

impl Finder {
    pub fn new() -> Self {
        let matcher = Nucleo::new(Config::DEFAULT, Arc::new(|| {}), None, 1);
        let injector = matcher.injector();
        let cancel_walk = Arc::new(AtomicBool::new(false));
        let cancel_clone = cancel_walk.clone();

        std::thread::spawn(move || {
            WalkBuilder::new(".").build_parallel().run(|| {
                let injector = injector.clone();
                let cancel = Arc::clone(&cancel_clone);

                Box::new(move |entry| {
                    if cancel.load(Ordering::Relaxed) {
                        return WalkState::Quit;
                    }
                    if let Ok(entry) = entry {
                        if entry.file_type().map_or(false, |ft| ft.is_file()) {
                            let path = entry.path().to_string_lossy().into_owned();
                            // Push item and populate column 0 for fuzzy matching
                            injector.push(path, |p, cols| {
                                cols[0] = Utf32String::from(p.as_str());
                            });
                        }
                    }
                    WalkState::Continue
                })
            });
        });

        Self {
            string: String::new(),
            visible: true,
            snapshot: Cell::new(vec![]),
            matcher,
            cancel_walk,
            selected: 0,
            cursor: 0,
        }
    }

    fn list_items(&self, height: u32) -> Vec<ListItem<'_>> {
        let snapshot = self.matcher.snapshot();
        let mut strings = snapshot
            .matched_items(0..height.min(snapshot.matched_item_count()))
            .map(|item| item.data.to_string())
            .collect::<Vec<String>>();

        strings.sort();

        self.snapshot.set(strings.clone());

        strings
            .into_iter()
            .enumerate()
            .map(|(i, s)| {
                if i == self.selected {
                    ListItem::new(format!("> {s}")).bg(Black)
                } else {
                    ListItem::new(format!("  {s}"))
                }
            })
            .collect()
    }

    fn try_open(&mut self, ctx: &mut crate::Context) {
        if let Some(str) = self.snapshot.get_mut().get(self.selected).cloned() {
            ctx.sender
                .send(crate::event::Event::Command(crate::event::CommandEvent {
                    cmd: "open".to_string(),
                    args: crate::event::StringOrNums::String(str),
                }))
                .unwrap();
            self.visible = false;
        }
    }
}

impl UIComponentTrait for Finder {
    fn redraw(&self, _ctx: &mut crate::Context) -> bool {
        self.visible
    }

    fn kb_input(
        &mut self,
        key_event: crossterm::event::KeyEvent,
        ctx: &mut crate::Context,
    ) -> Option<crossterm::event::KeyEvent> {
        match key_event.code {
            KeyCode::Esc => self.visible = false,
            KeyCode::Backspace if self.string.pop().is_some() => {
                self.cursor = self.cursor.saturating_sub(1);
                self.matcher.pattern.reparse(
                    0,
                    &self.string,
                    nucleo::pattern::CaseMatching::Smart,
                    nucleo::pattern::Normalization::Smart,
                    false,
                );
            }
            KeyCode::Char(ch) => {
                self.string.insert(self.cursor, ch);
                self.cursor += 1;
                self.matcher.pattern.reparse(
                    0,
                    &self.string,
                    nucleo::pattern::CaseMatching::Smart,
                    nucleo::pattern::Normalization::Smart,
                    true,
                );
            }
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.selected = self.selected.saturating_add(1),
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = self.cursor.saturating_add(1),

            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.string.len(),
            KeyCode::Enter => self.try_open(ctx),
            _ => return Some(key_event),
        }
        self.matcher.tick(10);
        None
    }

    fn captures_input(&self, _ctx: &mut crate::Context) -> bool {
        self.visible
    }

    fn is_visible(&self, _ctx: &mut crate::Context) -> bool {
        self.visible
    }

    fn render(
        &self,
        area: ratatui::prelude::Rect,
        buffer: &mut ratatui::prelude::Buffer,
        ctx: &mut crate::Context,
    ) {
        let [left, right] = Layout::new(
            Direction::Horizontal,
            [Constraint::Fill(1), Constraint::Fill(1)],
        )
        .spacing(Spacing::Overlap(1))
        .areas(area);

        let [input, list] = Layout::new(
            Direction::Vertical,
            [Constraint::Length(3), Constraint::Fill(1)],
        )
        .spacing(Spacing::Overlap(1))
        .areas(left);

        Paragraph::new(self.string.clone())
            .block(Block::bordered().merge_borders(MergeStrategy::Exact))
            .render(input, buffer);

        List::new(self.list_items(area.height as u32))
            .block(Block::bordered().merge_borders(MergeStrategy::Exact))
            .render(list, buffer);

        Block::bordered()
            .merge_borders(MergeStrategy::Exact)
            .render(right, buffer);

        ctx.editor.cursor = Some(Cursor {
            position: Position::new(1 + self.cursor as u16, 1),
            rect: area,
            scroll: 0,
        });
    }
}

impl Drop for Finder {
    fn drop(&mut self) {
        self.cancel_walk.store(true, Ordering::Relaxed);
    }
}
