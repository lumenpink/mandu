# Especificação Técnica — Ticket #4

## fix(android): corrigir resolucao de build.gradle.kts e package id

### 1. Objetivo
Garantir que a injeção do identificador de pacote oficial `in.twolp.mandu`, do versionamento CCCP e do `useLegacyPackaging = true` seja aplicada em todos os arquivos de configuração do Gradle (`build.gradle.kts`) gerados no subdiretório do aplicativo (`app/build.gradle.kts`), além de atualizar os manifestos Android para garantir emissão com `package="in.twolp.mandu"`.

### 2. Mudanças Previstas
1. **`scripts/package-apk.sh`**:
   - Varrer recursivamente todos os arquivos `build.gradle.kts` e `AndroidManifest.xml` em `$GRADLE_PROJECT_DIR` ou `$REPO_ROOT/target`.
   - Injetar `applicationId = "in.twolp.mandu"`, `namespace = "in.twolp.mandu"`, `versionCode` e `versionName`.
   - No `AndroidManifest.xml` gerado, substituir referências a `com.example.ManduMobile` por `in.twolp.mandu`.
   - Limpar e compilar com `./gradlew clean assembleRelease || ./gradlew clean assembleDebug`.
2. **`tests/mobile_packaging_and_metadata_test.rs`**:
   - Validar que o script realiza a busca recursiva e varredura sobre todos os `build.gradle.kts` e manifestos.
