use anyhow::Context;
use lsp_types::request::{
    HoverRequest, Initialize, Request, SemanticTokensFullRequest, SemanticTokensRangeRequest,
};
use serde_json::Value;

use crate::{
    components::buffer::TruePosition,
    editor::document::FilePath,
    event::{Event, LspResponse},
    lsp_server::LspServer,
};

impl LspServer {
    pub(crate) fn process_response(&mut self, id: u32, params: Value) -> anyhow::Result<()> {
        let str = self
            .pending
            .remove(&id)
            .context(anyhow::anyhow!("No such pending Request for {}", id))?;

        self.app_sender.send(Event::Info(str.to_string()))?;

        match str {
            Initialize::METHOD => self.on_initialize_result(params)?,
            HoverRequest::METHOD => self.on_hover_result(params, id)?,
            SemanticTokensFullRequest::METHOD => self.on_semantic_token_full_result(params, id)?,
            SemanticTokensRangeRequest::METHOD => {
                self.on_semantic_token_range_result(params, id)?
            }
            r => self.app_sender.send(crate::event::Event::Info(format!(
                "\"{r}\" is not implmented in {} yet",
                file!()
            )))?,
        };
        Ok(())
    }
    fn on_initialize_result(&mut self, params: Value) -> anyhow::Result<()> {
        let init_res = serde_json::from_value::<<Initialize as Request>::Result>(params)?;

        self.app_sender
            .send(Event::Info(serde_json::to_string_pretty(&init_res)?))?;

        self.initialized()?;

        std::thread::sleep(std::time::Duration::from_millis(500));

        self.app_sender.send(Event::Lsp(LspResponse::Initialized))?;
        Ok(())
    }
    fn on_hover_result(&mut self, params: Value, id: u32) -> anyhow::Result<()> {
        let (doc_id, position) = *self.get_pending_data::<(FilePath, TruePosition)>(id)?;
        if let Some(hover) = serde_json::from_value::<<HoverRequest as Request>::Result>(params)? {
            self.app_sender
                .send(Event::Lsp(LspResponse::HoverResponse {
                    doc_id,
                    position,
                    hover,
                }))?;
        } else {
            self.app_sender
                .send(Event::Info("No val in hover".to_string()))?;
        }

        Ok(())
    }
    fn on_semantic_token_full_result(&mut self, params: Value, id: u32) -> anyhow::Result<()> {
        let semantic_token_full =
            serde_json::from_value::<<SemanticTokensFullRequest as Request>::Result>(params)?;

        let doc_id = *self.get_pending_data::<FilePath>(id)?;

        let semantic_tokens = match semantic_token_full {
            Some(lsp_types::SemanticTokensResult::Tokens(semantic_tokens)) => semantic_tokens.data,
            Some(lsp_types::SemanticTokensResult::Partial(partial_semantic_tokens)) => {
                self.app_sender.send(Event::Info("partial".to_string()))?;
                partial_semantic_tokens.data
            }
            None => return Ok(()),
        };

        self.app_sender
            .send(Event::Lsp(LspResponse::SemanticTokens {
                doc_id,
                data: semantic_tokens,
            }))?;
        Ok(())
    }
    fn on_semantic_token_range_result(&mut self, params: Value, id: u32) -> anyhow::Result<()> {
        let semantic_token_range =
            serde_json::from_value::<<SemanticTokensRangeRequest as Request>::Result>(params)?;

        // let (doc_id, start, end) = self
        //     .get_pending_data::<(FilePath, Position, Position)>(id)
        //     .map(|b| (b.0, b.1, b.2))?;
        let doc_id = *self.get_pending_data::<FilePath>(id)?;

        let semantic_tokens = match semantic_token_range {
            Some(lsp_types::SemanticTokensRangeResult::Tokens(semantic_tokens)) => {
                semantic_tokens.data
            }
            Some(lsp_types::SemanticTokensRangeResult::Partial(partial_semantic_tokens)) => {
                self.app_sender.send(Event::Info("partial".to_string()))?;
                partial_semantic_tokens.data
            }
            None => return Ok(()),
        };

        self.app_sender
            .send(Event::Lsp(LspResponse::SemanticTokens {
                doc_id,
                // start,
                // end,
                data: semantic_tokens,
            }))?;

        Ok(())
    }
}
