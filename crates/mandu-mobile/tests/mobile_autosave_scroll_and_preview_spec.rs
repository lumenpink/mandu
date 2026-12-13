use mandu_mobile::components::preview::{PREVIEW_CSS, markdown_to_html};
use mandu_mobile::state::MobileState;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_markdown_to_html_renders_tables_and_pedigree() {
    // 1. Bloco de tabela canônica
    let table_md = "```table\nNome | Idade | Cidade\nAna | 30 | Belém\nBob | 25 | Curitiba\n```";
    let table_html = markdown_to_html(table_md);
    assert!(
        table_html.contains("joaju-table-container") || table_html.contains("joaju-academic-table"),
        "HTML gerado para tabela deve conter classes acadêmicas: {table_html}"
    );
    assert!(table_html.contains("Belém"));
    assert!(table_html.contains("Curitiba"));

    // 2. Bloco de heredograma pedigree canônico
    let pedigree_md = "```pedigree\nid,pai,mae,sex\n1,0,0,1\n2,0,0,2\n3,1,2,1\n```";
    let pedigree_html = markdown_to_html(pedigree_md);
    assert!(
        pedigree_html.contains("joaju-diagram-block")
            && pedigree_html.contains("joaju-pedigree-block"),
        "HTML gerado para pedigree deve conter classes de diagrama e pedigree: {pedigree_html}"
    );
    assert!(pedigree_html.contains("<svg"));

    // 3. Bloco de química chem canônico
    let chem_md = "```chem\nCCO\n```";
    let chem_html = markdown_to_html(chem_md);
    assert!(
        chem_html.contains("joaju-diagram-block") && chem_html.contains("joaju-chem-block"),
        "HTML gerado para chem deve conter classes de diagrama e química: {chem_html}"
    );
    assert!(chem_html.contains("<svg"));
}

#[test]
fn test_preview_css_styles_are_injected() {
    assert!(PREVIEW_CSS.contains(".joaju-diagram-block"));
    assert!(PREVIEW_CSS.contains(".joaju-academic-table"));
    assert!(PREVIEW_CSS.contains(".joaju-table-container"));
    assert!(PREVIEW_CSS.contains(".joaju-compile-error"));
    assert!(
        PREVIEW_CSS.contains("background: #ffffff") || PREVIEW_CSS.contains("background: #fdfdfd")
    );
}

#[test]
fn test_mobile_autosave_state_persistence() {
    let dir = tempdir().expect("temp dir");
    let vault_path = dir.path().to_path_buf();
    let mut state = MobileState::new(&vault_path);

    state.create_note("ensaio_clinico").expect("create note");
    assert_eq!(state.notes.len(), 1);

    state.buffer.push_str("Dados de acompanhamento paciente 1");
    state.is_dirty = true;

    // Simula disparo de autosave
    state.save_current_note().expect("autosave note");
    assert!(!state.is_dirty);

    let content = fs::read_to_string(vault_path.join("ensaio_clinico.md")).expect("read file");
    assert!(content.contains("Dados de acompanhamento paciente 1"));
    assert!(content.ends_with('\n'));
}
