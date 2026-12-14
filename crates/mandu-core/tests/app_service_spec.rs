//! Spec #66 (#68): serviço de aplicação do core — busca, filtro de
//! citações, alvo sob o cursor e política de salvamento fora da TUI.

use mandu_core::refs::ReferenceMd;
use mandu_core::service::{
    filter_citation_references, filter_search_items, prepare_note_save, target_under_cursor,
};

fn item(path: &str, title: &str) -> (std::path::PathBuf, String) {
    (std::path::PathBuf::from(path), title.to_string())
}

#[test]
fn busca_filtra_por_titulo_e_caminho() {
    let items = vec![
        item("notas/redes.md", "Redes de Computadores"),
        item("notas/algebra.md", "Álgebra Linear"),
        item("refs/silva2024.md", "Educação Popular"),
    ];
    // Query vazia devolve tudo, na ordem.
    assert_eq!(filter_search_items(&items, "").len(), 3);
    let redes = filter_search_items(&items, "redes");
    assert_eq!(redes.len(), 1);
    assert_eq!(redes[0].1, "Redes de Computadores");
    // Sem correspondência, lista vazia.
    assert!(filter_search_items(&items, "zzzz").is_empty());
}

fn referencia(citekey: &str, title: &str, collections: &[&str]) -> ReferenceMd {
    ReferenceMd {
        citekey: citekey.to_string(),
        note_path: format!("refs/{citekey}.md"),
        doi: None,
        title: title.to_string(),
        authors_json: None,
        year: None,
        csl_yaml: None,
        collections: collections.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn citacoes_filtro_de_colecoes_e_busca() {
    let refs = vec![
        referencia("silva2024", "Fisiologia Respiratória", &["Tese"]),
        referencia("santos2023", "Algoritmos Distribuídos", &["Sistemas"]),
    ];
    let allowed = vec!["Tese".to_string()];

    // Com filtro: só as da coleção permitida.
    let filtradas = filter_citation_references(&refs, "", Some(&allowed), true);
    assert_eq!(filtradas.len(), 1);
    assert_eq!(filtradas[0].citekey, "silva2024");

    // Sem filtro: todas; busca por título acha a outra.
    let todas = filter_citation_references(&refs, "", Some(&allowed), false);
    assert_eq!(todas.len(), 2);
    let busca = filter_citation_references(&refs, "algoritmos", None, false);
    assert_eq!(busca.len(), 1);
    assert_eq!(busca[0].citekey, "santos2023");

    // Busca ignora o @ inicial, como o modal sempre fez.
    let com_arroba = filter_citation_references(&refs, "@silva", None, false);
    assert_eq!(com_arroba.len(), 1);
}

#[test]
fn alvo_sob_cursor_linha_depois_texto() {
    let lines = vec![
        "sem link aqui".to_string(),
        "veja [[Nota Alvo]] depois".to_string(),
    ];
    assert_eq!(
        target_under_cursor(&lines, 1, "texto inteiro"),
        Some("[[Nota Alvo]]".to_string())
    );
    // Linha sem alvo: recua para o texto inteiro.
    let full = "nada\nmas @citacao2024 aparece";
    assert_eq!(
        target_under_cursor(&lines, 0, full),
        Some("@citacao2024".to_string())
    );
    assert_eq!(target_under_cursor(&lines, 0, "sem nada"), None);
}

#[test]
fn politica_de_salvamento_unica() {
    let saved = prepare_note_save("Texto sem frontmatter\r\n", "2026-12-13T20:00:00Z");
    assert!(saved.contains("modified: 2026-12-13T20:00:00Z"));
    assert!(!saved.contains('\r'), "LF sempre: {saved:?}");
}
