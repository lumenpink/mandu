//! Wrapper de ratatui-textarea e escape hatch para $EDITOR.
//!
//! É também o editor de Markdown registrado na casca (#55): implementa
//! `mandu_core::shell::DocumentEditor`, recebendo bytes + metadados e
//! devolvendo bytes, sem falar com disco.

use mandu_core::shell::{Document, DocumentEditor, DocumentMeta, EditorDescriptor, EditorError};
use ratatui_textarea::{CursorMove, TextArea, WrapMode};

/// Descritor do editor de Markdown na casca: registrado por extensão/MIME.
pub const MARKDOWN_EDITOR_DESCRIPTOR: EditorDescriptor = EditorDescriptor {
    id: "markdown",
    extensions: &["md", "markdown", "txt"],
    mime_types: &["text/markdown", "text/plain"],
};

/// Regra de lista mora no core (mandu#70); reexportada aqui para quem
/// já importava de `editor`.
pub use mandu_core::editor_lists::{
    parse_list_prefix, renumber_ordered_list, ListKind, ListPrefixInfo,
};

pub struct Editor<'a> {
    pub textarea: TextArea<'a>,
    meta: Option<DocumentMeta>,
}

impl Default for Editor<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl Editor<'_> {
    #[must_use]
    pub fn new() -> Self {
        let mut textarea = TextArea::default();
        textarea.set_wrap_mode(WrapMode::WordOrGlyph);
        Self {
            textarea,
            meta: None,
        }
    }

    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let lines: Vec<String> = text.lines().map(ToString::to_string).collect();
        let mut textarea = TextArea::new(lines);
        textarea.set_wrap_mode(WrapMode::WordOrGlyph);
        Self {
            textarea,
            meta: None,
        }
    }

    #[must_use]
    pub fn get_text(&self) -> String {
        self.textarea.lines().join("\n")
    }

    /// Processa o pressionamento de Enter de forma inteligente para listas com indentação e renumeração.
    pub fn handle_smart_enter(&mut self) -> bool {
        let cursor = self.textarea.cursor();
        let row = cursor.0;
        let col = cursor.1;
        let lines = self.textarea.lines();
        let current_line = match lines.get(row) {
            Some(l) => l.clone(),
            None => return false,
        };

        let prefix_info = match parse_list_prefix(&current_line) {
            Some(p) => p,
            None => return false,
        };

        let mut lines = self.textarea.lines().to_vec();
        let col = col.min(current_line.len());
        let after_marker = &current_line[prefix_info.marker_len..];

        // Se o marcador estiver vazio (Enter em item sem texto encerra a lista)
        if after_marker.trim().is_empty() {
            lines[row] = String::new();

            if let ListKind::Ordered(_) = prefix_info.kind {
                renumber_ordered_list(&mut lines, row + 1, &prefix_info.indent, 1);
            }

            let mut textarea = TextArea::new(lines);
            textarea.set_wrap_mode(WrapMode::WordOrGlyph);
            textarea.move_cursor(CursorMove::Jump(row as u16, 0));
            self.textarea = textarea;
            return true;
        }

        let byte_col = current_line
            .char_indices()
            .nth(col)
            .map(|(b, _)| b)
            .unwrap_or(current_line.len());

        let left = current_line[..byte_col].to_string();
        let right = current_line[byte_col..].to_string();

        let (new_prefix, next_num_opt) = match prefix_info.kind {
            ListKind::Unordered(b) => (format!("{}{b} ", prefix_info.indent), None),
            ListKind::Checklist(b) => (format!("{}{b} [ ] ", prefix_info.indent), None),
            ListKind::Ordered(num) => {
                let next_num = num + 1;
                (
                    format!("{}{next_num}. ", prefix_info.indent),
                    Some(next_num),
                )
            }
        };

        lines[row] = left;
        let new_line = format!("{new_prefix}{right}");
        lines.insert(row + 1, new_line);

        if let Some(next_num) = next_num_opt {
            renumber_ordered_list(&mut lines, row + 2, &prefix_info.indent, next_num + 1);
        }

        let new_col = new_prefix.len();
        let mut textarea = TextArea::new(lines);
        textarea.set_wrap_mode(WrapMode::WordOrGlyph);
        textarea.move_cursor(CursorMove::Jump((row + 1) as u16, new_col as u16));
        self.textarea = textarea;
        true
    }
}

impl DocumentEditor for Editor<'_> {
    fn descriptor(&self) -> EditorDescriptor {
        MARKDOWN_EDITOR_DESCRIPTOR
    }

    fn load(&mut self, document: Document) -> Result<(), EditorError> {
        if !MARKDOWN_EDITOR_DESCRIPTOR.accepts(&document.meta) {
            return Err(EditorError::Unsupported {
                name: document.meta.name,
                mime: document.meta.mime,
            });
        }
        // Valida antes de tocar no buffer: documento inválido preserva o
        // conteúdo anterior do editor.
        let text = String::from_utf8(document.bytes).map_err(|_| EditorError::InvalidUtf8)?;
        let lines: Vec<String> = text.lines().map(ToString::to_string).collect();
        let mut textarea = TextArea::new(lines);
        textarea.set_wrap_mode(WrapMode::WordOrGlyph);
        self.textarea = textarea;
        self.meta = Some(document.meta);
        Ok(())
    }

    fn content_bytes(&self) -> Vec<u8> {
        self.get_text().into_bytes()
    }

    fn meta(&self) -> Option<&DocumentMeta> {
        self.meta.as_ref()
    }
}
