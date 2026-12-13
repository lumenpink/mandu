# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Features
- inicializar repositorio mandu-mobile desacoplado (closes #1 - ph9)
- auditar e aprovar quality gate do mandu-mobile (ref #1 - ph8)
- adicionar teste de mutacao mobile (ref #1 - ph7)
- refatorar provedores e tipagem mobile (ref #1 - ph6)
- implementar pacote standalone mandu-mobile (ref #1 - ph5)
- adicionar teste de configuracao standalone (ref #1 - ph4)
- especificar arquitetura do mandu-mobile desacoplado (ref #1 - ph3)

### Bug Fixes
- restaurar versao dev canonica e fail-fast no packager (closes #8 - ph9)
- robustecer assinatura e propriedades apk (closes #7 - ph9)
- **android:** aprovar quality gate e formatacao (ref #7 - ph8)
- **android:** ler properties e assinar apk (ref #7 - ph5)
- escapar palavra reservada in no buildconfig (closes #6 - ph9)
- **android:** aprovar quality gate do escape kotlin (ref #6 - ph8)
- **android:** aplicar escape kotlin no buildconfig (ref #6 - ph5)
- ajustar identifier e selecao de release apk (closes #5 - ph9)
- **android:** aprovar quality gate do release apk (ref #5 - ph8)
- **android:** aplicar identifier e selecao de release apk (ref #5 - ph5)
- injetar namespace e atualizar manifestos (closes #4 - ph9)
- **android:** aprovar quality gate de namespace (ref #4 - ph8)
- **android:** injetar namespace e atualizar manifestos (ref #4 - ph5)
- empacotar multi-alvo e id in.twolp.mandu (closes #3 - ph9)
- **android:** aprovar quality gate do empacotamento (ref #3 - ph8)
- **android:** empacotar multi-alvo e id canonico (ref #3 - ph5)
- corrigir resolucao de raiz e auth container (closes #2 - ph9)
- **ci:** auditar e aprovar quality gate do packaging (ref #2 - ph8)
- **ci:** corrigir resolucao de raiz e auth container (ref #2 - ph5)

### Refactoring
- **android:** documentar fail fast da assinatura (ref #7 - ph6)
- **android:** documentar escape kotlin no activity (ref #6 - ph6)
- **android:** padronizar formatacao e selecao de apk (ref #5 - ph6)
- **android:** padronizar formatacao (ref #4 - ph6)
- **android:** padronizar formatacao de testes (ref #3 - ph6)
- **ci:** padronizar formatacao e packaging (ref #2 - ph6)

### Documentation
- **android:** especificar assinatura e propriedades apk (ref #7 - ph3)
- **android:** especificar escape kotlin no buildconfig (ref #6 - ph3)
- **android:** especificar correcao de identifier e apk (ref #5 - ph3)
- **android:** especificar correcao de package id (ref #4 - ph3)
- **android:** especificar empacotamento (ref #3 - ph3)
- **spec:** especificar correcao de caminho apk e auth (ref #2 - ph3)

### Testing
- **android:** adicionar mutacao para assinatura estrita (ref #7 - ph7)
- **android:** asserir parsing de keystore e erro estrito (ref #7 - ph4)
- **android:** adicionar mutacao para escape kotlin (ref #6 - ph7)
- **android:** adicionar testes para escape kotlin (ref #6 - ph4)
- **android:** adicionar mutacao para release apk (ref #5 - ph7)
- **android:** adicionar testes para identifier e apk (ref #5 - ph4)
- **android:** adicionar teste de mutacao para namespace (ref #4 - ph7)
- **android:** adicionar teste para namespace e manifest (ref #4 - ph4)
- **android:** adicionar testes de mutacao (ref #3 - ph7)
- **android:** adicionar testes para empacotamento (ref #3 - ph4)
- **ci:** adicionar teste de mutacao para empacotamento (ref #2 - ph7)
- **ci:** testes de caminho apk e auth container (ref #2 - ph4)

### Maintenance
- **ci:** desativar rustc wrapper em ci para evitar conflito de daemon
- **mobile:** atualizar cargo lock sem mandu-core
- **mobile:** desacoplar mandu-core de mandu-mobile e otimizar wasm
- **mobile:** scaffold inicial do repositorio mandu-mobile
