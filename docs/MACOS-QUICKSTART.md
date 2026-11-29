# Executar no macOS

Este guia prepara o Second Brain Local no Mac Apple Silicon ou Intel. O setup não importa, move ou apaga arquivos pessoais.

## Pré-requisitos
- Xcode Command Line Tools: `xcode-select --install`
- Homebrew
- Node.js 20+
- Rust stable via rustup

Instalação sugerida:
```bash
brew install node rustup-init
rustup-init -y
```
Feche e reabra o Terminal após instalar Rust.

## Baixar e preparar
```bash
git clone https://github.com/zaysauro/second-brain-local.git
cd second-brain-local
git checkout feature/knowledge-graph-macos
bash scripts/macos-setup.sh
```
O script verifica ferramentas, instala dependências JS e executa checks TypeScript, build Vite e `cargo check`. Não instala ferramentas do sistema automaticamente.

## Abrir e empacotar
```bash
npm run tauri:dev
npm run tauri:build
```
Artefatos: `src-tauri/target/release/bundle/`. Distribuição pública exige assinatura e notarização Apple; para uso local, siga o aviso do Gatekeeper se aparecer.

## Dados e privacidade
O banco fica no diretório de dados do usuário, resolvido pelo crate `directories`. Nesta versão, nós e relações do grafo são persistidos localmente. Nenhum arquivo pessoal é indexado automaticamente e nenhum conteúdo é enviado a serviços externos. Não armazene senhas, tokens ou chaves de API em notas sem proteção; ainda não existe cofre de segredos.

## Estado funcional
O dashboard e o Knowledge Graph estão implementados. O grafo permite criar notas, projetos, pessoas, conceitos e fontes; pesquisar, inspecionar e relacionar nós. A ingestão documental, links Markdown automáticos, Ollama, embeddings, RAG e chat ainda estão no roadmap.

## Diagnóstico
- `npm run check`: valida TypeScript.
- `npm run build`: compila frontend.
- `cd src-tauri && cargo check`: valida backend.
- `npm run tauri:dev`: abre app.
Em Apple Silicon, `uname -m` deve retornar `arm64`. Se houver erro de dependência nativa, confirme Xcode Command Line Tools.
