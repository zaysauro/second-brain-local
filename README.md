# Second Brain Local (SBL)

Aplicativo desktop local-first para organizar conhecimento pessoal com IA local. Desenvolvido para macOS Apple Silicon/Intel e Windows com Tauri 2, Rust, React, TypeScript e SQLite.

## Começar no Mac

Consulte [o guia de instalação macOS](docs/MACOS-QUICKSTART.md). Pré-requisitos: Node.js 20+, Rust stable e Xcode Command Line Tools.

```bash
git clone https://github.com/zaysauro/second-brain-local.git
cd second-brain-local
git checkout feature/knowledge-graph-macos
bash scripts/macos-setup.sh
npm run tauri:dev
```

## Funcionalidades implementadas

- Aplicativo desktop Tauri 2 com dashboard e métricas locais.
- SQLite no diretório de dados do usuário, em modo WAL.
- Knowledge Graph persistente: nós de nota, projeto, pessoa, conceito e fonte.
- Visualização SVG de nós e relações, com busca, inspeção, criação de itens e conexões nomeadas.
- Migração aditiva do banco; nenhuma tabela ou dado anterior é apagado.
- Setup macOS e CI de compilação para macOS e Windows.

## Limites atuais

O grafo já persiste e visualiza dados reais, mas a criação de nós ainda é manual. Ingestão de Markdown, links automáticos `[[wiki-style]]`, backlinks, layout force-directed, zoom/pan, Ollama, embeddings, RAG e chat ainda estão no roadmap. Não são inseridos dados fictícios automaticamente.

## Desenvolvimento

```bash
npm install
npm run check
npm run build
cd src-tauri && cargo check
cd ..
npm run tauri:dev
```

Build desktop: `npm run tauri:build`. Artefatos em `src-tauri/target/release/bundle/`. Builds nativos devem ser feitos no respectivo sistema operacional; assinatura e notarização macOS exigem certificados próprios.

## Privacidade e persistência

O banco SQLite é criado no diretório de dados do usuário via crate `directories`. Nós e relações do grafo ficam nesse banco local. O projeto não envia conteúdo para serviços externos nem altera, move ou apaga documentos originais. A integração com provedores de IA ainda não está ativa.

## Documentação

- [Instalação macOS](docs/MACOS-QUICKSTART.md)
- [Arquitetura](docs/ARCHITECTURE.md)
- [Modelo e interações do Knowledge Graph](docs/KNOWLEDGE-GRAPH.md)
