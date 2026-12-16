//! Grade de planilhas (#61), marco 2 da SPEC-002 com escopo fechado.
//!
//! Editor registrado na casca para `xlsx` e `csv`: recebe bytes, devolve
//! bytes, não toca disco. Motor XLSX é a crate `joaju-planilhas` (registro
//! local da Gambi) sobre IronCalc; CSV é `TabelaCsv` com schema sidecar
//! opcional. O que entra e o que fica fora está em
//! `docs/dev/grade-planilhas-escopo.md` — seleção, clipboard, autofill,
//! formatação e afins são tickets próprios, não entram por inércia.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use joaju_planilhas::{Esquema, Planilha, TabelaCsv};
use mandu_core::shell::{Document, DocumentEditor, DocumentMeta, EditorDescriptor, EditorError};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

/// Descritor do editor de planilhas na casca: registrado por extensão/MIME.
pub const PLANILHA_EDITOR_DESCRIPTOR: EditorDescriptor = EditorDescriptor {
    id: "planilha",
    extensions: &["xlsx", "csv"],
    mime_types: &[
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "text/csv",
    ],
};

/// Largura fixa de coluna da grade neste marco (redimensionar é fora de
/// escopo, spec #61).
const LARGURA_COLUNA: usize = 14;
/// Largura da calha com os números de linha.
const LARGURA_CALHA: usize = 5;

enum Motor {
    Xlsx(Box<Planilha>),
    Csv {
        tabela: TabelaCsv,
        esquema: Option<Esquema>,
        desfazer: Vec<(usize, usize, String, String)>,
        refazer: Vec<(usize, usize, String, String)>,
    },
}

/// Editor de grade: estado vivo sobre o motor, cursor e edição em curso.
/// Linhas e colunas do cursor são 1-based, como no endereço A1.
pub struct PlanilhaEditor {
    motor: Option<Motor>,
    meta: Option<DocumentMeta>,
    aba: u32,
    linha: usize,
    coluna: usize,
    /// Primeira linha/coluna visível (rolagem segue o cursor no render).
    topo: usize,
    esquerda: usize,
    /// Texto da edição em curso; `None` fora de edição.
    edicao: Option<String>,
    erro_edicao: Option<String>,
    dirty: bool,
}

impl Default for PlanilhaEditor {
    fn default() -> Self {
        Self::new()
    }
}

impl PlanilhaEditor {
    #[must_use]
    pub fn new() -> Self {
        Self {
            motor: None,
            meta: None,
            aba: 0,
            linha: 1,
            coluna: 1,
            topo: 1,
            esquerda: 1,
            edicao: None,
            erro_edicao: None,
            dirty: false,
        }
    }

    /// Entrega o schema sidecar já lido pela casca (editor não toca
    /// disco). Só faz sentido no modo CSV.
    pub fn definir_schema(&mut self, texto_toml: &str) -> Result<(), String> {
        let esquema = Esquema::de_toml(texto_toml).map_err(|e| e.to_string())?;
        if let Some(Motor::Csv { esquema: atual, .. }) = &mut self.motor {
            *atual = Some(esquema);
        }
        Ok(())
    }

    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Marca como salvo (a casca gravou; o buffer continua o mesmo).
    pub fn marcar_salvo(&mut self) {
        self.dirty = false;
    }

    #[must_use]
    pub fn erro_edicao(&self) -> Option<&str> {
        self.erro_edicao.as_deref()
    }

    #[must_use]
    pub fn editando(&self) -> bool {
        self.edicao.is_some()
    }

    /// Endereço do cursor, ex.: `B2`.
    #[must_use]
    pub fn endereco_cursor(&self) -> String {
        format!("{}{}", letras_coluna(self.coluna), self.linha)
    }

    /// Conteúdo do cursor como entrada localizada: fórmula ou valor.
    #[must_use]
    pub fn conteudo_cursor(&self) -> String {
        self.conteudo(self.linha, self.coluna)
    }

    fn conteudo(&self, linha: usize, coluna: usize) -> String {
        match &self.motor {
            Some(Motor::Xlsx(planilha)) => planilha
                .conteudo(self.aba, linha as i32, coluna as i32)
                .unwrap_or_default(),
            Some(Motor::Csv { tabela, .. }) => {
                tabela.celula(linha, coluna).unwrap_or_default().to_string()
            }
            None => String::new(),
        }
    }

    /// Valor como exibido na grade: pt-BR agrupado no XLSX (vem da
    /// crate), texto como está no CSV.
    #[must_use]
    pub fn valor_exibido(&self, linha: usize, coluna: usize) -> String {
        match &self.motor {
            Some(Motor::Xlsx(planilha)) => agrupar_milhares(
                &planilha
                    .valor_formatado(self.aba, linha as i32, coluna as i32)
                    .unwrap_or_default(),
            ),
            Some(Motor::Csv { tabela, .. }) => {
                tabela.celula(linha, coluna).unwrap_or_default().to_string()
            }
            None => String::new(),
        }
    }

    /// Nome das abas (XLSX); CSV tem uma só, com o nome do arquivo.
    #[must_use]
    pub fn abas(&self) -> Vec<String> {
        match &self.motor {
            Some(Motor::Xlsx(planilha)) => {
                planilha.abas().into_iter().map(|aba| aba.nome).collect()
            }
            _ => vec![self
                .meta
                .as_ref()
                .map(|meta| meta.name.clone())
                .unwrap_or_else(|| "csv".to_string())],
        }
    }

    /// Vocabulário permitido na coluna do cursor, se o schema declarar.
    fn vocabulario_cursor(&self) -> Option<Vec<String>> {
        let Some(Motor::Csv {
            tabela,
            esquema: Some(esquema),
            ..
        }) = &self.motor
        else {
            return None;
        };
        let nome = if esquema.cabecalho {
            tabela.celula(1, self.coluna)?.to_string()
        } else {
            esquema.colunas.get(self.coluna - 1)?.nome.clone()
        };
        let coluna = esquema.coluna(&nome)?;
        if coluna.valores.is_empty() {
            None
        } else {
            Some(coluna.valores.clone())
        }
    }

    /// Nome da coluna do cursor segundo o schema/cabeçalho (CSV).
    fn nome_coluna_cursor(&self) -> Option<String> {
        let Some(Motor::Csv {
            tabela,
            esquema: Some(esquema),
            ..
        }) = &self.motor
        else {
            return None;
        };
        if esquema.cabecalho {
            tabela.celula(1, self.coluna).map(str::to_string)
        } else {
            esquema
                .colunas
                .get(self.coluna - 1)
                .map(|coluna| coluna.nome.clone())
        }
    }

    fn comecar_edicao(&mut self, inicial: Option<char>) {
        self.erro_edicao = None;
        self.edicao = Some(match inicial {
            Some(c) => c.to_string(),
            None => self.conteudo_cursor(),
        });
    }

    /// Confirma a edição. No CSV com schema, valor recusado mantém a
    /// edição aberta e registra o erro localizado.
    fn confirmar_edicao(&mut self) -> bool {
        let Some(texto) = self.edicao.clone() else {
            return true;
        };
        let nome_coluna = self.nome_coluna_cursor();
        match &mut self.motor {
            Some(Motor::Xlsx(planilha)) => {
                match planilha.definir_celula(
                    self.aba,
                    self.linha as i32,
                    self.coluna as i32,
                    &texto,
                ) {
                    Ok(()) => {
                        self.edicao = None;
                        self.erro_edicao = None;
                        self.dirty = true;
                        true
                    }
                    Err(erro) => {
                        self.erro_edicao = Some(erro.to_string());
                        false
                    }
                }
            }
            Some(Motor::Csv {
                tabela,
                esquema,
                desfazer,
                refazer,
            }) => {
                if let (Some(esquema), Some(nome)) = (esquema.as_ref(), nome_coluna) {
                    // Cabeçalho não é dado: renomear coluna não passa pela
                    // validação de valor.
                    let eh_cabecalho = esquema.cabecalho && self.linha == 1;
                    if !eh_cabecalho {
                        if let Err(erro) = esquema.validar_valor(&nome, &texto) {
                            self.erro_edicao = Some(erro.mensagem);
                            return false;
                        }
                    }
                }
                let antes = tabela
                    .celula(self.linha, self.coluna)
                    .unwrap_or_default()
                    .to_string();
                if antes != texto {
                    tabela.definir_celula(self.linha, self.coluna, &texto);
                    desfazer.push((self.linha, self.coluna, antes, texto));
                    refazer.clear();
                    self.dirty = true;
                }
                self.edicao = None;
                self.erro_edicao = None;
                true
            }
            None => false,
        }
    }

    fn limpar_celula(&mut self) {
        self.edicao = Some(String::new());
        self.confirmar_edicao();
    }

    fn desfazer(&mut self) {
        match &mut self.motor {
            Some(Motor::Xlsx(planilha)) => {
                if planilha.desfazer().is_ok() {
                    self.dirty = true;
                }
            }
            Some(Motor::Csv {
                tabela,
                desfazer,
                refazer,
                ..
            }) => {
                if let Some((linha, coluna, antes, depois)) = desfazer.pop() {
                    tabela.definir_celula(linha, coluna, &antes);
                    refazer.push((linha, coluna, antes, depois));
                    self.dirty = true;
                }
            }
            None => {}
        }
    }

    fn refazer(&mut self) {
        match &mut self.motor {
            Some(Motor::Xlsx(planilha)) => {
                if planilha.refazer().is_ok() {
                    self.dirty = true;
                }
            }
            Some(Motor::Csv {
                tabela,
                desfazer,
                refazer,
                ..
            }) => {
                if let Some((linha, coluna, antes, depois)) = refazer.pop() {
                    tabela.definir_celula(linha, coluna, &depois);
                    desfazer.push((linha, coluna, antes, depois));
                    self.dirty = true;
                }
            }
            None => {}
        }
    }

    fn trocar_aba(&mut self, delta: i32) {
        let total = self.abas().len() as i32;
        if total <= 1 {
            return;
        }
        self.aba = (self.aba as i32 + delta).rem_euclid(total) as u32;
    }

    /// Teclas da grade. Devolve `true` se consumiu. Globais do app
    /// (salvar, sair, busca) são tratadas antes, no `TuiApp`.
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if self.motor.is_none() {
            return false;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            return match key.code {
                KeyCode::Char('z') | KeyCode::Char('Z') => {
                    self.desfazer();
                    true
                }
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.refazer();
                    true
                }
                _ => false,
            };
        }
        if key.modifiers.contains(KeyModifiers::ALT) {
            return match key.code {
                KeyCode::Left => {
                    self.trocar_aba(-1);
                    true
                }
                KeyCode::Right => {
                    self.trocar_aba(1);
                    true
                }
                _ => false,
            };
        }

        if self.edicao.is_some() {
            return self.handle_key_editando(key);
        }

        match key.code {
            KeyCode::Up => self.linha = self.linha.saturating_sub(1).max(1),
            KeyCode::Down => self.linha += 1,
            KeyCode::Left => self.coluna = self.coluna.saturating_sub(1).max(1),
            KeyCode::Right => self.coluna += 1,
            KeyCode::PageUp => self.linha = self.linha.saturating_sub(20).max(1),
            KeyCode::PageDown => self.linha += 20,
            KeyCode::Home => self.coluna = 1,
            KeyCode::End => self.coluna = self.ultima_coluna_ocupada(),
            KeyCode::Tab => self.coluna += 1,
            KeyCode::BackTab => self.coluna = self.coluna.saturating_sub(1).max(1),
            KeyCode::Enter | KeyCode::F(2) => self.comecar_edicao(None),
            KeyCode::Delete => self.limpar_celula(),
            KeyCode::Char(c) => self.comecar_edicao(Some(c)),
            _ => return false,
        }
        true
    }

    fn handle_key_editando(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Esc => {
                self.edicao = None;
                self.erro_edicao = None;
            }
            KeyCode::Enter => {
                if self.confirmar_edicao() {
                    self.linha += 1;
                }
            }
            KeyCode::Tab => {
                if self.confirmar_edicao() {
                    self.coluna += 1;
                }
            }
            KeyCode::BackTab => {
                if self.confirmar_edicao() {
                    self.coluna = self.coluna.saturating_sub(1).max(1);
                }
            }
            KeyCode::Backspace => {
                if let Some(texto) = &mut self.edicao {
                    texto.pop();
                }
                self.erro_edicao = None;
            }
            // Lista suspensa mínima: coluna de vocabulário cicla com ↑/↓.
            KeyCode::Up | KeyCode::Down => {
                if let Some(valores) = self.vocabulario_cursor() {
                    let atual = self.edicao.clone().unwrap_or_default();
                    let indice = valores.iter().position(|valor| *valor == atual);
                    let proximo = match (key.code, indice) {
                        (KeyCode::Down, Some(i)) => (i + 1) % valores.len(),
                        (KeyCode::Up, Some(i)) => (i + valores.len() - 1) % valores.len(),
                        (KeyCode::Down, None) => 0,
                        (_, None) => valores.len() - 1,
                        _ => 0,
                    };
                    self.edicao = Some(valores[proximo].clone());
                    self.erro_edicao = None;
                }
            }
            KeyCode::Char(c) => {
                if let Some(texto) = &mut self.edicao {
                    texto.push(c);
                }
                self.erro_edicao = None;
            }
            _ => return false,
        }
        true
    }

    fn ultima_coluna_ocupada(&self) -> usize {
        match &self.motor {
            Some(Motor::Xlsx(planilha)) => planilha
                .dimensao(self.aba)
                .map(|dim| dim.coluna_max.max(1) as usize)
                .unwrap_or(1),
            Some(Motor::Csv { tabela, .. }) => tabela.total_colunas().max(1),
            None => 1,
        }
    }

    /// Desenha a grade na área: barra de fórmulas, cabeçalho, células e
    /// barra de abas. Rolagem segue o cursor.
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        if area.height < 4 || area.width < 10 {
            return;
        }
        let linhas_grade = (area.height - 3) as usize;
        let colunas_grade = ((area.width as usize).saturating_sub(LARGURA_CALHA)) / LARGURA_COLUNA;
        if colunas_grade == 0 {
            return;
        }
        // Rolagem derivada do cursor, sem mutar estado no render.
        let topo = if self.linha < self.topo {
            self.linha
        } else if self.linha >= self.topo + linhas_grade {
            self.linha + 1 - linhas_grade
        } else {
            self.topo
        };
        let esquerda = if self.coluna < self.esquerda {
            self.coluna
        } else if self.coluna >= self.esquerda + colunas_grade {
            self.coluna + 1 - colunas_grade
        } else {
            self.esquerda
        };

        let mut linhas: Vec<Line> = Vec::new();

        // Barra de fórmulas: endereço + edição em curso ou conteúdo.
        let conteudo = match &self.edicao {
            Some(texto) => texto.clone(),
            None => self.conteudo_cursor(),
        };
        let mut barra = vec![
            Span::styled(
                format!(" {} ", self.endereco_cursor()),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!("│ {conteudo}")),
        ];
        if let Some(erro) = &self.erro_edicao {
            barra.push(Span::styled(
                format!("  ⚠ {erro}"),
                Style::default().fg(Color::Red),
            ));
        } else if self.edicao.is_some() && self.vocabulario_cursor().is_some() {
            barra.push(Span::styled(
                "  (↑/↓ escolhe do vocabulário)",
                Style::default().fg(Color::DarkGray),
            ));
        }
        linhas.push(Line::from(barra));

        // Cabeçalho de colunas.
        let mut cabecalho = vec![Span::raw(" ".repeat(LARGURA_CALHA))];
        for coluna in esquerda..esquerda + colunas_grade {
            cabecalho.push(Span::styled(
                format!("{:^LARGURA_COLUNA$}", letras_coluna(coluna)),
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            ));
        }
        linhas.push(Line::from(cabecalho));

        // Células.
        for linha in topo..topo + linhas_grade {
            let mut spans = vec![Span::styled(
                format!("{linha:>4} "),
                Style::default().fg(Color::DarkGray),
            )];
            for coluna in esquerda..esquerda + colunas_grade {
                let exibido = if linha == self.linha && coluna == self.coluna {
                    match &self.edicao {
                        Some(texto) => texto.clone(),
                        None => self.valor_exibido(linha, coluna),
                    }
                } else {
                    self.valor_exibido(linha, coluna)
                };
                let cortado: String = exibido.chars().take(LARGURA_COLUNA - 1).collect();
                let estilo = if linha == self.linha && coluna == self.coluna {
                    Style::default()
                        .bg(Color::Rgb(60, 60, 90))
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                spans.push(Span::styled(format!("{cortado:<LARGURA_COLUNA$}"), estilo));
            }
            linhas.push(Line::from(spans));
        }

        let titulo = self
            .meta
            .as_ref()
            .map(|meta| format!(" {} ", meta.name))
            .unwrap_or_else(|| " planilha ".to_string());
        let grade = Paragraph::new(linhas).block(
            Block::default()
                .borders(Borders::ALL)
                .title(titulo)
                .title_bottom(self.linha_abas()),
        );
        frame.render_widget(grade, area);
    }

    fn linha_abas(&self) -> String {
        let abas = self.abas();
        if abas.len() <= 1 {
            return format!(" {} ", abas.first().cloned().unwrap_or_default());
        }
        let partes: Vec<String> = abas
            .iter()
            .enumerate()
            .map(|(indice, nome)| {
                if indice as u32 == self.aba {
                    format!("[{nome}]")
                } else {
                    nome.clone()
                }
            })
            .collect();
        format!(" {}  (Alt+←/→ troca de aba) ", partes.join(" │ "))
    }
}

impl DocumentEditor for PlanilhaEditor {
    fn descriptor(&self) -> EditorDescriptor {
        PLANILHA_EDITOR_DESCRIPTOR
    }

    fn load(&mut self, document: Document) -> Result<(), EditorError> {
        if !PLANILHA_EDITOR_DESCRIPTOR.accepts(&document.meta) {
            return Err(EditorError::Unsupported {
                name: document.meta.name,
                mime: document.meta.mime,
            });
        }
        // Constrói o motor antes de tocar o estado: documento inválido
        // preserva o buffer anterior, como no editor de Markdown.
        let extensao = document.meta.extension().unwrap_or_default();
        let motor = if extensao == "csv" || document.meta.mime == "text/csv" {
            let tabela = TabelaCsv::abrir_csv_bytes(&document.bytes).map_err(|_| {
                EditorError::Unsupported {
                    name: document.meta.name.clone(),
                    mime: document.meta.mime.clone(),
                }
            })?;
            Motor::Csv {
                tabela,
                esquema: None,
                desfazer: Vec::new(),
                refazer: Vec::new(),
            }
        } else {
            let nome = document
                .meta
                .name
                .rsplit_once('.')
                .map(|(base, _)| base)
                .unwrap_or(&document.meta.name);
            let planilha = Planilha::abrir_xlsx_bytes(&document.bytes, nome).map_err(|_| {
                EditorError::Unsupported {
                    name: document.meta.name.clone(),
                    mime: document.meta.mime.clone(),
                }
            })?;
            Motor::Xlsx(Box::new(planilha))
        };
        self.motor = Some(motor);
        self.meta = Some(document.meta);
        self.aba = 0;
        self.linha = 1;
        self.coluna = 1;
        self.topo = 1;
        self.esquerda = 1;
        self.edicao = None;
        self.erro_edicao = None;
        self.dirty = false;
        Ok(())
    }

    fn content_bytes(&self) -> Vec<u8> {
        match &self.motor {
            Some(Motor::Xlsx(planilha)) => planilha.salvar_xlsx_bytes().unwrap_or_default(),
            Some(Motor::Csv { tabela, .. }) => tabela.salvar_csv_texto().into_bytes(),
            None => Vec::new(),
        }
    }

    fn meta(&self) -> Option<&DocumentMeta> {
        self.meta.as_ref()
    }
}

/// Letras da coluna 1-based: 1=A, 26=Z, 27=AA.
fn letras_coluna(mut coluna: usize) -> String {
    let mut letras = Vec::new();
    while coluna > 0 {
        coluna -= 1;
        letras.push((b'A' + (coluna % 26) as u8) as char);
        coluna /= 26;
    }
    letras.iter().rev().collect()
}

/// Agrupamento de milhares por padrão na exibição (decisão da Lumen,
/// DISC-002): o formato geral do IronCalc devolve `1655,35`; a grade
/// exibe `1.655,35`. Só número puro pt-BR (sinal, dígitos, vírgula
/// decimal) é reagrupado — moeda, data, percentual e texto com formato
/// explícito passam intactos. O valor guardado não muda.
fn agrupar_milhares(exibido: &str) -> String {
    let (sinal, resto) = match exibido.strip_prefix('-') {
        Some(resto) => ("-", resto),
        None => ("", exibido),
    };
    let (inteiro, decimal) = match resto.split_once(',') {
        Some((inteiro, decimal)) => (inteiro, Some(decimal)),
        None => (resto, None),
    };
    if inteiro.len() <= 3
        || !inteiro.bytes().all(|b| b.is_ascii_digit())
        || decimal.is_some_and(|d| d.is_empty() || !d.bytes().all(|b| b.is_ascii_digit()))
    {
        return exibido.to_string();
    }
    let mut agrupado = String::new();
    for (indice, digito) in inteiro.chars().enumerate() {
        if indice > 0 && (inteiro.len() - indice) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(digito);
    }
    match decimal {
        Some(decimal) => format!("{sinal}{agrupado},{decimal}"),
        None => format!("{sinal}{agrupado}"),
    }
}
