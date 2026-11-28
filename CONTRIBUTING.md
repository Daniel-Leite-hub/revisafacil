# Contribuindo com o RevisaFácil

Obrigado pelo interesse em contribuir! O foco do projeto é manter o aplicativo **ultra-leve**, **100% nativo no Windows** (sem Electron/WebView pesado) e **respeitoso com a privacidade**.

## Pré-requisitos

- **Windows 10/11 (x64)**
- **Rust** (`rustup`, target `x86_64-pc-windows-msvc`)
- **Visual Studio Build Tools** (Desktop development with C++ / MSVC linker e Windows SDK)

## Fluxo de desenvolvimento

```powershell
# Rodar testes automatizados (inclui regras offline e corretor nativo pt-BR)
cargo test

# Rodar versão de debug
cargo run

# Gerar executável otimizado (~1,2 MB)
cargo build --release
```

## Diretrizes para Pull Requests

1. Mantenha o consumo de RAM e o tamanho do binário mínimos — evite adicionar dependências pesadas quando a API nativa Win32 resolver o problema.
2. Adicione testes unitários para qualquer nova regra gramatical PT-BR, parser de API ou validação de atalhos.
3. Nunca inclua chaves de API ou arquivos `config.json` nos commits.
4. Execute `cargo test` e `cargo build --release` antes de abrir o PR.
