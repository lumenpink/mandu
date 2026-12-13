# Especificação Técnica — Ticket #3

## fix(android): empacotar aarch64 e x86_64 com id in.twolp.mandu

### 1. Objetivo
Garantir que o APK oficial do Mandu (`in.twolp.mandu`) seja empacotado com suporte completo às arquiteturas nativas Android necessárias (`arm64-v8a` para smartphones físicos e `x86_64` para emuladores), configurando o `applicationId` canônico como `in.twolp.mandu` e alinhando com a distribuição da Pratilera / F-Droid / Droid-ify.

### 2. Mudanças Previstas
1. **`scripts/package-apk.sh`**:
   - Detectar e compilar alvos nativos com Dioxus CLI:
     - `aarch64-linux-android` (prioritário para dispositivos móveis reais).
     - `x86_64-linux-android` (compatibilidade com emuladores e ChromeOS).
   - Aplicar strip das bibliotecas JNI compartilhadas com `llvm-strip`.
   - Injetar no `build.gradle.kts` gerado pelo Dioxus:
     - `applicationId = "in.twolp.mandu"` (evitando o fallback padrão `com.example.ManduMobile`).
     - `versionCode` numérico derivado da data e `versionName` do SemVer canônico CCCP.
     - `useLegacyPackaging = true` no bloco `packaging.jniLibs` para carregamento correto das bibliotecas nativas.
     - Garantir injeção de `network_security_config.xml` e atributos de aplicação se aplicável.
   - Montar o APK multi-arch via `./gradlew clean assembleDebug` (ou `assembleRelease`).
   - Assinar com `apksigner` e a chave oficial `in_twolp_release.keystore` quando disponível.
   - Validar tamanho mínimo (>= 1MB) e integridade de ABI (`arm64-v8a`).
2. **Testes (`tests/apk_integrity_test.rs` e `tests/mobile_packaging_and_metadata_test.rs`)**:
   - Validar que o script `scripts/package-apk.sh` contém as diretivas de multi-alvo (`aarch64-linux-android`, `x86_64-linux-android`), injeção de `applicationId = "in.twolp.mandu"` e `useLegacyPackaging`.
   - Adicionar teste unitário de integridade que valida o APK quando presente (`lib/arm64-v8a/libmain.so`, `AndroidManifest.xml`).
