<p align="center">
  <img src="assets/icon-256.png" alt="RevisaFácil" width="112" height="112" />
</p>

<h1 align="center">RevisaFácil</h1>

<p align="center">
  <strong>Revisor gramatical e de estilo ultra-leve para Windows.</strong><br/>
  Selecione qualquer texto em qualquer programa, acione o atalho e revise em segundos — online com <strong>Google Gemini</strong> ou automaticamente <strong>offline em PT-BR</strong>.
</p>

<p align="center">
  <img alt="Platform Windows" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows&logoColor=white" />
  <img alt="Built with Rust" src="https://img.shields.io/badge/Rust-Win32%20Nativo-orange?logo=rust&logoColor=white" />
  <img alt="Binary Size" src="https://img.shields.io/badge/Execut%C3%A1vel-~1.3%20MB-2563EB" />
  <img alt="License MIT" src="https://img.shields.io/badge/Licen%C3%A7a-MIT-10B981" />
</p>

---

## Por que o RevisaFácil existe?

Revisar mensagens formais no **WhatsApp, Gmail, Google Classroom, Outlook, Teams ou Discord** costumava exigir abrir uma IA, colar o texto, escrever um prompt e copiar tudo de volta.

O **RevisaFácil** fica silenciosamente na bandeja do Windows consumindo poucos megabytes de RAM e resolve isso em 1 atalho:

1. **Selecione** qualquer trecho de texto em qualquer aplicativo do Windows.
2. Acione **`Alt + Botão Direito`** *(ou **`Ctrl + Shift + R`**, ambos personalizáveis)*.
3. Escolha o estilo: **Neutro**, **Casual**, **Trabalho** ou **Formal**.
4. Pressione **`Enter`** na prévia enxuta (ou ative a **substituição direta**) para colar o texto revisado automaticamente — **sem perder o que estava no seu `Ctrl + C`**.

---

## Principais Recursos

| Recurso | Detalhes |
| :--- | :--- |
| **Funciona em qualquer app** | WhatsApp Desktop, navegadores, Outlook, Word, Teams, Discord, Bloco de Notas, etc. |
| **Ultra-leve (Rust + Win32)** | Executável único (~1,3 MB), sem Electron, sem Node, sem Java/JVM. |
| **4 estilos de revisão** | **Neutro** (só gramática), **Casual** (WhatsApp), **Trabalho** (profissional), **Formal** (culto). |
| **IA Online (Gemini API)** | Usa a `Interactions API (v1)` via WinHTTP nativo com `store: false` (suas mensagens não ficam armazenadas no servidor). Modelos: `gemini-3.5-flash-lite` e `gemini-4-hydrogen`. |
| **Fallback Offline Automático** | Sem internet (ou sem API Key), cai automaticamente para regras gramaticais PT-BR + **Corretor Nativo do Windows (`pt-BR`)**, protegendo nomes próprios, URLs e siglas. Suporta também **LanguageTool local** opcional. |
| **Atalhos Mapeáveis** | Personalize o gatilho de mouse (`Alt`/`Ctrl`/`Shift + Botão Direito` ou `Botão do Meio`) e grave atalhos de teclado tanto para o menu quanto diretos por estilo. |
| **Iniciar com o Windows** | Ativável com 1 clique na bandeja ou nas Configurações (sem precisar de administrador). |

---

## Configuração Rápida

1. Baixe ou compile `revisafacil.exe` e execute.
2. Clique com o botão direito no ícone do **RevisaFácil** perto do relógio → **Configurações...**
3. *(Opcional)* Cole sua chave gratuita da **Google Gemini API** (criada em [aistudio.google.com/apikey](https://aistudio.google.com/apikey)) — ou defina a variável de ambiente `GEMINI_API_KEY`.
   - Sem chave (ou sem internet), o aplicativo já funciona imediatamente usando o **Motor Gramatical Offline PT-BR**.
4. Na aba **Atalhos**, personalize o gatilho de mouse e grave seus atalhos de teclado preferidos.

> As configurações ficam salvas localmente em `%APPDATA%\RevisaFacil\config.json`.

---

## Compilar do Código-Fonte

Requisitos: Windows 10/11, [Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`) e Visual Studio C++ Build Tools.

```powershell
# 1. Clonar o repositório
git clone https://github.com/SEU_USUARIO/revisafacil.git
cd revisafacil

# 2. Executar testes automatizados
cargo test

# 3. Compilar executável otimizado
cargo build --release
```

O binário final com ícone e manifesto Windows 11 embutidos será gerado em `target\release\revisafacil.exe`.

---

## Estrutura do Projeto

```text
revisafacil/
├── .github/workflows/ci.yml  # CI de testes e publicação automática de releases no Windows
├── assets/                   # Identidade visual (SVG, PNG 256px, ICO multi-resolução e app.manifest)
├── src/
│   ├── config.rs             # Persistência de configurações (%APPDATA%\RevisaFacil\config.json)
│   ├── gemini.rs             # Cliente da Google Gemini Interactions API (v1)
│   ├── http_win.rs           # Cliente HTTP/HTTPS nativo via WinHTTP (respeita proxy do Windows)
│   ├── offline.rs            # Motor gramatical PT-BR offline + Windows Spell Checker COM + LanguageTool
│   ├── reviser.rs            # Orquestrador híbrido (IA Online -> Fallback Offline)
│   ├── hotkey.rs             # Validação, formatação e mapeamento de atalhos de teclado e mouse
│   ├── startup.rs            # Inicialização automática com o Windows (HKCU\...\Run)
│   ├── clipboard.rs          # Captura/cola via SendInput preservando a área de transferência
│   ├── icon.rs               # Carregamento DPI-aware do ícone embutido
│   ├── ui_preview.rs         # Janela de prévia simplificada (Win32 nativo)
│   ├── ui_settings.rs        # Configurações em abas: Geral, Atalhos e Avançado
│   └── main.rs               # System Tray, hooks globais e loop principal
├── build.rs                  # Embute ícone .ico, manifesto Fluent v6 e metadados no .exe
├── CHANGELOG.md
├── CONTRIBUTING.md
└── LICENSE
```

## Privacidade

- **Modo Online:** envia apenas o trecho selecionado para a API do Google Gemini com `"store": false`.
- **Modo Offline:** nenhum dado sai do seu computador — todo processamento acontece localmente no Windows.

## Licença

Distribuído sob a licença **MIT**. Veja [LICENSE](LICENSE) para mais detalhes.
