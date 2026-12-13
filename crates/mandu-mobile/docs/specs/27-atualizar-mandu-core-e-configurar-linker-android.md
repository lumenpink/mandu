# Spec 27: Atualizar mandu-core e configurar linker Android

## 1. Contexto e Problema
A esteira de integração contínua (CI) do `mandu-mobile` no Forgejo falhava no job `deploy-apk` durante a linkedição das bibliotecas nativas para o alvo `aarch64-linux-android` (`dx build --android --renderer webview --release --target aarch64-linux-android`).

Os motivos da falha eram duplos:
1. `mandu-core` até a versão `0.1.0-dev.421` baixava e tentava vincular uma biblioteca estática `libjoaju-aarch64-linux.a` (compilada contra glibc), introduzindo dependências de símbolos ausentes na Bionic libc do Android (`posix_spawn_file_actions_addchdir_np`, `__xpg_strerror_r`) e duplicação de símbolos de runtime Rust com o crate `joaju`.
2. O arquivo `.cargo/config.toml` do `mandu-mobile` possuía configurações de linker permissivo (`-Wl,--allow-multiple-definition`) apenas para alvos Linux desktop e Windows, deixando os alvos Android sem essa proteção contra duplicidade em compilações híbridas.

## 2. Decisões Arquiteturais e Árvore de Decisão
Para manter Natasha informada sobre o raciocínio arquitetural:

- **Alternativa A (Descartada):** Continuar no `mandu-core` 0.1.0-dev.421 e criar stubs manuais em C dentro de `mandu-mobile` para as funções ausentes da glibc.
  - *Por que descartada:* Frágil, suscetível a desalinhamento de ABI e adiciona dívida técnica diretamente no repositório do cliente móvel.
- **Alternativa B (Escolhida):**
  1. Consumir `mandu-core = { version = "=0.1.0-dev.426+20261120.6d9a03c", registry = "gambi" }` onde o `build.rs` explicitamente ignora a inclusão da staticlib Linux no alvo Android e expõe stubs FFI seguros.
  2. Adicionar entradas para alvos Android (`[target.aarch64-linux-android]`, `[target.x86_64-linux-android]`, etc.) em `.cargo/config.toml` contendo `rustflags = ["-C", "link-arg=-Wl,--allow-multiple-definition"]`.
  3. No script de empacotamento `scripts/package-apk.sh`, garantir que flags de linker compatíveis estejam disponíveis durante o build do Dioxus CLI.

## 3. Validação
1. Validar resolução do Cargo e compilação do `mandu-mobile` com testes locais (`cargo test`).
2. Testar o empacotamento do APK via Docker container canônico `gambi.2lp.in/lumen/gost-ci-android:latest`:
   `bash scripts/package-apk.sh --apk`
3. Confirmar que `dx build` gera o APK release sem falhas de linkedição.
