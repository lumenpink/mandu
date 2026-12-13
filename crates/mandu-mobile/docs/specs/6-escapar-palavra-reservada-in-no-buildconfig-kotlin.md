# Especificação Técnica — Ticket #6

## fix(android): escapar palavra reservada in no buildconfig kotlin

### 1. Objetivo
Garantir que os arquivos-fonte em Kotlin gerados para o aplicativo Android compilem sem erros de sintaxe decorrentes da palavra reservada `in` presente no identificador `in.twolp.mandu`.

### 2. Causa Raiz
Na linguagem Kotlin, `in` é uma palavra-chave reservada da gramática da linguagem. Quando o Dioxus CLI renderiza o arquivo `MainActivity.kt` a partir de seu template embutido, a linha:
```kotlin
typealias BuildConfig = in.twolp.mandu.BuildConfig
```
é gerada sem o escape exigido pela especificação do Kotlin. O compilador Kotlin (`kotlinc`) falha com `Syntax error: Expecting a top level declaration` na tarefa `:app:compileDebugKotlin` / `:app:compileReleaseKotlin`.

### 3. Mudanças Previstas
1. **`android/MainActivity.kt`**:
   - Fornecer implementação canônica contendo:
     ```kotlin
     package dev.dioxus.main

     typealias BuildConfig = `in`.twolp.mandu.BuildConfig

     class MainActivity : WryActivity()
     ```
2. **`Dioxus.toml`**:
   - Configurar `android_main_activity = "android/MainActivity.kt"` sob a tabela `[application]`.
3. **`scripts/package-apk.sh`**:
   - Implementar varredura recursiva em `$REPO_ROOT/target` e `$CRATE_DIR/target` para arquivos `.kt`, substituindo ocorrências não escapadas de `in.twolp.mandu` por `` `in`.twolp.mandu ``.
4. **Testes (`tests/mobile_packaging_and_metadata_test.rs`)**:
   - Testar a existência do arquivo canônico `android/MainActivity.kt` e o escape de `in`.
   - Testar que `Dioxus.toml` declara `android_main_activity = "android/MainActivity.kt"`.
   - Testar que `scripts/package-apk.sh` possui o bloco de escape de arquivos Kotlin.
5. **Testes de Mutação (`tests/mobile_mutation_edge_cases_test.rs`)**:
   - Mutação para validar que a ausência de crases em `android/MainActivity.kt` ou no script é detectada.
