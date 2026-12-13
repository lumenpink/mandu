#[cfg(feature = "storage-local")]
use mandu_core::db::ManduDb;
use mandu_core::refs::{FuzzySearcher, ReferenceMd};
use mandu_core::vault::Vault;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(feature = "storage-local")]
use std::sync::{Arc, Mutex, MutexGuard};

#[cfg(feature = "storage-local")]
#[derive(Clone)]
pub struct SharedDb(pub Arc<Mutex<ManduDb>>);

#[cfg(feature = "storage-local")]
impl std::fmt::Debug for SharedDb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ManduDb").finish()
    }
}

#[cfg(feature = "storage-local")]
impl SharedDb {
    pub fn open_in_memory() -> Result<Self, String> {
        let db = ManduDb::open_in_memory().map_err(|e| e.to_string())?;
        Ok(Self(Arc::new(Mutex::new(db))))
    }

    pub fn index_note(&self, note: &mandu_core::vault::Note) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .index_note(note)
            .map_err(|e| e.to_string())
    }

    pub fn index_reference(&self, r: &ReferenceMd) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .index_reference(r)
            .map_err(|e| e.to_string())
    }

    pub fn list_all_references(&self) -> Result<Vec<ReferenceMd>, String> {
        self.0
            .lock()
            .unwrap()
            .list_all_references()
            .map_err(|e| e.to_string())
    }

    pub fn lock(&self) -> MutexGuard<'_, ManduDb> {
        self.0.lock().unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Editor,
    Preview,
    Split,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteEntry {
    pub title: String,
    pub path: PathBuf,
    pub relative_path: String,
}

/// Resolve o caminho canônico e gravável para o cofre padrão.
/// No Android, evita o diretório raiz somente-leitura (cwd `/`) e prioriza o armazenamento interno.
#[must_use]
pub fn resolve_default_vault_path() -> PathBuf {
    if let Some(env_vault) = std::env::var_os("MANDU_VAULT") {
        let p = PathBuf::from(env_vault);
        if !p.as_os_str().is_empty() {
            return p;
        }
    }

    // 1. Armazenamento interno da aplicação Android
    for android_candidate in [
        "/data/data/in.twolp.mandu/files/notes",
        "/data/user/0/in.twolp.mandu/files/notes",
    ] {
        let path = PathBuf::from(android_candidate);
        if path.parent().is_some_and(|p| p.exists()) {
            return path;
        }
    }

    // 2. Variável de ambiente HOME
    if let Some(home) = std::env::var_os("HOME") {
        let home_path = PathBuf::from(home);
        if home_path.exists() {
            return home_path.join("notes");
        }
    }

    // 3. Fallback relativo
    PathBuf::from("notes")
}

#[derive(Debug, Clone)]
pub struct MobileState {
    pub vault_path: PathBuf,
    pub notes: Vec<NoteEntry>,
    pub active_note: Option<NoteEntry>,
    pub buffer: String,
    pub is_dirty: bool,
    pub view_mode: ViewMode,
    pub search_query: String,
    pub show_vault_drawer: bool,
    pub show_save_as_modal: bool,
    pub status: String,
    #[cfg(feature = "storage-local")]
    pub db: Option<SharedDb>,
    pub show_citation_modal: bool,
    pub citation_query: String,
    pub citation_results: Vec<ReferenceMd>,
    pub citation_filter_collections: bool,
    pub allowed_collections: Option<Vec<String>>,
    pub all_references: Vec<ReferenceMd>,
    pub citation_selected_index: usize,
}

impl MobileState {
    pub fn new<P: Into<PathBuf>>(vault_path: P) -> Self {
        let path = vault_path.into();
        #[cfg(feature = "storage-local")]
        let db = SharedDb::open_in_memory().ok();
        let mut state = Self {
            vault_path: path,
            notes: Vec::new(),
            active_note: None,
            buffer: String::new(),
            is_dirty: false,
            view_mode: ViewMode::Editor,
            search_query: String::new(),
            show_vault_drawer: false,
            show_save_as_modal: false,
            status: "Pronto".to_string(),
            #[cfg(feature = "storage-local")]
            db,
            show_citation_modal: false,
            citation_query: String::new(),
            citation_results: Vec::new(),
            citation_filter_collections: false,
            allowed_collections: None,
            all_references: Vec::new(),
            citation_selected_index: 0,
        };
        state.scan_vault();
        state
    }

    pub fn set_vault_path<P: Into<PathBuf>>(&mut self, path: P) -> Result<(), String> {
        let new_path = path.into();
        if !new_path.exists() {
            fs::create_dir_all(&new_path).map_err(|e| e.to_string())?;
        }
        self.vault_path = new_path;
        self.active_note = None;
        self.buffer.clear();
        self.is_dirty = false;
        self.scan_vault();
        self.status = format!("Cofre: {}", self.vault_path.display());
        Ok(())
    }

    pub fn scan_vault(&mut self) {
        self.notes.clear();
        if !self.vault_path.exists() {
            let _ = fs::create_dir_all(&self.vault_path);
        }

        #[cfg(feature = "storage-local")]
        let db_ref = self.db.as_ref();
        #[cfg(not(feature = "storage-local"))]
        let db_ref = None;

        let cfg = mandu_core::config::ManduConfig::load_hierarchical(Some(&self.vault_path));
        let custom_refs_dir = cfg.references.dir.as_deref();

        Self::scan_dir_recursive(
            &self.vault_path,
            &self.vault_path,
            &mut self.notes,
            db_ref,
            custom_refs_dir,
        );
        self.notes.sort_by(|a, b| a.title.cmp(&b.title));

        if self.active_note.is_none() && !self.notes.is_empty() {
            let first = self.notes[0].clone();
            self.select_note(&first.path);
        }
    }

    #[cfg(feature = "storage-local")]
    fn scan_dir_recursive(
        root: &Path,
        dir: &Path,
        notes: &mut Vec<NoteEntry>,
        db: Option<&SharedDb>,
        custom_refs_dir: Option<&str>,
    ) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    Self::scan_dir_recursive(root, &p, notes, db, custom_refs_dir);
                } else if p.is_file() && p.extension().map(|e| e == "md").unwrap_or(false) {
                    let relative_path = p
                        .strip_prefix(root)
                        .ok()
                        .and_then(|rel| rel.to_str())
                        .map(ToString::to_string)
                        .unwrap_or_else(|| {
                            p.file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("sem_titulo.md")
                                .to_string()
                        });

                    let title = p
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&relative_path)
                        .to_string();

                    if let (Ok(content), Some(d)) = (fs::read_to_string(&p), db) {
                        let note = Vault::parse_note_content(&p, &content);
                        let _ = d.index_note(&note);
                        if let Some(r) =
                            mandu_core::refs::extract_reference_from_note_with_custom_dir(
                                &note,
                                custom_refs_dir,
                            )
                        {
                            let _ = d.index_reference(&r);
                        }
                    }

                    notes.push(NoteEntry {
                        title,
                        path: p,
                        relative_path,
                    });
                }
            }
        }
    }

    #[cfg(not(feature = "storage-local"))]
    fn scan_dir_recursive(
        root: &Path,
        dir: &Path,
        notes: &mut Vec<NoteEntry>,
        db: Option<&()>,
        custom_refs_dir: Option<&str>,
    ) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    Self::scan_dir_recursive(root, &p, notes, db, custom_refs_dir);
                } else if p.is_file() && p.extension().map(|e| e == "md").unwrap_or(false) {
                    let relative_path = p
                        .strip_prefix(root)
                        .ok()
                        .and_then(|rel| rel.to_str())
                        .map(ToString::to_string)
                        .unwrap_or_else(|| {
                            p.file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("sem_titulo.md")
                                .to_string()
                        });

                    let title = p
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&relative_path)
                        .to_string();

                    notes.push(NoteEntry {
                        title,
                        path: p,
                        relative_path,
                    });
                }
            }
        }
    }

    #[must_use]
    pub fn available_subfolders(&self) -> Vec<String> {
        let mut subfolders = Vec::new();
        Self::collect_subfolders_recursive(&self.vault_path, &self.vault_path, &mut subfolders);
        subfolders.sort();
        subfolders.dedup();
        subfolders
    }

    fn collect_subfolders_recursive(root: &Path, dir: &Path, subfolders: &mut Vec<String>) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if let Some(s) = p
                        .strip_prefix(root)
                        .ok()
                        .and_then(|rel| rel.to_str())
                        .filter(|s| !s.is_empty())
                    {
                        subfolders.push(s.to_string());
                    }
                    Self::collect_subfolders_recursive(root, &p, subfolders);
                }
            }
        }
    }

    pub fn select_note(&mut self, path: &Path) {
        if let Ok(content) = fs::read_to_string(path) {
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("nota.md");
            let title = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(file_name)
                .to_string();

            self.active_note = Some(NoteEntry {
                title,
                path: path.to_path_buf(),
                relative_path: file_name.to_string(),
            });
            self.buffer = content;
            self.is_dirty = false;
            self.show_vault_drawer = false;
            self.status = "Nota carregada".to_string();
        }
    }

    pub fn save_current_note(&mut self) -> Result<(), String> {
        let note = self.active_note.as_ref().ok_or("Nenhuma nota aberta")?;
        let normalized = if self.buffer.ends_with('\n') {
            self.buffer.clone()
        } else {
            format!("{}\n", self.buffer)
        };

        fs::write(&note.path, &normalized).map_err(|e| e.to_string())?;
        self.buffer = normalized;
        self.is_dirty = false;
        self.status = "✓ Salvo".to_string();
        Ok(())
    }

    pub fn save_or_prompt(&mut self) -> bool {
        if self.active_note.is_some() {
            let _ = self.save_current_note();
            true
        } else {
            self.show_save_as_modal = true;
            false
        }
    }

    pub fn suggested_title(&self) -> String {
        for line in self.buffer.lines() {
            let trimmed = line.trim();
            if let Some(heading) = trimmed.strip_prefix('#') {
                let clean = heading.trim_start_matches('#').trim();
                if !clean.is_empty() {
                    return clean.to_string();
                }
            }
        }
        "sem_titulo".to_string()
    }

    pub fn create_note_in_folder(
        &mut self,
        folder: &str,
        title: &str,
        content: &str,
    ) -> Result<(), String> {
        let clean_title = title.trim();
        if clean_title.is_empty() {
            return Err("Título não pode ser vazio".to_string());
        }

        let clean_folder = folder.trim().trim_matches('/');
        let target_dir = if clean_folder.is_empty() {
            self.vault_path.clone()
        } else {
            if clean_folder.contains("..") {
                return Err("Caminho de pasta inválido".to_string());
            }
            self.vault_path.join(clean_folder)
        };

        if !target_dir.exists() {
            fs::create_dir_all(&target_dir).map_err(|e| format!("Erro ao criar diretório: {e}"))?;
        }

        let file_name = format!("{clean_title}.md");
        let path = target_dir.join(&file_name);
        let normalized = if content.ends_with('\n') {
            content.to_string()
        } else {
            format!("{content}\n")
        };

        fs::write(&path, &normalized).map_err(|e| format!("Erro ao gravar arquivo: {e}"))?;
        self.scan_vault();
        self.select_note(&path);
        self.buffer = normalized;
        self.is_dirty = false;
        self.show_save_as_modal = false;
        self.status = "✓ Salvo".to_string();
        Ok(())
    }

    pub fn create_note_with_content(&mut self, title: &str, content: &str) -> Result<(), String> {
        self.create_note_in_folder("", title, content)
    }

    pub fn create_note(&mut self, title: &str) -> Result<(), String> {
        let clean_title = title.trim();
        if clean_title.is_empty() {
            return Err("Título não pode ser vazio".to_string());
        }

        let file_name = format!("{clean_title}.md");
        let path = self.vault_path.join(&file_name);
        let initial_content = format!("# {clean_title}\n\n");

        fs::write(&path, &initial_content).map_err(|e| e.to_string())?;
        self.scan_vault();
        self.select_note(&path);
        Ok(())
    }

    pub fn apply_toolbar_action(&mut self, action: &str) {
        match action {
            "wikilink" => {
                self.buffer.push_str("[[nota]]");
            }
            "heading" => {
                if !self.buffer.ends_with('\n') && !self.buffer.is_empty() {
                    self.buffer.push('\n');
                }
                self.buffer.push_str("# ");
            }
            "task" => {
                if !self.buffer.ends_with('\n') && !self.buffer.is_empty() {
                    self.buffer.push('\n');
                }
                self.buffer.push_str("- [ ] ");
            }
            "ordered_list" => {
                if !self.buffer.ends_with('\n') && !self.buffer.is_empty() {
                    self.buffer.push('\n');
                }
                self.buffer.push_str("1. ");
            }
            "reorder_list" => {
                self.buffer = crate::editor_lists::reorder_all_ordered_lists(&self.buffer);
                self.status = "✓ Listas reordenadas".to_string();
            }
            "bold" => {
                self.buffer.push_str("**negrito**");
            }
            "italic" => {
                self.buffer.push_str("*itálico*");
            }
            "math" => {
                self.buffer.push_str("$formula$");
            }
            "code" => {
                self.buffer.push_str("\n```\n\n```\n");
            }
            "cite" | "citation" => {
                self.open_citation_picker();
                return;
            }
            _ => {}
        }
        self.is_dirty = true;
    }

    pub fn open_citation_picker(&mut self) {
        let (fm_val, _) = Vault::extract_frontmatter(&self.buffer);
        let mut allowed = Vec::new();
        if let Some(c_val) = fm_val
            .as_ref()
            .and_then(|fm| fm.get("ref_collections").or_else(|| fm.get("collections")))
        {
            if let Some(seq) = c_val.as_sequence() {
                for it in seq {
                    if let Some(s) = it.as_str() {
                        allowed.push(s.to_string());
                    }
                }
            } else if let Some(s) = c_val.as_str() {
                allowed.push(s.to_string());
            }
        }

        let has_collections = !allowed.is_empty();
        self.allowed_collections = if has_collections { Some(allowed) } else { None };
        self.citation_filter_collections = has_collections;
        #[cfg(feature = "storage-local")]
        {
            self.all_references = self
                .db
                .as_ref()
                .and_then(|d| d.list_all_references().ok())
                .unwrap_or_default();
        }
        self.citation_query.clear();
        self.citation_selected_index = 0;
        self.show_citation_modal = true;
        self.update_citation_results();
    }

    pub fn toggle_citation_filter(&mut self) {
        self.citation_filter_collections = !self.citation_filter_collections;
        self.update_citation_results();
    }

    pub fn update_citation_results(&mut self) {
        let prev_selected_citekey = self
            .citation_results
            .get(self.citation_selected_index)
            .map(|r| r.citekey.clone());

        let base_refs: Vec<ReferenceMd> = if self.citation_filter_collections {
            if let Some(ref allowed) = self.allowed_collections {
                self.all_references
                    .iter()
                    .filter(|r| r.collections.iter().any(|c| allowed.contains(c)))
                    .cloned()
                    .collect()
            } else {
                self.all_references.clone()
            }
        } else {
            self.all_references.clone()
        };

        if self.citation_query.is_empty() {
            self.citation_results = base_refs;
        } else {
            let clean_query = self.citation_query.trim_start_matches('@').trim();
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
            self.citation_results = res;
        }

        if let Some(ref prev_key) = prev_selected_citekey {
            if let Some(pos) = self
                .citation_results
                .iter()
                .position(|r| &r.citekey == prev_key)
            {
                self.citation_selected_index = pos;
            } else {
                self.citation_selected_index = 0;
            }
        } else {
            self.citation_selected_index = 0;
        }
    }

    pub fn search_citations(&mut self, query: &str) {
        self.citation_query = query.to_string();
        self.update_citation_results();
    }

    pub fn insert_citation(&mut self, citekey: &str) {
        self.buffer.push_str(&format!("@{citekey}"));
        self.is_dirty = true;
        self.show_citation_modal = false;
        self.citation_query.clear();
    }

    pub fn close_citation_picker(&mut self) {
        self.show_citation_modal = false;
        self.citation_query.clear();
    }

    #[cfg(feature = "storage-local")]
    pub fn get_references_map(&self) -> Option<HashMap<String, ReferenceMd>> {
        self.db.as_ref().and_then(|d| {
            d.list_all_references()
                .ok()
                .map(|refs| refs.into_iter().map(|r| (r.citekey.clone(), r)).collect())
        })
    }

    #[cfg(not(feature = "storage-local"))]
    pub fn get_references_map(&self) -> Option<HashMap<String, ReferenceMd>> {
        if self.all_references.is_empty() {
            None
        } else {
            Some(
                self.all_references
                    .iter()
                    .map(|r| (r.citekey.clone(), r.clone()))
                    .collect(),
            )
        }
    }

    pub fn filtered_notes(&self) -> Vec<&NoteEntry> {
        let q = self.search_query.trim().to_lowercase();
        if q.is_empty() {
            self.notes.iter().collect()
        } else {
            self.notes
                .iter()
                .filter(|n| n.title.to_lowercase().contains(&q))
                .collect()
        }
    }
}
