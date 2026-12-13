# Especificação Técnica — Ticket #18

## perf(packager): focar empacotamento em aarch64 e cache ssd

### 1. Objetivo
Otimizar o tempo e o consumo de recursos no empacotamento do APK Android (`scripts/package-apk.sh`), estabelecendo `aarch64-linux-android` como o alvo nativo padrão de release móvel, tornando o alvo `x86_64` estritamente opcional (sob demanda) e configurando o diretório de cache do `sccache` para o SSD raiz (`/var/cache/sccache`).

### 2. Causa Raiz
1. O script de empacotamento compilava sequencialmente tanto `aarch64-linux-android` quanto `x86_64-linux-android` sempre que ambos os toolchains estavam instalados no rustup. Como os runners de CI e máquinas de desenvolvimento possuem ambos instalados, todo ciclo de build pagava o custo duplo de compilar a árvore pesada do Dioxus (457 crates).
2. O APK distribuído no catálogo da Pratilera e nos dispositivos dos usuários é consumido em smartphones e tablets com processadores ARM64 (`aarch64`). A compilação forçada de `x86_64` dobrava o tempo de máquina sem benefício para a entrega do app.
3. Variáveis de ambiente antigas ainda referenciavam o caminho legado `/media/hd2/forgejo-cache/sccache` em disco mecânico, quando o cache de alta velocidade reside agora no SSD em `/var/cache/sccache`.

### 3. Mudanças Previstas
1. **Configuração de Cache SSD no `scripts/package-apk.sh`**:
   - Detectar e priorizar `/var/cache/sccache` no SSD quando `SCCACHE_DIR` não estiver definido ou apontar para diretório inexistente.
   - Garantir que o `sccache` opere com `SCCACHE_DIRECT="true"`.
2. **Alvo Padrão Focado em `aarch64`**:
   - Compilar `aarch64-linux-android` por padrão.
   - Compilar `x86_64-linux-android` apenas quando a flag `COMPILE_X86_64=true` ou `BUILD_ALL_ARCHS=true` estiver explicitamente ativada no ambiente.
3. **Zero Paralelização Concorrente**:
   - Manter compilação sequencial controlada para não esgotar a memória e a CPU do runner de CI ou do ambiente host.
4. **Testes de Regressão e Integridade**:
   - Atualizar [tests/mobile_packaging_and_metadata_test.rs](file:///home/lumen/src/mandu-mobile/tests/mobile_packaging_and_metadata_test.rs) garantindo asserções sobre o foco padrão em `aarch64`, o gatilho opcional para `x86_64` e a resolução do cache no SSD.

### 4. Decisões de Arquitetura e Rastreabilidade (Natasha)
1. **Foco em `aarch64` vs. Compilação Multi-Arch Incondicional**:
   - *Decisão*: `aarch64` como padrão único de release, com `x86_64` condicionado a `COMPILE_X86_64=true`.
   - *Motivo*: Dispositivos móveis modernos rodam 100% sobre `aarch64`. A compilação para `x86_64` serve primariamente para emuladores x86 de desenvolvedores em desktops. Forçar `x86_64` no runner de CI dobra o tempo de CI e acarreta timeouts sem utilidade para a Pratilera.
   - *Alternativa descartada*: Paralelizar `aarch64` e `x86_64`. Descartado expressamente para evitar saturação de CPU/RAM no runner.

2. **Por que não fracionar o Mandu em múltiplos crates nem inventar C-ABI intermediária**:
   - *Decisão*: Manter o `mandu-mobile` unificado e focar na causa real do tempo de compilação (árvore do Dioxus + alvos desnecessários).
   - *Motivo*: O código do Mandu tem menos de 2.000 linhas e compila em 3 segundos. Os 450 crates vêm do Dioxus Móvel, que não pode ser isolado por C-ABI sem destruir a reatividade, templates inline e signals do Rust. Fracionar os crates adicionaria complexidade de manutenção sem reduzir um único crate do Dioxus no APK final.

### 5. Laudo de Resolução (Fase 9)
- Status: Concluído e aprovado no Quality Gate (Fase 8).
- `scripts/package-apk.sh` atualizado com resolução de SSD e alvo `aarch64` padrão.
- Testes automatizados cobrindo a integridade do comportamento.
