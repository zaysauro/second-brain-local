# Arquitetura — Second Brain Local

## Princípios
- Local-first: conteúdo, índices, grafo e memória permanecem no dispositivo.
- Nenhuma API paga obrigatória e provedores de LLM/embeddings substituíveis.
- Respostas futuras do RAG devem citar arquivo e localização.
- Permissões mínimas e nenhuma operação destrutiva sobre originais.

## Componentes
- Tauri 2: janela desktop e bridge IPC.
- React + TypeScript + Vite: interface.
- Rust: comandos nativos, validação e acesso ao sistema.
- SQLite via rusqlite: persistência transacional local, WAL e foreign keys.
- sysinfo: métricas do dispositivo.
- directories: diretório de dados por plataforma.

## Knowledge Graph
- `graph_nodes`: título, tipo, conteúdo e timestamps.
- `graph_edges`: relações nomeadas com foreign keys e unicidade.
- Comandos Tauri validam tipos, limites de título/relação, existência dos nós e impedem auto-referência.
- A UI renderiza os registros persistidos em SVG; busca e inspeção são locais.
- A migração de grafo é aditiva e não modifica documentos ou memórias existentes.

## Segurança e persistência
O banco é criado no diretório de dados da aplicação. A conexão é protegida por Mutex; WAL, foreign_keys e timeout são habilitados. Operações de grafo são executadas pelo backend Rust, não diretamente pelo frontend. Não há envio de conteúdo à rede.

## Próximos módulos
MarkdownIngest, WikiLinkParser, OllamaClient, EmbeddingProvider, HybridRetriever, MemoryEngine, backup/restore e KnowledgeGraphLayout (force simulation, zoom e pan).
