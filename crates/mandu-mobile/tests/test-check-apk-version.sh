#!/usr/bin/env bash
# ==============================================================================
# Suíte de contrato do check de versão canônica do APK (mandu#105, gost#87)
# Especificação permanente: docs/dev/versao-canonica-apk.md
#
# Exercita crates/mandu-mobile/scripts/check-apk-version.sh com um dublê
# determinístico de `aapt` (sem toolchain Android) e fixtures de badging:
#   - derivação do versionCode a partir do contador dev do VERSION;
#   - fail-fast ERR_VERSION_CODE_UNDEFINED sem trecho -dev.<N>;
#   - APK conforme passa; versionName/versionCode/pacote divergentes
#     falham com ERR_VERSION_DIVERGENCE;
#   - fiação do empacotador: nada de versionCode por data e invocação do
#     check antes da sincronização com a Pratilera.
# ==============================================================================
set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CRATE_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
CHECK="$CRATE_DIR/scripts/check-apk-version.sh"
PACKAGER="$CRATE_DIR/scripts/package-apk.sh"

PASS=0
FAIL=0

ok() {
    PASS=$((PASS + 1))
    echo "ok - $1"
}

not_ok() {
    FAIL=$((FAIL + 1))
    echo "FALHA - $1" >&2
}

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

# --- Dublê determinístico de aapt -------------------------------------------
# Imprime o conteúdo de $FAKE_BADGING quando chamado como `aapt dump badging`.
mkdir -p "$TMP_DIR/bin"
cat > "$TMP_DIR/bin/aapt" <<'EOF'
#!/usr/bin/env bash
if [ "${1:-}" = "dump" ] && [ "${2:-}" = "badging" ]; then
    cat "${FAKE_BADGING:?FAKE_BADGING nao definido}"
    exit 0
fi
echo "aapt duble: uso nao suportado: $*" >&2
exit 1
EOF
chmod +x "$TMP_DIR/bin/aapt"
export PATH="$TMP_DIR/bin:$PATH"

write_badging() {
    # $1 = arquivo de saída, $2 = versionCode, $3 = versionName, $4 = pacote
    cat > "$1" <<EOF
package: name='$4' versionCode='$2' versionName='$3' platformBuildVersionName='14'
sdkVersion:'26'
targetSdkVersion:'34'
EOF
}

VERSION_DEV="$TMP_DIR/VERSION-dev"
printf '0.1.0-dev.437+20261212.194eb07\n' > "$VERSION_DEV"
VERSION_STABLE="$TMP_DIR/VERSION-stable"
printf '0.1.0\n' > "$VERSION_STABLE"
FAKE_APK="$TMP_DIR/mandu.apk"
printf 'apk-falso-para-o-duble-de-aapt' > "$FAKE_APK"

# --- 1. Derivação: contador dev vira versionCode ----------------------------
OUT="$("$CHECK" --version-file "$VERSION_DEV" --version-code 2>"$TMP_DIR/err")"
if [ "$OUT" = "437" ]; then
    ok "versionCode derivado do contador dev (437)"
else
    not_ok "versionCode derivado do contador dev (esperado 437, obtido '$OUT': $(cat "$TMP_DIR/err"))"
fi

# --- 2. Fail-fast: VERSION sem -dev.<N> --------------------------------------
OUT="$("$CHECK" --version-file "$VERSION_STABLE" --version-code 2>"$TMP_DIR/err")"
if [ -z "$OUT" ] && grep -q 'ERR_VERSION_CODE_UNDEFINED' "$TMP_DIR/err"; then
    ok "VERSION estável aborta com ERR_VERSION_CODE_UNDEFINED"
else
    not_ok "VERSION estável deveria abortar com ERR_VERSION_CODE_UNDEFINED (saída '$OUT', erro: $(cat "$TMP_DIR/err"))"
fi

# --- 3. Check conforme --------------------------------------------------------
export FAKE_BADGING="$TMP_DIR/badging-ok"
write_badging "$FAKE_BADGING" 437 '0.1.0-dev.437+20261212.194eb07' 'in.twolp.mandu'
if "$CHECK" --version-file "$VERSION_DEV" "$FAKE_APK" >"$TMP_DIR/out" 2>"$TMP_DIR/err"; then
    ok "APK conforme ao VERSION passa no check"
else
    not_ok "APK conforme deveria passar ($(cat "$TMP_DIR/err"))"
fi

# --- 4. Vermelho: versionName divergente (o caso dev.140 publicado) ----------
export FAKE_BADGING="$TMP_DIR/badging-name"
write_badging "$FAKE_BADGING" 437 '0.1.0-dev.140+20261116.874ff0e' 'in.twolp.mandu'
if "$CHECK" --version-file "$VERSION_DEV" "$FAKE_APK" >"$TMP_DIR/out" 2>"$TMP_DIR/err"; then
    not_ok "versionName divergente deveria falhar"
elif grep -q 'ERR_VERSION_DIVERGENCE' "$TMP_DIR/err"; then
    ok "versionName divergente falha com ERR_VERSION_DIVERGENCE"
else
    not_ok "versionName divergente sem ERR_VERSION_DIVERGENCE ($(cat "$TMP_DIR/err"))"
fi

# --- 5. Vermelho: versionCode por data (o caso 26111607 publicado) -----------
export FAKE_BADGING="$TMP_DIR/badging-code"
write_badging "$FAKE_BADGING" 26111607 '0.1.0-dev.437+20261212.194eb07' 'in.twolp.mandu'
if "$CHECK" --version-file "$VERSION_DEV" "$FAKE_APK" >"$TMP_DIR/out" 2>"$TMP_DIR/err"; then
    not_ok "versionCode por data deveria falhar"
elif grep -q 'ERR_VERSION_DIVERGENCE' "$TMP_DIR/err"; then
    ok "versionCode por data falha com ERR_VERSION_DIVERGENCE"
else
    not_ok "versionCode por data sem ERR_VERSION_DIVERGENCE ($(cat "$TMP_DIR/err"))"
fi

# --- 6. Vermelho: pacote divergente -------------------------------------------
export FAKE_BADGING="$TMP_DIR/badging-pkg"
write_badging "$FAKE_BADGING" 437 '0.1.0-dev.437+20261212.194eb07' 'com.example.mandu'
if "$CHECK" --version-file "$VERSION_DEV" "$FAKE_APK" >"$TMP_DIR/out" 2>"$TMP_DIR/err"; then
    not_ok "pacote divergente deveria falhar"
elif grep -q 'ERR_VERSION_DIVERGENCE' "$TMP_DIR/err"; then
    ok "pacote divergente falha com ERR_VERSION_DIVERGENCE"
else
    not_ok "pacote divergente sem ERR_VERSION_DIVERGENCE ($(cat "$TMP_DIR/err"))"
fi

# --- 7. Sem aapt: ERR_AAPT_AUSENTE (nada de instalar em runtime) --------------
export FAKE_BADGING="$TMP_DIR/badging-ok"
write_badging "$FAKE_BADGING" 437 '0.1.0-dev.437+20261212.194eb07' 'in.twolp.mandu'
mkdir -p "$TMP_DIR/sem-aapt"
for tool in bash cat grep sed tr ls sort tail dirname; do
    ln -s "$(command -v "$tool")" "$TMP_DIR/sem-aapt/$tool"
done
OUT="$(env -i PATH="$TMP_DIR/sem-aapt" HOME="$TMP_DIR" "$CHECK" --version-file "$VERSION_DEV" "$FAKE_APK" 2>&1)"
if printf '%s' "$OUT" | grep -q 'ERR_AAPT_AUSENTE'; then
    ok "sem aapt o check aborta com ERR_AAPT_AUSENTE"
else
    not_ok "sem aapt o check deveria abortar com ERR_AAPT_AUSENTE (obtido: $OUT)"
fi

# --- 8. Fiação do empacotador --------------------------------------------------
if grep -q 'VERSION_CODE="$(date' "$PACKAGER"; then
    not_ok "package-apk.sh ainda deriva versionCode de date"
else
    ok "package-apk.sh não deriva versionCode de date"
fi

if grep -q 'check-apk-version.sh' "$PACKAGER"; then
    ok "package-apk.sh invoca check-apk-version.sh"
else
    not_ok "package-apk.sh não invoca check-apk-version.sh"
fi

echo "== test-check-apk-version: $PASS ok, $FAIL falhas =="
[ "$FAIL" -eq 0 ]
