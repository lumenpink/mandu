use dioxus::prelude::*;
use joaju::{ReferenceNote, ReferenceSource};
use std::collections::HashMap;

pub const PREVIEW_CSS: &str = r#"
.joaju-diagram-block {
    background: #ffffff;
    color: #111111;
    padding: 16px;
    border-radius: 8px;
    margin: 16px 0;
    overflow-x: auto;
    display: flex;
    justify-content: center;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);
}
.joaju-diagram-block svg {
    max-width: 100%;
    height: auto;
    display: block;
}
.joaju-table-container {
    width: 100%;
    overflow-x: auto;
    margin: 16px 0;
}
.joaju-academic-table, table {
    width: 100%;
    border-collapse: collapse;
    margin: 12px 0;
    font-size: 14px;
    color: #f0f2f5;
}
.joaju-academic-table th, table th {
    border-top: 2px solid #bd93f9;
    border-bottom: 2px solid #bd93f9;
    padding: 10px 14px;
    font-weight: 600;
    text-align: left;
    background: #1a1b23;
    color: #bd93f9;
}
.joaju-academic-table td, table td {
    border-bottom: 1px solid #2d3039;
    padding: 8px 14px;
    text-align: left;
}
.joaju-academic-table tr:hover, table tr:hover {
    background: #1e1f29;
}
.joaju-compile-error {
    background: #381a1a;
    color: #ff5555;
    border: 1px solid #ff5555;
    padding: 12px 16px;
    border-radius: 6px;
    margin: 16px 0;
    font-family: monospace;
    font-size: 13px;
    white-space: pre-wrap;
}
blockquote {
    border-left: 4px solid #bd93f9;
    margin: 12px 0;
    padding: 6px 16px;
    background: #181922;
    color: #c0c5ce;
}
code {
    background: #1e1f29;
    color: #50fa7b;
    padding: 2px 6px;
    border-radius: 4px;
    font-size: 13px;
}
pre {
    background: #181922;
    padding: 12px;
    border-radius: 6px;
    overflow-x: auto;
}
"#;

#[derive(Props, Clone, PartialEq)]
pub struct NotePreviewProps {
    pub content: String,
    #[props(default)]
    pub references: Option<HashMap<String, mandu_core::refs::ReferenceMd>>,
}

#[must_use]
pub fn markdown_to_html_with_refs(
    markdown: &str,
    references: Option<&HashMap<String, mandu_core::refs::ReferenceMd>>,
) -> String {
    let converted: Option<HashMap<String, ReferenceNote>> = references.map(|refs_map| {
        refs_map
            .iter()
            .map(|(k, v)| {
                let authors: Vec<String> = if let Some(ref aj) = v.authors_json {
                    if aj.starts_with('[') {
                        serde_json::from_str(aj).unwrap_or_else(|_| vec![aj.clone()])
                    } else {
                        vec![aj.clone()]
                    }
                } else {
                    Vec::new()
                };

                (
                    k.clone(),
                    ReferenceNote {
                        citekey: v.citekey.clone(),
                        title: v.title.clone(),
                        authors,
                        year: v.year,
                        doi: v.doi.clone(),
                        publisher: None,
                        journal: None,
                    },
                )
            })
            .collect()
    });

    let source = converted.as_ref().map(ReferenceSource::from);

    joaju::compile_markdown_to_html_with_source(markdown, source).unwrap_or_else(|e| {
        let escaped = e
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        format!(
            "<div class=\"joaju-compile-error\" style=\"color: #ff5555; background: #282a36; padding: 12px; border-radius: 6px;\">Erro de compilação: {escaped}</div>"
        )
    })
}

#[must_use]
pub fn markdown_to_html(markdown: &str) -> String {
    markdown_to_html_with_refs(markdown, None)
}

#[component]
pub fn NotePreview(props: NotePreviewProps) -> Element {
    let rendered = markdown_to_html_with_refs(&props.content, props.references.as_ref());

    rsx! {
        div {
            class: "note-preview",
            id: "note-preview-container",
            style: "flex: 1; padding: 16px; overflow-y: auto; background: #121316; color: #e1e3e8; font-family: sans-serif; line-height: 1.6;",
            style { "{PREVIEW_CSS}" }
            div {
                dangerous_inner_html: "{rendered}",
            }
        }
    }
}
