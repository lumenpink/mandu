//! Mandu GUI — Interface Gráfica GPU nativa e multi-plataforma.

pub mod views;

pub use views::{GuiViewMode, ViewsState};

use mandu_core::db::ManduDb;
use mandu_core::linter::Linter;
use mandu_core::preview::PreviewEngine;
use mandu_core::refs::FuzzySearcher;
use mandu_core::vault::Vault;
use std::path::PathBuf;
use views::{render_editor, render_preview, render_statusbar};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchItem {
    pub path: PathBuf,
    pub title: String,
}

#[derive(Debug, Clone, Default)]
pub struct SearchModalState {
    pub query: String,
    pub results: Vec<SearchItem>,
    pub selected_index: usize,
    pub all_items: Vec<SearchItem>,
}

#[derive(Debug, Clone, Default)]
pub struct CitationModalState {
    pub query: String,
    pub results: Vec<mandu_core::refs::ReferenceMd>,
    pub selected_index: usize,
    pub all_references: Vec<mandu_core::refs::ReferenceMd>,
    pub allowed_collections: Option<Vec<String>>,
    pub filter_by_collections: bool,
    /// Máquina do picker em três passos do mandu-core (#91): a GUI só
    /// pinta o estado dela e traduz tecla/clique para os métodos dela.
    pub picker: Option<mandu_core::citations::CitationPicker>,
    /// Linha selecionada no passo 2 (extratos + a opção "sem extrato"
    /// na posição `extratos.len()`).
    pub excerpt_selected: usize,
    /// Espelho editável do campo de página do passo 2.
    pub page_text: String,
    /// Passo 2 com o campo de página em edição (Tab alterna).
    pub page_focus: bool,
    /// Diagnósticos de indexação exibidos ao abrir o picker.
    pub diagnostics: Vec<mandu_core::refs::ReferenceDiagnostic>,
}

pub struct ManduApp {
    pub state: ViewsState,
    pub vault_path: Option<PathBuf>,
    pub current_file: Option<PathBuf>,
    pub is_dirty: bool,
    pub db: Option<ManduDb>,
    pub search: SearchModalState,
    pub citation: CitationModalState,
    pub is_peek_open: bool,
    pub peek_content: Option<mandu_core::peek::PeekContent>,
    pub last_edit_time: Option<std::time::Instant>,
    pub autosave_delay: std::time::Duration,
    pub autosave_feedback_until: Option<std::time::Instant>,
}

impl Default for ManduApp {
    fn default() -> Self {
        Self::new_with_vault(None, None)
    }
}

impl ManduApp {
    #[must_use]
    pub fn new(cc: &eframe::CreationContext) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Self::default()
    }

    #[must_use]
    pub fn new_with_vault(vault_path: Option<PathBuf>, file_path: Option<PathBuf>) -> Self {
        let mut state = ViewsState::default();
        let mut all_items = Vec::new();
        let db = ManduDb::open_in_memory().ok();

        let cfg = mandu_core::config::ManduConfig::load_hierarchical(vault_path.as_deref());
        let custom_refs_dirs = cfg.references.dir.clone();

        if let Some(ref v_path) = vault_path {
            if v_path.is_dir() {
                let vault = Vault::new(v_path);
                if let Ok(notes) = vault.scan() {
                    for note in &notes {
                        all_items.push(SearchItem {
                            path: note.path.clone(),
                            title: note.title.clone(),
                        });
                        if let Some(ref d) = db {
                            let _ = d.index_note(note);
                            if let Some(r) =
                                mandu_core::refs::extract_reference_from_note_with_custom_dirs(
                                    note,
                                    &custom_refs_dirs,
                                )
                            {
                                let _ = d.index_reference(&r);
                            }
                            if let Ok(content) = std::fs::read_to_string(&note.path) {
                                let links = mandu_core::refs::extract_wikilinks(&content);
                                let _ = d.index_note_links(&note.path.to_string_lossy(), &links);
                            }
                        }
                    }
                }
            }
        }

        if let Some(ref path) = file_path {
            if path.is_file() {
                if let Ok(content) = std::fs::read_to_string(path) {
                    let note = Vault::parse_note_content(path, &content);
                    state.word_count = note.word_count;
                    state.buffer = content;
                    state.current_file = Some(path.to_string_lossy().to_string());

                    if let Some(ref d) = db {
                        state.backlink_count = resolve_backlinks(Some(d), path);
                    }
                }
            }
        }

        let results = all_items.clone();

        Self {
            state,
            vault_path,
            current_file: file_path,
            is_dirty: false,
            db,
            search: SearchModalState {
                query: String::new(),
                results,
                selected_index: 0,
                all_items,
            },
            citation: CitationModalState::default(),
            is_peek_open: false,
            peek_content: None,
            last_edit_time: None,
            autosave_delay: std::time::Duration::from_millis(1000),
            autosave_feedback_until: None,
        }
    }

    #[must_use]
    pub fn status_text(&self) -> String {
        let file_name = self
            .state
            .current_file
            .as_deref()
            .unwrap_or("nota_atual.md");

        let dirty_suffix = if self.is_dirty {
            " [●]"
        } else if self
            .autosave_feedback_until
            .is_some_and(|until| std::time::Instant::now() < until)
        {
            " [✓ Salvo]"
        } else {
            ""
        };

        let words_formatted = views::format_word_count(self.state.word_count);

        format!(
            "[ 📁 Buscar/Abrir ]  {file_name}{dirty_suffix} ({words_formatted} pal. | 🔗 {} backlinks)  [ 👁 {} ]  [ 📄 Gerar PDF ]",
            self.state.backlink_count,
            self.state.mode.label()
        )
    }

    pub fn open_note(&mut self, path: PathBuf) {
        if self.is_dirty {
            self.save_current_note();
        }

        if path.is_file() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                let note = Vault::parse_note_content(&path, &content);
                self.state.word_count = note.word_count;
                self.state.buffer = content;
                self.state.current_file = Some(path.to_string_lossy().to_string());
                self.current_file = Some(path.clone());
                self.is_dirty = false;
                self.state.is_dirty = false;
                self.last_edit_time = None;
                self.autosave_feedback_until = None;
                self.state.backlink_count = resolve_backlinks(self.db.as_ref(), &path);
            }
        }
    }

    pub fn check_autosave(&mut self) -> bool {
        if self.is_dirty
            && self
                .last_edit_time
                .is_some_and(|last| last.elapsed() >= self.autosave_delay)
        {
            self.save_current_note();
            self.autosave_feedback_until =
                Some(std::time::Instant::now() + std::time::Duration::from_secs(2));
            true
        } else {
            false
        }
    }

    pub fn save_current_note(&mut self) {
        let content = &self.state.buffer;
        let timestamp = chrono::Utc::now().to_rfc3339();
        let formatted = Linter::apply_save_hooks(content, &timestamp);
        let path_opt = self
            .current_file
            .clone()
            .or_else(|| self.state.current_file.as_ref().map(PathBuf::from));

        if let Some(path) = path_opt {
            if std::fs::write(&path, &formatted).is_ok() {
                let note = Vault::parse_note_content(&path, &formatted);
                self.state.word_count = note.word_count;
                if let Some(ref db) = self.db {
                    let _ = db.index_note(&note);
                    let links = mandu_core::refs::extract_wikilinks(&formatted);
                    let _ = db.index_note_links(&path.to_string_lossy(), &links);
                }
                self.state.buffer = formatted;
                self.is_dirty = false;
                self.state.is_dirty = false;
                self.last_edit_time = None;
                self.autosave_feedback_until =
                    Some(std::time::Instant::now() + std::time::Duration::from_secs(2));
                self.state.status_message = Some("Nota salva com sucesso".to_string());
            } else {
                self.state.status_message = Some("Erro ao gravar arquivo em disco".to_string());
            }
        } else {
            self.state.buffer = formatted;
            self.is_dirty = false;
            self.state.is_dirty = false;
            self.last_edit_time = None;
            self.autosave_feedback_until =
                Some(std::time::Instant::now() + std::time::Duration::from_secs(2));
            self.state.status_message = Some("Nota salva com sucesso".to_string());
        }
    }

    pub fn export_current_note_pdf(&mut self) {
        let path_opt = self
            .current_file
            .clone()
            .or_else(|| self.state.current_file.as_ref().map(PathBuf::from));

        if let Some(path) = path_opt {
            let is_buffer_empty = self.state.buffer.trim().is_empty();
            let file_exists = path.is_file();

            if self.is_dirty && !is_buffer_empty {
                self.save_current_note();
            } else if !file_exists && !is_buffer_empty {
                let _ = std::fs::write(&path, &self.state.buffer);
            }

            match PreviewEngine::export_note_to_pdf(&path, None) {
                Ok(_) => {
                    self.state.status_message = Some("Documento exportado via Joaju".to_string());
                }
                Err(e) => {
                    self.state.status_message = Some(format!("Erro ao exportar PDF: {e}"));
                }
            }
        } else {
            self.state.status_message = Some("Documento exportado via Joaju".to_string());
        }
    }

    pub fn search_notes(&mut self, query: &str) {
        self.search.query = query.to_string();
        if query.trim().is_empty() {
            self.search.results = self.search.all_items.clone();
        } else {
            let candidates: Vec<String> = self
                .search
                .all_items
                .iter()
                .map(|item| item.title.clone())
                .collect();
            let matches = FuzzySearcher::match_candidates(query, &candidates);
            let mut results = Vec::new();
            for m in matches {
                if let Some(item) = self.search.all_items.iter().find(|i| i.title == m) {
                    if !results.contains(item) {
                        results.push(item.clone());
                    }
                }
            }
            self.search.results = results;
        }
        self.search.selected_index = 0;
    }

    pub fn get_references_map(
        &self,
    ) -> Option<std::collections::HashMap<String, mandu_core::refs::ReferenceMd>> {
        self.db.as_ref().and_then(|d| {
            d.list_all_references()
                .ok()
                .map(|refs| refs.into_iter().map(|r| (r.citekey.clone(), r)).collect())
        })
    }

    pub fn toggle_citation_modal(&mut self) {
        self.state.is_citation_open = !self.state.is_citation_open;
        if self.state.is_citation_open {
            let (fm_val, _) = Vault::extract_frontmatter(&self.state.buffer);
            let mut allowed_collections = Vec::new();
            if let Some(fm) = fm_val {
                if let Some(c_val) = fm.get("ref_collections").or_else(|| fm.get("collections")) {
                    if let Some(seq) = c_val.as_sequence() {
                        for it in seq {
                            if let Some(s) = it.as_str() {
                                allowed_collections.push(s.to_string());
                            }
                        }
                    } else if let Some(s) = c_val.as_str() {
                        allowed_collections.push(s.to_string());
                    }
                }
            }

            let has_collections = !allowed_collections.is_empty();
            self.citation.allowed_collections = if has_collections {
                Some(allowed_collections)
            } else {
                None
            };
            self.citation.filter_by_collections = has_collections;
            self.citation.all_references = self
                .db
                .as_ref()
                .and_then(|d| d.list_all_references().ok())
                .unwrap_or_default();

            // Fontes do picker (#91), iguais às da TUI: referências
            // completas do contrato (varredura do cofre, com extratos
            // e diagnósticos) + as que só estão no índice enxuto do
            // banco, convertidas sem extrato.
            let mut full: Vec<mandu_core::refs::Reference> = Vec::new();
            let mut diagnostics: Vec<mandu_core::refs::ReferenceDiagnostic> = Vec::new();
            if let Some(ref v_path) = self.vault_path {
                if v_path.is_dir() {
                    let notes = mandu_core::service::scan_vault(Some(v_path));
                    let index = mandu_core::refs::ReferenceIndex::from_notes(&notes);
                    full = index.references;
                    diagnostics = index.diagnostics;
                }
            }
            let diagnosed = mandu_core::refs::diagnostic_paths(&diagnostics);
            for md in &self.citation.all_references {
                if diagnosed.contains(&md.note_path) {
                    continue;
                }
                if !full.iter().any(|r| r.citekey == md.citekey) {
                    full.push(mandu_core::refs::reference_from_md(md));
                }
            }
            let mut picker = mandu_core::citations::CitationPicker::new(
                full,
                self.citation.allowed_collections.clone(),
            );
            // Padrão do documento (contrato 6.3): página oculta no
            // frontmatter faz a citação nascer sem página.
            picker.doc_hides_pages =
                mandu_core::citations::document_hides_pages(&self.state.buffer);
            self.citation.picker = Some(picker);
            self.citation.diagnostics = diagnostics;
            self.citation.query.clear();
            self.citation.selected_index = 0;
            self.citation.excerpt_selected = 0;
            self.citation.page_text.clear();
            self.citation.page_focus = false;
            self.sync_citation_from_picker();

            if !self.citation.diagnostics.is_empty() {
                self.state.status_message = Some(format!(
                    "Referências: {} diagnóstico(s) de indexação (citekey ausente ou duplicada)",
                    self.citation.diagnostics.len()
                ));
            }
        }
    }

    /// Espelha o estado do picker do core nos campos do modal que a
    /// renderização lê (resultados, filtro, coleções). A seleção é
    /// preservada pela citekey: alternar o filtro reordena a lista,
    /// mas não troca a referência destacada.
    fn sync_citation_from_picker(&mut self) {
        let prev_citekey = self
            .citation
            .results
            .get(self.citation.selected_index)
            .map(|r| r.citekey.clone());
        if let Some(picker) = &self.citation.picker {
            self.citation.results = picker
                .results
                .iter()
                .map(mandu_core::refs::reference_md_from_reference)
                .collect();
            self.citation.filter_by_collections = picker.filter_by_collections;
            self.citation.allowed_collections = picker.allowed_collections.clone();
            if let Some(prev) = prev_citekey {
                if let Some(pos) = self.citation.results.iter().position(|r| r.citekey == prev) {
                    self.citation.selected_index = pos;
                    return;
                }
            }
            if self.citation.selected_index >= self.citation.results.len() {
                self.citation.selected_index = 0;
            }
        }
    }

    pub fn update_citation_results(&mut self) {
        if self.citation.picker.is_some() {
            if let Some(picker) = &mut self.citation.picker {
                picker.query = self.citation.query.clone();
                picker.refresh_results();
            }
            self.sync_citation_from_picker();
            if self.citation.selected_index >= self.citation.results.len() {
                self.citation.selected_index = 0;
            }
            return;
        }
        self.update_citation_results_legacy();
    }

    fn update_citation_results_legacy(&mut self) {
        let prev_selected_citekey = self
            .citation
            .results
            .get(self.citation.selected_index)
            .map(|r| r.citekey.clone());

        let base_refs: Vec<mandu_core::refs::ReferenceMd> = if self.citation.filter_by_collections {
            if let Some(ref allowed) = self.citation.allowed_collections {
                self.citation
                    .all_references
                    .iter()
                    .filter(|r| r.collections.iter().any(|c| allowed.contains(c)))
                    .cloned()
                    .collect()
            } else {
                self.citation.all_references.clone()
            }
        } else {
            self.citation.all_references.clone()
        };

        if self.citation.query.is_empty() {
            self.citation.results = base_refs;
        } else {
            let clean_query = self.citation.query.trim_start_matches('@').trim();
            let candidates: Vec<String> = base_refs
                .iter()
                .map(|r| format!("{} {}", r.citekey, r.title))
                .collect();
            let matches = FuzzySearcher::match_candidates(clean_query, &candidates);
            let mut res = Vec::new();
            let mut used = std::collections::HashSet::new();
            for m in matches {
                if let Some((idx, r)) = base_refs
                    .iter()
                    .enumerate()
                    .find(|(i, r)| !used.contains(i) && format!("{} {}", r.citekey, r.title) == m)
                {
                    used.insert(idx);
                    res.push(r.clone());
                }
            }
            self.citation.results = res;
        }

        if let Some(ref prev_key) = prev_selected_citekey {
            if let Some(pos) = self
                .citation
                .results
                .iter()
                .position(|r| &r.citekey == prev_key)
            {
                self.citation.selected_index = pos;
            } else {
                self.citation.selected_index = 0;
            }
        } else {
            self.citation.selected_index = 0;
        }
    }

    pub fn search_citations(&mut self, query: &str) {
        self.citation.query = query.to_string();
        self.update_citation_results();
    }

    fn citation_excerpt_count(&self) -> usize {
        self.citation
            .picker
            .as_ref()
            .and_then(|p| p.current_reference())
            .map_or(0, |r| r.excerpts.len())
    }

    /// Marca o buffer como editado após uma inserção no editor.
    fn mark_buffer_edited(&mut self) {
        self.state.word_count = self.state.buffer.split_whitespace().count();
        self.is_dirty = true;
        self.state.is_dirty = true;
        self.last_edit_time = Some(std::time::Instant::now());
        self.autosave_feedback_until = None;
    }

    /// Insere a sintaxe montada pelo picker do core e fecha o modal
    /// (#91). Os editores da GUI não expõem a posição do cursor de
    /// texto; a inserção segue o ponto que a interface já usa para os
    /// demais trechos inseridos (fim do buffer).
    fn insert_citation_and_close(&mut self) {
        if let Some(picker) = &self.citation.picker {
            let syntax = picker.build_syntax();
            if !syntax.is_empty() {
                self.state.buffer.push_str(&syntax);
                self.mark_buffer_edited();
            }
        }
        self.state.is_citation_open = false;
        self.citation.query.clear();
    }

    /// Sincroniza o espelho do campo de página com o picker.
    fn sync_citation_page_text(&mut self) {
        self.citation.page_text = self
            .citation
            .picker
            .as_ref()
            .and_then(|p| p.page.clone())
            .unwrap_or_default();
    }

    pub fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // Atalhos de navegação e seleção na modal de busca
        if self.state.is_search_open {
            ctx.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                    self.state.is_search_open = false;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                    self.search.selected_index = self.search.selected_index.saturating_sub(1);
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                    && !self.search.results.is_empty()
                    && self.search.selected_index + 1 < self.search.results.len()
                {
                    self.search.selected_index += 1;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                    && !self.search.results.is_empty()
                {
                    let target = self.search.results[self.search.selected_index].path.clone();
                    self.open_note(target);
                    self.state.is_search_open = false;
                }
            });
        }

        // Atalhos do modal de citação, seguindo a tabela da seção 8
        // do contrato (equivalentes da TUI): Enter avança/confirma,
        // Shift+Enter insere no modo direto, Tab alterna coleções
        // (passo 1), vai ao campo de página (passo 2) ou alterna a
        // forma narrativa (passo 3), Ctrl+P remove/restaura a página
        // e Esc volta um passo.
        if self.state.is_citation_open {
            use mandu_core::citations::{PickerMode, PickerStep};

            let step = self.citation.picker.as_ref().map(|p| p.step);
            ctx.input_mut(|i| {
                if i.consume_key(egui::Modifiers::COMMAND, egui::Key::P) {
                    if let Some(picker) = &mut self.citation.picker {
                        picker.toggle_page_off();
                    }
                    self.sync_citation_page_text();
                }

                match step {
                    Some(PickerStep::Reference) => {
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                            self.state.is_citation_open = false;
                            self.citation.query.clear();
                        }
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::Tab) {
                            if let Some(picker) = &mut self.citation.picker {
                                picker.toggle_collections_filter();
                            }
                            self.sync_citation_from_picker();
                        }
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                            self.citation.selected_index =
                                self.citation.selected_index.saturating_sub(1);
                        }
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                            && !self.citation.results.is_empty()
                            && self.citation.selected_index + 1 < self.citation.results.len()
                        {
                            self.citation.selected_index += 1;
                        }
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                            && !self.citation.results.is_empty()
                        {
                            let idx = self.citation.selected_index;
                            if let Some(picker) = &mut self.citation.picker {
                                if picker.choose_reference(idx).is_ok() {
                                    self.citation.excerpt_selected = 0;
                                    self.citation.page_focus = false;
                                }
                            }
                        }
                    }
                    Some(PickerStep::ExcerptPage) => {
                        let count = self.citation_excerpt_count();
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                            if let Some(picker) = &mut self.citation.picker {
                                picker.back();
                            }
                            self.citation.page_focus = false;
                        }
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::Tab) {
                            self.citation.page_focus = !self.citation.page_focus;
                        }
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)
                            && !self.citation.page_focus
                        {
                            self.citation.excerpt_selected =
                                self.citation.excerpt_selected.saturating_sub(1);
                        }
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                            && !self.citation.page_focus
                            && self.citation.excerpt_selected < count
                        {
                            self.citation.excerpt_selected += 1;
                        }
                        if i.consume_key(egui::Modifiers::SHIFT, egui::Key::Enter)
                            && self.citation.excerpt_selected < count
                        {
                            let sel = self.citation.excerpt_selected;
                            if let Some(picker) = &mut self.citation.picker {
                                let _ = picker.choose_excerpt(sel);
                                picker.mode = PickerMode::Direct;
                            }
                            self.insert_citation_and_close();
                        } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                            let sel = self.citation.excerpt_selected;
                            if let Some(picker) = &mut self.citation.picker {
                                if sel < count {
                                    let _ = picker.choose_excerpt(sel);
                                } else {
                                    picker.choose_no_excerpt();
                                }
                            }
                            self.citation.page_focus = false;
                            self.sync_citation_page_text();
                        }
                    }
                    Some(PickerStep::Mode) => {
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                            if let Some(picker) = &mut self.citation.picker {
                                picker.back();
                            }
                        }
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::Tab) {
                            if let Some(picker) = &mut self.citation.picker {
                                picker.narrative = !picker.narrative;
                            }
                        }
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)
                            || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                        {
                            let has_excerpt = self
                                .citation
                                .picker
                                .as_ref()
                                .and_then(|p| p.current_excerpt())
                                .is_some();
                            if let Some(picker) = &mut self.citation.picker {
                                picker.mode = match (picker.mode, has_excerpt) {
                                    (PickerMode::Simple, true) => PickerMode::ExcerptReference,
                                    (PickerMode::ExcerptReference, true) => PickerMode::Direct,
                                    (PickerMode::Direct, true) => PickerMode::Simple,
                                    _ => PickerMode::Simple,
                                };
                            }
                        }
                        if i.consume_key(egui::Modifiers::SHIFT, egui::Key::Enter) {
                            let has_excerpt = self
                                .citation
                                .picker
                                .as_ref()
                                .and_then(|p| p.current_excerpt())
                                .is_some();
                            if has_excerpt {
                                if let Some(picker) = &mut self.citation.picker {
                                    picker.mode = PickerMode::Direct;
                                }
                                self.insert_citation_and_close();
                            }
                        } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                            self.insert_citation_and_close();
                        }
                    }
                    None => {
                        if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                            self.state.is_citation_open = false;
                            self.citation.query.clear();
                        }
                    }
                }
            });
        }

        ctx.input_mut(|i| {
            // Ctrl+T: Alternar Modo
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::T) {
                self.state.mode = self.state.mode.next();
            }

            // Ctrl+O: Buscar/Abrir
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::O) {
                self.state.is_search_open = !self.state.is_search_open;
            }

            // Ctrl+R: Inserir Citação
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::R) {
                self.toggle_citation_modal();
            }

            // Ctrl+S: Salvar
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::S) {
                self.save_current_note();
            }

            // Ctrl+D: Gerar PDF
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::D) {
                self.export_current_note_pdf();
            }

            // Ctrl+P: Peek (Espiar Link/Citação)
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::P) {
                self.peek_current_cursor();
            }

            // Ctrl+G: Seguir Link sob o cursor
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::G) {
                self.go_to_link_under_cursor();
            }

            // Ctrl+Q: Sair
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Q) {
                if self.is_dirty {
                    self.save_current_note();
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });

        if self.is_peek_open {
            ctx.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                    self.open_current_peek_target();
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                    self.is_peek_open = false;
                }
            });
        }
    }

    pub fn render_search_modal(&mut self, ctx: &egui::Context) {
        if !self.state.is_search_open {
            return;
        }

        egui::Window::new("📁 Buscar / Abrir Nota")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -80.0))
            .fixed_size(egui::vec2(500.0, 320.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("🔍");
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.search.query)
                            .hint_text("Buscar por título...")
                            .desired_width(f32::INFINITY),
                    );
                    if response.changed() {
                        let q = self.search.query.clone();
                        self.search_notes(&q);
                    }
                });

                ui.separator();

                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        let mut chosen_path = None;
                        for (idx, item) in self.search.results.iter().enumerate() {
                            let is_selected = idx == self.search.selected_index;
                            let file_label =
                                item.path.file_name().and_then(|f| f.to_str()).unwrap_or("");
                            let label_text = format!("📄 {} ({file_label})", item.title);
                            if ui.selectable_label(is_selected, label_text).clicked() {
                                self.search.selected_index = idx;
                                chosen_path = Some(item.path.clone());
                            }
                        }
                        if let Some(path) = chosen_path {
                            self.open_note(path);
                            self.state.is_search_open = false;
                        }
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Abrir (Enter)").clicked() && !self.search.results.is_empty() {
                        if let Some(item) = self.search.results.get(self.search.selected_index) {
                            let path = item.path.clone();
                            self.open_note(path);
                            self.state.is_search_open = false;
                        }
                    }
                    if ui.button("Fechar (Esc)").clicked() {
                        self.state.is_search_open = false;
                    }
                });
            });
    }

    pub fn render_citation_modal(&mut self, ctx: &egui::Context) {
        if !self.state.is_citation_open {
            return;
        }

        use mandu_core::citations::{PickerMode, PickerStep};

        let step = self
            .citation
            .picker
            .as_ref()
            .map_or(PickerStep::Reference, |p| p.step);

        egui::Window::new("📚 Inserir Citação")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -80.0))
            .fixed_size(egui::vec2(540.0, 420.0))
            .show(ctx, |ui| match step {
                PickerStep::Reference => {
                    let filter_mode_label = if self.citation.filter_by_collections {
                        "Coleções da Nota (Tab para alternar)"
                    } else {
                        "Todas as Referências (Tab para alternar)"
                    };

                    ui.label(egui::RichText::new("Passo 1 de 3 — escolher a referência").strong());
                    ui.horizontal(|ui| {
                        ui.label("🔍");
                        let response = ui.add(
                            egui::TextEdit::singleline(&mut self.citation.query)
                                .hint_text("Buscar por citekey, título, autor ou ano...")
                                .desired_width(f32::INFINITY),
                        );
                        if response.changed() {
                            self.update_citation_results();
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(filter_mode_label).italics());
                        if ui.button("Alternar Filtro (Tab)").clicked() {
                            if let Some(picker) = &mut self.citation.picker {
                                picker.toggle_collections_filter();
                            }
                            self.sync_citation_from_picker();
                        }
                    });

                    if !self.citation.diagnostics.is_empty() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!(
                                "⚠ {} diagnóstico(s) de indexação:",
                                self.citation.diagnostics.len()
                            ))
                            .color(egui::Color32::from_rgb(255, 184, 108)),
                        );
                        for diagnostic in &self.citation.diagnostics {
                            let text = match diagnostic {
                                mandu_core::refs::ReferenceDiagnostic::MissingCitekey { path } => {
                                    format!("• {path}: referência sem citekey do Better BibTeX")
                                }
                                mandu_core::refs::ReferenceDiagnostic::MissingZoteroKey {
                                    path,
                                    citekey,
                                } => format!("• {path}: @{citekey} sem zotero_key"),
                                mandu_core::refs::ReferenceDiagnostic::DuplicateCitekey {
                                    citekey,
                                    paths,
                                } => format!("• @{citekey} duplicada em {}", paths.join(" e ")),
                            };
                            ui.label(egui::RichText::new(text).small());
                        }
                    }

                    ui.separator();

                    egui::ScrollArea::vertical()
                        .max_height(180.0)
                        .show(ui, |ui| {
                            let mut chosen_idx = None;
                            for (idx, item) in self.citation.results.iter().enumerate() {
                                let is_selected = idx == self.citation.selected_index;
                                let year_str =
                                    item.year.map(|y| format!(" ({y})")).unwrap_or_default();
                                let label_text =
                                    format!("@{} - {}{}", item.citekey, item.title, year_str);
                                if ui.selectable_label(is_selected, label_text).clicked() {
                                    self.citation.selected_index = idx;
                                    chosen_idx = Some(idx);
                                }
                            }
                            if self.citation.results.is_empty() {
                                ui.label("Nenhuma referência encontrada.");
                            }
                            if let Some(idx) = chosen_idx {
                                if let Some(picker) = &mut self.citation.picker {
                                    if picker.choose_reference(idx).is_ok() {
                                        self.citation.excerpt_selected = 0;
                                        self.citation.page_focus = false;
                                    }
                                }
                            }
                        });

                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Avançar (Enter)").clicked()
                            && !self.citation.results.is_empty()
                        {
                            let idx = self.citation.selected_index;
                            if let Some(picker) = &mut self.citation.picker {
                                if picker.choose_reference(idx).is_ok() {
                                    self.citation.excerpt_selected = 0;
                                    self.citation.page_focus = false;
                                }
                            }
                        }
                        if ui.button("Fechar (Esc)").clicked() {
                            self.state.is_citation_open = false;
                        }
                    });
                }
                PickerStep::ExcerptPage => {
                    let (citekey, title, excerpts) = self
                        .citation
                        .picker
                        .as_ref()
                        .and_then(|p| p.current_reference())
                        .map(|r| (r.citekey.clone(), r.title.clone(), r.excerpts.clone()))
                        .unwrap_or_default();

                    ui.label(egui::RichText::new("Passo 2 de 3 — página ou extrato").strong());
                    ui.label(egui::RichText::new(format!("@{citekey} - {title}")).italics());
                    ui.separator();

                    egui::ScrollArea::vertical()
                        .max_height(150.0)
                        .show(ui, |ui| {
                            let mut clicked: Option<Option<usize>> = None;
                            for (idx, excerpt) in excerpts.iter().enumerate() {
                                let is_selected = idx == self.citation.excerpt_selected;
                                let page_str = excerpt
                                    .page_label
                                    .as_deref()
                                    .map(|p| format!("p. {p}"))
                                    .unwrap_or_else(|| "sem página".to_string());
                                let inicio: String = excerpt.text.chars().take(60).collect();
                                let removed_str = if excerpt.removed {
                                    " (removido na origem)"
                                } else {
                                    ""
                                };
                                let label_text = format!("{page_str} — {inicio}…{removed_str}");
                                if ui.selectable_label(is_selected, label_text).clicked() {
                                    self.citation.excerpt_selected = idx;
                                    clicked = Some(Some(idx));
                                }
                            }
                            let no_excerpt_selected =
                                self.citation.excerpt_selected >= excerpts.len();
                            if ui
                                .selectable_label(no_excerpt_selected, "Sem extrato")
                                .clicked()
                            {
                                self.citation.excerpt_selected = excerpts.len();
                                clicked = Some(None);
                            }
                            if let Some(choice) = clicked {
                                if let Some(picker) = &mut self.citation.picker {
                                    match choice {
                                        Some(idx) => {
                                            let _ = picker.choose_excerpt(idx);
                                        }
                                        None => picker.choose_no_excerpt(),
                                    }
                                }
                                self.citation.page_focus = false;
                                self.sync_citation_page_text();
                            }
                        });

                    ui.separator();
                    let page_removed = self
                        .citation
                        .picker
                        .as_ref()
                        .is_some_and(|p| p.page_removed);
                    ui.horizontal(|ui| {
                        ui.label("Página:");
                        if page_removed {
                            ui.label(egui::RichText::new("removida (page=none)").italics());
                            if ui.button("Restaurar (Ctrl+P)").clicked() {
                                if let Some(picker) = &mut self.citation.picker {
                                    picker.toggle_page_off();
                                }
                                self.sync_citation_page_text();
                            }
                        } else {
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut self.citation.page_text)
                                    .hint_text("página do extrato")
                                    .desired_width(120.0),
                            );
                            if response.changed() {
                                let text = self.citation.page_text.clone();
                                if let Some(picker) = &mut self.citation.picker {
                                    picker.page = if text.trim().is_empty() {
                                        None
                                    } else {
                                        Some(text)
                                    };
                                    picker.page_removed = false;
                                }
                            }
                            if ui.button("Remover página (Ctrl+P)").clicked() {
                                if let Some(picker) = &mut self.citation.picker {
                                    picker.toggle_page_off();
                                }
                            }
                        }
                    });

                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Voltar (Esc)").clicked() {
                            if let Some(picker) = &mut self.citation.picker {
                                picker.back();
                            }
                            self.citation.page_focus = false;
                        }
                        if ui.button("Fechar").clicked() {
                            self.state.is_citation_open = false;
                        }
                    });
                }
                PickerStep::Mode => {
                    let (mode, narrative, has_excerpt, syntax) = self
                        .citation
                        .picker
                        .as_ref()
                        .map(|p| {
                            (
                                p.mode,
                                p.narrative,
                                p.current_excerpt().is_some(),
                                p.build_syntax(),
                            )
                        })
                        .unwrap_or((PickerMode::Simple, false, false, String::new()));

                    ui.label(egui::RichText::new("Passo 3 de 3 — modo de inserção").strong());
                    ui.separator();

                    let mut new_mode = mode;
                    ui.radio_value(&mut new_mode, PickerMode::Simple, "Simples — [@citekey]");
                    ui.add_enabled(
                        has_excerpt,
                        egui::RadioButton::new(
                            new_mode == PickerMode::ExcerptReference,
                            "Referência do extrato — [@citekey#^extrato-…]",
                        ),
                    )
                    .clicked()
                    .then(|| new_mode = PickerMode::ExcerptReference);
                    ui.add_enabled(
                        has_excerpt,
                        egui::RadioButton::new(
                            new_mode == PickerMode::Direct,
                            "Citação direta — ![@citekey#^extrato-…]",
                        ),
                    )
                    .clicked()
                    .then(|| new_mode = PickerMode::Direct);
                    if new_mode != mode {
                        if let Some(picker) = &mut self.citation.picker {
                            picker.mode = new_mode;
                        }
                    }

                    let mut narrative_value = narrative;
                    if ui
                        .checkbox(&mut narrative_value, "Forma narrativa (@citekey solto)")
                        .changed()
                    {
                        if let Some(picker) = &mut self.citation.picker {
                            picker.narrative = narrative_value;
                        }
                    }

                    ui.separator();
                    ui.label(format!("Prévia: {syntax}"));

                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Inserir (Enter)").clicked() {
                            self.insert_citation_and_close();
                        }
                        if ui.button("Voltar (Esc)").clicked() {
                            if let Some(picker) = &mut self.citation.picker {
                                picker.back();
                            }
                        }
                        if ui.button("Fechar").clicked() {
                            self.state.is_citation_open = false;
                        }
                    });
                }
            });
    }

    pub fn render_ui(&mut self, ctx: &egui::Context) {
        self.handle_shortcuts(ctx);
        self.state.references = self.get_references_map();

        // Ações acionadas por botões da interface
        if self.state.trigger_export {
            self.state.trigger_export = false;
            self.export_current_note_pdf();
        }
        if self.state.trigger_save {
            self.state.trigger_save = false;
            self.save_current_note();
        }

        // Sincronizar flag is_dirty com o estado visual
        if self.state.is_dirty {
            if !self.is_dirty {
                self.last_edit_time = Some(std::time::Instant::now());
                self.autosave_feedback_until = None;
            }
            self.is_dirty = true;
        }

        self.check_autosave();

        // Barra de status inferior de 1 linha
        egui::TopBottomPanel::bottom("bottom_statusbar").show(ctx, |ui| {
            render_statusbar(ui, &mut self.state);
        });

        // Painel central nos 3 modos HedgeDoc
        egui::CentralPanel::default().show(ctx, |ui| match self.state.mode {
            GuiViewMode::Source => {
                render_editor(ui, &mut self.state);
            }
            GuiViewMode::Split => {
                let width = ui.available_width() * 0.5;
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            render_editor(ui, &mut self.state);
                        },
                    );
                    ui.separator();
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            render_preview(ui, &self.state);
                        },
                    );
                });
            }
            GuiViewMode::Preview => {
                render_preview(ui, &self.state);
            }
        });

        // Modal flutuante de busca rápida
        self.render_search_modal(ctx);

        // Modal flutuante de inserção de citação (@ref)
        self.render_citation_modal(ctx);

        // Modal flutuante de Peek (Espiar Conteúdo)
        self.render_peek_modal(ctx);
    }

    pub fn peek_current_cursor(&mut self) {
        if let Some(ref db) = self.db {
            let text = &self.state.buffer;
            if let Some(t) = mandu_core::peek::extract_peek_target(text) {
                if let Some(content) =
                    mandu_core::peek::peek_target(db, &t, self.vault_path.as_deref())
                {
                    self.peek_content = Some(content);
                    self.is_peek_open = true;
                } else {
                    self.state.status_message = Some(format!("Nenhum destino para peek: {t}"));
                }
            } else {
                self.state.status_message = Some("Nenhum link ou citação para espiar".to_string());
            }
        }
    }

    pub fn go_to_link_under_cursor(&mut self) {
        if let Some(ref db) = self.db {
            let text = &self.state.buffer;
            if let Some(t) = mandu_core::peek::extract_peek_target(text) {
                if let Some(path) =
                    mandu_core::peek::resolve_target_path(db, &t, self.vault_path.as_deref())
                {
                    self.open_note(path);
                    self.state.status_message = Some(format!("Abrindo: {t}"));
                } else {
                    self.state.status_message = Some(format!("Destino não encontrado: {t}"));
                }
            } else {
                self.state.status_message = Some("Nenhum link ou citação para navegar".to_string());
            }
        }
    }

    pub fn open_current_peek_target(&mut self) {
        if let Some(ref peek) = self.peek_content {
            let target = peek.target.clone();
            self.is_peek_open = false;
            self.peek_content = None;
            if let Some(ref db) = self.db {
                if let Some(path) =
                    mandu_core::peek::resolve_target_path(db, &target, self.vault_path.as_deref())
                {
                    self.open_note(path);
                    self.state.status_message = Some(format!("Abrindo: {target}"));
                }
            }
        } else {
            self.is_peek_open = false;
        }
    }

    pub fn render_peek_modal(&mut self, ctx: &egui::Context) {
        if !self.is_peek_open {
            return;
        }

        let mut close_clicked = false;
        let mut open_clicked = false;
        if let Some(ref peek) = self.peek_content {
            egui::Window::new(format!("🔍 Espiar (Peek): {}", peek.title))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -50.0))
                .fixed_size(egui::vec2(520.0, 360.0))
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new(format!("Alvo: {}", peek.target)).italics());
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .max_height(260.0)
                        .show(ui, |ui| {
                            ui.label(&peek.content);
                        });
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Abrir no Editor (Enter)").clicked() {
                            open_clicked = true;
                        }
                        if ui.button("Fechar (Esc)").clicked() {
                            close_clicked = true;
                        }
                    });
                });
        }
        if open_clicked {
            self.open_current_peek_target();
        } else if close_clicked {
            self.is_peek_open = false;
        }
    }
}

impl eframe::App for ManduApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_ui(ctx);
    }
}

fn resolve_backlinks(db: Option<&ManduDb>, path: &std::path::Path) -> usize {
    if let Some(d) = db {
        let path_str = path.to_string_lossy();
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let mut count = d.get_backlinks(&path_str).map_or(0, |b| b.len());
        if count == 0 && !stem.is_empty() {
            count = d.get_backlinks(stem).map_or(0, |b| b.len());
        }
        if count == 0 && !file_name.is_empty() {
            count = d.get_backlinks(file_name).map_or(0, |b| b.len());
        }
        count
    } else {
        0
    }
}

/// Retorna o nome canônico do pacote client desktop
pub fn package_name() -> &'static str {
    env!("CARGO_PKG_NAME")
}

/// Retorna o nome canônico do executável da aplicação desktop
#[must_use]
pub fn desktop_binary_name() -> &'static str {
    "mandu-desktop"
}

/// Verifica se há servidor gráfico configurado considerando as variáveis fornecidas.
#[must_use]
pub fn has_graphic_display_env(display: Option<&str>, wayland: Option<&str>) -> bool {
    let has_x11 = display.is_some_and(|val| !val.trim().is_empty());
    let has_wayland = wayland.is_some_and(|val| !val.trim().is_empty());
    has_x11 || has_wayland
}

/// Verifica se há servidor gráfico ativo no ambiente atual (X11 ou Wayland).
#[must_use]
pub fn has_graphic_display() -> bool {
    let display = std::env::var("DISPLAY").ok();
    let wayland = std::env::var("WAYLAND_DISPLAY").ok();
    has_graphic_display_env(display.as_deref(), wayland.as_deref())
}

/// Determina se o despachante deve utilizar a interface de terminal (TUI).
#[must_use]
pub fn should_use_tui(force_tui: bool, has_display: bool) -> bool {
    force_tui || !has_display
}

/// Executa a TUI embutida diretamente no processo corrente.
pub fn run_embedded_tui(vault: Option<PathBuf>, file: Option<PathBuf>) -> anyhow::Result<()> {
    mandu_tui::run(vault, file)
}
