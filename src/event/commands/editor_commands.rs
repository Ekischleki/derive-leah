use crate::{App, components::buffer, compositor::ComponentPosition};

impl App {
    pub(crate) fn open_file(&mut self, path: String) -> anyhow::Result<()> {
        let mut full_path = self.editor.current_dir.clone();
        full_path.push(path);
        if full_path.try_exists()? {
            let doc_id = self.editor.add_doc(full_path.clone())?;

            self.compositor
                .add(ComponentPosition::Main, buffer::TextBuffer::new(doc_id));

            if !self.editor.lsp_connections.is_empty() {
                self.full_semantic_tokens(doc_id)?;
            }
        }
        Ok(())
    }
    pub(crate) fn close_first_main(&mut self) {
        if let Some((index, id)) = self.compositor.get_buffer_id() {
            self.editor.buffers.remove(&id);
            self.compositor.remove_main(index);
        }
    }
}
