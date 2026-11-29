# Knowledge Graph

## Objetivo
Um mapa visual navegável, inspirado no fluxo de exploração do Obsidian, sem depender de uma conta, servidor ou API externa.

## Modelo local
- `graph_nodes`: itens de conhecimento com título, tipo, descrição e timestamps.
- `graph_edges`: relações direcionadas entre nós, com rótulo; chaves estrangeiras impedem conexões órfãs.
- SQLite com WAL e foreign keys habilitadas. A migração é aditiva e preserva as tabelas existentes.

## Tipos de nó
Nota, projeto, pessoa, conceito e fonte. O frontend usa cores e legenda para diferenciar os tipos.

## Interações da primeira entrega
- Mapa SVG com nós e arestas reais persistidos no SQLite.
- Busca por título ou tipo.
- Inspeção de conteúdo e conexões.
- Criação de nós.
- Seleção de dois nós e criação de relação nomeada.
- Estado vazio explícito; nenhum dado de demonstração é inserido automaticamente.

## Próximas etapas
1. Ingestão de Markdown com links `[[wiki-style]]` e backlinks.
2. Layout force-directed com estabilização, zoom e pan.
3. Edição, remoção com confirmação e histórico de alterações.
4. Indexação de pastas com exclusões configuráveis.
5. Geração de relações sugeridas por modelo local, sempre com aprovação humana.
6. Exportação/importação em formato aberto e backup verificável.

## Integridade e privacidade
O grafo é gravado no banco da aplicação. Nenhuma nota ou relação é enviada para fora do dispositivo. A criação de relações verifica os dois nós e rejeita auto-referências.
