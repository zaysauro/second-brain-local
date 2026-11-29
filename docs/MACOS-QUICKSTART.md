# Quickstart macOS — Second Brain Local

## Requisitos

- macOS 14+ recomendado; Apple Silicon (M1–M5) ou Intel.
- Node.js 20+.
- Rust stable.
- Xcode Command Line Tools.
- Ollama para chat/embeddings locais (opcional).
- Poppler para extrair texto de PDF (opcional).

## Preparar ambiente

```bash
xcode-select --install
brew install node rustup-init
rustup-init -y
source "$HOME/.cargo/env"
brew install poppler
```

Se Rust já estiver instalado, não execute `rustup-init` novamente.

## Clonar e executar

```bash
git clone https://github.com/zaysauro/second-brain-local.git
cd second-brain-local
git checkout feature/knowledge-graph-mainline
bash scripts/macos-setup.sh
npm run tauri:dev
```

## Ativar IA local

Instale Ollama para macOS e execute:

```bash
ollama pull qwen3.5:9b
ollama pull nomic-embed-text
```

O app acessa a API local em `http://127.0.0.1:11434`. Não configure chaves de API.

## Importar sua base

1. Abra Biblioteca.
2. Informe o caminho absoluto da pasta que deseja indexar.
3. Clique em Indexar pastas.
4. Gere embeddings com `nomic-embed-text`.
5. Abra Conhecimento para explorar notas e conexões.
6. Abra Chat com memória para consultar os documentos.

Formatos atuais: Markdown, TXT, RST e PDF com texto selecionável. PDFs escaneados precisam de OCR externo, ainda não incluído.

A tela Biblioteca revarre as pastas a cada 60 segundos enquanto permanecer aberta. Os arquivos originais são somente leitura para o indexador.

## Validar

```bash
npm run check
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
```

Se `cargo check` ou o build falhar, guarde a saída integral antes de tentar corrigir. Não apague o banco local para resolver erros.
