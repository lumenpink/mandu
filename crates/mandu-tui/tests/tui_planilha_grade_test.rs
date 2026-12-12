//! Grade de planilhas (#61): abrir pela casca, navegar, editar com
//! recálculo, desfazer, salvar com conflito, CSV com schema.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use mandu_core::shell::{Document, DocumentEditor, DocumentMeta};
use mandu_tui::app::TuiApp;
use mandu_tui::planilha::{PlanilhaEditor, PLANILHA_EDITOR_DESCRIPTOR};
use std::path::PathBuf;

fn tecla(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

fn digitar(editor: &mut PlanilhaEditor, texto: &str) {
    for c in texto.chars() {
        editor.handle_key(tecla(KeyCode::Char(c)));
    }
}

/// XLSX de fixture: A1=425,35 B1=1.230,00 C1==SUM(A1:B1) na aba ativa.
fn fixture_xlsx() -> Vec<u8> {
    let mut planilha = joaju_planilhas::Planilha::nova("contas").unwrap();
    planilha.definir_celula(0, 1, 1, "425,35").unwrap();
    planilha.definir_celula(0, 1, 2, "1230").unwrap();
    planilha.definir_celula(0, 1, 3, "=SUM(A1:B1)").unwrap();
    planilha.salvar_xlsx_bytes().unwrap()
}

fn editor_xlsx() -> PlanilhaEditor {
    let mut editor = PlanilhaEditor::new();
    editor
        .load(Document {
            meta: DocumentMeta {
                name: "contas.xlsx".to_string(),
                mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                    .to_string(),
            },
            bytes: fixture_xlsx(),
        })
        .unwrap();
    editor
}

#[test]
fn descritor_aceita_xlsx_e_csv_e_recusa_markdown() {
    let xlsx = DocumentMeta::from_path(&PathBuf::from("contas.xlsx"));
    let csv = DocumentMeta::from_path(&PathBuf::from("heredograma.csv"));
    let md = DocumentMeta::from_path(&PathBuf::from("nota.md"));
    assert!(PLANILHA_EDITOR_DESCRIPTOR.accepts(&xlsx));
    assert!(PLANILHA_EDITOR_DESCRIPTOR.accepts(&csv));
    assert!(!PLANILHA_EDITOR_DESCRIPTOR.accepts(&md));
}

#[test]
fn grade_exibe_pt_agrupado_e_formula_recalcula_ao_editar() {
    let mut editor = editor_xlsx();
    // Cursor em A1; C1 exibe o total agrupado em pt-BR.
    assert_eq!(editor.valor_exibido(1, 3), "1.655,35");
    assert_eq!(editor.endereco_cursor(), "A1");

    // Edita A1 para 100 e confirma com Enter: C1 recalcula.
    digitar(&mut editor, "100");
    editor.handle_key(tecla(KeyCode::Enter));
    assert_eq!(editor.valor_exibido(1, 3), "1.330");
    assert!(editor.is_dirty());

    // Desfazer volta o valor e o total; refazer reaplica.
    editor.handle_key(ctrl('z'));
    assert_eq!(editor.valor_exibido(1, 3), "1.655,35");
    editor.handle_key(ctrl('y'));
    assert_eq!(editor.valor_exibido(1, 3), "1.330");
}

#[test]
fn navegacao_e_esc_cancela_edicao() {
    let mut editor = editor_xlsx();
    editor.handle_key(tecla(KeyCode::Right));
    editor.handle_key(tecla(KeyCode::Down));
    assert_eq!(editor.endereco_cursor(), "B2");
    editor.handle_key(tecla(KeyCode::Home));
    assert_eq!(editor.endereco_cursor(), "A2");
    editor.handle_key(tecla(KeyCode::PageDown));
    assert_ne!(editor.endereco_cursor(), "A2");

    // Esc cancela: valor original intacto e sem dirty novo.
    let mut editor = editor_xlsx();
    digitar(&mut editor, "999");
    editor.handle_key(tecla(KeyCode::Esc));
    assert_eq!(editor.valor_exibido(1, 1), "425,35");
    assert!(!editor.is_dirty());
}

#[test]
fn salvar_e_reabrir_preserva_formula_e_valores() {
    let mut editor = editor_xlsx();
    digitar(&mut editor, "100");
    editor.handle_key(tecla(KeyCode::Enter));
    let bytes = editor.content_bytes();

    let mut reaberto = PlanilhaEditor::new();
    reaberto
        .load(Document {
            meta: DocumentMeta::from_path(&PathBuf::from("contas.xlsx")),
            bytes,
        })
        .unwrap();
    assert_eq!(reaberto.valor_exibido(1, 3), "1.330");
    assert_eq!(reaberto.conteudo_cursor(), "100");
    reaberto.handle_key(tecla(KeyCode::Right));
    reaberto.handle_key(tecla(KeyCode::Right));
    assert_eq!(reaberto.conteudo_cursor(), "=SUM(A1:B1)");
}

#[test]
fn csv_com_schema_recusa_fora_do_vocabulario_e_cicla_valores() {
    let csv = "nome;sexo;afetado\nAna;F;sim\n";
    let schema = r#"
[[coluna]]
nome = "nome"
tipo = "texto"
obrigatoria = true

[[coluna]]
nome = "sexo"
tipo = "vocabulario"
valores = ["F", "M"]

[[coluna]]
nome = "afetado"
tipo = "vocabulario"
valores = ["sim", "não"]
"#;
    let mut editor = PlanilhaEditor::new();
    editor
        .load(Document {
            meta: DocumentMeta::from_path(&PathBuf::from("heredograma.csv")),
            bytes: csv.as_bytes().to_vec(),
        })
        .unwrap();
    editor.definir_schema(schema).unwrap();

    // Vai para B2 (sexo da Ana) e tenta valor fora do vocabulário.
    editor.handle_key(tecla(KeyCode::Down));
    editor.handle_key(tecla(KeyCode::Right));
    assert_eq!(editor.endereco_cursor(), "B2");
    digitar(&mut editor, "X");
    editor.handle_key(tecla(KeyCode::Enter));
    assert!(editor.erro_edicao().is_some(), "schema devia recusar X");
    assert_eq!(editor.valor_exibido(2, 2), "F");

    // Esc sai da edição recusada; editar de novo e ciclar com ↓ escolhe M.
    editor.handle_key(tecla(KeyCode::Esc));
    editor.handle_key(tecla(KeyCode::Enter));
    editor.handle_key(tecla(KeyCode::Down));
    editor.handle_key(tecla(KeyCode::Enter));
    assert_eq!(editor.valor_exibido(2, 2), "M");
    assert!(editor.erro_edicao().is_none());

    // Salvar devolve CSV limpo com o valor novo.
    let texto = String::from_utf8(editor.content_bytes()).unwrap();
    assert!(texto.contains("Ana;M;sim"), "csv salvo: {texto}");
}

#[test]
fn app_abre_xlsx_na_grade_salva_e_conflito_preserva_destino() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("contas.xlsx");
    std::fs::write(&path, fixture_xlsx()).unwrap();

    let mut app = TuiApp::new(Some(path.clone()));
    assert!(app.planilha.is_some(), "xlsx devia abrir na grade");
    assert_eq!(app.current_file.as_deref(), Some(path.as_path()));

    // Edita A1 pela grade e salva com Ctrl+S.
    app.handle_key(tecla(KeyCode::Char('1')));
    app.handle_key(tecla(KeyCode::Char('0')));
    app.handle_key(tecla(KeyCode::Char('0')));
    app.handle_key(tecla(KeyCode::Enter));
    assert!(app.is_dirty);
    app.handle_key(ctrl('s'));
    assert!(!app.is_dirty);

    // A crate devolve o formato geral sem agrupar; quem agrupa é a grade.
    let relido = joaju_planilhas::Planilha::abrir_xlsx(&path).unwrap();
    assert_eq!(relido.valor_formatado(0, 1, 3).unwrap(), "1330");
    assert_eq!(app.planilha.as_ref().unwrap().valor_exibido(1, 3), "1.330");

    // Destino alterado por fora: salvar gera cópia de conflito, não
    // sobrescreve.
    std::fs::write(&path, fixture_xlsx()).unwrap();
    app.handle_key(tecla(KeyCode::Char('7')));
    app.handle_key(tecla(KeyCode::Enter));
    app.handle_key(ctrl('s'));
    assert!(app.last_conflict.is_some(), "devia gerar cópia de conflito");
    let destino = joaju_planilhas::Planilha::abrir_xlsx(&path).unwrap();
    assert_eq!(destino.valor_formatado(0, 1, 1).unwrap(), "425,35");
}

#[test]
fn app_continua_abrindo_markdown_no_editor_de_texto() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nota.md");
    std::fs::write(&path, "# Título\n\ntexto\n").unwrap();
    let app = TuiApp::new(Some(path));
    assert!(app.planilha.is_none());
    assert!(app.editor.get_text().contains("Título"));
}
