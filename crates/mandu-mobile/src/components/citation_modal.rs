use dioxus::prelude::*;
use mandu_core::citations::{PickerMode, PickerStep};
use mandu_core::refs::{Excerpt, ReferenceMd};

/// Modal do picker de citações em três passos (#91): quem decide
/// passo, página e sintaxe é a `CitationPicker` do mandu-core; este
/// componente só pinta o estado e devolve os toques como eventos.
#[derive(Props, Clone, PartialEq)]
pub struct CitationModalProps {
    pub step: PickerStep,
    pub query: String,
    pub results: Vec<ReferenceMd>,
    pub filter_by_collections: bool,
    pub excerpts: Vec<Excerpt>,
    pub has_excerpt: bool,
    pub excerpt_selected: usize,
    pub page_text: String,
    pub page_removed: bool,
    pub mode: PickerMode,
    pub narrative: bool,
    pub syntax_preview: String,
    pub diagnostics: Vec<String>,
    pub on_search: EventHandler<String>,
    pub on_toggle_filter: EventHandler<()>,
    pub on_select_reference: EventHandler<usize>,
    pub on_select_excerpt: EventHandler<usize>,
    pub on_select_no_excerpt: EventHandler<()>,
    pub on_page_change: EventHandler<String>,
    pub on_toggle_page_off: EventHandler<()>,
    pub on_mode_change: EventHandler<PickerMode>,
    pub on_toggle_narrative: EventHandler<()>,
    pub on_back: EventHandler<()>,
    pub on_insert: EventHandler<()>,
    pub on_close: EventHandler<()>,
}

#[component]
pub fn CitationModal(props: CitationModalProps) -> Element {
    let filter_label = if props.filter_by_collections {
        "Coleções da Nota (Toque para ver todas)"
    } else {
        "Todas as Referências (Toque para filtrar por coleções)"
    };

    let step_label = match props.step {
        PickerStep::Reference => "Passo 1 de 3 — escolher a referência",
        PickerStep::ExcerptPage => "Passo 2 de 3 — página ou extrato",
        PickerStep::Mode => "Passo 3 de 3 — modo de inserção",
    };

    rsx! {
        div {
            class: "citation-modal-backdrop",
            style: "position: fixed; top: 0; left: 0; right: 0; bottom: 0; background: rgba(0, 0, 0, 0.75); display: flex; align-items: center; justify-content: center; z-index: 100; padding: 16px; box-sizing: border-box;",
            div {
                class: "citation-modal-content",
                style: "background: #18191f; border: 1px solid #44475a; border-radius: 8px; padding: 16px; width: 100%; max-width: 480px; max-height: 80vh; display: flex; flex-direction: column; gap: 12px; box-shadow: 0 8px 24px rgba(0,0,0,0.5); overflow-y: auto;",
                div {
                    style: "display: flex; justify-content: space-between; align-items: center;",
                    h3 {
                        style: "margin: 0; color: #f8f8f2; font-size: 16px; display: flex; align-items: center; gap: 6px;",
                        "📚 Inserir Citação"
                    }
                    button {
                        r#type: "button",
                        style: "background: transparent; border: none; color: #ff5555; font-size: 18px; font-weight: bold; cursor: pointer; padding: 4px 8px;",
                        onclick: move |_| props.on_close.call(()),
                        "✕"
                    }
                }
                div {
                    style: "color: #8be9fd; font-size: 12px; font-weight: 600;",
                    "{step_label}"
                }

                match props.step {
                    PickerStep::Reference => rsx! {
                        input {
                            r#type: "text",
                            value: "{props.query}",
                            placeholder: "Buscar por citekey, título, autor ou ano...",
                            style: "width: 100%; padding: 8px 12px; background: #282a36; border: 1px solid #44475a; border-radius: 6px; color: #f8f8f2; font-size: 14px; box-sizing: border-box; outline: none;",
                            oninput: move |evt| props.on_search.call(evt.value()),
                        }
                        button {
                            r#type: "button",
                            style: "background: #21222c; color: #50fa7b; border: 1px solid #44475a; border-radius: 6px; padding: 6px 10px; font-size: 12px; font-weight: 500; cursor: pointer; text-align: left;",
                            onclick: move |_| props.on_toggle_filter.call(()),
                            "🏷 {filter_label}"
                        }
                        if !props.diagnostics.is_empty() {
                            div {
                                style: "background: #2d2233; border: 1px solid #ff79c6; border-radius: 6px; padding: 8px 10px; display: flex; flex-direction: column; gap: 2px;",
                                span {
                                    style: "color: #ffb86c; font-size: 12px; font-weight: 600;",
                                    "⚠ {props.diagnostics.len()} diagnóstico(s) de indexação:"
                                }
                                for diag in props.diagnostics.iter() {
                                    span {
                                        key: "{diag}",
                                        style: "color: #f8f8f2; font-size: 11px;",
                                        "• {diag}"
                                    }
                                }
                            }
                        }
                        div {
                            style: "display: flex; flex-direction: column; gap: 6px; overflow-y: auto; max-height: 240px; padding-right: 4px;",
                            if props.results.is_empty() {
                                div {
                                    style: "color: #6272a4; font-size: 13px; text-align: center; padding: 16px;",
                                    "Nenhuma referência encontrada."
                                }
                            } else {
                                for (idx, item) in props.results.iter().enumerate() {
                                    {
                                        let year_str = item.year.map(|y| format!(" ({y})")).unwrap_or_default();
                                        rsx! {
                                            button {
                                                key: "{item.citekey}",
                                                r#type: "button",
                                                style: "background: #282a36; color: #f8f8f2; border: 1px solid #44475a; border-radius: 6px; padding: 8px 10px; text-align: left; cursor: pointer; display: flex; flex-direction: column; gap: 2px;",
                                                onclick: move |_| props.on_select_reference.call(idx),
                                                span {
                                                    style: "color: #8be9fd; font-weight: bold; font-size: 13px;",
                                                    "@{item.citekey}"
                                                }
                                                span {
                                                    style: "color: #f8f8f2; font-size: 12px;",
                                                    "{item.title}{year_str}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                    PickerStep::ExcerptPage => rsx! {
                        div {
                            style: "display: flex; flex-direction: column; gap: 6px; overflow-y: auto; max-height: 220px; padding-right: 4px;",
                            for (idx, excerpt) in props.excerpts.iter().enumerate() {
                                {
                                    let page_str = excerpt.page_label.as_deref().map(|p| format!("p. {p}")).unwrap_or_else(|| "sem página".to_string());
                                    let inicio: String = excerpt.text.chars().take(60).collect();
                                    let selected = idx == props.excerpt_selected;
                                    let border = if selected { "#50fa7b" } else { "#44475a" };
                                    let removed_str = if excerpt.removed { " (removido na origem)" } else { "" };
                                    rsx! {
                                        button {
                                            key: "{excerpt.key}",
                                            r#type: "button",
                                            style: "background: #282a36; color: #f8f8f2; border: 1px solid {border}; border-radius: 6px; padding: 8px 10px; text-align: left; cursor: pointer; display: flex; flex-direction: column; gap: 2px;",
                                            onclick: move |_| props.on_select_excerpt.call(idx),
                                            span {
                                                style: "color: #8be9fd; font-weight: bold; font-size: 12px;",
                                                "{page_str}{removed_str}"
                                            }
                                            span {
                                                style: "color: #f8f8f2; font-size: 12px;",
                                                "{inicio}…"
                                            }
                                        }
                                    }
                                }
                            }
                            button {
                                r#type: "button",
                                style: "background: #21222c; color: #f8f8f2; border: 1px solid #44475a; border-radius: 6px; padding: 8px 10px; text-align: left; cursor: pointer; font-size: 12px;",
                                onclick: move |_| props.on_select_no_excerpt.call(()),
                                "Sem extrato"
                            }
                        }
                        div {
                            style: "display: flex; align-items: center; gap: 8px;",
                            span {
                                style: "color: #f8f8f2; font-size: 12px;",
                                "Página:"
                            }
                            if props.page_removed {
                                span {
                                    style: "color: #ffb86c; font-size: 12px; font-style: italic;",
                                    "removida (page=none)"
                                }
                            } else {
                                input {
                                    r#type: "text",
                                    value: "{props.page_text}",
                                    placeholder: "página do extrato",
                                    style: "flex: 1; padding: 6px 10px; background: #282a36; border: 1px solid #44475a; border-radius: 6px; color: #f8f8f2; font-size: 13px; box-sizing: border-box; outline: none;",
                                    oninput: move |evt| props.on_page_change.call(evt.value()),
                                }
                            }
                            button {
                                r#type: "button",
                                style: "background: #21222c; color: #50fa7b; border: 1px solid #44475a; border-radius: 6px; padding: 6px 10px; font-size: 12px; cursor: pointer;",
                                onclick: move |_| props.on_toggle_page_off.call(()),
                                if props.page_removed { "Restaurar página" } else { "Remover página" }
                            }
                        }
                        button {
                            r#type: "button",
                            style: "background: transparent; color: #8be9fd; border: 1px solid #44475a; border-radius: 6px; padding: 6px 10px; font-size: 12px; cursor: pointer; text-align: left;",
                            onclick: move |_| props.on_back.call(()),
                            "← Voltar"
                        }
                    },
                    PickerStep::Mode => rsx! {
                        div {
                            style: "display: flex; flex-direction: column; gap: 6px;",
                            {
                                let modes: [(PickerMode, &str, bool); 3] = [
                                    (PickerMode::Simple, "Simples — [@citekey]", true),
                                    (PickerMode::ExcerptReference, "Referência do extrato — [@citekey#^extrato-…]", props.has_excerpt),
                                    (PickerMode::Direct, "Citação direta — ![@citekey#^extrato-…]", props.has_excerpt),
                                ];
                                rsx! {
                                    for (m, label, enabled) in modes.iter() {
                                        {
                                            let m = *m;
                                            let selected = props.mode == m;
                                            let border = if selected { "#50fa7b" } else { "#44475a" };
                                            let opacity = if *enabled { "1" } else { "0.4" };
                                            rsx! {
                                                button {
                                                    key: "{label}",
                                                    r#type: "button",
                                                    disabled: !*enabled,
                                                    style: "background: #282a36; color: #f8f8f2; border: 1px solid {border}; border-radius: 6px; padding: 8px 10px; text-align: left; cursor: pointer; font-size: 12px; opacity: {opacity};",
                                                    onclick: move |_| props.on_mode_change.call(m),
                                                    "{label}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            button {
                                r#type: "button",
                                style: "background: #21222c; color: #f8f8f2; border: 1px solid #44475a; border-radius: 6px; padding: 6px 10px; font-size: 12px; cursor: pointer; text-align: left;",
                                onclick: move |_| props.on_toggle_narrative.call(()),
                                if props.narrative { "Forma: narrativa (@citekey solto) — toque para parentética" } else { "Forma: parentética — toque para narrativa" }
                            }
                            div {
                                style: "color: #6272a4; font-size: 12px;",
                                "Prévia: {props.syntax_preview}"
                            }
                            div {
                                style: "display: flex; gap: 8px;",
                                button {
                                    r#type: "button",
                                    style: "flex: 1; background: transparent; color: #8be9fd; border: 1px solid #44475a; border-radius: 6px; padding: 8px 10px; font-size: 12px; cursor: pointer;",
                                    onclick: move |_| props.on_back.call(()),
                                    "← Voltar"
                                }
                                button {
                                    r#type: "button",
                                    style: "flex: 2; background: #50fa7b; color: #1e1f29; border: none; font-weight: bold; border-radius: 6px; padding: 8px 10px; font-size: 13px; cursor: pointer;",
                                    onclick: move |_| props.on_insert.call(()),
                                    "Inserir citação"
                                }
                            }
                        }
                    },
                }
            }
        }
    }
}
