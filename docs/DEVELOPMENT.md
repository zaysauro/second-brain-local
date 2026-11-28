# Desenvolvimento

## Requisitos
Node.js 20+, npm, Rust stable e pré-requisitos nativos do Tauri 2: https://v2.tauri.app/start/prerequisites/

## Comandos
- `npm install`
- `npm run check`
- `npm run build`
- `npm run tauri:dev`
- `npm run tauri:build`
- `cd src-tauri && cargo check`

## Builds multiplataforma
Build de macOS deve rodar em macOS; build Windows deve rodar em Windows. Configure runners nativos para cada plataforma. Assinatura e notarização macOS exigem certificados próprios.
