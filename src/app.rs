use crossterm::event::KeyEvent;
use ratatui::{buffer::Buffer, layout::Size};

use crate::{compositor::Compositor, editor::Editor, event::Event};

pub struct Context<'e> {
    pub editor: &'e mut Editor,
    pub sender: &'e mut kanal::Sender<Event>,
    pub log: &'e Vec<String>,
}

pub struct App {
    pub compositor: Compositor,
    pub sender: kanal::Sender<Event>,
    pub receiver: kanal::Receiver<Event>,
    pub editor: Editor,
    pub log: Vec<String>,
}

impl App {
    pub fn new(size: Size) -> anyhow::Result<Self> {
        let (sender, receiver) = kanal::bounded(16);
        let key_sender = sender.clone();

        std::thread::spawn(move || {
            loop {
                key_sender
                    .send(Event::Terminal(crossterm::event::read().unwrap()))
                    .unwrap();
            }
        });

        Ok(Self {
            compositor: Compositor::new(size),
            editor: Editor::new()?,
            receiver,
            sender,
            log: vec![],
        })
    }

    pub fn render(&mut self, buffer: &mut Buffer) {
        let App {
            compositor,
            editor,
            sender,
            log,
            ..
        } = self;
        compositor.render(
            buffer,
            &mut Context {
                editor,
                sender,
                log,
            },
        );
    }

    pub fn process_key_event(&mut self, key_event: KeyEvent) -> Option<KeyEvent> {
        let App {
            compositor,
            editor,
            sender,
            log,
            ..
        } = self;

        compositor.process_key_event(
            key_event,
            &mut Context {
                editor,
                sender,
                log,
            },
        )
    }
}
