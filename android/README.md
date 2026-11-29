# RevisaFácil para Android

Versão nativa ultra-leve do **RevisaFácil** para Android (Kotlin + Jetpack Compose / Material 3 + R8), projetada para revisar gramática e ajustar o tom de mensagens em qualquer aplicativo sem rodar serviços em segundo plano.

## Recursos

- **Menu de Seleção de Texto (`ACTION_PROCESS_TEXT`)**: selecione qualquer trecho no WhatsApp, Gmail, Google Classroom, Outlook, Teams ou navegador e toque em **RevisaFácil** ao lado de *Copiar / Colar*. Em campos editáveis, o texto pode ser **substituído automaticamente**.
- **Bottom Sheet compacto sobre o app atual**: revisa imediatamente no estilo padrão, permite alternar entre **Neutro**, **Casual**, **Trabalho** e **Formal**, comparar com o original (`Ver original`) ou ativar o modo **Substituição direta** nos ajustes.
- **Bloco nas Configurações Rápidas (*Quick Settings Tile*)**: para apps que ocultam itens no menu de seleção, adicione o bloco **RevisaFácil** no painel rápido do Android para abrir o Bottom Sheet direto com o texto copiado.
- **Compartilhar (`ACTION_SEND`) + Editor rápido**: abra o app diretamente (2 abas: `Revisar` e `Ajustes`) ou compartilhe texto de qualquer aplicativo.
- **IA Online + Fallback Offline automático**:
  - Online: **Google Gemini Interactions API (`v1`, `Api-Revision: 2026-05-20`, `store: false`)** nos modelos `gemini-3.5-flash-lite` (padrão) e `gemini-4-hydrogen`.
  - Offline: regras gramaticais PT-BR + **dicionário PT-BR compacto embutido (~60.000 palavras, ~242 KB)** com proteção de nomes próprios/marcas + URL opcional do LanguageTool.
- **Privacidade e Segurança**:
  - Chave API cifrada via **Android Keystore (`AES-256-GCM`)**.
  - `android:allowBackup="false"` e `data_extraction_rules.xml` impedindo backup da chave na nuvem.
  - Nenhum histórico de mensagens salvo no aparelho.
  - Tráfego HTTP em texto puro bloqueado globalmente (`network_security_config.xml`), com exceção restrita a `localhost`/`127.0.0.1` para LanguageTool local.

## Requisitos de Build

- **JDK 21** (ou Android Studio JBR)
- **Android SDK** (`compileSdk = 36`, `minSdk = 26`)

## Como compilar e testar localmente

```bash
cd android
./gradlew testDebugUnitTest
./gradlew assembleDebug
./gradlew assembleRelease
```

No Windows (PowerShell):

```powershell
cd android
.\gradlew.bat testDebugUnitTest assembleDebug assembleRelease
```

Os APKs são gerados em `android/app/build/outputs/apk/`.

## Assinatura para Release (`.apk` instalável)

Nunca versione arquivos `.jks`, `.keystore` ou `keystore.properties` (todos já estão no `.gitignore`).

1. Crie uma keystore local (uma única vez):

```bash
keytool -genkeypair -v -keystore revisafacil-release.jks -alias revisafacil \
  -keyalg RSA -keysize 2048 -validity 10000
```

2. Crie `android/keystore.properties` (ignorado pelo Git) **ou** defina as variáveis de ambiente `REVISAFACIL_KEYSTORE_PATH`, `REVISAFACIL_KEYSTORE_PASSWORD`, `REVISAFACIL_KEY_ALIAS` e `REVISAFACIL_KEY_PASSWORD`:

```properties
storeFile=revisafacil-release.jks
storePassword=SUA_SENHA
keyAlias=revisafacil
keyPassword=SUA_SENHA
```

3. No GitHub Actions (`.github/workflows/android.yml`), configure opcionalmente os *Repository Secrets* `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` e `ANDROID_KEY_PASSWORD` para publicar o APK assinado automaticamente a cada tag `v*`.

## Licenças de Terceiros

Consulte [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) para a atribuição MIT do dicionário PT-BR embutido.
