# Arquitetura — Second Brain Local

## Princípios
- Local-first: conteúdo, índices e memória permanecem no dispositivo.
- Respostas futuras do RAG devem citar arquivo e localização.
- Provedores de LLM, embeddings e armazenamento substituíveis.
- Permissões mínimas e nenhuma operação destrutiva sobre originais.

## Componentes atuais
- Tauri 2: janela desktop e bridge IPC.
- React + TypeScript + Vite: interface.
- Rust: comandos nativos e acesso ao sistema.
- SQLite via rusqlite: metadados e persistência.
- sysinfo: métricas do dispositivo.
- directories: diretório de dados por plataforma.

## Persistência
O banco é criado no diretório de dados da aplicação. A conexão é protegida por Mutex; WAL, foreign_keys e timeout são habilitados.

## Próximos módulos
OllamaClient, DocumentIngest, EmbeddingProvider, HybridRetriever, MemoryEngine e KnowledgeGraph.
