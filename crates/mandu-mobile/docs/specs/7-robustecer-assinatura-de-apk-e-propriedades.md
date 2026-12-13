# Especificação Técnica — Ticket #7

## fix(android): robustecer assinatura de apk e propriedades de keystore

### 1. Objetivo
Garantir que todo APK Android gerado pelo fluxo de empacotamento seja assinado de forma válida e verificável com a chave oficial `in_twolp_release.keystore`, realizando a leitura dinâmica e segura das credenciais a partir de `in_twolp_release.properties` ou de variáveis de ambiente (`MANDU_KEYSTORE_PASS`, `MANDU_KEY_ALIAS`, `MANDU_KEY_PASS`), e bloqueando com erro fatal qualquer tentativa de publicação de APK sem assinatura íntegra.

### 2. Causa Raiz
No script `scripts/package-apk.sh`, a invocação do `apksigner sign` usava uma senha mockada hardcoded (`--ks-pass "pass:in_twolp"`), incompatível com o segredo real contido no arquivo `~/.android/in_twolp_release.properties` (`storePassword=Xm4ez...`, `keyAlias=in_twolp`, `keyPassword=Xm4ez...`).
Além disso:
1. O comando `apksigner sign` redirecionava erros para `2>/dev/null`, ocultando a falha de autenticação.
2. O comando subsequente `apksigner verify` emitia aviso/erro, mas o script continuava a execução normalmente sem abortar, permitindo que um APK unsigned fosse publicado na CDN/bucket R2. No Android, binários não assinados são rejeitados pelo sistema operacional com `INSTALL_PARSE_FAILED_NO_CERTIFICATES`.

### 3. Mudanças Previstas
1. **`scripts/package-apk.sh`**:
   - Detectar a presença do arquivo de propriedades da keystore (`in_twolp_release.properties`) no diretório do arquivo `.keystore` ou nos caminhos canônicos (`$HOME/.android`, `/root/.android`).
   - Fazer parsing de `storePassword`, `keyAlias` e `keyPassword` respeitando precedência de variáveis de ambiente (`MANDU_KEYSTORE_PASS`, `MANDU_KEY_ALIAS`, `MANDU_KEY_PASS`).
   - Chamar `apksigner sign` fornecendo `--ks`, `--ks-pass`, `--ks-key-alias` e `--key-pass`.
   - Implementar verificação estrita de assinatura (`apksigner verify --verbose`): se falhar ou se a assinatura não for validada, o script deve emitir mensagem descritiva para stderr e falhar imediatamente com `exit 1`.
2. **`tests/mobile_packaging_and_metadata_test.rs`**:
   - Adicionar asserções unitárias validando a presença do parsing de propriedades e suporte a `in_twolp_release.properties`.
   - Validar que o comando `apksigner` inclui os parâmetros de alias e key-pass.
   - Validar que a verificação de assinatura não é tolerante a falhas (possui tratamento de erro obrigatório com `exit 1`).
3. **`tests/mobile_mutation_edge_cases_test.rs`**:
   - Adicionar casos de mutação assegurando que mutantes que reintroduzem supressão cega de erro ou ignoram falha do apksigner são aniquilados.
