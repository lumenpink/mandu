use dioxus::prelude::*;
use mandu_core::refs::ReferenceMd;

#[derive(Props, Clone, PartialEq)]
pub struct CitationModalProps {
    pub query: String,
    pub results: Vec<ReferenceMd>,
    pub filter_by_collections: bool,
    pub on_search: EventHandler<String>,
    pub on_toggle_filter: EventHandler<()>,
    pub on_select: EventHandler<String>,
    pub on_close: EventHandler<()>,
}

#[component]
pub fn CitationModal(props: CitationModalProps) -> Element {
    let filter_label = if props.filter_by_collections {
        "Coleções da Nota (Toque para ver todas)"
    } else {
        "Todas as Referências (Toque para filtrar por coleções)"
    };

    rsx! {
        div {
            class: "citation-modal-backdrop",
            style: "position: fixed; top: 0; left: 0; right: 0; bottom: 0; background: rgba(0, 0, 0, 0.75); display: flex; align-items: center; justify-content: center; z-index: 100; padding: 16px; box-sizing: border-box;",
            div {
                class: "citation-modal-content",
                style: "background: #18191f; border: 1px solid #44475a; border-radius: 8px; padding: 16px; width: 100%; max-width: 480px; max-height: 80vh; display: flex; flex-direction: column; gap: 12px; box-shadow: 0 8px 24px rgba(0,0,0,0.5);",
                div {
                    style: "display: flex; justify-content: space-between; align-items: center;",
                    h3 {
                        style: "margin: 0; color: #f8f8f2; font-size: 16px; display: flex; align-items: center; gap: 6px;",
                        "📚 Inserir Citação (@ref)"
                    }
                    button {
                        r#type: "button",
                        style: "background: transparent; border: none; color: #ff5555; font-size: 18px; font-weight: bold; cursor: pointer; padding: 4px 8px;",
                        onclick: move |_| props.on_close.call(()),
                        "✕"
                    }
                }
                input {
                    r#type: "text",
                    value: "{props.query}",
                    placeholder: "Buscar por citekey ou título...",
                    style: "width: 100%; padding: 8px 12px; background: #282a36; border: 1px solid #44475a; border-radius: 6px; color: #f8f8f2; font-size: 14px; box-sizing: border-box; outline: none;",
                    oninput: move |evt| props.on_search.call(evt.value()),
                }
                button {
                    r#type: "button",
                    style: "background: #21222c; color: #50fa7b; border: 1px solid #44475a; border-radius: 6px; padding: 6px 10px; font-size: 12px; font-weight: 500; cursor: pointer; text-align: left;",
                    onclick: move |_| props.on_toggle_filter.call(()),
                    "🏷 {filter_label}"
                }
                div {
                    style: "display: flex; flex-direction: column; gap: 6px; overflow-y: auto; max-height: 240px; padding-right: 4px;",
                    if props.results.is_empty() {
                        div {
                            style: "color: #6272a4; font-size: 13px; text-align: center; padding: 16px;",
                            "Nenhuma referência encontrada."
                        }
                    } else {
                        for item in props.results.iter() {
                            {
                                let citekey = item.citekey.clone();
                                let year_str = item.year.map(|y| format!(" ({y})")).unwrap_or_default();
                                rsx! {
                                    button {
                                        key: "{item.citekey}",
                                        r#type: "button",
                                        style: "background: #282a36; color: #f8f8f2; border: 1px solid #44475a; border-radius: 6px; padding: 8px 10px; text-align: left; cursor: pointer; display: flex; flex-direction: column; gap: 2px;",
                                        onclick: move |_| props.on_select.call(citekey.clone()),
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
            }
        }
    }
}
