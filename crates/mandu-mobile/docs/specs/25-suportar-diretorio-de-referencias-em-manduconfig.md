# Especificação 25: Suportar Diretório de Referências em ManduConfig no Mobile

- **ID do Ticket:** #25
- **Status:** Concluído (DD-TDD Fase 9)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
No ticket #48 do `mandu`, foi introduzida a seção `[references] dir` no `ManduConfig`, permitindo que o cofre defina uma pasta relativa arbitrária para suas notas bibliográficas (ex.: `bibliografia/`).
No `mandu-mobile`, o `MobileState` realiza a varredura (`scan_vault`) diretamente nos arquivos `.md` do cofre. Para manter a coerência arquitetural e a manutenibilidade para Natasha, o `mandu-mobile` deve carregar o `ManduConfig` hierárquico do cofre e passar o `references.dir` na extração de referências.

## 2. Decisões Arquiteturais (Para Natasha)
- Carregar `ManduConfig::load_hierarchical(Some(&self.vault_path))` ao iniciar `scan_vault`.
- Utilizar `extract_reference_from_note_with_custom_dir(&note, custom_dir)` para indexar notas de referências encontradas na pasta configurada (além de `refs/` e `type: reference`).

## 3. Requisitos Técnicos
1. Em `src/state.rs`:
   - Ao executar `scan_vault()`, ler `ManduConfig::load_hierarchical(Some(&self.vault_path))` e extrair `custom_dir = cfg.references.dir.as_deref()`.
   - Passar `custom_dir` para `extract_reference_from_note_with_custom_dir(&note, custom_dir)`.
2. Testes:
   - Adicionar teste em `tests/mobile_citation_and_pipeline_spec.rs` criando um cofre temporário com `.mandu/config.toml` apontando para `bibliografia/` e validando que o `MobileState` indexa e popula `citation_results`.
