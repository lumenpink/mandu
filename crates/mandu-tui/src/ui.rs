//! Layout dos 3 modos e renderização TUI.

use crate::app::TuiApp;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Source,
    Split,
    Preview,
}

impl ViewMode {
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Source => Self::Split,
            Self::Split => Self::Preview,
            Self::Preview => Self::Source,
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Source => "Modo: Escrita",
            Self::Split => "Modo: Split",
            Self::Preview => "Modo: Preview",
        }
    }
}

pub fn render_app(app: &TuiApp, frame: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(frame.area());

    let main_area = chunks[0];
    let status_area = chunks[1];

    if let Some(planilha) = &app.planilha {
        // Grade de planilhas (#61) ocupa a área principal inteira.
        planilha.render(frame, main_area);
    } else {
        match app.mode {
            ViewMode::Source => {
                frame.render_widget(&app.editor.textarea, main_area);
            }
            ViewMode::Split => {
                let split_chunks = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .split(main_area);

                frame.render_widget(&app.editor.textarea, split_chunks[0]);

                let text = app.editor.get_text();
                let refs = app.get_references_map();
                let (preview_widget, total_lines) = render_preview_pane(
                    &text,
                    "Visualização Joaju",
                    split_chunks[1].width,
                    refs.as_ref(),
                );
                let scroll = app.calculate_preview_scroll(split_chunks[1].height, total_lines);
                frame.render_widget(preview_widget.scroll((scroll, 0)), split_chunks[1]);
            }
            ViewMode::Preview => {
                let text = app.editor.get_text();
                let refs = app.get_references_map();
                let (preview_widget, total_lines) = render_preview_pane(
                    &text,
                    "Visualização Joaju (Modo Leitura)",
                    main_area.width,
                    refs.as_ref(),
                );
                let visible_height = main_area.height.saturating_sub(2) as usize;
                let max_scroll = total_lines.saturating_sub(visible_height) as u16;
                let scroll = app.preview_scroll.min(max_scroll);
                frame.render_widget(preview_widget.scroll((scroll, 0)), main_area);
            }
        }
    }

    // Barra de status de 1 linha
    let status_bar = Paragraph::new(Line::from(vec![Span::styled(
        app.status_text(),
        Style::default()
            .bg(Color::Rgb(30, 30, 35))
            .fg(Color::Rgb(220, 220, 225))
            .add_modifier(Modifier::BOLD),
    )]));
    frame.render_widget(status_bar, status_area);

    // Modal de busca overlay (Ctrl+O)
    if app.is_search_open {
        render_search_modal(app, frame);
    }

    // Modal de Citação overlay (Ctrl+R)
    if app.is_citation_open {
        render_citation_modal(app, frame);
    }

    // Modal de Peek overlay (Ctrl+P)
    if app.is_peek_open {
        render_peek_modal(app, frame);
    }

    // Modal de Ajuda overlay (Ctrl+H)
    if app.is_help_open {
        render_help_modal(app, frame);
    }

    // Modal de Salvar Como overlay (Ctrl+Shift+S)
    if app.is_save_as_open {
        render_save_as_modal(app, frame);
    }

    // Modal de Sobre overlay (Ctrl+I)
    if app.is_about_open {
        render_about_modal(app, frame);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn render_search_modal(app: &TuiApp, frame: &mut Frame) {
    let area = centered_rect(70, 60, frame.area());
    frame.render_widget(Clear, area);

    let modal_block = Block::default()
        .borders(Borders::ALL)
        .title(" [ 🔍 Buscar / Abrir Nota (Ctrl+O) ] ")
        .style(Style::default().bg(Color::Rgb(20, 20, 24)));
    frame.render_widget(modal_block.clone(), area);

    let inner = modal_block.inner(area);
    let modal_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(3),
            Constraint::Length(1),
        ])
        .split(inner);

    // Linha de consulta
    let query_line = Line::from(vec![
        Span::styled(
            " > ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(&app.search.query),
        Span::styled("_", Style::default().add_modifier(Modifier::RAPID_BLINK)),
    ]);
    frame.render_widget(Paragraph::new(query_line), modal_chunks[0]);

    // Lista de resultados
    let mut lines = Vec::new();
    if app.search.results.is_empty() {
        lines.push(Line::from(Span::styled(
            "  Nenhuma nota encontrada.",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for (i, item) in app.search.results.iter().enumerate().take(10) {
            let is_selected = i == app.search.selected_index;
            let file_stem = item
                .path
                .file_name()
                .map(|f| f.to_string_lossy())
                .unwrap_or_default();

            let line_style = if is_selected {
                Style::default()
                    .bg(Color::Rgb(50, 50, 70))
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let prefix = if is_selected { "▶ " } else { "  " };
            lines.push(Line::from(vec![
                Span::styled(prefix, line_style),
                Span::styled(format!("{} ", item.title), line_style),
                Span::styled(
                    format!("({file_stem})"),
                    Style::default().fg(Color::DarkGray),
                ),
            ]));
        }
    }
    frame.render_widget(Paragraph::new(lines), modal_chunks[1]);

    // Rodapé de instruções
    let footer = Line::from(vec![Span::styled(
        " ↑/↓ Navegar  |  Enter Abrir  |  Esc Cancelar",
        Style::default().fg(Color::DarkGray),
    )]);
    frame.render_widget(Paragraph::new(footer), modal_chunks[2]);
}

fn render_peek_modal(app: &TuiApp, frame: &mut Frame) {
    let area = centered_rect(65, 60, frame.area());
    frame.render_widget(Clear, area);

    if let Some(ref peek) = app.peek_content {
        let title = format!(
            " 🔍 Espiar (Peek): {} [Enter: Abrir | Esc: Fechar] ",
            peek.title
        );
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan))
            .title(title);
        let paragraph = Paragraph::new(peek.content.as_str())
            .block(block)
            .style(Style::default().fg(Color::White));
        frame.render_widget(paragraph, area);
    }
}

fn render_help_modal(_app: &TuiApp, frame: &mut Frame) {
    let area = centered_rect(65, 55, frame.area());
    frame.render_widget(Clear, area);

    let modal_block = Block::default()
        .borders(Borders::ALL)
        .title(" [ 📖 Ajuda & Atalhos de Teclado (Esc para fechar) ] ")
        .style(Style::default().bg(Color::Rgb(20, 20, 24)));
    frame.render_widget(modal_block.clone(), area);

    let inner = modal_block.inner(area);
    let shortcuts = [
        ("Ctrl + O", "Buscar ou abrir nota no cofre"),
        ("Ctrl + R", "Inserir citação bibliográfica (@citekey)"),
        ("Ctrl + S", "Salvar nota atual"),
        ("Ctrl+Shift+S", "Salvar Como (renomeia nova_nota.md)"),
        ("Ctrl + D", "Exportar documento para PDF via Joaju"),
        (
            "Ctrl + T",
            "Alternar modo de visão (Escrita / Split / Leitura)",
        ),
        (
            "Ctrl + P",
            "Espiar (Peek) conteúdo de link ou citação sob o cursor",
        ),
        (
            "Ctrl + G",
            "Navegar diretamente para o destino sob o cursor",
        ),
        (
            "Ctrl + E",
            "Abrir nota no editor externo configurado ($EDITOR)",
        ),
        ("Ctrl + I", "Sobre o Mandu (diagnóstico de versões)"),
        ("Ctrl + H", "Exibir ou ocultar este modal de ajuda"),
        ("Ctrl + Q", "Salvar e sair do Mandu"),
        ("Esc / q", "Fechar modais suspensos"),
    ];

    let mut lines = Vec::new();
    lines.push(Line::from(""));
    for (key, desc) in shortcuts {
        lines.push(Line::from(vec![
            Span::styled(
                format!("  {key:<12}  "),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(desc, Style::default().fg(Color::White)),
        ]));
    }

    frame.render_widget(Paragraph::new(lines), inner);
}

fn render_save_as_modal(app: &TuiApp, frame: &mut Frame) {
    let area = centered_rect(60, 20, frame.area());
    frame.render_widget(Clear, area);

    let modal_block = Block::default()
        .borders(Borders::ALL)
        .title(" [ 💾 Salvar Como (Ctrl+Shift+S) ] ")
        .style(Style::default().bg(Color::Rgb(20, 20, 24)));
    frame.render_widget(modal_block.clone(), area);

    let inner = modal_block.inner(area);
    let modal_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let prompt_line = Line::from(vec![
        Span::styled(
            " Novo nome da nota: ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(&app.save_as_input),
        Span::styled("_", Style::default().add_modifier(Modifier::RAPID_BLINK)),
    ]);
    frame.render_widget(Paragraph::new(prompt_line), modal_chunks[0]);

    let help_line = Line::from(vec![Span::styled(
        " Enter Confirmar  |  Esc Cancelar (extensão .md automática)",
        Style::default().fg(Color::DarkGray),
    )]);
    frame.render_widget(Paragraph::new(help_line), modal_chunks[2]);
}

fn render_about_modal(_app: &TuiApp, frame: &mut Frame) {
    let area = centered_rect(70, 60, frame.area());
    frame.render_widget(Clear, area);

    let modal_block = Block::default()
        .borders(Borders::ALL)
        .title(" [ ℹ️ Sobre o Mandu — Diagnóstico de Motores e Bibliotecas ] ")
        .style(Style::default().bg(Color::Rgb(20, 20, 24)));
    frame.render_widget(modal_block.clone(), area);

    let inner = modal_block.inner(area);
    let mut lines = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(
            format!("  Mandu v{}", mandu_core::VERSION),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " (HedgeDoc PKM & Academic Typst Engine)",
            Style::default().fg(Color::DarkGray),
        ),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Componentes e motores embutidos:",
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    for comp in mandu_core::about::get_components_tree() {
        lines.push(Line::from(vec![
            Span::styled(
                format!("  • {:<20} : ", comp.name),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(comp.version, Style::default().fg(Color::Green)),
        ]));
        lines.push(Line::from(Span::styled(
            format!("    ↳ {}", comp.description),
            Style::default().fg(Color::DarkGray),
        )));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled(
        "  Pressione Esc, q ou Ctrl+I para fechar",
        Style::default().fg(Color::DarkGray),
    )));

    frame.render_widget(Paragraph::new(lines), inner);
}

fn render_preview_pane(
    text: &str,
    title: &str,
    pane_width: u16,
    references: Option<&std::collections::HashMap<String, mandu_core::refs::ReferenceMd>>,
) -> (Paragraph<'static>, usize) {
    let mut lines = Vec::new();
    let (meta_opt, raw_body) = mandu_core::vault::Vault::extract_metadata(text);

    let number_headings = meta_opt.as_ref().is_some_and(|m| m.number_headings);

    if let Some(ref meta) = meta_opt {
        let mut meta_spans = vec![Span::styled(" [ 📑 ", Style::default().fg(Color::Cyan))];
        if let Some(ref t) = meta.title {
            meta_spans.push(Span::styled(
                t.clone(),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ));
        }
        if !meta.tags.is_empty() {
            meta_spans.push(Span::styled(" | 🏷 ", Style::default().fg(Color::Yellow)));
            meta_spans.push(Span::styled(
                meta.tags.join(", "),
                Style::default().fg(Color::LightYellow),
            ));
        }
        if number_headings {
            let badge = if let Some(ref pat) = meta.number_type {
                format!(" | 🔢 {pat} ")
            } else {
                " | 🔢 1.1 ".to_string()
            };
            meta_spans.push(Span::styled(badge, Style::default().fg(Color::Green)));
        }
        meta_spans.push(Span::styled(" ]", Style::default().fg(Color::Cyan)));
        lines.push(Line::from(meta_spans));
        lines.push(Line::from(""));
    }

    let pattern = meta_opt.as_ref().and_then(|m| m.number_type.as_deref());
    let card_width = (pane_width as usize).saturating_sub(4).clamp(24, 76);
    let prepared_body = mandu_core::preview::prepare_markdown_pipeline(raw_body, references);
    lines.extend(crate::blocks::render_markdown_lines(
        &prepared_body,
        number_headings,
        pattern,
        card_width,
    ));

    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(" {title} "));

    let total_lines = lines.len();
    (
        Paragraph::new(lines)
            .block(block)
            .wrap(ratatui::widgets::Wrap { trim: false }),
        total_lines,
    )
}

fn render_citation_modal(app: &TuiApp, frame: &mut Frame) {
    let area = centered_rect(75, 60, frame.area());
    frame.render_widget(Clear, area);

    let title = if app.citation.filter_by_collections {
        if let Some(ref cols) = app.citation.allowed_collections {
            format!(
                " [ 📚 Inserir Citação (Ctrl+R) | Coleções: {} | Tab: Ver todas ] ",
                cols.join(", ")
            )
        } else {
            " [ 📚 Inserir Citação (Ctrl+R) | Todas as referências ] ".to_string()
        }
    } else if app.citation.allowed_collections.is_some() {
        " [ 📚 Inserir Citação (Ctrl+R) | Todas as referências | Tab: Filtrar por coleções ] "
            .to_string()
    } else {
        " [ 📚 Inserir Citação (Ctrl+R) | Todas as referências ] ".to_string()
    };

    let step_label = match app.citation.picker.as_ref().map(|p| p.step) {
        Some(mandu_core::citations::PickerStep::ExcerptPage) => " — passo 2/3: página ou extrato",
        Some(mandu_core::citations::PickerStep::Mode) => " — passo 3/3: modo de inserção",
        _ => " — passo 1/3: referência",
    };
    let title = format!("{title}{step_label} ");

    let modal_block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .style(Style::default().bg(Color::Rgb(20, 20, 24)));
    frame.render_widget(modal_block.clone(), area);

    let inner = modal_block.inner(area);
    let modal_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(1),
        ])
        .split(inner);

    // Linha de consulta
    let query_line = Line::from(vec![
        Span::styled(
            " > @",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(&app.citation.query),
        Span::styled("_", Style::default().add_modifier(Modifier::RAPID_BLINK)),
    ]);
    frame.render_widget(Paragraph::new(query_line), modal_chunks[0]);

    // Corpo por passo do picker (#83)
    let step = app.citation.picker.as_ref().map(|p| p.step);
    let mut lines: Vec<Line> = Vec::new();
    let footer_text: &str;
    match step {
        Some(mandu_core::citations::PickerStep::ExcerptPage) => {
            footer_text = " ↑/↓ Escolher  |  Enter Avançar  |  Shift+Enter Direto  |  Tab Campo de página  |  Ctrl+P Remove/restaura página  |  Esc Voltar";
            let picker = app.citation.picker.as_ref().expect("picker");
            match picker.current_reference() {
                Some(reference) => {
                    lines.push(Line::from(Span::styled(
                        format!("  @{} — {}", reference.citekey, reference.title),
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    )));
                    if reference.excerpts.is_empty() {
                        lines.push(Line::from(Span::styled(
                            "  (esta referência não tem extratos)",
                            Style::default().fg(Color::DarkGray),
                        )));
                    }
                    for (idx, excerpt) in reference.excerpts.iter().enumerate() {
                        let is_selected = idx == app.citation.excerpt_selected;
                        let style = if is_selected {
                            Style::default()
                                .bg(Color::Rgb(50, 50, 70))
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(Color::White)
                        };
                        let prefix = if is_selected { "▶ " } else { "  " };
                        let page = excerpt
                            .page_label
                            .as_deref()
                            .map(|p| format!("p. {p}"))
                            .unwrap_or_else(|| "sem página".to_string());
                        let inicio: String = excerpt.text.chars().take(48).collect();
                        lines.push(Line::from(Span::styled(
                            format!("{prefix}[{page}] {inicio}…"),
                            style,
                        )));
                    }
                    let sem_idx = reference.excerpts.len();
                    let is_selected = sem_idx == app.citation.excerpt_selected;
                    let style = if is_selected {
                        Style::default()
                            .bg(Color::Rgb(50, 50, 70))
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(Color::White)
                    };
                    let prefix = if is_selected { "▶ " } else { "  " };
                    lines.push(Line::from(Span::styled(
                        format!("{prefix}(sem extrato)"),
                        style,
                    )));
                    let page_display = if picker.page_removed {
                        "(removida — page=none)".to_string()
                    } else if app.citation.page_focus {
                        format!("{}_", picker.page.clone().unwrap_or_default())
                    } else {
                        picker.page.clone().unwrap_or_else(|| "—".to_string())
                    };
                    lines.push(Line::from(""));
                    lines.push(Line::from(vec![
                        Span::styled("  Página: ", Style::default().fg(Color::Cyan)),
                        Span::raw(page_display),
                    ]));
                }
                None => {
                    lines.push(Line::from(Span::styled(
                        "  Nenhuma referência escolhida.",
                        Style::default().fg(Color::DarkGray),
                    )));
                }
            }
        }
        Some(mandu_core::citations::PickerStep::Mode) => {
            footer_text = " ↑/↓ Modo  |  Enter Inserir  |  Shift+Enter Direto  |  Tab Narrativa/parentética  |  Ctrl+P Página  |  Esc Voltar";
            let picker = app.citation.picker.as_ref().expect("picker");
            let has_excerpt = picker.current_excerpt().is_some();
            let modes = [
                (
                    mandu_core::citations::PickerMode::Simple,
                    "Referência simples",
                ),
                (
                    mandu_core::citations::PickerMode::ExcerptReference,
                    "Só referência do extrato",
                ),
                (
                    mandu_core::citations::PickerMode::Direct,
                    "Citação direta completa (texto do extrato)",
                ),
            ];
            for (mode, label) in modes {
                if mode != mandu_core::citations::PickerMode::Simple && !has_excerpt {
                    continue;
                }
                let is_selected = picker.mode == mode;
                let style = if is_selected {
                    Style::default()
                        .bg(Color::Rgb(50, 50, 70))
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };
                let prefix = if is_selected { "▶ " } else { "  " };
                lines.push(Line::from(Span::styled(format!("{prefix}{label}"), style)));
            }
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled("  Forma: ", Style::default().fg(Color::Cyan)),
                Span::raw(if picker.narrative {
                    "narrativa"
                } else {
                    "parentética"
                }),
            ]));
            lines.push(Line::from(vec![
                Span::styled("  Inserir: ", Style::default().fg(Color::Cyan)),
                Span::raw(picker.build_syntax()),
            ]));
        }
        _ => {
            footer_text =
                " ↑/↓ Navegar  |  Enter Avançar  |  Tab Alternar Coleções  |  Esc Cancelar";
            if app.citation.results.is_empty() {
                lines.push(Line::from(Span::styled(
                    "  Nenhuma referência encontrada.",
                    Style::default().fg(Color::DarkGray),
                )));
            } else {
                for (i, item) in app.citation.results.iter().enumerate().take(12) {
                    let is_selected = i == app.citation.selected_index;
                    let line_style = if is_selected {
                        Style::default()
                            .bg(Color::Rgb(50, 50, 70))
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(Color::White)
                    };

                    let prefix = if is_selected { "▶ " } else { "  " };
                    let mut spans = vec![
                        Span::styled(prefix, line_style),
                        Span::styled(format!("@{} ", item.citekey), line_style),
                        Span::styled(
                            format!("— {} ", item.title),
                            Style::default().fg(Color::White),
                        ),
                    ];

                    if let Some(ref authors) = item.authors_json {
                        let yr = item.year.map(|y| format!(" ({y})")).unwrap_or_default();
                        spans.push(Span::styled(
                            format!("({authors}{yr}) "),
                            Style::default().fg(Color::DarkGray),
                        ));
                    }

                    if !item.collections.is_empty() {
                        spans.push(Span::styled(
                            format!("[{}]", item.collections.join(", ")),
                            Style::default().fg(Color::Cyan),
                        ));
                    }

                    lines.push(Line::from(spans));
                }
            }
        }
    }
    frame.render_widget(Paragraph::new(lines), modal_chunks[1]);

    // Rodapé de instruções
    let footer = Line::from(vec![Span::styled(
        footer_text,
        Style::default().fg(Color::DarkGray),
    )]);
    frame.render_widget(Paragraph::new(footer), modal_chunks[2]);
}
