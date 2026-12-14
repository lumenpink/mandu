//! Estado e controlador da aplicação TUI.

use crate::editor::{Editor, MARKDOWN_EDITOR_DESCRIPTOR};
use crate::planilha::{PlanilhaEditor, PLANILHA_EDITOR_DESCRIPTOR};
use crate::ui::ViewMode;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use mandu_core::config::ManduConfig;
use mandu_core::db::ManduDb;
use mandu_core::linter::Linter;
use mandu_core::refs::FuzzySearcher;
use mandu_core::shell::{
    DocumentEditor, DocumentMeta, DocumentSession, EditorShell, LocalStorage, SaveOutcome,
    ShellError, Storage,
};
use mandu_core::vault::Vault;
use std::path::PathBuf;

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
    /// Picker em três passos do contrato v1 (#83, seção 8): a máquina de
    /// estado mora no core; o modal só pinta e traduz tecla.
    pub picker: Option<mandu_core::citations::CitationPicker>,
    /// Item selecionado no passo 2: `0..extratos` ou `extratos.len()`
    /// para a opção "sem extrato".
    pub excerpt_selected: usize,
    /// No passo 2, o foco está no campo de página (Tab alterna).
    pub page_focus: bool,
}

pub struct TuiApp<'a> {
    pub mode: ViewMode,
    pub editor: Editor<'a>,
    pub vault_path: Option<PathBuf>,
    pub current_file: Option<PathBuf>,
    pub is_dirty: bool,
    pub word_count: usize,
    pub backlink_count: usize,
    pub should_quit: bool,
    pub is_search_open: bool,
    pub search: SearchModalState,
    pub is_citation_open: bool,
    pub citation: CitationModalState,
    pub is_peek_open: bool,
    pub peek_content: Option<mandu_core::peek::PeekContent>,
    pub status_message: Option<String>,
    pub db: Option<ManduDb>,
    pub last_edit_time: Option<std::time::Instant>,
    pub autosave_delay: std::time::Duration,
    pub autosave_feedback_until: Option<std::time::Instant>,
    pub preview_scroll: u16,
    pub is_help_open: bool,
    pub is_save_as_open: bool,
    pub save_as_input: String,
    pub save_as_initial: bool,
    pub is_about_open: bool,
    /// Casca de editores (#55): única peça que fala com o storage local.
    pub shell: EditorShell<LocalStorage>,
    /// Sessão do documento aberto, com o hash base para a regra de
    /// conflito (#56). Sincronizada com `current_file` pela casca.
    pub session: Option<DocumentSession>,
    /// Última cópia de conflito gerada, exibida na barra de status até um
    /// salvamento normal.
    pub last_conflict: Option<PathBuf>,
    /// Grade de planilhas (#61): presente quando o documento aberto é
    /// XLSX/CSV; a tela e as teclas vão para ela.
    pub planilha: Option<PlanilhaEditor>,
    /// Referências completas do contrato v1 (#83) das notas varridas,
    /// com extratos: fonte do picker em três passos.
    pub full_references: Vec<mandu_core::refs::Reference>,
    /// Diagnósticos de indexação de referências (citekey ausente ou
    /// duplicada): barulhentos por contrato, vão para o status.
    pub reference_diagnostics: Vec<mandu_core::refs::ReferenceDiagnostic>,
}

impl Default for TuiApp<'_> {
    fn default() -> Self {
        Self::new(None)
    }
}

impl TuiApp<'_> {
    #[must_use]
    pub fn new(file_path: Option<PathBuf>) -> Self {
        Self::new_with_vault(None, file_path)
    }

    #[must_use]
    pub fn new_with_vault(vault_path: Option<PathBuf>, file_path: Option<PathBuf>) -> Self {
        let mut editor = Editor::new();
        let mut word_count = 0;
        let mut backlink_count = 0;
        let mut all_items = Vec::new();

        let db = ManduDb::open_in_memory().ok();

        let cfg = ManduConfig::load_hierarchical(vault_path.as_deref());
        let custom_refs_dirs = cfg.references.dir.clone();

        let mut full_references = Vec::new();
        let mut reference_diagnostics = Vec::new();
        let mut shell_refs_note: Option<String> = None;
        if let Some(ref v_path) = vault_path {
            if v_path.is_dir() {
                let vault = Vault::new(v_path);
                if let Ok(notes) = vault.scan() {
                    let index = mandu_core::refs::ReferenceIndex::from_notes(&notes);
                    full_references = index.references;
                    reference_diagnostics = index.diagnostics;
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
                        }
                    }

                    // Referências sobre a casca (#67): com Mocambo
                    // configurado, as notas de referência do storage
                    // entram no mesmo índice. Sem Mocambo — ou com ele
                    // inacessível — o vault local segue sozinho e o
                    // motivo aparece na barra de status.
                    #[cfg(feature = "storage-mocambo")]
                    {
                        let mocambo_configured = cfg.mocambo.url.is_some()
                            || std::env::var_os("MANDU_MOCAMBO_URL").is_some();
                        if mocambo_configured {
                            match mandu_core::mocambo::MocamboStorage::from_config(&cfg) {
                                Ok(storage) => {
                                    let dirs = if custom_refs_dirs.is_empty() {
                                        vec!["refs".to_string()]
                                    } else {
                                        custom_refs_dirs.clone()
                                    };
                                    let (shell_notes, errors) =
                                        mandu_core::refs::load_reference_notes_from_storage(
                                            &storage, &dirs,
                                        );
                                    if !errors.is_empty() {
                                        shell_refs_note = Some(format!(
                                            "Mocambo: {} erro(s) ao coletar referências ({})",
                                            errors.len(),
                                            errors[0]
                                        ));
                                    }
                                    let shell_index =
                                        mandu_core::refs::ReferenceIndex::from_notes(&shell_notes);
                                    for r in shell_index.references {
                                        if !full_references.iter().any(|x| x.citekey == r.citekey) {
                                            full_references.push(r);
                                        }
                                    }
                                    reference_diagnostics.extend(shell_index.diagnostics);
                                    if let Some(ref d) = db {
                                        for note in &shell_notes {
                                            if let Some(r) = mandu_core::refs::extract_reference_from_note_with_custom_dirs(
                                                note,
                                                &custom_refs_dirs,
                                            ) {
                                                let _ = d.index_reference(&r);
                                            }
                                        }
                                    }
                                }
                                Err(error) => {
                                    shell_refs_note = Some(format!("Mocambo inacessível: {error}"));
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut shell = EditorShell::new(LocalStorage);
        shell.register_editor(MARKDOWN_EDITOR_DESCRIPTOR);
        shell.register_editor(PLANILHA_EDITOR_DESCRIPTOR);
        let mut session = None;
        let mut status_message = shell_refs_note;
        let mut planilha = None;

        if let Some(ref path) = file_path {
            match shell.open(path) {
                Ok((document, opened_session))
                    if PLANILHA_EDITOR_DESCRIPTOR.accepts(&document.meta) =>
                {
                    let mut grade = PlanilhaEditor::new();
                    if grade.load(document).is_ok() {
                        carregar_schema_sidecar(&shell, path, &mut grade);
                        planilha = Some(grade);
                        session = Some(opened_session);
                    } else {
                        status_message = Some(format!(
                            "Não foi possível abrir a planilha: {}",
                            path.display()
                        ));
                    }
                }
                Ok((document, opened_session)) => {
                    let mut loaded = Editor::new();
                    if loaded.load(document).is_ok() {
                        let note = Vault::parse_note_content(path, &loaded.get_text());
                        word_count = note.word_count;
                        editor = loaded;
                        session = Some(opened_session);

                        if let Some(ref d) = db {
                            let path_str = path.to_string_lossy();
                            backlink_count = d.get_backlinks(&path_str).map_or(0, |b| b.len());
                        }
                    } else {
                        // Sem sessão com base: o primeiro salvamento cai na
                        // regra de conflito e preserva o original, em vez de
                        // sobrescrevê-lo com o buffer vazio.
                        status_message = Some(format!(
                            "Arquivo não é texto UTF-8 válido: {}",
                            path.display()
                        ));
                    }
                }
                Err(ShellError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                    session = Some(shell.open_new(path));
                }
                Err(ShellError::UnsupportedEditor { name, mime }) => {
                    status_message = Some(format!("Nenhum editor registrado para {name} ({mime})"));
                }
                Err(error) => {
                    status_message = Some(format!("Erro ao abrir arquivo: {error}"));
                }
            }
        }

        let results = all_items.clone();

        Self {
            mode: ViewMode::Split,
            editor,
            vault_path,
            current_file: file_path,
            is_dirty: false,
            word_count,
            backlink_count,
            should_quit: false,
            is_search_open: false,
            search: SearchModalState {
                query: String::new(),
                results,
                selected_index: 0,
                all_items,
            },
            is_citation_open: false,
            citation: CitationModalState::default(),
            is_peek_open: false,
            peek_content: None,
            status_message,
            db,
            last_edit_time: None,
            autosave_delay: std::time::Duration::from_millis(1000),
            autosave_feedback_until: None,
            preview_scroll: 0,
            is_help_open: false,
            is_save_as_open: false,
            save_as_input: String::new(),
            save_as_initial: false,
            is_about_open: false,
            shell,
            session,
            last_conflict: None,
            planilha,
            full_references,
            reference_diagnostics,
        }
    }

    /// Abre uma nota pela casca, guardando o hash base na sessão. Em erro
    /// (inexistente, ilegível ou sem editor registrado), a nota atual fica
    /// intacta e o motivo vai para `status_message`.
    pub fn open_note(&mut self, path: PathBuf) -> bool {
        if self.is_dirty {
            self.save_current_note();
        }

        match self.shell.open(&path) {
            Ok((document, session)) if PLANILHA_EDITOR_DESCRIPTOR.accepts(&document.meta) => {
                let mut grade = PlanilhaEditor::new();
                if grade.load(document).is_err() {
                    self.status_message = Some(format!(
                        "Não foi possível abrir a planilha: {}",
                        path.display()
                    ));
                    return false;
                }
                carregar_schema_sidecar(&self.shell, &path, &mut grade);
                self.planilha = Some(grade);
                self.session = Some(session);
                self.current_file = Some(path);
                self.is_dirty = false;
                self.last_edit_time = None;
                self.autosave_feedback_until = None;
                true
            }
            Ok((document, session)) => {
                let mut editor = Editor::new();
                if editor.load(document).is_err() {
                    self.status_message = Some(format!(
                        "Arquivo não é texto UTF-8 válido: {}",
                        path.display()
                    ));
                    return false;
                }
                let note = Vault::parse_note_content(&path, &editor.get_text());
                self.word_count = note.word_count;
                self.editor = editor;
                self.planilha = None;
                self.session = Some(session);
                self.current_file = Some(path.clone());
                self.is_dirty = false;
                self.last_edit_time = None;
                self.autosave_feedback_until = None;
                self.preview_scroll = 0;

                if let Some(ref db) = self.db {
                    let path_str = path.to_string_lossy();
                    self.backlink_count = db.get_backlinks(&path_str).map_or(0, |b| b.len());
                }
                true
            }
            Err(ShellError::UnsupportedEditor { name, mime }) => {
                self.status_message =
                    Some(format!("Nenhum editor registrado para {name} ({mime})"));
                false
            }
            Err(error) => {
                self.status_message = Some(format!("Erro ao abrir {}: {error}", path.display()));
                false
            }
        }
    }

    pub fn check_autosave(&mut self) -> bool {
        if self.is_dirty
            && self
                .last_edit_time
                .is_some_and(|last| last.elapsed() >= self.autosave_delay)
        {
            // O feedback "[✓ Salvo]" só aparece em salvamento normal:
            // conflito e erro têm aviso próprio e não fingem sucesso.
            if matches!(self.save_current_note(), Some(SaveOutcome::Saved { .. })) {
                self.autosave_feedback_until =
                    Some(std::time::Instant::now() + std::time::Duration::from_secs(2));
            }
            true
        } else {
            false
        }
    }

    /// Salva a nota atual pela casca, aplicando a regra de conflito (#56).
    /// Devolve o desfecho, ou `None` em erro de gravação.
    pub fn save_current_note(&mut self) -> Option<SaveOutcome> {
        self.save_current_note_to(None)
    }

    fn save_current_note_to(&mut self, explicit_target: Option<PathBuf>) -> Option<SaveOutcome> {
        if self.planilha.is_some() && explicit_target.is_none() {
            return self.save_planilha();
        }
        // Bytes do editor pelo contrato da casca; os hooks de salvamento do
        // Markdown (frontmatter, newline POSIX) são política de nota do
        // Mandu e ficam entre o editor e a casca, como antes.
        let content = String::from_utf8_lossy(&self.editor.content_bytes()).into_owned();
        let timestamp = chrono::Utc::now().to_rfc3339();
        let formatted = Linter::apply_save_hooks(&content, &timestamp);

        let target = explicit_target
            .clone()
            .or_else(|| self.current_file.clone())
            .unwrap_or_else(|| {
                self.vault_path
                    .as_ref()
                    .map(|v| v.join("nova_nota.md"))
                    .unwrap_or_else(|| PathBuf::from("nova_nota.md"))
            });
        if explicit_target.is_some() {
            self.current_file = Some(target.clone());
        }

        // Sessão sem correspondência com o destino (ex.: `current_file`
        // trocado por fora) vira base desconhecida: arquivo existente cai
        // na regra de conflito, arquivo novo é criado. Nunca sobrescreve
        // às cegas.
        let mut session = match self.session.take() {
            Some(session) if explicit_target.is_some() || session.path() == target => session,
            _ => DocumentSession::new(target.clone(), None),
        };

        let result = if explicit_target.is_some() {
            self.shell
                .save_as(&mut session, &target, formatted.as_bytes())
        } else {
            self.shell.save(&mut session, formatted.as_bytes())
        };

        match result {
            Ok(outcome @ SaveOutcome::Saved { .. }) => {
                let note = Vault::parse_note_content(&target, &formatted);
                self.word_count = note.word_count;
                if let Some(ref db) = self.db {
                    let _ = db.index_note(&note);
                }
                self.current_file = Some(target);
                self.is_dirty = false;
                self.status_message = Some("Nota salva com sucesso".to_string());
                self.autosave_feedback_until =
                    Some(std::time::Instant::now() + std::time::Duration::from_millis(2500));
                self.last_conflict = None;
                self.session = Some(session);
                Some(outcome)
            }
            Ok(SaveOutcome::Conflict { conflict_path, .. }) => {
                // Conflito é salvamento concluído na cópia: limpa o dirty
                // para o autosave não gerar cópias em loop, não indexa o
                // buffer como se estivesse no destino e avisa visivelmente.
                let note = Vault::parse_note_content(&target, &formatted);
                self.word_count = note.word_count;
                self.is_dirty = false;
                self.autosave_feedback_until = None;
                let conflict_name = conflict_path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| conflict_path.display().to_string());
                self.status_message = Some(format!(
                    "Conflito: destino alterado por fora; edição gravada em {conflict_name}"
                ));
                self.last_conflict = Some(conflict_path.clone());
                self.session = Some(session);
                Some(SaveOutcome::Conflict {
                    path: target,
                    conflict_path,
                })
            }
            Err(_) => {
                self.status_message = Some("Erro ao gravar arquivo em disco".to_string());
                self.autosave_feedback_until = None;
                self.session = Some(session);
                None
            }
        }
    }

    /// Salva a grade pela casca, com a mesma regra de conflito (#56) das
    /// notas. Hooks de Markdown não se aplicam a planilha.
    fn save_planilha(&mut self) -> Option<SaveOutcome> {
        let target = self.current_file.clone()?;
        let bytes = self.planilha.as_ref()?.content_bytes();
        let mut session = match self.session.take() {
            Some(session) if session.path() == target => session,
            _ => DocumentSession::new(target.clone(), None),
        };
        match self.shell.save(&mut session, &bytes) {
            Ok(outcome @ SaveOutcome::Saved { .. }) => {
                if let Some(grade) = &mut self.planilha {
                    grade.marcar_salvo();
                }
                self.is_dirty = false;
                self.status_message = Some("Planilha salva com sucesso".to_string());
                self.autosave_feedback_until =
                    Some(std::time::Instant::now() + std::time::Duration::from_millis(2500));
                self.last_conflict = None;
                self.session = Some(session);
                Some(outcome)
            }
            Ok(SaveOutcome::Conflict { conflict_path, .. }) => {
                if let Some(grade) = &mut self.planilha {
                    grade.marcar_salvo();
                }
                self.is_dirty = false;
                self.autosave_feedback_until = None;
                let conflict_name = conflict_path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| conflict_path.display().to_string());
                self.status_message = Some(format!(
                    "Conflito: destino alterado por fora; edição gravada em {conflict_name}"
                ));
                self.last_conflict = Some(conflict_path.clone());
                self.session = Some(session);
                Some(SaveOutcome::Conflict {
                    path: target,
                    conflict_path,
                })
            }
            Err(_) => {
                self.status_message = Some("Erro ao gravar planilha em disco".to_string());
                self.autosave_feedback_until = None;
                self.session = Some(session);
                None
            }
        }
    }

    pub fn export_pdf(&mut self) {
        if let Some(ref path) = self.current_file {
            match mandu_core::preview::PreviewEngine::export_note_to_pdf(path, None) {
                Ok(pdf_path) => {
                    let name = pdf_path.file_name().unwrap_or_default().to_string_lossy();
                    self.status_message = Some(format!("Documento exportado via Joaju: {name}"));
                }
                Err(e) => {
                    self.status_message = Some(format!("Falha ao exportar PDF: {e}"));
                }
            }
        } else {
            self.status_message = Some("Documento exportado via Joaju".to_string());
        }
    }

    #[must_use]
    pub fn get_editor_command() -> String {
        std::env::var("EDITOR").unwrap_or_else(|_| "nvim".to_string())
    }

    /// Calcula o offset de scroll vertical do painel de preview proporcional à linha do cursor no editor.
    #[must_use]
    pub fn calculate_preview_scroll(&self, pane_height: u16, total_preview_lines: usize) -> u16 {
        let cursor_row = self.editor.textarea.cursor().0;
        let total_editor_lines = self.editor.textarea.lines().len();
        if total_editor_lines <= 1 {
            return 0;
        }

        let visible_height = pane_height.saturating_sub(2) as usize;
        let max_scroll = total_preview_lines.saturating_sub(visible_height);
        if max_scroll == 0 {
            return 0;
        }

        let ratio = cursor_row as f32 / (total_editor_lines - 1) as f32;
        (ratio * max_scroll as f32)
            .round()
            .clamp(0.0, max_scroll as f32) as u16
    }

    pub fn escape_hatch_editor(&mut self) {
        if let Some(path) = self.current_file.clone() {
            let outcome = self.save_current_note();
            let editor = Self::get_editor_command();
            let _ = std::process::Command::new(&editor).arg(&path).status();
            // Reabrir faz rebase do hash: a edição externa é a nova base.
            // Aviso de conflito/erro não é apagado pelo retorno.
            if self.open_note(path) && !matches!(outcome, Some(SaveOutcome::Conflict { .. })) {
                self.status_message = Some(format!("Retornado de {editor}"));
            }
        } else {
            self.status_message = Some("Nenhum arquivo ativo para editar externamente".to_string());
        }
    }

    pub fn go_to_link_under_cursor(&mut self) {
        if let Some(ref db) = self.db {
            let cursor_line = self.editor.textarea.cursor().0;
            let lines = self.editor.textarea.lines();
            let target = lines
                .get(cursor_line)
                .and_then(|l| mandu_core::peek::extract_peek_target(l))
                .or_else(|| mandu_core::peek::extract_peek_target(&self.editor.get_text()));

            if let Some(t) = target {
                if let Some(path) =
                    mandu_core::peek::resolve_target_path(db, &t, self.vault_path.as_deref())
                {
                    self.open_note(path);
                    self.status_message = Some(format!("Abrindo: {t}"));
                } else {
                    self.status_message = Some(format!("Destino não encontrado: {t}"));
                }
            } else {
                self.status_message =
                    Some("Nenhum link ou citação encontrado sob o cursor".to_string());
            }
        }
    }

    pub fn peek_current_cursor(&mut self) {
        if let Some(ref db) = self.db {
            let cursor_line = self.editor.textarea.cursor().0;
            let lines = self.editor.textarea.lines();
            let target = lines
                .get(cursor_line)
                .and_then(|l| mandu_core::peek::extract_peek_target(l))
                .or_else(|| mandu_core::peek::extract_peek_target(&self.editor.get_text()));

            if let Some(t) = target {
                if let Some(content) =
                    mandu_core::peek::peek_target(db, &t, self.vault_path.as_deref())
                {
                    self.peek_content = Some(content);
                    self.is_peek_open = true;
                } else {
                    self.status_message = Some(format!("Nenhum destino para peek: {t}"));
                }
            } else {
                self.status_message = Some("Nenhum link ou citação para espiar".to_string());
            }
        }
    }

    pub fn update_search_results(&mut self) {
        if self.search.query.is_empty() {
            self.search.results = self.search.all_items.clone();
        } else {
            let candidate_strings: Vec<String> = self
                .search
                .all_items
                .iter()
                .map(|item| format!("{} | {}", item.title, item.path.display()))
                .collect();

            let matched = FuzzySearcher::match_candidates(&self.search.query, &candidate_strings);

            let mut sorted = Vec::new();
            for m in matched {
                if let Some(idx) = candidate_strings.iter().position(|c| c == &m) {
                    sorted.push(self.search.all_items[idx].clone());
                }
            }
            self.search.results = sorted;
        }
        self.search.selected_index = 0;
    }

    #[must_use]
    pub fn get_references_map(
        &self,
    ) -> Option<std::collections::HashMap<String, mandu_core::refs::ReferenceMd>> {
        let db = self.db.as_ref()?;
        let refs = db.list_all_references().ok()?;
        let mut map = std::collections::HashMap::new();
        for r in refs {
            map.insert(r.citekey.clone(), r);
        }
        Some(map)
    }

    pub fn toggle_citation_modal(&mut self) {
        self.is_citation_open = !self.is_citation_open;
        if self.is_citation_open {
            let text = self.editor.get_text();
            let (fm_val, _) = Vault::extract_frontmatter(&text);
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

            // Fontes do picker: referências completas do contrato
            // (varredura, com extratos) + as que só estão no índice
            // enxuto do banco, convertidas sem extrato.
            let mut full = self.full_references.clone();
            for md in &self.citation.all_references {
                if !full.iter().any(|r| r.citekey == md.citekey) {
                    full.push(reference_from_md(md));
                }
            }
            self.citation.picker = Some(mandu_core::citations::CitationPicker::new(
                full,
                self.citation.allowed_collections.clone(),
            ));
            self.citation.query.clear();
            self.citation.selected_index = 0;
            self.citation.excerpt_selected = 0;
            self.citation.page_focus = false;
            self.sync_citation_from_picker();

            if !self.reference_diagnostics.is_empty() {
                self.status_message = Some(format!(
                    "Referências: {} diagnóstico(s) de indexação (citekey ausente ou duplicada)",
                    self.reference_diagnostics.len()
                ));
            }
        }
    }

    /// Espelha o estado do picker do core nos campos do modal que a
    /// renderização e os testes leem (resultados, filtro, coleções).
    fn sync_citation_from_picker(&mut self) {
        if let Some(picker) = &self.citation.picker {
            self.citation.results = picker
                .results
                .iter()
                .map(reference_md_from_reference)
                .collect();
            self.citation.filter_by_collections = picker.filter_by_collections;
            self.citation.allowed_collections = picker.allowed_collections.clone();
            if self.citation.selected_index >= self.citation.results.len() {
                self.citation.selected_index = 0;
            }
        }
    }

    /// Insere a sintaxe montada pelo picker na posição do cursor e
    /// fecha o modal (contrato seção 8: a inserção marca a nota como
    /// modificada e o salvamento normal/autosave cuida do resto).
    fn insert_citation_and_close(&mut self) {
        if let Some(picker) = &self.citation.picker {
            let syntax = picker.build_syntax();
            if !syntax.is_empty() {
                self.editor.textarea.insert_str(syntax);
                self.is_dirty = true;
                self.last_edit_time = Some(std::time::Instant::now());
                self.autosave_feedback_until = None;
            }
        }
        self.is_citation_open = false;
        self.citation.query.clear();
    }

    fn citation_excerpt_count(&self) -> usize {
        self.citation
            .picker
            .as_ref()
            .and_then(|p| p.current_reference())
            .map_or(0, |r| r.excerpts.len())
    }

    /// Teclas do modal de citação, seguindo a tabela da seção 8 do
    /// contrato: Enter avança/confirma, Shift+Enter insere no modo
    /// direto, Tab alterna coleções (passo 1) ou vai ao campo de página
    /// (passo 2), Ctrl+P remove/restaura a página, Esc volta um passo.
    fn handle_citation_key(&mut self, key: KeyEvent) -> bool {
        use mandu_core::citations::{PickerMode, PickerStep};

        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('p') | KeyCode::Char('P'))
        {
            if let Some(picker) = &mut self.citation.picker {
                picker.toggle_page_off();
            }
            return true;
        }

        let step = self.citation.picker.as_ref().map(|p| p.step);
        match step {
            Some(PickerStep::Reference) => match key.code {
                KeyCode::Esc => {
                    self.is_citation_open = false;
                    self.citation.query.clear();
                }
                KeyCode::Tab => {
                    if let Some(picker) = &mut self.citation.picker {
                        picker.toggle_collections_filter();
                    }
                    self.sync_citation_from_picker();
                }
                KeyCode::Up => {
                    self.citation.selected_index = self.citation.selected_index.saturating_sub(1);
                }
                KeyCode::Down => {
                    if !self.citation.results.is_empty()
                        && self.citation.selected_index + 1 < self.citation.results.len()
                    {
                        self.citation.selected_index += 1;
                    }
                }
                KeyCode::Enter => {
                    let idx = self.citation.selected_index;
                    if !self.citation.results.is_empty() {
                        if let Some(picker) = &mut self.citation.picker {
                            if picker.choose_reference(idx).is_ok() {
                                self.citation.excerpt_selected = 0;
                                self.citation.page_focus = false;
                            }
                        }
                    }
                }
                KeyCode::Backspace => {
                    self.citation.query.pop();
                    self.update_citation_results();
                }
                KeyCode::Char(c)
                    if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
                {
                    self.citation.query.push(c);
                    self.update_citation_results();
                }
                _ => {}
            },
            Some(PickerStep::ExcerptPage) => {
                let count = self.citation_excerpt_count();
                match key.code {
                    KeyCode::Esc => {
                        if let Some(picker) = &mut self.citation.picker {
                            picker.back();
                        }
                        self.citation.page_focus = false;
                    }
                    KeyCode::Tab => {
                        self.citation.page_focus = !self.citation.page_focus;
                    }
                    KeyCode::Up if !self.citation.page_focus => {
                        self.citation.excerpt_selected =
                            self.citation.excerpt_selected.saturating_sub(1);
                    }
                    KeyCode::Down if !self.citation.page_focus => {
                        if self.citation.excerpt_selected < count {
                            self.citation.excerpt_selected += 1;
                        }
                    }
                    KeyCode::Enter if key.modifiers.contains(KeyModifiers::SHIFT) => {
                        if self.citation.excerpt_selected < count {
                            if let Some(picker) = &mut self.citation.picker {
                                let _ = picker.choose_excerpt(self.citation.excerpt_selected);
                                picker.mode = PickerMode::Direct;
                            }
                            self.insert_citation_and_close();
                        }
                    }
                    KeyCode::Enter => {
                        let sel = self.citation.excerpt_selected;
                        if let Some(picker) = &mut self.citation.picker {
                            if sel < count {
                                let _ = picker.choose_excerpt(sel);
                            } else {
                                picker.choose_no_excerpt();
                            }
                        }
                        self.citation.page_focus = false;
                    }
                    KeyCode::Backspace if self.citation.page_focus => {
                        if let Some(picker) = &mut self.citation.picker {
                            let mut page = picker.page.clone().unwrap_or_default();
                            page.pop();
                            picker.page = if page.is_empty() { None } else { Some(page) };
                            picker.page_removed = false;
                        }
                    }
                    KeyCode::Char(c)
                        if self.citation.page_focus
                            && (key.modifiers.is_empty()
                                || key.modifiers == KeyModifiers::SHIFT) =>
                    {
                        if let Some(picker) = &mut self.citation.picker {
                            let mut page = picker.page.clone().unwrap_or_default();
                            page.push(c);
                            picker.page = Some(page);
                            picker.page_removed = false;
                        }
                    }
                    _ => {}
                }
            }
            Some(PickerStep::Mode) => match key.code {
                KeyCode::Esc => {
                    if let Some(picker) = &mut self.citation.picker {
                        picker.back();
                    }
                }
                KeyCode::Tab => {
                    if let Some(picker) = &mut self.citation.picker {
                        picker.narrative = !picker.narrative;
                    }
                }
                KeyCode::Up | KeyCode::Down => {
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
                KeyCode::Enter if key.modifiers.contains(KeyModifiers::SHIFT) => {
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
                }
                KeyCode::Enter => {
                    self.insert_citation_and_close();
                }
                _ => {}
            },
            None => {
                if key.code == KeyCode::Esc {
                    self.is_citation_open = false;
                    self.citation.query.clear();
                }
            }
        }
        true
    }

    pub fn update_citation_results(&mut self) {
        if self.citation.picker.is_some() {
            if let Some(picker) = &mut self.citation.picker {
                picker.query = self.citation.query.clone();
                picker.filter_by_collections = self.citation.filter_by_collections;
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

        if self.citation.selected_index >= self.citation.results.len() {
            self.citation.selected_index = 0;
        }
    }

    pub fn prompt_save_as(&mut self) {
        let suggested_name = self
            .current_file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .map(ToString::to_string)
            .unwrap_or_else(|| {
                let text = self.editor.get_text();
                let (meta, _) = mandu_core::vault::Vault::extract_metadata(&text);
                if let Some(t) = meta.and_then(|m| m.title) {
                    let clean: String = t
                        .chars()
                        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                        .collect();
                    if !clean.is_empty() {
                        format!("{clean}.md")
                    } else {
                        "nova_nota.md".to_string()
                    }
                } else {
                    "nova_nota.md".to_string()
                }
            });

        self.save_as_input = suggested_name;
        self.save_as_initial = true;
        self.is_save_as_open = true;
    }

    pub fn confirm_save_as(&mut self) {
        let raw_name = self.save_as_input.trim();
        if raw_name.is_empty() {
            self.is_save_as_open = false;
            return;
        }
        let file_name = if raw_name.ends_with(".md") {
            raw_name.to_string()
        } else {
            format!("{raw_name}.md")
        };

        let target_path = if let Some(ref v) = self.vault_path {
            v.join(&file_name)
        } else {
            PathBuf::from(&file_name)
        };

        let is_nova_nota = self
            .current_file
            .as_ref()
            .is_some_and(|p| p.file_name().and_then(|s| s.to_str()) == Some("nova_nota.md"));

        if is_nova_nota {
            if let Some(ref old_path) = self.current_file {
                if old_path.exists() && old_path != &target_path {
                    let _ = std::fs::rename(old_path, &target_path);
                }
            }
        }

        let is_rename = self
            .current_file
            .as_ref()
            .is_some_and(|p| p != &target_path);
        let was_named = self
            .current_file
            .as_ref()
            .is_some_and(|p| p.file_name().and_then(|s| s.to_str()) != Some("nova_nota.md"));

        // Destino explícito escolhido no modal: a casca faz rebase e grava
        // nele (semântica atual do Salvar Como), sem cópia de conflito.
        let outcome = self.save_current_note_to(Some(target_path));
        self.is_save_as_open = false;
        self.save_as_input.clear();
        if matches!(outcome, Some(SaveOutcome::Saved { .. })) {
            if (is_rename && was_named) || (is_rename && file_name != "nova_nota.md") {
                self.status_message = Some(format!("Salvo como: {file_name}"));
            }
            self.autosave_feedback_until =
                Some(std::time::Instant::now() + std::time::Duration::from_millis(2500));
        }
    }

    /// Processa eventos de teclado sem utilizar teclas de função (F1-F12)
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if self.is_save_as_open {
            match key.code {
                KeyCode::Esc => {
                    self.is_save_as_open = false;
                    self.save_as_input.clear();
                    self.save_as_initial = false;
                    return true;
                }
                KeyCode::Backspace => {
                    if self.save_as_initial {
                        self.save_as_input.clear();
                        self.save_as_initial = false;
                    } else {
                        self.save_as_input.pop();
                    }
                    return true;
                }
                KeyCode::Left | KeyCode::Right | KeyCode::Home | KeyCode::End => {
                    self.save_as_initial = false;
                    return true;
                }
                KeyCode::Enter => {
                    self.confirm_save_as();
                    return true;
                }
                KeyCode::Char(c) => {
                    if self.save_as_initial {
                        self.save_as_input.clear();
                        self.save_as_initial = false;
                    }
                    self.save_as_input.push(c);
                    return true;
                }
                _ => return true,
            }
        }

        // Atalhos globais com Control (Zero Teclas de Função)
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    if self.planilha.is_some() {
                        self.save_current_note();
                    } else {
                        self.prompt_save_as();
                    }
                    return true;
                }
                KeyCode::Char('q') => {
                    if self.is_dirty {
                        self.save_current_note();
                    }
                    self.should_quit = true;
                    return true;
                }
                KeyCode::Char('t') if self.planilha.is_none() => {
                    self.mode = self.mode.next();
                    return true;
                }
                KeyCode::Char('o') => {
                    self.is_search_open = !self.is_search_open;
                    if self.is_search_open {
                        self.search.query.clear();
                        self.update_search_results();
                    }
                    return true;
                }
                KeyCode::Char('r') | KeyCode::Char('R') if self.planilha.is_none() => {
                    self.toggle_citation_modal();
                    return true;
                }
                KeyCode::Char('d') if self.planilha.is_none() => {
                    self.export_pdf();
                    return true;
                }
                KeyCode::Char('e') if self.planilha.is_none() => {
                    self.escape_hatch_editor();
                    return true;
                }
                KeyCode::Char('p') if self.planilha.is_none() => {
                    self.peek_current_cursor();
                    return true;
                }
                KeyCode::Char('g') if self.planilha.is_none() => {
                    self.go_to_link_under_cursor();
                    return true;
                }
                KeyCode::Char('h') => {
                    self.is_help_open = !self.is_help_open;
                    return true;
                }
                KeyCode::Char('i') => {
                    self.is_about_open = !self.is_about_open;
                    return true;
                }
                _ => {}
            }
        }

        if self.is_help_open {
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.is_help_open = false;
                    return true;
                }
                _ => return true,
            }
        }

        if self.is_about_open {
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('i') => {
                    self.is_about_open = false;
                    return true;
                }
                _ => return true,
            }
        }

        if self.is_peek_open {
            match key.code {
                KeyCode::Enter => {
                    if let Some(ref peek) = self.peek_content {
                        let target = peek.target.clone();
                        self.is_peek_open = false;
                        self.peek_content = None;
                        if let Some(ref db) = self.db {
                            if let Some(path) = mandu_core::peek::resolve_target_path(
                                db,
                                &target,
                                self.vault_path.as_deref(),
                            ) {
                                self.open_note(path);
                                self.status_message = Some(format!("Abrindo: {target}"));
                            }
                        }
                    } else {
                        self.is_peek_open = false;
                    }
                    return true;
                }
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.is_peek_open = false;
                    self.peek_content = None;
                    return true;
                }
                _ => return true,
            }
        }

        if self.is_citation_open {
            return self.handle_citation_key(key);
        }

        if self.is_search_open {
            match key.code {
                KeyCode::Esc => {
                    self.is_search_open = false;
                    self.search.query.clear();
                    self.update_search_results();
                    return true;
                }

                KeyCode::Up => {
                    self.search.selected_index = self.search.selected_index.saturating_sub(1);
                    return true;
                }
                KeyCode::Down => {
                    if !self.search.results.is_empty()
                        && self.search.selected_index + 1 < self.search.results.len()
                    {
                        self.search.selected_index += 1;
                    }
                    return true;
                }
                KeyCode::Enter => {
                    if let Some(item) = self.search.results.get(self.search.selected_index) {
                        let path = item.path.clone();
                        self.open_note(path);
                        self.is_search_open = false;
                        self.search.query.clear();
                        self.update_search_results();
                    }
                    return true;
                }
                KeyCode::Backspace => {
                    self.search.query.pop();
                    self.update_search_results();
                    return true;
                }
                KeyCode::Char(c)
                    if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
                {
                    self.search.query.push(c);
                    self.update_search_results();
                    return true;
                }
                _ => return true,
            }
        }

        // Grade de planilhas (#61): teclas vão para ela; dirty/autosave
        // acompanham a edição da grade.
        if self.planilha.is_some() {
            let consumiu = self
                .planilha
                .as_mut()
                .is_some_and(|grade| grade.handle_key(key));
            if consumiu {
                let grade_dirty = self.planilha.as_ref().is_some_and(|g| g.is_dirty());
                if grade_dirty && !self.is_dirty {
                    self.is_dirty = true;
                    self.last_edit_time = Some(std::time::Instant::now());
                    self.autosave_feedback_until = None;
                }
                if let Some(erro) = self
                    .planilha
                    .as_ref()
                    .and_then(|g| g.erro_edicao().map(str::to_string))
                {
                    self.status_message = Some(format!("Schema: {erro}"));
                }
            }
            return consumiu;
        }

        // No modo Leitura (Preview), tratar navegação de rolagem sem repassar digitação para a textarea
        if self.mode == crate::ui::ViewMode::Preview {
            match key.code {
                KeyCode::Up => {
                    self.preview_scroll = self.preview_scroll.saturating_sub(1);
                    return true;
                }
                KeyCode::Down => {
                    self.preview_scroll = self.preview_scroll.saturating_add(1);
                    return true;
                }
                KeyCode::PageUp => {
                    self.preview_scroll = self.preview_scroll.saturating_sub(10);
                    return true;
                }
                KeyCode::PageDown => {
                    self.preview_scroll = self.preview_scroll.saturating_add(10);
                    return true;
                }
                KeyCode::Home => {
                    self.preview_scroll = 0;
                    return true;
                }
                KeyCode::End => {
                    self.preview_scroll = u16::MAX;
                    return true;
                }
                _ => return false,
            }
        }

        // Se a tecla for Enter e estivermos em modo de edição, tenta continuação inteligente de listas
        if key.code == KeyCode::Enter
            && (self.mode == ViewMode::Source || self.mode == ViewMode::Split)
            && self.editor.handle_smart_enter()
        {
            self.is_dirty = true;
            self.last_edit_time = Some(std::time::Instant::now());
            self.autosave_feedback_until = None;
            self.word_count = self.editor.get_text().split_whitespace().count();
            return true;
        }

        // Teclas normais de edição no editor
        if self.editor.textarea.input(key) {
            self.is_dirty = true;
            self.last_edit_time = Some(std::time::Instant::now());
            self.autosave_feedback_until = None;
            self.word_count = self.editor.get_text().split_whitespace().count();
            true
        } else {
            false
        }
    }

    /// Gera o texto canônico da barra de status inferior de 1 linha
    #[must_use]
    pub fn status_text(&self) -> String {
        if let Some(grade) = &self.planilha {
            let dirty_indicator = if self.is_dirty { " [●]" } else { "" };
            let file_name = self
                .current_file
                .as_ref()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("planilha");
            return format!(
                "{file_name}{dirty_indicator}  [ {} ]  [ ^S Salvar ]  [ ^O Abrir ]  [ ^H Ajuda ]",
                grade.endereco_cursor()
            );
        }
        let dirty_indicator = if self.is_dirty {
            " [●]"
        } else if self
            .autosave_feedback_until
            .is_some_and(|until| std::time::Instant::now() < until)
        {
            " [✓ Salvo]"
        } else {
            ""
        };
        let file_name = self
            .current_file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("nova_nota.md");

        let words_formatted = if self.word_count >= 1000 {
            let thousands = self.word_count / 1000;
            let remainder = self.word_count % 1000;
            format!("{thousands}.{remainder:03}")
        } else {
            self.word_count.to_string()
        };

        let conflict_indicator = self
            .last_conflict
            .as_ref()
            .map(|path| {
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                format!(" [⚠ Conflito: {name}]")
            })
            .unwrap_or_default();

        format!(
            "{file_name}{dirty_indicator}{conflict_indicator}  ({words_formatted} pal. | 🔗 {} backlinks)  [ {} (Ctrl+T) ]  [ ^R Citar ]  [ ^H Ajuda ]",
            self.backlink_count,
            self.mode.label()
        )
    }
}

/// Converte a referência completa do contrato para o modelo enxuto
/// do índice (`ReferenceMd`), para renderização e compatibilidade.
fn reference_md_from_reference(r: &mandu_core::refs::Reference) -> mandu_core::refs::ReferenceMd {
    let authors = r
        .authors
        .iter()
        .map(mandu_core::refs::AuthorName::display)
        .collect::<Vec<_>>()
        .join("; ");
    mandu_core::refs::ReferenceMd {
        citekey: r.citekey.clone(),
        note_path: r.note_path.clone(),
        doi: r.doi.clone(),
        title: r.title.clone(),
        authors_json: if authors.is_empty() {
            None
        } else {
            Some(authors)
        },
        year: r.year,
        csl_yaml: r.raw_frontmatter_json.clone(),
        collections: r.collections.clone(),
    }
}

/// Converte o modelo enxuto do índice para a referência do contrato
/// (sem extratos: o índice enxuto não os guarda).
fn reference_from_md(md: &mandu_core::refs::ReferenceMd) -> mandu_core::refs::Reference {
    let mut reference = mandu_core::refs::Reference {
        citekey: md.citekey.clone(),
        title: md.title.clone(),
        year: md.year,
        doi: md.doi.clone(),
        collections: md.collections.clone(),
        note_path: md.note_path.clone(),
        raw_frontmatter_json: md.csl_yaml.clone(),
        ..Default::default()
    };
    if let Some(authors) = &md.authors_json {
        reference.authors = vec![mandu_core::refs::AuthorName {
            literal: Some(authors.clone()),
            ..Default::default()
        }];
    }
    reference
}

/// Lê o `nome.schema.toml` ao lado do CSV pelo storage da casca e entrega
/// ao editor de grade. Sem sidecar ou com schema inválido, o CSV abre como
/// texto livre e o erro vai para o status de quem chamou decidir — aqui,
/// silencioso por ser opcional (SPEC-002 seção 5).
fn carregar_schema_sidecar(
    shell: &EditorShell<LocalStorage>,
    path: &std::path::Path,
    grade: &mut PlanilhaEditor,
) {
    let meta = DocumentMeta::from_path(path);
    if meta.extension().as_deref() != Some("csv") {
        return;
    }
    let schema_path = joaju_planilhas::TabelaCsv::caminho_schema(path);
    if let Ok(bytes) = shell.storage().read(&schema_path) {
        if let Ok(texto) = String::from_utf8(bytes) {
            let _ = grade.definir_schema(&texto);
        }
    }
}
