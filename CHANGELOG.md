# Changelog

Todas as mudanças notáveis neste projeto serão documentadas neste arquivo.

O formato segue [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [0.3.1] - 2026-11-29

### Aprimorado (Estilos dos Revisores — Windows & Android)
- **Revisão editorial completa dos 4 estilos** em 100% de paridade entre Windows (`src/styles.rs`) e Android (`RevisionStyle.kt`), fundamentada em obras e manuais de referência documentados em `docs/GUIA_DE_ESTILOS.md`:
  - **Salvaguardas universais (`COMMON_EDITORIAL_RULES`):** preservação de fatos, números, datas, nomes próprios, siglas, menções (`@`), URLs, e-mails, blocos de código, emojis existentes e quebras de linha; proibição de inventar saudações/despedidas/informações ausentes no original; regra anti-resposta (revisar perguntas sem respondê-las); e princípio da parcimônia (devolver inalterado se já estiver adequado).
  - **Neutro (*Apenas gramática*):** revisão estritamente ortográfico-gramatical (sem copidesque), incluindo hífen (VOLP/Acordo Ortográfico) e regência verbal/nominal, com intervenção mínima e proteção contra hipercorreção.
  - **Casual (*Natural / WhatsApp*):** sintaxe conversacional viva do PT-BR (frases curtas, ordem direta e próclise espontânea), evitando ênclises rígidas, jargão corporativo, gírias forçadas e emojis não solicitados.
  - **Trabalho (*Profissional / E-mail*):** alinhado à **Linguagem Simples (ABNT NBR ISO 24495-1)** — ordem direta, voz ativa, períodos curtos, verbos concretos no lugar de nominalizações pesadas, corte de gerundismo e destaque do ponto principal/ação esperada.
  - **Formal (*Norma culta / Polido*):** substituído o rótulo *"Cerimonioso"*; norma-padrão culta contemporânea com paralelismo sintático, propriedade vocabular e coesão, rejeitando expressamente *"burocratês"*, arcaísmos (*"venho por meio desta"*, *"outrossim"*, *"supracitado"*) e pronomes de tratamento solenes inventados.

### Aprimorado (Motor Offline PT-BR — Windows & Android)
- Novas regras gramaticais/ortográficas inequívocas baseadas no Acordo Ortográfico (VOLP) e gramáticas de referência: casos de crase estritamente proibida (*"à partir"*, *"à prazo"*, *"à pé"*, *"à respeito"*, *"à bordo"*, *"à ela/você/todos..."*), hifenização (*"mão-de-obra"*, *"fim-de-semana"*, *"ponto-de-vista"*), pleonasmo temporal (*"há X anos atrás"*) e erros ortográficos recorrentes (*"excessão"*, *"paralização"*, *"beneficiente"*, *"impecilho"*, *"reinvindicar"*, além da sincronização de *"amanha"* no Windows).
- **Android:** corrigido *case-folding* Unicode (`(?iu)`) nas expressões regulares de frase do `OfflineReviser`, garantindo captura de acentos maiúsculos em início de período (ex.: `"À partir..."`).

## [0.3.0] - 2026-11-28

### Adicionado (Windows & Android)
- **Aplicação direta ao chamar o programa com estilo pré-selecionado:**
  - **Windows:** novo seletor **Estilo pré-selecionado (padrão)** nas Configurações (`Geral`) e no submenu da bandeja (`Estilo pré-selecionado ▸`), combinado com **Aplicar revisão diretamente ao chamar** — ao acionar o atalho principal ou o gatilho de mouse, o texto selecionado é revisado e colado diretamente no estilo escolhido sem abrir o menu nem a prévia.
  - **Android:** alternância rápida de **Aplicar revisão diretamente ao chamar** e sincronização instantânea do estilo pré-selecionado direto na aba `Revisar` (além dos `Ajustes`), com aplicação direta tanto em campos editáveis (`ACTION_PROCESS_TEXT`) quanto em campos somente leitura / Quick Settings Tile (revisa e copia automaticamente) e subtítulo dinâmico no bloco (`Direto • <Estilo>` / `Prévia • <Estilo>`).

### Adicionado (Android)
- Versão nativa para **Android (`android/`)** em **Kotlin + Jetpack Compose (Material 3)** com R8 (~1,5 MB), compatível a partir do Android 8.0 (`minSdk = 26`, `targetSdk = 36`).
- Integração nativa ao **menu de seleção de texto (`ACTION_PROCESS_TEXT`)** com Bottom Sheet translúcido sobre o app atual, troca entre os 4 estilos (`Neutro`, `Casual`, `Trabalho`, `Formal`), `Ver original`, substituição automática em campos editáveis e modo opcional **Aplicar revisão diretamente ao chamar**.
- **Bloco nas Configurações Rápidas (*Quick Settings Tile*)** para revisar textos copiados em apps que ocultam o menu de seleção, sem serviços em segundo plano.
- Suporte a **Compartilhar (`ACTION_SEND`)** + app principal em 2 abas simples (`Revisar` e `Ajustes`), sem histórico persistido no aparelho.
- **Motor offline PT-BR compacto** combinando as regras gramaticais do Windows + **dicionário PT-BR embutido (~60.000 palavras, ~242 KB, licença MIT)** com proteção de nomes próprios/marcas + LanguageTool opcional (`http://` restrito a loopback ou `https://`).
- Criptografia da chave API Gemini via **Android Keystore (`AES-256-GCM`)**, `allowBackup="false"`, `network_security_config.xml` e `data_extraction_rules.xml`.
- *Adaptive Icon* oficial (incluindo versão monocromática Android 13+) + ícone do Quick Settings Tile.
- Workflow de CI dedicado em `.github/workflows/android.yml` (testes unitários JVM + build APK release).

## [0.2.0] - 2026-11-28

### Adicionado
- Identidade visual oficial do **RevisaFácil** (`assets/revisafacil.svg`, `assets/icon-256.png`, ícone multi-resolução `assets/revisafacil.ico`).
- Embutimento de ícone, metadados e manifesto **Windows 11 Common Controls v6** via `build.rs`.
- Opção **Iniciar junto com o Windows** (`HKCU\...\Run`, sem privilégios de administrador), disponível na bandeja e nas Configurações.
- **Mapeamento interativo de atalhos** (gravação ao vivo para o menu de revisão e atalhos diretos por estilo + seleção de gatilho de mouse).
- Tutorial passo a passo para obter a chave gratuita da API Gemini no `README.md` e botão **Como obter?** nas Configurações.
- Estrutura completa para GitHub (`.gitignore`, `LICENSE`, `CONTRIBUTING.md`, workflow CI/Release em `.github/workflows/ci.yml`).

### Segurança e Otimização
- Criptografia da chave API em repouso com **Windows DPAPI (`CryptProtectData` / `CryptUnprotectData`)** + migração automática de chaves legadas e redação em `Debug`.
- Endurecimento do cliente WinHTTP: TLS 1.2/1.3 obrigatório, bloqueio de redirecionamentos, proteção contra injeção CRLF em cabeçalhos, limite de resposta (2 MiB) e reutilização de sessão (pool keep-alive).
- Proteção contra *prompt injection* via delimitadores `<texto_para_revisar>` e limite de tamanho de entrada (32.000 caracteres).
- Validação da URL opcional do LanguageTool (permite apenas `http://` em loopback ou `https://`).
- Correção de limites de leitura em `CF_UNICODETEXT` (`GlobalSize`) e liberação de `HGLOBAL` em caso de falha no `SetClipboardData`.
- Otimização do motor offline PT-BR: ~100 regras de palavra única convertidas em tabela `HashMap` O(1) de passagem única + `HashSet` para palavras protegidas.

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
