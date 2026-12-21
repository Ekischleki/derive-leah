use crate::{
    App,
    editor::{LspConnection, document::FilePath},
    lsp_server::{EditorRequest, spawn_server},
};

impl App {
    pub(crate) fn spawn_lsp(&mut self) -> anyhow::Result<()> {
        let name = "rust-analyzer".to_string();
        let sender = spawn_server(name.clone(), self.sender.clone())?;
        sender.send(crate::lsp_server::EditorRequest::Init).unwrap();
        self.editor
            .lsp_connections
            .push(LspConnection { name, sender });
        Ok(())
    }
    pub(crate) fn hover(&mut self) -> anyhow::Result<()> {
        if let Some(((lsp_con, cursor), (_, file))) = self
            .editor
            .lsp_connections
            .first()
            .zip(self.editor.cursor)
            .zip(self.compositor.get_buffer_id())
        {
            let uri = self.buffers.0.get(&file).unwrap().file.uri()?;

            lsp_con
                .sender
                .send(crate::lsp_server::EditorRequest::Hover {
                    uri,
                    line: cursor.position.y as u32 + cursor.scroll as u32,
                    index: cursor.position.x as u32,
                    file,
                })?;
        }
        Ok(())
    }
    pub(crate) fn full_semantic_tokens(&mut self, file: FilePath) -> anyhow::Result<()> {
        if let Some(lsp_con) = self.editor.lsp_connections.first() {
            let uri = self.buffers.0.get(&file).unwrap().file.uri()?;
            lsp_con
                .sender
                .send(EditorRequest::SemanticTokenDocument { uri, file })?;
        }
        Ok(())
    }
}
