# Changelog

Todas as mudanças notáveis neste projeto serão documentadas neste arquivo.

O formato segue [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [0.2.0] - 2026-11-28

### Adicionado
- Identidade visual oficial do **RevisaFácil** (`assets/revisafacil.svg`, `assets/icon-256.png`, ícone multi-resolução `assets/revisafacil.ico`).
- Embutimento de ícone, metadados e manifesto **Windows 11 Common Controls v6** via `build.rs`.
- Opção **Iniciar junto com o Windows** (`HKCU\...\Run`, sem privilégios de administrador), disponível na bandeja e nas Configurações.
- **Mapeamento interativo de atalhos** (gravação ao vivo para o menu de revisão e atalhos diretos por estilo + seleção de gatilho de mouse).
- Estrutura completa para GitHub (`.gitignore`, `LICENSE`, `CONTRIBUTING.md`, workflow CI/Release em `.github/workflows/ci.yml`).

### Alterado
- **Interface simplificada:**
  - Janela de prévia reduzida para um editor único limpo com botão alternável `Ver original`.
  - Janela de Configurações organizada em 3 abas compactas (`Geral`, `Atalhos`, `Avançado`).
  - Menu flutuante de revisão mais enxuto.
- Lista de modelos Gemini simplificada para `gemini-3.5-flash-lite` (padrão) e `gemini-4-hydrogen`.

### Removido
- Modelo `gemini-4-argon` da lista de modelos disponíveis (com migração automática em configurações antigas).

## [0.1.0] - 2026-11-28

### Adicionado
- Primeira versão funcional em Rust nativo (Win32) na bandeja do sistema.
- 4 estilos de revisão: **Neutro**, **Casual**, **Trabalho** e **Formal**.
- Integração nativa WinHTTP com a **Google Gemini Interactions API (`v1/interactions`)** com `store: false`.
- Fallback automático 100% offline combinando regras gramaticais PT-BR + **Windows Spell Checking API (`pt-BR`)** + suporte opcional a **LanguageTool local**.
- Preservação automática da área de transferência (`Ctrl+C` / `Ctrl+V`).
