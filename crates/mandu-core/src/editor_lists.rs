//! Regra de listas Markdown compartilhada pelas interfaces (mandu#70).
//!
//! Parser de prefixo, renumeração e continuidade inteligente viviam
//! duplicados na TUI (`editor.rs`) e no mobile (`editor_lists.rs`).
//! A regra é de texto, não de tela: mora no core, testável sem UI, e
//! TUI e mobile consomem daqui.

/// Categoria de lista detectada no texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Unordered(char),
    Checklist(char),
    Ordered(usize),
}

/// Metadados do prefixo de lista extraídos de uma linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListPrefixInfo {
    pub indent: String,
    pub kind: ListKind,
    pub marker_len: usize,
}

/// Analisa se a linha começa com um prefixo de lista reconhecido.
#[must_use]
pub fn parse_list_prefix(line: &str) -> Option<ListPrefixInfo> {
    let indent_len = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
    let indent = line[..indent_len].to_string();
    let after_indent = &line[indent_len..];

    // Checklist: e.g. "- [ ] ", "- [x] ", "* [ ] ", "* [x] "
    if after_indent.starts_with("- [ ] ")
        || after_indent.starts_with("- [x] ")
        || after_indent.starts_with("- [X] ")
        || after_indent.starts_with("* [ ] ")
        || after_indent.starts_with("* [x] ")
        || after_indent.starts_with("* [X] ")
    {
        let bullet = after_indent.chars().next().unwrap_or('-');
        return Some(ListPrefixInfo {
            indent,
            kind: ListKind::Checklist(bullet),
            marker_len: indent_len + 6,
        });
    }

    // Não ordenada: "- ", "* ", "+ "
    if after_indent.starts_with("- ")
        || after_indent.starts_with("* ")
        || after_indent.starts_with("+ ")
    {
        let bullet = after_indent.chars().next().unwrap_or('-');
        return Some(ListPrefixInfo {
            indent,
            kind: ListKind::Unordered(bullet),
            marker_len: indent_len + 2,
        });
    }

    // Ordenada: e.g. "1. ", "12. "
    let digits_len = after_indent
        .chars()
        .take_while(char::is_ascii_digit)
        .count();
    if digits_len > 0 && after_indent[digits_len..].starts_with(". ") {
        if let Ok(num) = after_indent[..digits_len].parse::<usize>() {
            return Some(ListPrefixInfo {
                indent,
                kind: ListKind::Ordered(num),
                marker_len: indent_len + digits_len + 2,
            });
        }
    }

    None
}

/// Renumera itens de lista ordenada contíguos com a mesma indentação a partir de `start_row`.
pub fn renumber_ordered_list(
    lines: &mut [String],
    start_row: usize,
    expected_indent: &str,
    mut next_seq: usize,
) {
    for line in lines.iter_mut().skip(start_row) {
        if let Some(info) = parse_list_prefix(line) {
            if info.indent == expected_indent && matches!(info.kind, ListKind::Ordered(_)) {
                let content = &line[info.marker_len..];
                *line = format!("{}{next_seq}. {content}", info.indent);
                next_seq += 1;
                continue;
            }
        }
        break;
    }
}

/// Varre todo o texto e renumera sequencialmente todas as listas ordenadas encontradas.
#[must_use]
pub fn reorder_all_ordered_lists(text: &str) -> String {
    let mut lines: Vec<String> = text.split('\n').map(ToString::to_string).collect();

    for i in 0..lines.len() {
        if let Some(info) = parse_list_prefix(&lines[i]) {
            if let ListKind::Ordered(_) = info.kind {
                let mut prev_num = None;
                for prev_line in lines[..i].iter().rev() {
                    let trimmed = prev_line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Some(prev_info) = parse_list_prefix(prev_line) {
                        if prev_info.indent == info.indent {
                            if let ListKind::Ordered(num) = prev_info.kind {
                                prev_num = Some(num);
                            }
                            break;
                        } else if prev_info.indent.len() < info.indent.len() {
                            break;
                        }
                    } else {
                        let line_indent_len = prev_line
                            .chars()
                            .take_while(|c| *c == ' ' || *c == '\t')
                            .count();
                        if line_indent_len <= info.indent.len() {
                            break;
                        }
                    }
                }

                let next_seq = prev_num.map(|n| n + 1).unwrap_or(1);
                let content = &lines[i][info.marker_len..];
                lines[i] = format!("{}{next_seq}. {content}", info.indent);
            }
        }
    }

    lines.join("\n")
}

/// Calcula a continuação de uma lista ordenada ou cancelamento em linha vazia.
#[must_use]
pub fn continue_smart_list(line: &str) -> String {
    if let Some(info) = parse_list_prefix(line) {
        let content = &line[info.marker_len..];
        if content.trim().is_empty() {
            // Se o item estava vazio, encerra a lista
            String::new()
        } else {
            match info.kind {
                ListKind::Ordered(num) => format!("{line}\n{}{}. ", info.indent, num + 1),
                ListKind::Unordered(b) => format!("{line}\n{}{b} ", info.indent),
                ListKind::Checklist(b) => format!("{line}\n{}{b} [ ] ", info.indent),
            }
        }
    } else {
        format!("{line}\n")
    }
}

/// Processa a entrada do editor aplicando continuidade inteligente e renumeração automática.
#[must_use]
pub fn process_smart_list_input(old_text: &str, new_text: &str) -> String {
    if old_text == new_text {
        return new_text.to_string();
    }

    let old_len = old_text.len();
    let new_len = new_text.len();

    // 1. Detectar inserção de uma nova linha (Enter) usando sufixo comum
    if new_len > old_len {
        let old_bytes = old_text.as_bytes();
        let new_bytes = new_text.as_bytes();
        let mut suffix_len = 0;
        while suffix_len < old_len
            && suffix_len < new_len
            && old_bytes[old_len - 1 - suffix_len] == new_bytes[new_len - 1 - suffix_len]
        {
            suffix_len += 1;
        }

        let insert_pos = old_len - suffix_len;
        let inserted = &new_text[insert_pos..new_len - suffix_len];

        if inserted == "\n" {
            let line_start = old_text[..insert_pos]
                .rfind('\n')
                .map(|i| i + 1)
                .unwrap_or(0);
            let line_end = old_text[insert_pos..]
                .find('\n')
                .map(|i| insert_pos + i)
                .unwrap_or(old_len);
            let full_line = &old_text[line_start..line_end];

            if let Some(info) = parse_list_prefix(full_line) {
                let content = &full_line[info.marker_len..];

                // Item vazio: Enter cancela a lista e limpa o marcador
                if content.trim().is_empty() {
                    let mut res = String::with_capacity(new_len);
                    res.push_str(&old_text[..line_start]);
                    res.push('\n');
                    res.push_str(&old_text[line_end..]);
                    return reorder_all_ordered_lists(&res);
                }

                // Item com texto: Gerar próximo marcador na nova linha
                let line_before = &old_text[line_start..insert_pos];
                let line_after = &old_text[insert_pos..line_end];

                let new_prefix = match info.kind {
                    ListKind::Ordered(num) => format!("{}{}. ", info.indent, num + 1),
                    ListKind::Unordered(b) => format!("{}{b} ", info.indent),
                    ListKind::Checklist(b) => format!("{}{b} [ ] ", info.indent),
                };

                let mut res = String::with_capacity(new_len + new_prefix.len() + 8);
                res.push_str(&old_text[..line_start]);
                res.push_str(line_before);
                res.push('\n');
                res.push_str(&new_prefix);
                res.push_str(line_after);
                res.push_str(&old_text[line_end..]);

                return reorder_all_ordered_lists(&res);
            }
        }
    }

    // 2. Se linhas foram adicionadas, removidas ou reorganizadas, garantir sequenciamento
    if new_text.lines().count() != old_text.lines().count() {
        return reorder_all_ordered_lists(new_text);
    }

    new_text.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ordenada_com_indentacao() {
        let info = parse_list_prefix("  42. Item quarenta e dois").expect("deve detectar lista");
        assert_eq!(info.indent, "  ");
        assert_eq!(info.kind, ListKind::Ordered(42));
    }

    #[test]
    fn parse_checklist_e_bullets() {
        assert_eq!(
            parse_list_prefix("- [x] Feito").expect("checklist x").kind,
            ListKind::Checklist('-')
        );
        assert_eq!(
            parse_list_prefix("* [X] Feito").expect("checklist X").kind,
            ListKind::Checklist('*')
        );
        assert_eq!(
            parse_list_prefix("+ item").expect("bullet +").kind,
            ListKind::Unordered('+')
        );
        assert_eq!(
            parse_list_prefix("- [ ] Aberto")
                .expect("checklist aberta")
                .kind,
            ListKind::Checklist('-')
        );
    }

    #[test]
    fn parse_rejeita_nao_lista() {
        assert!(parse_list_prefix("123 texto sem ponto").is_none());
        assert!(parse_list_prefix("1.sem espaco").is_none());
        assert!(parse_list_prefix("texto comum").is_none());
        assert!(parse_list_prefix("").is_none());
    }

    #[test]
    fn renumber_contiguo_mesma_indentacao() {
        let mut lines: Vec<String> = ["1. a", "5. b", "9. c", "texto", "7. d"]
            .iter()
            .map(ToString::to_string)
            .collect();
        renumber_ordered_list(&mut lines, 1, "", 2);
        assert_eq!(lines, ["1. a", "2. b", "3. c", "texto", "7. d"]);
    }

    #[test]
    fn reorder_todas_as_listas() {
        let text = "3. a\n7. b\n\ntexto\n9. c\n9. d";
        assert_eq!(
            reorder_all_ordered_lists(text),
            "1. a\n2. b\n\ntexto\n1. c\n2. d"
        );
    }

    #[test]
    fn continue_smart_list_casos() {
        assert_eq!(continue_smart_list("1. a"), "1. a\n2. ");
        assert_eq!(continue_smart_list("- a"), "- a\n- ");
        assert_eq!(continue_smart_list("- [x] a"), "- [x] a\n- [ ] ");
        assert_eq!(continue_smart_list("- "), "");
        assert_eq!(continue_smart_list("texto"), "texto\n");
    }

    #[test]
    fn process_enter_continua_e_renumera() {
        assert_eq!(
            process_smart_list_input("1. a\n2. b", "1. a\n\n2. b"),
            "1. a\n2. \n3. b"
        );
    }

    #[test]
    fn process_enter_em_item_vazio_cancela() {
        assert_eq!(process_smart_list_input("- a\n- ", "- a\n- \n"), "- a\n\n");
    }
}
