# Second Brain Local (SBL)

Aplicativo desktop local-first para organizar conhecimento pessoal com grafo visual e IA local. Tauri 2, Rust, React, TypeScript e SQLite. Alvo principal: macOS Apple Silicon (incluindo M5); Windows também é suportado.

## Instalação no Mac

Consulte [docs/MACOS-QUICKSTART.md](docs/MACOS-QUICKSTART.md).

```bash
git clone https://github.com/zaysauro/second-brain-local.git
cd second-brain-local
git checkout feature/knowledge-graph-mainline
bash scripts/macos-setup.sh
npm run tauri:dev
```

## Funcionalidades na branch atual

- Desktop nativo com Tauri 2, dashboard e SQLite local com migrações aditivas.
- Editor de notas Markdown com criação, edição, busca e exclusão local explícita.
- Memórias persistentes com categoria, nível de confiança, referências e fluxo candidata → confirmada/rejeitada/arquivada.
- Chat RAG incorpora somente memórias confirmadas e solicita citações dos IDs de documentos e memórias.
- Grafo de conhecimento visual com notas, projetos, pessoas, conceitos, fontes, relações, pesquisa, zoom, pan e inspetor.
- Biblioteca com pastas locais, indexação recursiva de Markdown, TXT, RST e PDF textual.
- PDF extraído via `pdftotext` (Poppler); arquivos originais nunca são alterados.
- Indexação periódica a cada 60 segundos enquanto a tela Biblioteca estiver aberta; botão para indexar imediatamente.
- Conteúdo indexado em SQLite FTS5 para busca textual.
- Links `[[wiki-links]]` convertidos em arestas do grafo; links são atualizados ao salvar notas.
- Integração local com Ollama: listagem de modelos, chat, geração de embeddings e recuperação semântica por similaridade de cosseno.
- RAG local com busca textual como fallback quando embeddings ainda não existem.
- Nenhuma chave de API ou serviço de nuvem é exigido.

## Configurar IA local

Instale e inicie o Ollama, depois:

```bash
ollama pull qwen3.5:9b
ollama pull nomic-embed-text
```

No app, abra Biblioteca, adicione uma pasta e indexe. Gere os embeddings com `nomic-embed-text`. Em seguida use Chat com memória e escolha o modelo de chat instalado.

PDF requer Poppler:

```bash
brew install poppler
```

## Formatos e limites atuais

- Indexação: Markdown, TXT, RST e PDF com camada de texto.
- Tamanho máximo por arquivo: 10 MB.
- Profundidade máxima de varredura: 12 diretórios.
- Até 100 documentos por lote de embeddings.
- Embeddings armazenados localmente; se o conteúdo mudar, o vetor antigo é invalidado.
- A varredura automática ocorre enquanto a tela Biblioteca está aberta; não é um daemon de background.
- Wiki-links: links são resolvidos para documentos já indexados; reindexe após importar destinos novos para resolver referências pendentes.
- Ainda não há OCR para PDFs escaneados, importação DOCX/HTML, sincronização iCloud, preview Markdown renderizado, gerenciamento de exclusão de documentos importados, nem serviço de background independente da tela.

## Verificações

```bash
npm install
npm run check
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
npm run tauri:dev
```

Build nativo: `npm run tauri:build`. Assinatura e notarização macOS exigem certificados Apple próprios.

## Privacidade e segurança

Banco, índice FTS e embeddings ficam no diretório de dados local do aplicativo. A comunicação com Ollama usa apenas `127.0.0.1:11434`. Nenhum documento é movido ou apagado. A indexação lê arquivos e grava cópias derivadas no SQLite. Pastas adicionadas são explicitamente selecionadas pelo usuário.

## Documentação

- [Quickstart macOS](docs/MACOS-QUICKSTART.md)
- [Arquitetura](docs/ARCHITECTURE.md)
- [Knowledge Graph](docs/KNOWLEDGE-GRAPH.md)
