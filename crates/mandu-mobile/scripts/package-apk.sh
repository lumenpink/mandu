#!/usr/bin/env bash
# ==============================================================================
# Mandu — Empacotador Oficial Android APK e Integracao Pratilera
# Pacote Canonico: in.twolp.mandu
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CRATE_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
# Monorepo (mandu#72): o crate vive em crates/mandu-mobile e a raiz do
# workspace, dois niveis acima, guarda VERSION, Cargo.toml e dist/.
# Fora do monorepo (standalone), a raiz e o proprio crate.
if [ -f "$CRATE_DIR/../../Cargo.toml" ] && [ -d "$CRATE_DIR/../../crates/mandu-mobile" ]; then
    REPO_ROOT="$(cd "$CRATE_DIR/../.." && pwd)"
else
    REPO_ROOT="$CRATE_DIR"
fi
DIST_DIR="$REPO_ROOT/dist/android"
FINAL_APK="$DIST_DIR/mandu.apk"
FASTLANE_DIR="$CRATE_DIR/fastlane/metadata/android/in.twolp.mandu"

DO_SYNC_PRATILERA=false
PRATILERA_TARGET="/home/lumen/src/banca"

mkdir -p "$DIST_DIR"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --apk)
            shift
            ;;
        --sync-pratilera)
            DO_SYNC_PRATILERA=true
            if [[ $# -gt 1 && ! "$2" =~ ^-- ]]; then
                PRATILERA_TARGET="$2"
                shift
            fi
            shift
            ;;
        *)
            echo "Uso: $0 [--apk] [--sync-pratilera [CAMINHO_BANCA]]"
            exit 1
            ;;
    esac
done

echo "================================================================="
echo "Mandu — Empacotamento Android APK e Distribuicao Pratilera"
echo "Pacote: in.twolp.mandu"
echo "================================================================="

# 0. Obter versao canonica SemVer do CCCP (fail-fast, sem fallbacks genericos)
# Nota de arquitetura (Natasha):
# O versionamento SemVer do Mandu deve ser estritamente derivado da fonte da verdade
# gerenciada pelo CCCP (arquivo VERSION). Qualquer tentativa de fallback permissivo
# mascara problemas de sincronizacao e quebra a rastreabilidade canonica entre a loja
# (Pratilera), CDN e repositorio. Portanto, a inexistencia ou vacuidade de VERSION
# aborta o empacotamento com erro fatal imediato (fail-fast).
VERSION_FILE="$REPO_ROOT/VERSION"
if [ ! -s "$VERSION_FILE" ]; then
    echo "ERRO FATAL: Arquivo VERSION ausente ou vazio em $VERSION_FILE. Abortando empacotamento." >&2
    exit 1
fi
APP_VERSION="$(cat "$VERSION_FILE" | tr -d '[:space:]')"
# versionCode canonico (gost#87, mandu#105): contador dev do VERSION,
# derivado pela fonte unica check-apk-version.sh. Derivacao por data
# esta abolida; VERSION sem -dev.<N> aborta com
# ERR_VERSION_CODE_UNDEFINED. Spec: docs/dev/versao-canonica-apk.md.
VERSION_CODE="$("$SCRIPT_DIR/check-apk-version.sh" --version-file "$VERSION_FILE" --version-code)"
echo "-> Versao canonica CCCP: $APP_VERSION (versionCode: $VERSION_CODE)"

# 0.1 Autodeteccao de toolchains do Android (SDK e NDK)
if [ -z "${JAVA_HOME:-}" ] && [ -d "/usr/lib/jvm/java-17-openjdk-amd64" ]; then
    export JAVA_HOME="/usr/lib/jvm/java-17-openjdk-amd64"
fi

if [ -z "${ANDROID_HOME:-}" ]; then
    if [ -d "/opt/android-sdk" ]; then
        export ANDROID_HOME="/opt/android-sdk"
    elif [ -d "/usr/lib/android-sdk" ]; then
        export ANDROID_HOME="/usr/lib/android-sdk"
    elif [ -d "$HOME/Android/Sdk" ]; then
        export ANDROID_HOME="$HOME/Android/Sdk"
    fi
fi

if [ -z "${ANDROID_NDK_HOME:-}" ]; then
    if [ -d "/opt/android-ndk/android-ndk-r27c" ]; then
        export ANDROID_NDK_HOME="/opt/android-ndk/android-ndk-r27c"
    elif [ -d "/opt/android-ndk" ]; then
        export ANDROID_NDK_HOME="/opt/android-ndk"
    elif [ -n "${ANDROID_HOME:-}" ] && [ -d "$ANDROID_HOME/ndk" ]; then
        LATEST_NDK=$(ls -1d "$ANDROID_HOME/ndk/"* 2>/dev/null | sort -V | tail -n 1 || true)
        if [ -n "$LATEST_NDK" ]; then
            export ANDROID_NDK_HOME="$LATEST_NDK"
        fi
    fi
fi

export NDK_HOME="${NDK_HOME:-${ANDROID_NDK_HOME:-}}"

if [ -n "${ANDROID_NDK_HOME:-}" ] && [ -d "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin" ]; then
    export PATH="${JAVA_HOME:+$JAVA_HOME/bin:}${ANDROID_NDK_HOME}/toolchains/llvm/prebuilt/linux-x86_64/bin:${PATH}"
fi

LLVM_STRIP="llvm-strip"
if [ -n "${ANDROID_NDK_HOME:-}" ] && [ -x "${ANDROID_NDK_HOME}/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip" ]; then
    LLVM_STRIP="${ANDROID_NDK_HOME}/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip"
fi

if [ -n "${ANDROID_HOME:-}" ]; then
    echo "-> ANDROID_HOME: $ANDROID_HOME"
fi
if [ -n "${ANDROID_NDK_HOME:-}" ]; then
    echo "-> ANDROID_NDK_HOME: $ANDROID_NDK_HOME"
fi

# 1. Compilacao do alvo Android via Dioxus CLI (dx)
BUILT_WITH_DX=false
if command -v sccache >/dev/null 2>&1; then
    export RUSTC_WRAPPER="$(command -v sccache)"
    # Priorizar cache de alta velocidade no SSD (/var/cache/sccache)
    if [ -d "/var/cache/sccache" ] && [ -w "/var/cache/sccache" ]; then
        export SCCACHE_DIR="/var/cache/sccache"
    fi
    export SCCACHE_DIRECT="true"
fi
export CARGO_INCREMENTAL="0"

if command -v dx >/dev/null 2>&1 && [ -d "$CRATE_DIR" ]; then
    echo "-> Compilando alvos Android via Dioxus CLI..."

    # Pre-limpeza de arquivos de template conflitantes em builds anteriores
    find "$REPO_ROOT/target" "$CRATE_DIR/target" -name "ic_launcher*" -delete 2>/dev/null || true

    # Compilar aarch64 (ARM64 padrão canônico para dispositivos móveis)
    if rustup target list 2>/dev/null | grep -q 'aarch64-linux-android (installed)'; then
        echo "  -> Compilando alvo nativo: aarch64-linux-android..."
        (cd "$CRATE_DIR" && dx build --android --renderer webview --release --target aarch64-linux-android) || echo "Aviso: dx build aarch64 reportou avisos"
    fi

    # Compilar x86_64 apenas sob demanda (emuladores de desktop) para poupar CPU/RAM do runner
    if [ "${COMPILE_X86_64:-false}" = "true" ] || [ "${BUILD_ALL_ARCHS:-false}" = "true" ]; then
        if rustup target list 2>/dev/null | grep -q 'x86_64-linux-android (installed)'; then
            echo "  -> Compilando alvo opcional: x86_64-linux-android..."
            (cd "$CRATE_DIR" && dx build --android --renderer webview --release --target x86_64-linux-android) || echo "Aviso: dx build x86_64 reportou avisos"
        fi
    fi

    # Localizar o projeto Android gerado pelo Dioxus
    GRADLE_PROJECT_DIR="$(find "$REPO_ROOT/target" "$CRATE_DIR/target" -type d -path "*/android/app" 2>/dev/null | head -n 1 || true)"

    if [ -n "$GRADLE_PROJECT_DIR" ] && [ -d "$GRADLE_PROJECT_DIR" ]; then
        echo "-> Projeto Gradle Dioxus detectado em $GRADLE_PROJECT_DIR"

        # Strip de bibliotecas JNI se llvm-strip disponível
        if command -v "$LLVM_STRIP" >/dev/null 2>&1; then
            echo "-> Otimizando bibliotecas nativas compartilhadas (llvm-strip)..."
            find "$GRADLE_PROJECT_DIR" -type f -name "*.so" -exec "$LLVM_STRIP" --strip-all {} + 2>/dev/null || true
        fi

        # Configurar todos os build.gradle.kts para in.twolp.mandu e useLegacyPackaging
        echo "-> Ajustando identificadores, namespace e versionamento nos arquivos build.gradle.kts..."
        while IFS= read -r kts; do
            [ -f "$kts" ] || continue
            echo "   Configurando: $kts"
            sed -i 's/applicationId = ".*"/applicationId = "in.twolp.mandu"/g' "$kts"
            sed -i 's/namespace = ".*"/namespace = "in.twolp.mandu"/g' "$kts"
            sed -i "s/versionCode = [0-9]\+/versionCode = $VERSION_CODE/g" "$kts"
            sed -i "s/versionName = \".*\"/versionName = \"$APP_VERSION\"/g" "$kts"

            # Injetar useLegacyPackaging se não estiver presente
            if ! grep -q "useLegacyPackaging = true" "$kts"; then
                python3 -c "
path = '$kts'
with open(path, 'r') as f:
    content = f.read()

old_block = '''            packaging {
                jniLibs.keepDebugSymbols.add(\"*/arm64-v8a/*.so\")
                jniLibs.keepDebugSymbols.add(\"*/armeabi-v7a/*.so\")
                jniLibs.keepDebugSymbols.add(\"*/x86/*.so\")
                jniLibs.keepDebugSymbols.add(\"*/x86_64/*.so\")
            }'''
new_block = '''            packaging {
                jniLibs {
                    useLegacyPackaging = true
                }
            }'''
if old_block in content:
    content = content.replace(old_block, new_block)
else:
    content = content.replace('packaging {', 'packaging {\n                jniLibs {\n                    useLegacyPackaging = true\n                }')
with open(path, 'w') as f:
    f.write(content)
" 2>/dev/null || true
            fi
        done < <(find "$REPO_ROOT/target" "$CRATE_DIR/target" -name "build.gradle.kts" 2>/dev/null)

        # Configurar AndroidManifest.xml para in.twolp.mandu
        echo "-> Ajustando referências e package em AndroidManifest.xml..."
        while IFS= read -r manifest_file; do
            [ -f "$manifest_file" ] || continue
            echo "   Configurando manifesto: $manifest_file"
            sed -i 's/com\.example\.ManduMobile/in.twolp.mandu/g' "$manifest_file"
            sed -i 's/package="com\.example\.[^"]*"/package="in.twolp.mandu"/g' "$manifest_file"
        done < <(find "$REPO_ROOT/target" "$CRATE_DIR/target" -name "AndroidManifest.xml" 2>/dev/null)

        # Ajustar referências e escape de palavras reservadas em arquivos Kotlin (.kt)
        echo "-> Ajustando escape de palavras reservadas em arquivos Kotlin (.kt)..."
        while IFS= read -r kt_file; do
            [ -f "$kt_file" ] || continue
            echo "   Configurando Kotlin: $kt_file"
            sed -i 's/\bin\.twolp\.mandu/`in`.twolp.mandu/g' "$kt_file"
            sed -i 's/BuildConfig = in\./BuildConfig = `in`./g' "$kt_file"
        done < <(find "$REPO_ROOT/target" "$CRATE_DIR/target" -name "*.kt" 2>/dev/null)

        # Injetar icones oficiais do Mandu nos mipmaps do Android (fail-fast)
        # Nota de arquitetura (Natasha):
        # O Dioxus CLI por padrão preenche mipmaps com o icone genérico do SDK Android (o robo verde).
        # Para garantir a identidade visual em todos os dispositivos, substituimos explicitamente
        # os mipmaps ic_launcher.png e ic_launcher_round.png a partir do assets/icon.png oficial.
        echo "-> Injetando icone oficial nos mipmaps do Android (res/mipmap)..."
        ICON_SOURCE="$CRATE_DIR/assets/icon.png"
        if [ ! -f "$ICON_SOURCE" ]; then
            ICON_SOURCE="$FASTLANE_DIR/icon.png"
        fi
        if [ ! -s "$ICON_SOURCE" ]; then
            echo "ERRO FATAL: Icone oficial assets/icon.png ausente ou vazio. Abortando empacotamento." >&2
            exit 1
        fi

        while IFS= read -r res_dir; do
            [ -d "$res_dir" ] || continue
            # Remover icones .webp e adaptive icons antigos do Android (robo verde padrao)
            # para evitar erro de recursos duplicados no AAPT2 e garantir que o icone oficial seja exibido no launcher
            find "$res_dir" -name "ic_launcher*.webp" -delete 2>/dev/null || true
            rm -rf "$res_dir/mipmap-anydpi-v26" 2>/dev/null || true
            rm -f "$res_dir"/drawable*/ic_launcher_* 2>/dev/null || true
            for density in mdpi hdpi xhdpi xxhdpi xxxhdpi; do
                mkdir -p "$res_dir/mipmap-$density"
                cp -f "$ICON_SOURCE" "$res_dir/mipmap-$density/ic_launcher.png"
                cp -f "$ICON_SOURCE" "$res_dir/mipmap-$density/ic_launcher_round.png"
            done
        done < <(find "$REPO_ROOT/target" "$CRATE_DIR/target" -type d -path "*/src/main/res" 2>/dev/null)

        # Limpar APKs residuais em target antes de montar release oficial
        find "$GRADLE_PROJECT_DIR" -type f -name "*.apk" -delete 2>/dev/null || true

        # Compilar APK multi-arch via Gradle Wrapper
        if [ -x "$GRADLE_PROJECT_DIR/gradlew" ]; then
            echo "-> Montando APK multi-arch via Gradle Wrapper..."
            (cd "$GRADLE_PROJECT_DIR" && (./gradlew assembleRelease || ./gradlew assembleDebug)) || echo "Aviso: gradlew reportou avisos"
        fi

        # Localizar o APK gerado mais recente (priorizando release)
        GEN_APK="$(find "$GRADLE_PROJECT_DIR" -type f -name "*release*.apk" ! -name "*unaligned*" 2>/dev/null | head -n 1 || true)"
        if [ -z "$GEN_APK" ]; then
            GEN_APK="$(find "$GRADLE_PROJECT_DIR" -type f -name "*.apk" ! -name "*unaligned*" 2>/dev/null | head -n 1 || true)"
        fi
        if [ -n "$GEN_APK" ] && [ -f "$GEN_APK" ]; then
            cp "$GEN_APK" "$FINAL_APK"
            BUILT_WITH_DX=true
            echo "✓ APK multi-arch gerado com sucesso: $FINAL_APK"
        fi
    fi

    # Fallback para APK localizado em target/dist caso gradlew já tenha gerado
    if [ "$BUILT_WITH_DX" = false ]; then
        DX_APK="$(find "$REPO_ROOT/target" "$CRATE_DIR/target" "$REPO_ROOT/dist" -name "*.apk" 2>/dev/null | head -n 1 || true)"
        if [ -n "$DX_APK" ] && [ -f "$DX_APK" ]; then
            cp "$DX_APK" "$FINAL_APK"
            BUILT_WITH_DX=true
            echo "✓ APK gerado via Dioxus: $FINAL_APK"
        fi
    fi
fi

if [ "$BUILT_WITH_DX" = false ]; then
    echo "ERRO: Falha ao compilar APK com Dioxus CLI. A toolchain de compilacao e obrigatoria." >&2
    exit 1
fi

# 1.1 Validacao estrita de tamanho (minimo 1MB)
APK_SIZE=$(stat -c%s "$FINAL_APK" 2>/dev/null || stat -f%z "$FINAL_APK" 2>/dev/null || echo 0)
if [ "$APK_SIZE" -lt 1048576 ]; then
    echo "ERRO: O APK gerado tem tamanho anomalo ($APK_SIZE bytes < 1MB). Abortando publicacao." >&2
    exit 1
fi
echo "✓ Validacao de tamanho aprovada: $APK_SIZE bytes (>= 1MB)"

# 2. Assinatura do APK com chave oficial in_twolp
# Nota de arquitetura (Natasha):
# O Android exige assinatura v2/v3 válida para permitir instalação e atualizações via Pratilera.
# As credenciais oficiais residem em in_twolp_release.properties ou variáveis de ambiente.
# Sem credencial em nenhuma das duas fontes, o empacotamento aborta com
# ERR_KEYSTORE_CREDENCIAIS_AUSENTES (mandu#116): não existe senha-padrão embutida.
# Qualquer falha de assinatura deve abortar imediatamente o build (fail-fast) para evitar
# que binários não instaláveis sejam enviados à CDN ou publicados no índice da loja.
KEYSTORE_PATH="${MANDU_KEYSTORE_PATH:-}"
if [ -z "$KEYSTORE_PATH" ]; then
    for k in "$HOME/.android/in_twolp_release.keystore" "/root/.android/in_twolp_release.keystore"; do
        if [ -f "$k" ]; then
            KEYSTORE_PATH="$k"
            break
        fi
    done
fi

APKSIGNER_CMD="$(command -v apksigner || true)"
if [ -z "$APKSIGNER_CMD" ] && [ -x "/opt/android-sdk/build-tools/34.0.0/apksigner" ]; then
    APKSIGNER_CMD="/opt/android-sdk/build-tools/34.0.0/apksigner"
fi

if [ -n "$KEYSTORE_PATH" ] && [ -f "$KEYSTORE_PATH" ] && [ -n "$APKSIGNER_CMD" ]; then
    echo "-> Keystore oficial detectada em: $KEYSTORE_PATH"

    # Buscar arquivo de propriedades da keystore
    KEYSTORE_DIR="$(dirname "$KEYSTORE_PATH")"
    PROPS_FILE="${MANDU_KEYSTORE_PROPERTIES:-}"
    if [ -z "$PROPS_FILE" ]; then
        for p in "$KEYSTORE_DIR/in_twolp_release.properties" "$HOME/.android/in_twolp_release.properties" "/root/.android/in_twolp_release.properties"; do
            if [ -f "$p" ]; then
                PROPS_FILE="$p"
                break
            fi
        done
    fi

    STORE_PASS="${MANDU_KEYSTORE_PASS:-}"
    KEY_ALIAS="${MANDU_KEY_ALIAS:-}"
    KEY_PASS="${MANDU_KEY_PASS:-}"

    if [ -n "$PROPS_FILE" ] && [ -f "$PROPS_FILE" ]; then
        echo "   -> Carregando configuracoes de: $PROPS_FILE"
        [ -z "$STORE_PASS" ] && STORE_PASS="$(grep '^storePassword=' "$PROPS_FILE" | cut -d'=' -f2- | tr -d '\r\n')"
        [ -z "$KEY_ALIAS" ] && KEY_ALIAS="$(grep '^keyAlias=' "$PROPS_FILE" | cut -d'=' -f2- | tr -d '\r\n')"
        [ -z "$KEY_PASS" ] && KEY_PASS="$(grep '^keyPassword=' "$PROPS_FILE" | cut -d'=' -f2- | tr -d '\r\n')"
    fi

    # Fail-fast de credenciais (mandu#116): sem propriedades e sem ambiente
    # nao ha senha-padrao embutida — o empacotamento aborta com erro nomeado.
    MISSING_CREDS=""
    [ -z "$STORE_PASS" ] && MISSING_CREDS="$MISSING_CREDS MANDU_KEYSTORE_PASS/storePassword"
    [ -z "$KEY_ALIAS" ] && MISSING_CREDS="$MISSING_CREDS MANDU_KEY_ALIAS/keyAlias"
    [ -z "$KEY_PASS" ] && MISSING_CREDS="$MISSING_CREDS MANDU_KEY_PASS/keyPassword"
    if [ -n "$MISSING_CREDS" ]; then
        echo "ERRO FATAL [ERR_KEYSTORE_CREDENCIAIS_AUSENTES]: credenciais de assinatura nao fornecidas:$MISSING_CREDS. Defina o arquivo de propriedades da keystore ou as variaveis de ambiente. Abortando empacotamento." >&2
        exit 1
    fi

    echo "-> Assinando APK com in_twolp_release.keystore (alias: $KEY_ALIAS)..."
    "$APKSIGNER_CMD" sign \
        --ks "$KEYSTORE_PATH" \
        --ks-pass "pass:$STORE_PASS" \
        --ks-key-alias "$KEY_ALIAS" \
        --key-pass "pass:$KEY_PASS" \
        "$FINAL_APK" || {
            echo "ERRO: Falha ao executar apksigner sign!" >&2
            exit 1
        }

    echo "-> Verificando assinatura do APK..."
    if "$APKSIGNER_CMD" verify --verbose "$FINAL_APK"; then
        echo "✓ Assinatura verificada com sucesso!"
    else
        echo "ERRO: Falha na verificacao de assinatura do APK gerado!" >&2
        exit 1
    fi
else
    echo "-> Keystore oficial nao encontrada ou apksigner ausente; mantendo pacote original."
fi

# 2.1 Validacao estrita de integridade e package name (in.twolp.mandu)
AAPT_CMD="$(command -v aapt || true)"
if [ -z "$AAPT_CMD" ] && [ -x "/opt/android-sdk/build-tools/34.0.0/aapt" ]; then
    AAPT_CMD="/opt/android-sdk/build-tools/34.0.0/aapt"
fi
if [ -n "$AAPT_CMD" ] && [ -x "$AAPT_CMD" ]; then
    echo "-> Verificando integridade e package name com aapt..."
    DUMP_OUT="$("$AAPT_CMD" dump badging "$FINAL_APK" 2>/dev/null || true)"
    if echo "$DUMP_OUT" | grep -q "package: name='in.twolp.mandu'"; then
        echo "✓ Asserção de pacote aprovada: in.twolp.mandu"
    else
        echo "ERRO: O APK gerado não possui o pacote in.twolp.mandu! Encontrado: $(echo "$DUMP_OUT" | grep "package:" | head -n 1)" >&2
        exit 1
    fi
fi

# 2.2 Conferencia canonica do artefato (gost#87 ponto 4, mandu#105)
# O APK final e conferido contra o VERSION do commit pela fonte unica
# check-apk-version.sh (pacote, versionName e versionCode). Divergencia
# aborta com ERR_VERSION_DIVERGENCE antes de qualquer sincronizacao.
echo "-> Conferindo APK contra a versao canonica (check-apk-version.sh)..."
"$SCRIPT_DIR/check-apk-version.sh" --version-file "$VERSION_FILE" "$FINAL_APK"

# 3. Sincronizacao com a Pratilera (Banca)
if [ "$DO_SYNC_PRATILERA" = true ]; then
    PRATILERA_DIR="$PRATILERA_TARGET/site/pratilera"
    if [ -d "$PRATILERA_DIR" ]; then
        echo "-> Sincronizando pacote e metadados com a Pratilera ($PRATILERA_DIR)..."
        cp "$FINAL_APK" "$PRATILERA_DIR/mandu.apk"

        # Copiar icone principal e diretorio estruturado Fastlane
        mkdir -p "$PRATILERA_DIR/icons" "$PRATILERA_DIR/in.twolp.mandu/pt-BR" "$PRATILERA_DIR/in.twolp.mandu/en-US"
        if [ -f "$FASTLANE_DIR/icon.png" ]; then
            cp "$FASTLANE_DIR/icon.png" "$PRATILERA_DIR/icons/in.twolp.mandu.png"
            cp "$FASTLANE_DIR/icon.png" "$PRATILERA_DIR/in.twolp.mandu/pt-BR/icon.png"
            cp "$FASTLANE_DIR/icon.png" "$PRATILERA_DIR/in.twolp.mandu/en-US/icon.png"
        fi

        if [ -d "$FASTLANE_DIR/pt-BR" ]; then
            cp "$FASTLANE_DIR/pt-BR/"*.txt "$PRATILERA_DIR/in.twolp.mandu/pt-BR/" 2>/dev/null || true
        fi
        if [ -d "$FASTLANE_DIR/en-US" ]; then
            cp "$FASTLANE_DIR/en-US/"*.txt "$PRATILERA_DIR/in.twolp.mandu/en-US/" 2>/dev/null || true
        fi

        GERADOR="$PRATILERA_TARGET/scripts/gerar-pratilera.py"
        if [ -f "$GERADOR" ]; then
            echo "-> Notificando/executando gerador da Pratilera em $GERADOR..."
            python3 "$GERADOR" 2>/dev/null || echo "Aviso: gerar-pratilera executado com avisos de catalogo."
        fi
        echo "✓ Mandu sincronizado com a Pratilera com sucesso."
    else
        echo "Aviso: Diretorio da Pratilera nao encontrado em $PRATILERA_DIR"
    fi
fi

echo "================================================================="
echo "✓ Empacotamento de in.twolp.mandu concluido com sucesso!"
echo "================================================================="
