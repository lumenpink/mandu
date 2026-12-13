# 🧠 mandu

> **Mandu** (do Guarani *mandu'a*: memória, lembrança, recordação) é um caderno pessoal seguro e bloco de notas para organizar pensamentos, estudos e anotações com privacidade total e publicação elegante integrada ao motor **Joaju**.

## 📋 Conformidade GOST
Este projeto adota a norma **[GOST](https://codeberg.org/lumenpink/gost)** (versão `1.5.0`, perfil `profiles/lumen.md`).
Documentação e especificação técnica: consulte [SPEC.md](./SPEC.md).

## 🏗 Arquitetura do Workspace

Monorepo reunificado em 2026-12-13 (mandu#72): os repos que viviam separados
(`mandu-mobile`, `mandu-gui`, `mandu-server`, `mandu-web`) voltaram para este
workspace com histórico preservado. O mapa dos tickets antigos está em
[docs/historico-repos-separados.md](docs/historico-repos-separados.md);
referência canônica de ticket antigo é `repo#número`, porque os números colidem.

- `crates/mandu-core`: Núcleo de domínio, cofre, indexador SQLite (FTS5) e resolvedor de notas.
- `crates/mandu-tui`: Interface TUI nativa de terminal.
- `crates/mandu-cli`: Utilitários CLI e processamento.
- `crates/mandu-mobile`: Aplicativo Android em Dioxus 0.7.
- `crates/mandu-gui`: Interface gráfica desktop em egui/eframe.
- `crates/mandu-server`: Servidor HTTP REST (Axum).
- `crates/mandu-web`: Cliente web em Dioxus 0.7 (WASM), sobre o crate `mandu-mobile`.

Os `default-members` do workspace são só `mandu-core`, `mandu-tui` e
`mandu-cli`: o build do dia a dia não compila Dioxus, egui nem Axum. Os demais
crates compilam sob demanda, por exemplo `cargo check -p mandu-mobile`.

## 🚀 Como Iniciar
```bash
# Executar conformidade e testes
cccp check --strict
cargo test   # default-members: core, TUI e CLI

# Executar a interface TUI ou GUI
cargo run -p mandu-tui
cargo run -p mandu-gui
```

## 📄 Licença
Software livre sob a [GNU General Public License v3.0](LICENSE) (GPL-3.0-or-later).
- **Código-fonte:** GPL-3.0-or-later ([LICENSE](LICENSE))
- **Logotipos:** CC-BY-ND-4.0 ([LICENSE-LOGO](LICENSE-LOGO))
- **Mídias e documentação:** CC-BY-SA-4.0 ([LICENSE-MEDIA](LICENSE-MEDIA))

---

Feito com amor travesti por [Lumen Pink](https://lumen.pink).
