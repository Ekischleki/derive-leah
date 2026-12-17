use crate::{App, components::buffer, compositor::ComponentPosition};

impl App {
    pub(crate) fn open_file(&mut self, path: String) -> anyhow::Result<()> {
        let mut full_path = std::env::current_dir()?;
        full_path.push(path);
        if full_path.try_exists()? {
            let doc_id = self.editor.add_doc(full_path.clone())?;

            self.compositor
                .add(ComponentPosition::Main, buffer::TextBuffer::new(doc_id));
        }
        Ok(())
    }
}
