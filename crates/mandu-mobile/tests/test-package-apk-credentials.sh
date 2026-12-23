#!/usr/bin/env bash
# ==============================================================================
# Suíte de contrato das credenciais de assinatura do APK (mandu#116)
# Especificação permanente: docs/dev/empacotamento-android.md
#
# Exercita os dois empacotadores — crates/mandu-mobile/scripts/package-apk.sh
# (canônico) e scripts/package-apk.sh (raiz) — em árvores-sandbox com dublês
# determinísticos de `dx`, `gradlew`, `apksigner` e `aapt` e uma keystore
# fictícia, sem toolchain Android:
#   - sem arquivo de propriedades e sem variáveis de ambiente, com keystore
#     presente: o empacotamento aborta com ERR_KEYSTORE_CREDENCIAIS_AUSENTES
#     e o `apksigner` não é invocado (não existe senha-padrão embutida);
#   - com as variáveis MANDU_KEYSTORE_PASS/MANDU_KEY_ALIAS/MANDU_KEY_PASS
#     (valores dummy): passa da etapa de credencial e assina com elas;
#   - com o arquivo de propriedades junto à keystore (valores dummy):
#     idem, pelos valores do propriedades — o caminho normal fica intacto.
# Os valores dummy abaixo são fictícios e existem só para esta suíte.
# ==============================================================================
set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CRATE_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_DIR="$(cd "$CRATE_DIR/../.." && pwd)"
MOBILE_PACKAGER_SRC="$CRATE_DIR/scripts/package-apk.sh"
CHECK_SRC="$CRATE_DIR/scripts/check-apk-version.sh"
ROOT_PACKAGER_SRC="$REPO_DIR/scripts/package-apk.sh"
VERSION_CONTENT="$(tr -d '[:space:]' < "$REPO_DIR/VERSION")"
VERSION_CODE="$(printf '%s' "$VERSION_CONTENT" | sed -E 's/.*-dev\.([0-9]+).*/\1/')"

ENV_STORE='dummy-store-pass-116'
ENV_ALIAS='dummy-alias-116'
ENV_KEY='dummy-key-pass-116'
PROP_STORE='props-store-pass-116'
PROP_ALIAS='props-alias-116'
PROP_KEY='props-key-pass-116'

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

# --- Dublês determinísticos ---------------------------------------------------
mkdir -p "$TMP_DIR/bin"
cat > "$TMP_DIR/bin/dx" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF
cat > "$TMP_DIR/bin/apksigner" <<'EOF'
#!/usr/bin/env bash
echo "apksigner $*" >> "${APKSIGNER_LOG:?APKSIGNER_LOG nao definido}"
exit 0
EOF
cat > "$TMP_DIR/bin/aapt" <<'EOF'
#!/usr/bin/env bash
if [ "${1:-}" = "dump" ] && [ "${2:-}" = "badging" ]; then
    cat "${FAKE_BADGING:?FAKE_BADGING nao definido}"
    exit 0
fi
echo "aapt duble: uso nao suportado: $*" >&2
exit 1
EOF
chmod +x "$TMP_DIR/bin/dx" "$TMP_DIR/bin/apksigner" "$TMP_DIR/bin/aapt"
FAKEBIN="$TMP_DIR/bin"

FAKE_BADGING="$TMP_DIR/badging-ok"
cat > "$FAKE_BADGING" <<EOF
package: name='in.twolp.mandu' versionCode='$VERSION_CODE' versionName='$VERSION_CONTENT' platformBuildVersionName='14'
sdkVersion:'26'
targetSdkVersion:'34'
EOF
export FAKE_BADGING

# --- Sandbox do empacotador canônico (crate) ----------------------------------
build_mobile_sandbox() {
    local sbx="$1"
    mkdir -p "$sbx/crates/mandu-mobile/scripts" \
             "$sbx/crates/mandu-mobile/assets" \
             "$sbx/crates/mandu-mobile/target/fakeproj/android/app/src/main/res" \
             "$sbx/keys" "$sbx/home"
    cp -p "$MOBILE_PACKAGER_SRC" "$sbx/crates/mandu-mobile/scripts/package-apk.sh"
    cp -p "$CHECK_SRC" "$sbx/crates/mandu-mobile/scripts/check-apk-version.sh"
    printf 'icone-falso' > "$sbx/crates/mandu-mobile/assets/icon.png"
    printf '[workspace]\n' > "$sbx/Cargo.toml"
    printf '%s\n' "$VERSION_CONTENT" > "$sbx/VERSION"
    cat > "$sbx/crates/mandu-mobile/target/fakeproj/android/app/gradlew" <<'EOF'
#!/usr/bin/env bash
mkdir -p build/outputs/apk/release
head -c 1100000 /dev/zero > build/outputs/apk/release/app-release.apk
exit 0
EOF
    chmod +x "$sbx/crates/mandu-mobile/target/fakeproj/android/app/gradlew"
    cat > "$sbx/crates/mandu-mobile/target/fakeproj/android/app/build.gradle.kts" <<'EOF'
android {
    namespace = "com.example.ManduMobile"
    defaultConfig {
        applicationId = "com.example.ManduMobile"
        versionCode = 1
        versionName = "0.0.0"
    }
    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}
EOF
    printf 'keystore-falsa' > "$sbx/keys/in_twolp_release.keystore"
}

# Executa o empacotador canônico no sandbox; "$@" são pares VAR=valor extras.
run_mobile() {
    local sbx="$1"
    shift
    : > "$sbx/apksigner.log"
    env -i PATH="$FAKEBIN:/usr/bin:/bin" HOME="$sbx/home" \
        APKSIGNER_LOG="$sbx/apksigner.log" FAKE_BADGING="$FAKE_BADGING" \
        MANDU_KEYSTORE_PATH="$sbx/keys/in_twolp_release.keystore" \
        "$@" bash "$sbx/crates/mandu-mobile/scripts/package-apk.sh" \
        > "$sbx/out.log" 2>&1
}

# --- Sandbox do empacotador da raiz -------------------------------------------
build_root_sandbox() {
    local sbx="$1"
    mkdir -p "$sbx/scripts" "$sbx/crates/mandu-mobile" "$sbx/target/dx" \
             "$sbx/keys" "$sbx/home"
    cp -p "$ROOT_PACKAGER_SRC" "$sbx/scripts/package-apk.sh"
    printf '%s\n' "$VERSION_CONTENT" > "$sbx/VERSION"
    head -c 1100000 /dev/zero > "$sbx/target/dx/mandu.apk"
    printf 'keystore-falsa' > "$sbx/keys/in_twolp_release.keystore"
}

run_root() {
    local sbx="$1"
    shift
    : > "$sbx/apksigner.log"
    env -i PATH="$FAKEBIN:/usr/bin:/bin" HOME="$sbx/home" \
        APKSIGNER_LOG="$sbx/apksigner.log" FAKE_BADGING="$FAKE_BADGING" \
        MANDU_KEYSTORE_PATH="$sbx/keys/in_twolp_release.keystore" \
        "$@" bash "$sbx/scripts/package-apk.sh" \
        > "$sbx/out.log" 2>&1
}

write_props() {
    local sbx="$1"
    cat > "$sbx/keys/in_twolp_release.properties" <<EOF
storePassword=$PROP_STORE
keyAlias=$PROP_ALIAS
keyPassword=$PROP_KEY
EOF
}

signed_with() {
    # $1 = log do apksigner, $2 = senha esperada, $3 = alias esperado
    grep -q "sign --ks" "$1" && grep -q "pass:$2" "$1" && grep -q "$3" "$1"
}

# ==============================================================================
# Empacotador canônico (crate mandu-mobile)
# ==============================================================================

# --- 1. Sem propriedades e sem ambiente: fail-fast nomeado, sem assinar -------
SBX="$TMP_DIR/mobile-sem-credencial"
build_mobile_sandbox "$SBX"
if run_mobile "$SBX"; then
    not_ok "canônico sem credencial deveria abortar (assinou ou seguiu)"
elif ! grep -q 'ERR_KEYSTORE_CREDENCIAIS_AUSENTES' "$SBX/out.log"; then
    not_ok "canônico sem credencial sem ERR_KEYSTORE_CREDENCIAIS_AUSENTES ($(tail -n 3 "$SBX/out.log"))"
elif grep -q 'sign --ks' "$SBX/apksigner.log"; then
    not_ok "canônico sem credencial invocou apksigner sign"
else
    ok "canônico sem credencial aborta com ERR_KEYSTORE_CREDENCIAIS_AUSENTES e não assina"
fi

# --- 2. Com variáveis de ambiente: assina com os valores do ambiente ----------
SBX="$TMP_DIR/mobile-com-ambiente"
build_mobile_sandbox "$SBX"
if run_mobile "$SBX" MANDU_KEYSTORE_PASS="$ENV_STORE" MANDU_KEY_ALIAS="$ENV_ALIAS" MANDU_KEY_PASS="$ENV_KEY"; then
    if signed_with "$SBX/apksigner.log" "$ENV_STORE" "$ENV_ALIAS"; then
        ok "canônico com ambiente assina com as credenciais do ambiente"
    else
        not_ok "canônico com ambiente não assinou com os valores do ambiente"
    fi
else
    not_ok "canônico com ambiente deveria concluir ($(tail -n 3 "$SBX/out.log"))"
fi

# --- 3. Com arquivo de propriedades: caminho normal intacto -------------------
SBX="$TMP_DIR/mobile-com-propriedades"
build_mobile_sandbox "$SBX"
write_props "$SBX"
if run_mobile "$SBX"; then
    if signed_with "$SBX/apksigner.log" "$PROP_STORE" "$PROP_ALIAS"; then
        ok "canônico com propriedades assina com as credenciais do arquivo"
    else
        not_ok "canônico com propriedades não assinou com os valores do arquivo"
    fi
else
    not_ok "canônico com propriedades deveria concluir ($(tail -n 3 "$SBX/out.log"))"
fi

# ==============================================================================
# Empacotador da raiz (scripts/package-apk.sh)
# ==============================================================================

# --- 4. Sem propriedades e sem ambiente: fail-fast nomeado, sem assinar -------
SBX="$TMP_DIR/raiz-sem-credencial"
build_root_sandbox "$SBX"
if run_root "$SBX"; then
    not_ok "raiz sem credencial deveria abortar (assinou ou seguiu)"
elif ! grep -q 'ERR_KEYSTORE_CREDENCIAIS_AUSENTES' "$SBX/out.log"; then
    not_ok "raiz sem credencial sem ERR_KEYSTORE_CREDENCIAIS_AUSENTES ($(tail -n 3 "$SBX/out.log"))"
elif grep -q 'sign --ks' "$SBX/apksigner.log"; then
    not_ok "raiz sem credencial invocou apksigner sign"
else
    ok "raiz sem credencial aborta com ERR_KEYSTORE_CREDENCIAIS_AUSENTES e não assina"
fi

# --- 5. Com variáveis de ambiente: assina com os valores do ambiente ----------
SBX="$TMP_DIR/raiz-com-ambiente"
build_root_sandbox "$SBX"
if run_root "$SBX" MANDU_KEYSTORE_PASS="$ENV_STORE" MANDU_KEY_ALIAS="$ENV_ALIAS" MANDU_KEY_PASS="$ENV_KEY"; then
    if signed_with "$SBX/apksigner.log" "$ENV_STORE" "$ENV_ALIAS"; then
        ok "raiz com ambiente assina com as credenciais do ambiente"
    else
        not_ok "raiz com ambiente não assinou com os valores do ambiente"
    fi
else
    not_ok "raiz com ambiente deveria concluir ($(tail -n 3 "$SBX/out.log"))"
fi

# --- 6. Com arquivo de propriedades: caminho normal intacto -------------------
SBX="$TMP_DIR/raiz-com-propriedades"
build_root_sandbox "$SBX"
write_props "$SBX"
if run_root "$SBX"; then
    if signed_with "$SBX/apksigner.log" "$PROP_STORE" "$PROP_ALIAS"; then
        ok "raiz com propriedades assina com as credenciais do arquivo"
    else
        not_ok "raiz com propriedades não assinou com os valores do arquivo"
    fi
else
    not_ok "raiz com propriedades deveria concluir ($(tail -n 3 "$SBX/out.log"))"
fi

# ==============================================================================
# Fiação: nenhum dos dois scripts carrega senha-padrão embutida
# ==============================================================================

if grep -qE 'ks-pass "pass:[^$"]' "$ROOT_PACKAGER_SRC"; then
    not_ok "script da raiz ainda passa senha literal ao apksigner"
else
    ok "script da raiz não passa senha literal ao apksigner"
fi

if grep -qE '\[ -z "\$(STORE_PASS|KEY_ALIAS|KEY_PASS)" \] && (STORE_PASS|KEY_ALIAS|KEY_PASS)="[^$"]' "$MOBILE_PACKAGER_SRC"; then
    not_ok "script canônico ainda preenche credencial com valor-padrão embutido"
else
    ok "script canônico não preenche credencial com valor-padrão embutido"
fi

for f in "$MOBILE_PACKAGER_SRC" "$ROOT_PACKAGER_SRC"; do
    if grep -q 'ERR_KEYSTORE_CREDENCIAIS_AUSENTES' "$f"; then
        ok "$(basename "$(dirname "$f")")/package-apk.sh nomeia ERR_KEYSTORE_CREDENCIAIS_AUSENTES"
    else
        not_ok "$f não nomeia ERR_KEYSTORE_CREDENCIAIS_AUSENTES"
    fi
done

echo "== test-package-apk-credentials: $PASS ok, $FAIL falhas =="
[ "$FAIL" -eq 0 ]
