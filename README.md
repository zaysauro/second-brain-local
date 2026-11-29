# Second Brain Local (SBL)

Aplicativo desktop local-first para organizar conhecimento pessoal com IA local. Desenvolvido para macOS e Windows com Tauri 2, Rust, React, TypeScript e SQLite.

## Começar no Mac

Consulte [o guia de instalação macOS](docs/MACOS-QUICKSTART.md). Com os pré-requisitos instalados:

```bash
git clone https://github.com/zaysauro/second-brain-local.git
cd second-brain-local
git checkout feature/fase-1-foundation
bash scripts/macos-setup.sh
npm run tauri:dev
```

## Estado do projeto

**Fase 1 — Fundação desktop**
- Shell desktop Tauri 2 e interface React.
- Dashboard com métricas do sistema operacional.
- Banco SQLite no diretório de dados do usuário.
- Esquema inicial para documentos e memórias.
- Estrutura modular para integração futura com Ollama.

Ainda não há ingestão documental, RAG ou chat com IA nesta fase. A interface identifica os módulos ainda não implementados.

## Requisitos

- Node.js 20+ e npm.
- Rust stable via rustup.
- Pré-requisitos nativos do Tauri 2: https://v2.tauri.app/start/prerequisites/

## Desenvolvimento

```bash
npm install
npm run check
npm run build
npm run tauri:dev
```

Backend Rust: `cd src-tauri && cargo check`

Build desktop: `npm run tauri:build`

Os artefatos são gerados em `src-tauri/target/release/bundle`. Builds macOS devem rodar em macOS; builds Windows devem rodar em Windows. Assinatura e notarização macOS exigem certificados próprios.

## Privacidade e persistência

O banco SQLite é criado no diretório de dados do usuário resolvido pelo crate `directories`. Os arquivos originais não são movidos, renomeados, apagados nem enviados para serviços externos. Nesta fase, não há comunicação de rede com serviços de IA.

## Estrutura

- `src/`: interface React.
- `src-tauri/src/commands/`: comandos nativos.
- `src-tauri/src/database/`: banco e migrações iniciais.
- `docs/`: arquitetura e instruções de desenvolvimento.

## Roadmap

1. Fundação desktop e persistência local.
2. Descoberta do Ollama e chat local.
3. Biblioteca e ingestão documental.
4. Busca híbrida e RAG com citações.
5. Memória persistente e consolidação.
6. Knowledge Graph.
7. Contradições e inteligência temporal.
8. Monitoramento de pastas.
9. Segurança, backup e restauração.
10. CI multiplataforma e instaladores.
