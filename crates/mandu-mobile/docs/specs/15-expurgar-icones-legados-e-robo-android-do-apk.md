# Especificação Técnica — Ticket #15

## fix(android): expurgar icones legados e robo android do apk

### 1. Objetivo
Garantir que o APK gerado para Android não carregue referências, arquivos `.webp` conflitantes ou `adaptive-icon` vetoriais que exibam o robô verde padrão do Android em aparelhos com Android 8.0+ (API 26+), forçando a apresentação visual exclusiva do ícone oficial do Mandu em todas as densidades.

### 2. Causa Raiz
1. O template base de scaffolding Android do Dioxus CLI cria `mipmap-anydpi-v26/ic_launcher.xml` e `ic_launcher_round.xml` apontando para `@drawable/ic_launcher_foreground`.
2. O arquivo `@drawable/ic_launcher_foreground` continha um vetor XML representando o robô padrão do Android (cabeça redonda com duas antenas e olhos).
3. No Android 8.0+ (API 26 e superior), o sistema operacional do dispositivo prioriza recursos em `mipmap-anydpi-v26` em detrimento dos bitmaps PNG em pastas `mipmap-*dpi`. Por causa disso, mesmo com os arquivos `ic_launcher.png` injetados nas pastas de densidade, o launcher do sistema carregava e exibia o robô verde.
4. Adicionalmente, quando o script `package-apk.sh` injetava arquivos `.png` nos diretórios `mipmap-*dpi` que já continham `ic_launcher.webp` criados pelo template do Dioxus, o compilador de recursos AAPT2 abortava com erro fatal `Duplicate resources: [mipmap-.../ic_launcher]`.

### 3. Mudanças Previstas
1. **Limpeza Prévia e Expurgamento no `scripts/package-apk.sh`**:
   - Antes do comando `dx build`, remover preventivamente qualquer arquivo residual `ic_launcher*.webp` em `target/`.
   - Na etapa de injeção de ícones oficiais:
     - Remover todos os arquivos `ic_launcher*.webp` existentes em cada pasta de recursos `res/`.
     - Deletar o diretório `mipmap-anydpi-v26` para impedir que o launcher utilize o adaptive icon legado.
     - Remover arquivos de vetores legados `drawable*/ic_launcher_*` que desenham o robô do Android.
     - Copiar deterministicamente o [assets/icon.png](file:///home/lumen/src/mandu-mobile/assets/icon.png) oficial para `ic_launcher.png` e `ic_launcher_round.png` em todas as densidades (`mdpi`, `hdpi`, `xhdpi`, `xxhdpi`, `xxxhdpi`).
2. **Garantia de Regressão e Qualidade**:
   - Atualizar [tests/mobile_packaging_and_metadata_test.rs](file:///home/lumen/src/mandu-mobile/tests/mobile_packaging_and_metadata_test.rs) com asserção explícita de remoção de `ic_launcher*.webp` e `mipmap-anydpi-v26`.
   - Validar via `aapt dump badging` que o APK de release declara apenas `application-icon-*: 'res/*.png'`.

### 4. Decisões de Arquitetura e Rastreabilidade (Natasha)
1. **Remoção de `mipmap-anydpi-v26` vs. Geração Dinâmica de Adaptive Icon**:
   - *Decisão*: Remover completamente a pasta `mipmap-anydpi-v26` e os drawables do robô verde, delegando ao Android a resolução dos bitmaps canônicos `ic_launcher.png` em `res/mipmap-*dpi`.
   - *Motivo*: O Android 8.0+ manipula nativamente ícones legados de bitmap caso não encontre `mipmap-anydpi-v26`, enquadrando-os no contêiner adaptativo do launcher sem distorção. A tentativa de sintetizar um vetor adaptive-icon a partir de um PNG requer ferramentas adicionais e gera riscos de artefatos visuais ou quebras em diferentes fabricantes.
   - *Alternativa descartada*: Manter `mipmap-anydpi-v26` apontando para o vetor do robô. Absolutamente descartada pois exibia o robô verde no launcher dos usuários.

2. **Limpeza em Dois Estágios (Pré e Pós Build Dioxus)**:
   - *Decisão*: Executar `find -name "ic_launcher*.webp" -delete` antes do `dx build` e novamente na fase de injeção antes do `gradlew assemble`.
   - *Motivo*: Se o diretório `target` já tiver sido utilizado em um empacotamento anterior, o `dx build` dispara o Gradle internamente e falharia imediatamente antes mesmo de alcançar a etapa de injeção caso os `.png` e `.webp` coexistissem.

### 5. Laudo de Resolução (Fase 9)
- Status: Concluído e aprovado no Quality Gate (Fase 8).
- `scripts/package-apk.sh` atualizado e testado.
- Testes de integridade aprovados (55 testes passando).
- `aapt dump badging` do APK de release confirma resolução de ícone PNG oficial e ausência do robô verde.
