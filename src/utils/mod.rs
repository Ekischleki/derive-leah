use lsp_types::Hover;
use ratatui::layout::Rect;

pub fn hover_to_string(hover: Hover) -> (Rect, String) {
    let from_marked_string = |mark_str| match mark_str {
        lsp_types::MarkedString::String(str) => str,
        lsp_types::MarkedString::LanguageString(lang_str) => lang_str.value,
    };

    let str = match hover.contents {
        lsp_types::HoverContents::Scalar(mark_str) => from_marked_string(mark_str),
        lsp_types::HoverContents::Array(array) => array
            .into_iter()
            .map(from_marked_string)
            .map(|str| ["--------".to_string(), str])
            .flatten()
            .skip(1)
            .collect::<Vec<String>>()
            .join("\n"),
        lsp_types::HoverContents::Markup(content) => content.value,
    };
    let height = str.chars().filter(|c| c == &'\n').count() as u16 + 1;
    let width = str
        .lines()
        .max_by_key(|s| s.len())
        .map(|s| s.len())
        .unwrap_or_default() as u16
        + 1;

    let rect = Rect {
        width,
        height,
        ..Default::default()
    };

    (rect, str)
}
