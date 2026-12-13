//! Editor de Markdown passando pela casca (#55) e conflito por hash (#56).
//!
//! Regressão: abrir, salvar, autosave com debounce e Salvar Como mantêm o
//! comportamento anterior. Novidade: mudança externa entre abrir e salvar
//! gera cópia de conflito em vez de sobrescrever.

use mandu_core::shell::{Document, DocumentEditor, DocumentMeta};
use mandu_tui::app::TuiApp;
use mandu_tui::editor::Editor;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tempfile::tempdir;

fn conflict_copies(dir: &Path) -> Vec<PathBuf> {
    let mut copies: Vec<PathBuf> = fs::read_dir(dir)
        .expect("read_dir")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.contains(".conflito-"))
        })
        .collect();
    copies.sort();
    copies
}

#[test]
fn test_markdown_editor_implements_editor_contract() {
    let mut editor = Editor::new();
    assert_eq!(editor.descriptor().id, "markdown");
    assert!(editor
        .descriptor()
        .accepts(&DocumentMeta::from_path(Path::new("nota.md"))));

    editor
        .load(Document {
            meta: DocumentMeta::from_path(Path::new("nota.md")),
            bytes: "# Título\n\nCorpo".as_bytes().to_vec(),
        })
        .expect("load markdown");
    assert_eq!(editor.meta().map(|m| m.name.as_str()), Some("nota.md"));
    assert_eq!(editor.content_bytes(), "# Título\n\nCorpo".as_bytes());

    // Bytes inválidos como UTF-8 são recusados sem tocar no buffer.
    let result = editor.load(Document {
        meta: DocumentMeta::from_path(Path::new("nota.md")),
        bytes: vec![0xff, 0xfe],
    });
    assert!(result.is_err());
    assert_eq!(editor.content_bytes(), "# Título\n\nCorpo".as_bytes());
}

#[test]
fn test_regression_open_and_save_through_shell_keeps_behavior() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota.md");
    fs::write(
        &note_path,
        "---\ntitulo: Regressão\ncriado: 2026-12-12\n---\n\nCorpo original\n",
    )
    .expect("write");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path.clone()));
    assert!(app.editor.get_text().contains("Corpo original"));
    assert!(!app.is_dirty);

    app.editor =
        Editor::from_text("---\ntitulo: Regressão\ncriado: 2026-12-12\n---\n\nCorpo editado");
    app.is_dirty = true;
    app.save_current_note();

    assert!(!app.is_dirty);
    assert_eq!(
        app.status_message.as_deref(),
        Some("Nota salva com sucesso")
    );
    let on_disk = fs::read_to_string(&note_path).expect("read");
    assert!(on_disk.contains("Corpo editado"), "disco: {on_disk}");
    assert!(on_disk.contains("titulo: Regressão"), "disco: {on_disk}");
    assert!(on_disk.contains("modified: "), "disco: {on_disk}");
    assert!(conflict_copies(dir.path()).is_empty());
}

#[test]
fn test_second_save_after_normal_save_has_no_false_conflict() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota.md");
    fs::write(&note_path, "Texto base").expect("write");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path.clone()));
    app.editor = Editor::from_text("Primeira edição");
    app.is_dirty = true;
    app.save_current_note();

    // Os hooks mudam o timestamp a cada gravação; o hash base precisa
    // acompanhar o que foi gravado para não acusar conflito consigo mesmo.
    app.editor = Editor::from_text("Segunda edição");
    app.is_dirty = true;
    app.save_current_note();

    let on_disk = fs::read_to_string(&note_path).expect("read");
    assert!(on_disk.contains("Segunda edição"), "disco: {on_disk}");
    assert!(
        conflict_copies(dir.path()).is_empty(),
        "sem mudança externa não há cópia de conflito"
    );
}

#[test]
fn test_external_change_on_manual_save_generates_conflict_copy() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota.md");
    fs::write(&note_path, "Texto base").expect("write");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path.clone()));

    // Outra instância / Syncthing / a Blau grava por fora depois da abertura.
    fs::write(&note_path, "Versão externa").expect("external write");

    app.editor = Editor::from_text("Minha edição");
    app.is_dirty = true;
    app.save_current_note();

    assert_eq!(
        fs::read_to_string(&note_path).expect("read original"),
        "Versão externa",
        "destino externo nunca é sobrescrito"
    );
    let copies = conflict_copies(dir.path());
    assert_eq!(copies.len(), 1, "uma cópia de conflito: {copies:?}");
    let copy_content = fs::read_to_string(&copies[0]).expect("read copy");
    assert!(
        copy_content.contains("Minha edição"),
        "cópia guarda a edição do buffer: {copy_content}"
    );
    assert!(!app.is_dirty, "conflito é salvamento concluído na cópia");
    assert_eq!(app.current_file, Some(note_path));
    let status = app.status_message.clone().unwrap_or_default();
    assert!(
        status.contains("conflito"),
        "aviso nomeia o conflito: {status}"
    );
    assert!(
        app.status_text().contains("Conflito"),
        "aviso visível na barra de status: {}",
        app.status_text()
    );
    assert!(
        !app.status_text().contains("[✓ Salvo]"),
        "conflito não finge salvamento normal"
    );
}

#[test]
fn test_external_change_on_autosave_conflicts_once_without_loop() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota.md");
    fs::write(&note_path, "Texto base").expect("write");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path.clone()));
    fs::write(&note_path, "Versão externa").expect("external write");

    app.editor = Editor::from_text("Edição do autosave");
    app.is_dirty = true;
    app.last_edit_time = Some(Instant::now() - Duration::from_millis(1500));

    assert!(app.check_autosave(), "autosave dispara após o debounce");
    assert_eq!(conflict_copies(dir.path()).len(), 1);
    assert_eq!(
        fs::read_to_string(&note_path).expect("read original"),
        "Versão externa"
    );

    // Sem nova edição, o autosave não pode gerar cópias em loop.
    assert!(!app.check_autosave());
    assert_eq!(conflict_copies(dir.path()).len(), 1);
}

#[test]
fn test_external_deletion_on_save_generates_conflict_copy() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota.md");
    fs::write(&note_path, "Texto base").expect("write");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path.clone()));
    fs::remove_file(&note_path).expect("external delete");

    app.editor = Editor::from_text("Minha edição");
    app.is_dirty = true;
    app.save_current_note();

    assert!(!note_path.exists(), "remoção externa é respeitada");
    let copies = conflict_copies(dir.path());
    assert_eq!(copies.len(), 1);
    assert!(fs::read_to_string(&copies[0])
        .expect("read copy")
        .contains("Minha edição"));
}

#[test]
fn test_save_on_switch_with_external_change_preserves_both_versions() {
    let dir = tempdir().expect("tempdir");
    let note_a = dir.path().join("nota_a.md");
    let note_b = dir.path().join("nota_b.md");
    fs::write(&note_a, "Base A").expect("write a");
    fs::write(&note_b, "Base B").expect("write b");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_a.clone()));
    fs::write(&note_a, "A externa").expect("external write a");

    app.editor = Editor::from_text("A editada no buffer");
    app.is_dirty = true;
    app.open_note(note_b.clone());

    assert_eq!(fs::read_to_string(&note_a).expect("read a"), "A externa");
    let copies = conflict_copies(dir.path());
    assert_eq!(copies.len(), 1);
    assert!(fs::read_to_string(&copies[0])
        .expect("read copy")
        .contains("A editada no buffer"));
    assert_eq!(app.current_file, Some(note_b));
    assert!(app.editor.get_text().contains("Base B"));
    assert!(
        app.status_text().contains("Conflito"),
        "aviso de conflito sobrevive à troca de nota: {}",
        app.status_text()
    );
}

#[test]
fn test_new_note_does_not_overwrite_existing_nova_nota() {
    let dir = tempdir().expect("tempdir");
    let nova_nota = dir.path().join("nova_nota.md");
    fs::write(&nova_nota, "Rascunho que já existia").expect("write");

    // App sem arquivo aberto: o destino padrão nova_nota.md já existe por fora.
    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), None);
    app.editor = Editor::from_text("Rascunho novo");
    app.is_dirty = true;
    app.save_current_note();

    assert_eq!(
        fs::read_to_string(&nova_nota).expect("read original"),
        "Rascunho que já existia"
    );
    let copies = conflict_copies(dir.path());
    assert_eq!(copies.len(), 1);
    assert!(fs::read_to_string(&copies[0])
        .expect("read copy")
        .contains("Rascunho novo"));
}

#[test]
fn test_save_as_explicit_existing_target_still_overwrites_by_choice() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota.md");
    let target_path = dir.path().join("escolhida.md");
    fs::write(&note_path, "Base").expect("write note");
    fs::write(&target_path, "Conteúdo anterior do destino").expect("write target");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path));
    app.editor = Editor::from_text("Texto salvo como");
    app.is_dirty = true;
    app.save_as_input = "escolhida".to_string();
    app.is_save_as_open = true;
    app.confirm_save_as();

    assert_eq!(app.current_file, Some(target_path.clone()));
    let on_disk = fs::read_to_string(&target_path).expect("read target");
    assert!(on_disk.contains("Texto salvo como"), "disco: {on_disk}");
    assert!(
        conflict_copies(dir.path()).is_empty(),
        "Salvar Como explícito não gera cópia de conflito"
    );
}

#[test]
fn test_open_note_invalid_utf8_preserves_current_note() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota.md");
    let broken_path = dir.path().join("quebrada.md");
    fs::write(&note_path, "Nota boa").expect("write note");
    fs::write(&broken_path, [0xff, 0xfe, 0xfd]).expect("write broken");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path.clone()));
    app.open_note(broken_path);

    assert_eq!(app.current_file, Some(note_path));
    assert!(app.editor.get_text().contains("Nota boa"));
}

#[test]
fn test_open_note_without_registered_editor_preserves_current_note() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("nota.md");
    // Extensão sem editor registrado na casca. Era planilha.xlsx, mas a
    // grade do #61 registrou editor para xlsx/csv e o teste ficou velho.
    let sheet_path = dir.path().join("arquivo.bin");
    fs::write(&note_path, "Nota boa").expect("write note");
    fs::write(&sheet_path, [0x50, 0x4b, 0x03, 0x04]).expect("write sheet");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path.clone()));
    app.open_note(sheet_path);

    assert_eq!(app.current_file, Some(note_path));
    assert!(app.editor.get_text().contains("Nota boa"));
    let status = app.status_message.clone().unwrap_or_default();
    assert!(
        status.contains("editor"),
        "aviso explica a recusa: {status}"
    );
}

#[test]
fn test_regression_open_missing_note_then_save_creates_it() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("ainda-nao-existe.md");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path.clone()));
    assert_eq!(app.current_file, Some(note_path.clone()));
    app.editor = Editor::from_text("Primeiro texto");
    app.is_dirty = true;
    app.save_current_note();

    assert!(!app.is_dirty);
    assert!(fs::read_to_string(&note_path)
        .expect("read created")
        .contains("Primeiro texto"));
    assert!(conflict_copies(dir.path()).is_empty());
}

#[test]
fn test_write_error_keeps_dirty_and_shows_no_saved_feedback() {
    let dir = tempdir().expect("tempdir");
    // Diretório pai inexistente: a casca não cria diretórios, como antes.
    let note_path = dir.path().join("sem-diretorio").join("nota.md");

    let mut app = TuiApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path));
    app.editor = Editor::from_text("Texto sem destino");
    app.is_dirty = true;
    app.last_edit_time = Some(Instant::now() - Duration::from_millis(1500));

    assert!(app.check_autosave(), "autosave tenta após o debounce");
    assert!(app.is_dirty, "erro de gravação mantém o buffer dirty");
    assert_eq!(
        app.status_message.as_deref(),
        Some("Erro ao gravar arquivo em disco")
    );
    assert!(
        !app.status_text().contains("[✓ Salvo]"),
        "erro não mostra feedback de salvo"
    );
}
