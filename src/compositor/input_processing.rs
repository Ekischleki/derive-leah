use std::collections::HashSet;

use crossterm::event::KeyEvent;

use crate::{Context, compositor::Compositor, event::CommandEvent};

impl Compositor {
    // pub fn update_capture_components(&mut self, ctx: &mut Context) {
    //     let mut capture_components = self
    //         .components
    //         .iter()
    //         .enumerate()
    //         .filter(|(_, item)| item.component.captures_input(ctx))
    //         .map(|(i, _)| i)
    //         .collect::<HashSet<usize>>();

    //     let mut input_component_stack = vec![];
    //     for index in &self.input_component_stack {
    //         if capture_components.remove(index) {
    //             input_component_stack.push(*index);
    //         }
    //     }
    //     input_component_stack.append(&mut capture_components.into_iter().collect());
    //     self.input_component_stack = input_component_stack;
    // }

    pub fn process_key_event(
        &mut self,
        key_event: KeyEvent,
        ctx: &mut crate::Context,
    ) -> Option<KeyEvent> {
        let mut key_event = Some(key_event);

        let main_iter = self
            .components
            .iter_mut()
            .map(|(_, c)| c)
            .chain(self.main_components.first_mut());

        for comp in main_iter {
            if let Some(ke) = key_event
                && comp.captures_input(ctx)
                && comp.is_visible(ctx)
            {
                key_event = comp.kb_input(ke, ctx);
            }
        }

        key_event
    }

    pub fn process_command_event(&mut self, command: CommandEvent, ctx: &mut crate::Context) {
        let main_iter = self
            .components
            .iter_mut()
            .map(|(_, c)| c)
            .chain(self.main_components.first_mut());

        for comp in main_iter {
            comp.command_input(command.clone(), ctx);
        }
    }
}
