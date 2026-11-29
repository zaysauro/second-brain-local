# Arquitetura

## Camadas

- UI: React + TypeScript + Vite.
- Desktop: Tauri 2.
- Backend: Rust commands.
- Persistência: SQLite com WAL e migrações aditivas.
- Busca lexical: FTS5.
- Busca semântica: embeddings via Ollama e similaridade de cosseno no backend.
- Geração: Ollama `/api/chat`, acessível somente em loopback.

## Dados locais

- `documents`: metadados e status de indexação.
- `document_content`: conteúdo extraído.
- `document_fts`: índice textual.
- `document_embeddings`: vetores e modelo usado.
- `watched_folders`: caminhos explicitamente adicionados.
- `graph_nodes` / `graph_edges`: mapa do conhecimento e relações.
- `memories`: reservado para memória curada.

A indexação não modifica arquivos de origem. Atualizações de conteúdo invalidam embeddings antigos. IDs de documentos são estáveis por caminho.

## Editor de notas

Notas Markdown são armazenadas em `graph_nodes` com `kind='note'`. O editor permite criar, editar e excluir notas criadas manualmente. Documentos importados usam IDs `document-*` e são somente leitura no editor. Ao salvar uma nota, as arestas `wikilink` de origem são reconstruídas a partir de `[[Título]]`.

## Fluxo de ingestão

A tela Biblioteca executa varredura recursiva limitada a 12 níveis, ignora links simbólicos, aceita arquivos de até 10 MB e indexa Markdown, TXT, RST e PDF com texto. PDF usa `pdftotext`. O FTS5 mantém busca textual; links `[[...]]` são mapeados para arestas quando o documento de destino já existe.

A varredura periódica ocorre a cada 60 segundos enquanto Biblioteca estiver aberta. Não existe serviço de background separado.

## Memória curada

A tabela `memories` mantém registros com categoria, conteúdo, confiança, referências de origem e status. Novos registros começam como `candidate`; somente registros `confirmed` são incluídos no contexto do chat. Rejeitar ou arquivar altera o status sem apagar o histórico.

## Histórico de conversa

A tabela `chat_messages` persiste mensagens por `conversation_id`, com papéis `user` e `assistant`. O backend recupera as últimas oito mensagens para manter continuidade contextual. A interface mantém o identificador da conversa no armazenamento local do WebView; iniciar uma nova conversa gera outro identificador, sem apagar conversas anteriores.

## RAG

1. Pergunta é enviada ao endpoint local de embeddings.
2. Se houver vetores compatíveis, o backend calcula similaridade por cosseno.
3. Sem vetor disponível, usa FTS5.
4. Os trechos recuperados são enviados como contexto ao modelo de chat Ollama.
5. O prompt instrui o modelo a sinalizar falta de evidência.

O projeto não envia documentos a APIs externas.

## Limites e próximos incrementos

OCR, DOCX/HTML, chunking com sobreposição, citações com posição/página, resolução bidirecional de links pendentes, importação/exportação Markdown, edição de notas, gestão de exclusões, serviço de background, sincronização e testes de integração ainda requerem trabalho.
