# Guia Editorial dos Estilos — RevisaFácil

Este documento registra os critérios linguísticos e as obras de referência que fundamentam os **4 estilos de revisão** do RevisaFácil (mantidos em paridade exata entre [`src/styles.rs`](../src/styles.rs) no Windows e [`RevisionStyle.kt`](../android/app/src/main/java/io/github/danielleitehub/revisafacil/core/RevisionStyle.kt) no Android).

---

## Regras Universais (aplicadas a todos os estilos)

Independentemente do estilo selecionado, todo revisor do RevisaFácil obedece a quatro salvaguardas editoriais:

1. **Preservação integral de sentido e dados:** fatos, números, datas, nomes próprios, siglas, menções (`@`), URLs, e-mails, blocos de código, emojis já existentes e quebras de linha são mantidos intactos.
2. **Proibição de invenção e de resposta:** o revisor nunca acrescenta informações, títulos, saudações (*"Prezado,"*) ou despedidas (*"Atenciosamente,"*) ausentes no texto original — e, se o trecho contiver perguntas ou pedidos, apenas os revisa sem respondê-los.
3. **Princípio da parcimônia:** se o texto já estiver adequado ao estilo pedido, é devolvido inalterado (evitando trocas gratuitas por sinônimos).
4. **Isolamento de saída e segurança:** a resposta traz exclusivamente o texto revisado, sem aspas extras nem comentários, e o texto do usuário é encapsulado em `<texto_para_revisar>` para impedir *prompt injection*.

---

## Os 4 Estilos de Revisão

### 1. Neutro — *Apenas gramática (intervenção mínima)*

- **Objetivo:** revisão estritamente ortográfico-gramatical (**sem copidesque**). Corrige desvios objetivos de ortografia (Acordo Ortográfico/VOLP), acentuação, hífen, pontuação, crase, concordância verbal/nominal, regência e erros evidentes de digitação.
- **Limites explícitos:** preserva a voz, o vocabulário, a ordem frasal e o grau de formalidade do autor; evita **hipercorreção** (como impor ênclises artificiais onde o registro é espontâneo).
- **Fundamentação:**
  - **Aristides Coelho Neto** — *Além da Revisão: critérios para revisão textual* (Ed. Senac): separação rigorosa entre revisão linguística (intervenção mínima e respeito à autoria) e copidesque.
  - **Academia Brasileira de Letras (ABL)** — *Vocabulário Ortográfico da Língua Portuguesa (VOLP)* e *Acordo Ortográfico da Língua Portuguesa*.
  - **Evanildo Bechara** — *Moderna Gramática Portuguesa*; **Celso Cunha & Lindley Cintra** — *Nova Gramática do Português Contemporâneo*.
  - **Ataliba Teixeira de Castilho** — *Nova Gramática do Português Brasileiro*; **Marcos Bagno** — *Gramática Pedagógica do Português Brasileiro*: prevenção à hipercorreção frente ao português brasileiro real.

### 2. Casual — *Natural / WhatsApp*

- **Objetivo:** português brasileiro vivo, claro, próximo e fluido para chats, WhatsApp e mensagens cotidianas.
- **Critérios práticos:** frases curtas, ordem direta, vocabulário cotidiano e sintaxe natural do Brasil (incluindo próclise espontânea como *"me avisa"* / *"te mando"* e uso natural de *"você"* ou *"a gente"*), evitando ênclises rígidas, jargão corporativo ou tom robótico.
- **Limites explícitos:** naturalidade sem caricatura — não inventa gírias forçadas, não exagera em exclamações nem adiciona emojis que não existam no original.
- **Fundamentação:**
  - **Luiz Antônio Marcuschi** — *Da fala para a escrita*, *Produção Textual, Análise de Gênero e Compreensão* e *Hipertexto e Gêneros Digitais* (org. com Antônio Carlos Xavier): mensagens instantâneas situam-se no **contínuo fala-escrita**, aliando ritmo conversacional e inteligibilidade.
  - **Ataliba Teixeira de Castilho** (*Nova Gramática do Português Brasileiro*) e **Marcos Bagno** (*Gramática Pedagógica do Português Brasileiro*): legitimidade da próclise e da sintaxe brasileira espontânea.
  - **William Zinsser** — *Como Escrever Bem* (*On Writing Well*): voz humana, direta e autêntica.

### 3. Trabalho — *Profissional / E-mail*

- **Objetivo:** comunicação profissional clara, precisa, concisa e cordial para e-mails, Teams, Slack, relatórios e estudos.
- **Critérios práticos:**
  - **Ordem direta** (sujeito + verbo + complemento) e períodos curtos;
  - **Voz ativa** e **verbos concretos** no lugar de nominalizações pesadas / "zumbis nominais" (*"validar"* em vez de *"realizar a validação"*);
  - Eliminação de **gerundismo** (*"vou estar enviando"*), redundâncias, palavras vazias e corporativês opaco;
  - Evidência do ponto principal ou da ação esperada, com tom cooperativo e sem rispidez.
- **Fundamentação:**
  - **ABNT NBR ISO 24495-1** (*Linguagem Simples / Plain Language*) e **Heloisa Fischer** (*Clareza em textos de e-gov, uma questão de cidadania* / Comunica Simples): o leitor deve encontrar, compreender e usar a informação sem esforço excessivo.
  - **Othon Moacyr Garcia** — *Comunicação em Prosa Moderna* (FGV): clareza, precisão vocabular e concisão.
  - **Manual da Redação da Folha de S.Paulo**, **Manual de Comunicação do Senado Federal (Secom)** e **Dad Squarisi & Arlete Salvador** (*Escrever Melhor: guia para passar os textos a limpo*, Ed. Contexto): ordem direta, voz ativa e combate ao gerundismo e clichês.
  - **William Zinsser** (*Como Escrever Bem*), **William Strunk Jr. & E. B. White** (*Elementos de Estilo*) e **Steven Pinker** (*O Sentido do Estilo*): corte de excessos (*clutter*) e eliminação de "zumbis nominais".
  - **Barbara Minto** — *O Princípio da Pirâmide* (*The Pyramid Principle*): destaque do ponto central/ação esperada na comunicação executiva.

### 4. Formal — *Norma culta / Polido*

- **Objetivo:** redação formal contemporânea para comunicações institucionais, acadêmicas, diretoria, clientes e professores.
- **Critérios práticos:**
  - Rigor na **norma-padrão escrita do PT-BR**: ortografia, pontuação, crase, concordância, regência verbal/nominal e colocação pronominal culta (evitando próclise em início de período e coloquialismos como *"a gente"*, *"pra"*, *"tá"* ou *"ter"* existencial);
  - Tom polido e respeitoso, propriedade vocabular, **paralelismo sintático** e **coesão** clara entre as ideias;
  - **Elegância com clareza e concisão:** rejeição explícita ao **"burocratês"**, à prolixidade, ao gerundismo e a clichês arcaicos (*"venho por meio desta"*, *"outrossim"*, *"supracitado"*, *"diante do exposto"*), sem inventar pronomes de tratamento solenes (*"Vossa Senhoria"*) ausentes no original.
- **Fundamentação:**
  - **Manual de Redação da Presidência da República (3ª edição, 2018)**: consolida clareza, precisão, concisão, coesão, coerência, formalidade e uso da norma-padrão — afastando arcaísmos e rebuscamento artificial.
  - **Othon Moacyr Garcia** — *Comunicação em Prosa Moderna* (FGV): propriedade vocabular, paralelismo sintático e estruturação lógica.
  - **Irandé Antunes** — *Lutar com palavras: coesão e coerência* (Parábola Editorial): articulação coesiva e unidade lógica do texto.
  - **Steven Pinker** — *O Sentido do Estilo* (*The Sense of Style*): defesa do **estilo clássico** (lúcido e elegante) contra o estilo burocrático.
  - **Evanildo Bechara** (*Moderna Gramática Portuguesa*) e **Celso Cunha & Lindley Cintra** (*Nova Gramática do Português Contemporâneo*): referência normativa de concordância, regência, crase e colocação pronominal.

---

## Motor Offline PT-BR

Quando sem internet ou sem chave API, o RevisaFácil aplica automaticamente correção gramatical/ortográfica neutra e determinística (`src/offline.rs` e `OfflineReviser.kt`), restringindo-se a desvios inequívocos (concordância clássica com *"a gente"*, verbos impessoais *"haver"* e *"fazer"*, *"para eu"* + infinitivo, casos de crase estritamente proibida, pleonasmo temporal *"há ... atrás"*, hifenização do Acordo Ortográfico/VOLP e ortografia), sem alterar o estilo nem o vocabulário do autor.
