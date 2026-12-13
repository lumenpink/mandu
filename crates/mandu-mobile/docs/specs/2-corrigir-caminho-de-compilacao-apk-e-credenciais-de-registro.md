# Especificação Técnica — Ticket #2

## fix(ci): corrigir caminho de compilacao apk e credenciais de registro

### 1. Objetivo
Garantir que a rotina de empacotamento Android (`scripts/package-apk.sh`) localize a raiz do repositório standalone `mandu-mobile` corretamente, sem depender da estrutura legada de subpastas `crates/mandu-mobile`, e assegurar autenticação robusta para imagens de contêineres na esteira de CI.

### 2. Mudanças Previstas
1. **`scripts/package-apk.sh`**:
   - Ajustar `CRATE_DIR`: verificar se `$REPO_ROOT/crates/mandu-mobile` existe; caso contrário, utilizar `$REPO_ROOT`.
   - Ajustar busca de APK gerado para cobrir `$REPO_ROOT/target`, `$REPO_ROOT/dist` e subdiretórios.
2. **`.forgejo/workflows/ci.yml`**:
   - Adicionar `credentials` explícitas (`username: lumen`, `password: ${{ secrets.GAMBI_2LP_IN_TOKEN }}`) sob as definições de `container:` dos jobs `test` e `deploy-apk`.
3. **Testes**:
   - Adicionar teste unitário/integração validando a existência do script de empacotamento e a consistência dos caminhos e de `Dioxus.toml`.
