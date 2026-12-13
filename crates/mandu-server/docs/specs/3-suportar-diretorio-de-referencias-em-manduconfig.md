# Especificação 3: Suportar Diretório de Referências em ManduConfig no Servidor

- **ID do Ticket:** #3
- **Status:** Concluído (DD-TDD Fase 9)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
O Mandu Server serve a API HTTP para navegadores e clientes remotos. Ao iniciar o `AppState` e ao salvar notas (`put_note_handler`), ele varre o cofre e indexa as referências bibliográficas no SQLite in-memory compartilhado.
Este ticket integra a leitura de `ManduConfig` do cofre para que o endpoint `/api/references` retorne também as referências localizadas no diretório customizado (`[references] dir`).

## 2. Decisões Arquiteturais (Para Natasha)
- Ler `ManduConfig::load_hierarchical(Some(&vault_path))` em `AppState::new` e em `put_note_handler`.
- Usar `mandu_core::refs::extract_reference_from_note_with_custom_dir(note, custom_refs_dir)` garantindo indexação consistente no SQLite do servidor.

## 3. Requisitos Técnicos
1. Em `src/state.rs`:
   - Resolver `custom_refs_dir` a partir de `ManduConfig::load_hierarchical(Some(&config.vault_path))`.
   - Utilizar na iteração de indexação inicial.
2. Em `src/routes.rs`:
   - No `put_note_handler`, aplicar o mesmo `custom_refs_dir` ao re-indexar as referências.
3. Testes:
   - Adicionar teste em `tests/server_api_test.rs` validando que `/api/references` retorna itens de uma pasta customizada configurada em `.mandu/config.toml`.
