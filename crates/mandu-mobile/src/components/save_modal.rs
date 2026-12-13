use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct SaveAsModalProps {
    pub suggested_title: String,
    #[props(default)]
    pub available_folders: Vec<String>,
    pub on_save: EventHandler<(String, String)>,
    pub on_cancel: EventHandler<()>,
}

#[component]
pub fn SaveAsModal(props: SaveAsModalProps) -> Element {
    let mut title_input = use_signal(|| props.suggested_title.clone());
    let mut folder_input = use_signal(String::new);

    rsx! {
        div {
            class: "save-as-modal-backdrop",
            style: "position: fixed; top: 0; left: 0; right: 0; bottom: 0; background: rgba(0, 0, 0, 0.75); display: flex; align-items: center; justify-content: center; z-index: 100; padding: 20px; box-sizing: border-box;",
            div {
                class: "save-as-modal-content",
                style: "background: #18191f; border: 1px solid #44475a; border-radius: 8px; padding: 20px; width: 100%; max-width: 400px; display: flex; flex-direction: column; gap: 14px; box-shadow: 0 8px 24px rgba(0,0,0,0.5);",
                h3 {
                    style: "margin: 0; color: #f8f8f2; font-size: 18px;",
                    "Salvar Nova Nota"
                }
                div {
                    style: "display: flex; flex-direction: column; gap: 6px;",
                    label {
                        style: "color: #bd93f9; font-size: 13px; font-weight: bold;",
                        "Pasta no Cofre:"
                    }
                    input {
                        r#type: "text",
                        value: "{folder_input}",
                        placeholder: "Raiz do cofre (ou ex: trabalho, ideias)",
                        style: "width: 100%; padding: 8px 12px; background: #282a36; border: 1px solid #44475a; border-radius: 6px; color: #f8f8f2; font-size: 14px; box-sizing: border-box; outline: none;",
                        oninput: move |evt| folder_input.set(evt.value()),
                    }
                    if !props.available_folders.is_empty() {
                        div {
                            style: "display: flex; flex-wrap: wrap; gap: 6px; margin-top: 4px;",
                            for folder in props.available_folders.iter() {
                                {
                                    let f = folder.clone();
                                    rsx! {
                                        button {
                                            key: "{folder}",
                                            r#type: "button",
                                            style: "background: #21222c; color: #6272a4; border: 1px solid #44475a; border-radius: 4px; padding: 2px 8px; font-size: 12px; cursor: pointer;",
                                            onclick: move |_| folder_input.set(f.clone()),
                                            "📁 {folder}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div {
                    style: "display: flex; flex-direction: column; gap: 6px;",
                    label {
                        style: "color: #bd93f9; font-size: 13px; font-weight: bold;",
                        "Título do Arquivo:"
                    }
                    input {
                        r#type: "text",
                        value: "{title_input}",
                        placeholder: "Título da nota...",
                        style: "width: 100%; padding: 10px 12px; background: #282a36; border: 1px solid #44475a; border-radius: 6px; color: #f8f8f2; font-size: 16px; box-sizing: border-box; outline: none;",
                        oninput: move |evt| title_input.set(evt.value()),
                    }
                }
                div {
                    style: "display: flex; justify-content: flex-end; gap: 10px; margin-top: 6px;",
                    button {
                        style: "background: #282a36; color: #f8f8f2; border: 1px solid #44475a; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px;",
                        onclick: move |_| props.on_cancel.call(()),
                        "Cancelar"
                    }
                    button {
                        style: "background: #50fa7b; color: #1e1f29; border: none; font-weight: bold; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px;",
                        onclick: move |_| {
                            let t = title_input().trim().to_string();
                            if !t.is_empty() {
                                let f = folder_input().trim().to_string();
                                props.on_save.call((f, t));
                            }
                        },
                        "Salvar Nota"
                    }
                }
            }
        }
    }
}
