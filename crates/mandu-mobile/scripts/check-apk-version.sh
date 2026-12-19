#!/usr/bin/env bash
# ==============================================================================
# Mandu — Check de versão canônica do APK (mandu#105, gost#87)
# Spec permanente: docs/dev/versao-canonica-apk.md
#
# Fonte única de duas operações:
#   check-apk-version.sh [--version-file PATH] --version-code
#       Imprime o versionCode derivado do VERSION: o contador dev do
#       trecho -dev.<N>. Sem -dev.<N>, aborta com
#       ERR_VERSION_CODE_UNDEFINED (fail-fast, GOST §2.3: nada de
#       fallback por data, hash ou composto).
#   check-apk-version.sh [--version-file PATH] <apk>
#       Confere o APK gerado contra o VERSION do commit via
#       `aapt dump badging`: pacote in.twolp.mandu, versionName idêntico
#       ao VERSION e versionCode idêntico ao derivado. Divergência
#       aborta com ERR_VERSION_DIVERGENCE. Sem aapt, aborta com
#       ERR_AAPT_AUSENTE (na CI hermética a ferramenta é da imagem do
#       runner, nunca de um passo de instalação no workflow).
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CRATE_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

# Raiz do repo: no monorepo (mandu#72) o VERSION vive dois níveis acima
# do crate; fora dele, na raiz do próprio crate.
if [ -f "$CRATE_DIR/../../VERSION" ]; then
    DEFAULT_VERSION_FILE="$(cd "$CRATE_DIR/../.." && pwd)/VERSION"
else
    DEFAULT_VERSION_FILE="$CRATE_DIR/VERSION"
fi

VERSION_FILE="$DEFAULT_VERSION_FILE"
MODE=""
APK=""

while [[ $# -gt 0 ]]; do
    case "$1" in
        --version-file)
            VERSION_FILE="$2"
            shift 2
            ;;
        --version-code)
            MODE="code"
            shift
            ;;
        -*)
            echo "ERR_VERSION_CHECK_USAGE: opcao desconhecida: $1 (ver docs/dev/versao-canonica-apk.md)" >&2
            exit 1
            ;;
        *)
            APK="$1"
            MODE="check"
            shift
            ;;
    esac
done

if [ ! -s "$VERSION_FILE" ]; then
    echo "ERR_VERSION_FILE_MISSING: arquivo VERSION ausente ou vazio em $VERSION_FILE (ver docs/dev/versao-canonica-apk.md)" >&2
    exit 1
fi
APP_VERSION="$(tr -d '[:space:]' < "$VERSION_FILE")"

# Derivação canônica: versionCode = contador dev de -dev.<N>.
if [[ "$APP_VERSION" =~ -dev\.([0-9]+) ]]; then
    VERSION_CODE="${BASH_REMATCH[1]}"
else
    echo "ERR_VERSION_CODE_UNDEFINED: VERSION '$APP_VERSION' nao traz contador -dev.<N>; versionCode canonico indefinido (ver docs/dev/versao-canonica-apk.md)" >&2
    exit 1
fi

if [ "$MODE" = "code" ]; then
    echo "$VERSION_CODE"
    exit 0
fi

if [ "$MODE" != "check" ] || [ -z "$APK" ]; then
    echo "ERR_VERSION_CHECK_USAGE: informe --version-code ou o caminho do APK (ver docs/dev/versao-canonica-apk.md)" >&2
    exit 1
fi

if [ ! -f "$APK" ]; then
    echo "ERR_VERSION_DIVERGENCE: APK nao encontrado em $APK" >&2
    exit 1
fi

# Localizar aapt (sem instalar nada: ferramenta do ambiente/imagem).
AAPT_CMD="${AAPT:-}"
if [ -z "$AAPT_CMD" ]; then
    AAPT_CMD="$(command -v aapt || true)"
fi
if [ -z "$AAPT_CMD" ] && [ -x "/opt/android-sdk/build-tools/34.0.0/aapt" ]; then
    AAPT_CMD="/opt/android-sdk/build-tools/34.0.0/aapt"
fi
if [ -z "$AAPT_CMD" ] && [ -n "${ANDROID_HOME:-}" ]; then
    AAPT_CANDIDATE="$(ls -1d "$ANDROID_HOME"/build-tools/*/aapt 2>/dev/null | sort -V | tail -n 1 || true)"
    if [ -n "$AAPT_CANDIDATE" ] && [ -x "$AAPT_CANDIDATE" ]; then
        AAPT_CMD="$AAPT_CANDIDATE"
    fi
fi
if [ -z "$AAPT_CMD" ]; then
    echo "ERR_AAPT_AUSENTE: aapt nao encontrado (PATH, /opt/android-sdk ou ANDROID_HOME/build-tools); a ferramenta pertence a imagem do runner (ver docs/dev/versao-canonica-apk.md)" >&2
    exit 1
fi

DUMP_OUT="$("$AAPT_CMD" dump badging "$APK" 2>/dev/null || true)"
PACKAGE_LINE="$(printf '%s\n' "$DUMP_OUT" | grep -m 1 '^package: ' || true)"
APK_NAME="$(printf '%s' "$PACKAGE_LINE" | sed -n "s/.*name='\([^']*\)'.*/\1/p")"
APK_CODE="$(printf '%s' "$PACKAGE_LINE" | sed -n "s/.*versionCode='\([^']*\)'.*/\1/p")"
APK_NAME_VERSION="$(printf '%s' "$PACKAGE_LINE" | sed -n "s/.*versionName='\([^']*\)'.*/\1/p")"

if [ "$APK_NAME" != "in.twolp.mandu" ] || [ "$APK_NAME_VERSION" != "$APP_VERSION" ] || [ "$APK_CODE" != "$VERSION_CODE" ]; then
    echo "ERR_VERSION_DIVERGENCE: APK diverge do VERSION do commit: esperado pacote=in.twolp.mandu versionName=$APP_VERSION versionCode=$VERSION_CODE; encontrado pacote=$APK_NAME versionName=$APK_NAME_VERSION versionCode=$APK_CODE (ver docs/dev/versao-canonica-apk.md)" >&2
    exit 1
fi

echo "✓ APK conforme a versao canonica: versionName=$APP_VERSION versionCode=$VERSION_CODE"
