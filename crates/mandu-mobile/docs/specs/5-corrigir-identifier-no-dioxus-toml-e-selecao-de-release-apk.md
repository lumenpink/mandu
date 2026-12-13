# Especificação Técnica — Ticket #5

## fix(android): corrigir identifier no Dioxus.toml e selecao de release apk

### 1. Objetivo
Garantir que a compilação mobile gere e empacote o APK com o identificador canônico `in.twolp.mandu`, eliminando qualquer ocorrência de `com.example.ManduMobile` e assegurando que o artefato publicado seja o APK de release multi-alvo compilado e assinado.

### 2. Causa Raiz
1. O `Dioxus.toml` declarava `package = "in.twolp.mandu"` em vez de `identifier = "in.twolp.mandu"` nas seções `[bundle]` e `[android]`. A CLI Dioxus 0.7 ignora `package` e utiliza o template padrão com ID `com.example.ManduMobile`.
2. A CLI do Dioxus gera previamente um artefato `app-debug.apk` antes da intervenção no Gradle. A busca recursiva com `head -n 1` em `scripts/package-apk.sh` capturava esse debug obsoleto em vez do `app-release.apk` compilado posteriormente pelo Gradle com as alterações de manifesto e empacotamento.

### 3. Mudanças Previstas
1. **`Dioxus.toml`**:
   - Adicionar seção `[bundle]` com `identifier = "in.twolp.mandu"`.
   - Na seção `[android]`, definir `identifier = "in.twolp.mandu"`.
2. **`scripts/package-apk.sh`**:
   - Limpar arquivos `.apk` residuais em `$GRADLE_PROJECT_DIR` antes do `assembleRelease`.
   - Priorizar a busca pelo APK de release (`*release*.apk`) e ordenar por modificação recente caso existam múltiplos.
   - Adicionar asserção pós-empacotamento com `aapt dump badging` garantindo que o pacote seja `in.twolp.mandu`.
3. **Testes (`tests/mobile_packaging_and_metadata_test.rs`)**:
   - Testar que `Dioxus.toml` contém `identifier = "in.twolp.mandu"` tanto em `[bundle]` quanto em `[android]`.
   - Testar que `scripts/package-apk.sh` busca especificamente o APK de release e valida o `aapt dump badging`.
4. **Testes de Mutação (`tests/mobile_mutation_edge_cases_test.rs`)**:
   - Mutação para verificar que falha se `identifier` for substituído ou removido do `Dioxus.toml`.
   - Mutação para validar asserção de rejeição caso o APK gerado tenha pacote divergente de `in.twolp.mandu`.
