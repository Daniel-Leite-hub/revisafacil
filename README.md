<p align="center">
  <img src="assets/icon-256.png" alt="RevisaFácil" width="112" height="112" />
</p>

<h1 align="center">RevisaFácil</h1>

<p align="center">
  <strong>Revisor gramatical e de estilo ultra-leve para Windows e Android.</strong><br/>
  Selecione qualquer texto em qualquer programa ou aplicativo, acione o atalho e revise em segundos — online com <strong>Google Gemini</strong> ou automaticamente <strong>offline em PT-BR</strong>.
</p>

<p align="center">
  <img alt="Platform Windows" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows&logoColor=white" />
  <img alt="Platform Android" src="https://img.shields.io/badge/Android-8.0%2B%20(Kotlin%20%2B%20Compose)-3DDC84?logo=android&logoColor=white" />
  <img alt="Built with Rust" src="https://img.shields.io/badge/Rust-Win32%20Nativo-orange?logo=rust&logoColor=white" />
  <img alt="Binary Size" src="https://img.shields.io/badge/Windows-~1.3%20MB-2563EB" />
  <img alt="APK Size" src="https://img.shields.io/badge/Android-~1.5%20MB-0EA5E9" />
  <img alt="License MIT" src="https://img.shields.io/badge/Licen%C3%A7a-MIT-10B981" />
</p>

<p align="center">
  <a href="https://github.com/Daniel-Leite-hub/revisafacil/releases/latest/download/revisafacil.exe">
    <img alt="Baixar para Windows" src="https://img.shields.io/badge/Baixar%20para%20Windows-(.exe)-2563EB?style=for-the-badge&logo=windows&logoColor=white" />
  </a>
  <a href="https://github.com/Daniel-Leite-hub/revisafacil/releases/latest/download/revisafacil-android.apk">
    <img alt="Baixar para Android" src="https://img.shields.io/badge/Baixar%20para%20Android-(.apk)-10B981?style=for-the-badge&logo=android&logoColor=white" />
  </a>
  <a href="https://github.com/Daniel-Leite-hub/revisafacil/releases/latest">
    <img alt="Última Release" src="https://img.shields.io/github/v/release/Daniel-Leite-hub/revisafacil?style=for-the-badge&label=%C3%9Altima%20Release&color=0EA5E9" />
  </a>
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
| **4 estilos de revisão** | **Neutro** (só gramática, intervenção mínima), **Casual** (natural / WhatsApp), **Trabalho** (profissional / Linguagem Simples), **Formal** (norma culta contemporânea, sem burocratês). Veja o [Guia Editorial](docs/GUIA_DE_ESTILOS.md). |
| **IA Online (Gemini API)** | Usa a `Interactions API (v1)` via WinHTTP nativo com `store: false` (suas mensagens não ficam armazenadas no servidor). Modelos: `gemini-3.5-flash-lite` e `gemini-4-hydrogen`. |
| **Fallback Offline Automático** | Sem internet (ou sem API Key), cai automaticamente para regras gramaticais PT-BR + **Corretor Nativo do Windows (`pt-BR`)**, protegendo nomes próprios, URLs e siglas. Suporta também **LanguageTool local** opcional. |
| **Atalhos Mapeáveis** | Personalize o gatilho de mouse (`Alt`/`Ctrl`/`Shift + Botão Direito` ou `Botão do Meio`) e grave atalhos de teclado tanto para o menu quanto diretos por estilo. |
| **Iniciar com o Windows** | Ativável com 1 clique na bandeja ou nas Configurações (sem precisar de administrador). |

---

## Como obter sua chave gratuita da API Gemini (em 2 minutos)

O RevisaFácil funciona **100% offline** sem chave, mas com uma chave gratuita da **Google Gemini API** você libera a revisão contextual por IA e todos os 4 estilos (*Neutro, Casual, Trabalho e Formal*):

1. Acesse o **Google AI Studio**: **[aistudio.google.com/apikey](https://aistudio.google.com/apikey)** e faça login com sua conta Google.
2. Clique em **"Create API key"** *(ou **"Criar chave de API"**)* e escolha/crie um projeto gratuito.
3. Copie a chave gerada (ela começa com `AIza...`).
4. Abra o **RevisaFácil** → clique com o botão direito no ícone da bandeja perto do relógio → **Configurações...** → aba **Geral**.
5. Cole a chave no campo **Chave API Gemini**, clique em **Testar Revisão** para validar e depois em **Salvar**.

> **Dicas de segurança e uso:**
> - O plano gratuito do Google AI Studio atende com folga o uso diário de revisão de mensagens e e-mails.
> - A chave salva pelo RevisaFácil é **criptografada no disco via Windows DPAPI** (vinculada exclusivamente à sua conta do Windows — nunca fica em texto puro no `config.json`).
> - Se preferir não salvar a chave no arquivo, você também pode definir a variável de ambiente `GEMINI_API_KEY` no Windows.
> - **Nunca** compartilhe sua chave nem faça commit dela em repositórios públicos.

---

## Instalação Rápida

1. Baixe o **`revisafacil.exe`** na página de [**Releases**](https://github.com/Daniel-Leite-hub/revisafacil/releases/latest) e execute (não precisa instalar).
2. Clique com o botão direito no ícone do **RevisaFácil** perto do relógio → **Configurações...**
3. Na aba **Geral**, cole sua chave da API Gemini *(ou clique em **Como obter?** dentro do próprio app)*.
4. Na aba **Atalhos**, personalize o gatilho de mouse e grave seus atalhos de teclado preferidos.

> As configurações ficam salvas localmente em `%APPDATA%\RevisaFacil\config.json` (com a chave API protegida via Windows DPAPI).

---

## Compilar do Código-Fonte

Requisitos: Windows 10/11, [Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`) e Visual Studio C++ Build Tools.

```powershell
# 1. Clonar o repositório
git clone https://github.com/Daniel-Leite-hub/revisafacil.git
cd revisafacil

# 2. Executar testes automatizados
cargo test

# 3. Compilar executável otimizado
cargo build --release
```

O binário final com ícone e manifesto Windows 11 embutidos será gerado em `target\release\revisafacil.exe`.

---

## Versão Android (`android/`)

O RevisaFácil também conta com um aplicativo **100% nativo em Kotlin + Jetpack Compose (Material 3)** (~1,5 MB com R8) integrado diretamente ao **menu de seleção de texto do Android (`ACTION_PROCESS_TEXT`)**, **Compartilhar** e **Bloco nas Configurações Rápidas (*Quick Settings Tile*)** — sem serviços em segundo plano, com chave cifrada no **Android Keystore (`AES-256-GCM`)** e dicionário offline PT-BR embutido (~60.000 palavras).

Veja as instruções de uso, compilação e assinatura de release em **[android/README.md](android/README.md)**.

---

## Estrutura do Projeto

```text
revisafacil/
├── .github/workflows/
│   ├── ci.yml                # CI de testes e publicação automática de releases no Windows
│   └── android.yml           # CI de testes JVM e build do APK Android
├── android/                  # Aplicativo nativo Android (Kotlin + Jetpack Compose + Material 3)
├── assets/                   # Identidade visual (SVG, PNG 256px, ICO multi-resolução e app.manifest)
├── src/
│   ├── config.rs             # Persistência de configurações (%APPDATA%\RevisaFacil\config.json)
│   ├── crypto.rs             # Criptografia nativa de segredos via Windows DPAPI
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

## Segurança e Privacidade

- **Chave criptografada em repouso:** a API Key é cifrada nativamente com **Windows DPAPI (`CryptProtectData`)** vinculada ao usuário atual do Windows e ocultada em logs (`[REDACTED]`).
- **Modo Online seguro:** envia apenas o trecho selecionado (limite de 32.000 caracteres) via **TLS 1.2/1.3** com `"store": false`, redirecionamentos HTTP desativados (evita vazamento do cabeçalho de autenticação), validação contra injeção CRLF e delimitadores explícitos contra *prompt injection*.
- **Modo Offline verdadeiro:** nenhum dado sai do computador; a integração opcional com LanguageTool aceita apenas `http://localhost` / `127.0.0.1` / `[::1]` ou `https://`.
- **Memória e área de transferência protegidas:** leituras de `CF_UNICODETEXT` limitadas pelo tamanho real do `HGLOBAL`, liberação segura de memória em falhas e limite de resposta HTTP (2 MiB).

## Licença

Distribuído sob a licença **MIT**. Veja [LICENSE](LICENSE) para mais detalhes.
