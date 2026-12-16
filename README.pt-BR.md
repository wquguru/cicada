<p align="center">
  <img src="docs/icon.png" width="128" height="128" alt="Ícone do Cicada">
</p>

<h1 align="center">Cicada · 知了</h1>

<p align="center">
  Toda chamada. Toda transmissão. Nenhuma barreira de idioma.<br>
  Entenda, responda falando e lembre de tudo. Notas de reunião ao vivo, transcrições bilíngues, legendas e interpretação no Mac, Windows, Linux, Android, iPhone e iPad.
</p>

<p align="center">
  <a href="https://cicada.indaloop.app"><img src="https://img.shields.io/badge/Website-cicada.indaloop.app-E8552B?style=for-the-badge" alt="Site: cicada.indaloop.app" height="36"></a>
  &nbsp;
  <a href="https://cicada.indaloop.app/en/download/"><img src="https://img.shields.io/badge/Download-Mac%20·%20Windows%20·%20Linux%20·%20Android%20·%20iPhone%20·%20iPad-15171C?style=for-the-badge" alt="Baixar para Mac, Windows, Linux, Android, iPhone e iPad" height="36"></a>
  &nbsp;
  <a href="https://x.com/wquguru"><img src="https://img.shields.io/badge/Follow-@wquguru-000000?style=for-the-badge&logo=x&logoColor=white" alt="Siga @wquguru no X" height="36"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/macOS-14.4%2B-black" alt="macOS 14.4+">
  <img src="https://img.shields.io/badge/Windows-10%202004%2B-black" alt="Windows 10 2004+">
  <img src="https://img.shields.io/badge/Ubuntu-22.04%2B-black" alt="Ubuntu 22.04+">
  <img src="https://img.shields.io/badge/Android-10%2B-black" alt="Android 10+">
  <img src="https://img.shields.io/badge/iOS-26%2B-black" alt="iOS 26+">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue" alt="Apache-2.0">
</p>

<p align="center">⭐ Dê uma estrela neste repositório se ele for útil para você, assim fica fácil encontrá-lo depois</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.pt-BR.md">Português</a></p>

> [!WARNING]
> **Aviso**: o Cicada não tem nenhuma relação com criptomoedas, tokens ou NFTs. Nunca emitimos uma moeda e nunca emitiremos.

Em reuniões ou transmissões ao vivo, o Cicada mostra legendas bilíngues em tempo real e escreve notas de reunião estruturadas enquanto escuta. Quando chega a sua vez de falar, mantenha pressionada a tecla de fala (`⌥` direito no Mac, `Ctrl` direito no Windows, personalizável) e fale — o outro lado ouve a sua voz traduzida direto na chamada. O Cicada escuta o áudio do sistema diretamente, sem enviar bots para a reunião, então ninguém percebe nada. Em Macs com Apple silicon, todo o reconhecimento de fala acontece no dispositivo, então o áudio nunca sai do seu computador.

**Onde funciona**: qualquer coisa que reproduza som no seu computador — Tencent Meeting, Feishu, DingTalk, WeCom, Zoom, Teams, Google Meet, Webex, Discord e chats de voz do Telegram, além de X Spaces, YouTube, Twitch, Bilibili Live, podcasts e páginas da web. Nos celulares, o sistema bloqueia a gravação do áudio de aplicativos de chamada e de reunião — coloque no viva-voz e use o modo Presencial.

<p align="center">
  <img src="docs/demo.gif" width="800" alt="Uma transmissão ao vivo da Bloomberg em inglês no YouTube com as notas ao vivo em chinês do Cicada, tópicos e diagrama de espinha de peixe à direita e legendas bilíngues na parte inferior">
</p>

## Plataformas

| Plataforma | Requisitos | Observações |
|---|---|---|
| Mac | macOS 14.4+, Apple silicon / Intel | Conjunto completo de recursos. Reconhecimento no dispositivo em Apple silicon (funciona sem chave); o Intel precisa de uma chave Ling (fala reconhecida pelo Ming) |
| Windows | Windows 10 2004+, x64 / ARM64 | Precisa de uma chave de serviço de IA (Ling, OpenRouter, ZenMux etc.); veja [windows/](windows/README.md) |
| Linux | Ubuntu 22.04 / 24.04 desktop | Precisa de uma chave de serviço de IA; a janela de notas fica visível no compartilhamento de tela; veja [linux/](linux/README.md) |
| Android | Android 10+ | Precisa de uma chave de serviço de IA; legendas para vídeos e transmissões, interpretação presencial; veja [android/](android/README.md) |
| iPhone / iPad | iOS / iPadOS 26+ | Beta público no TestFlight. Reconhecimento no dispositivo (funciona sem chave); escuta o ambiente e outros apps por meio de uma transmissão de tela; interpretação presencial; veja [abaixo](#iphone-e-ipad) |

Os instaladores estão disponíveis na [página de download](https://cicada.indaloop.app/en/download/) e em [Releases](https://github.com/wquguru/cicada/releases). O app para iPhone e iPad é instalado pelo [TestFlight](https://testflight.apple.com/join/6qzpqJQf). Todas as plataformas compartilham o mesmo número de versão e o mesmo formato de registro de reunião. As seções abaixo usam o app para Mac para apresentar os recursos.

## Recursos

### Notas ao vivo e transcrição bilíngue

Enquanto você escuta, o Cicada organiza um resumo, tópicos e pontos-chave, conclusões, tarefas, um diagrama de espinha de peixe e um glossário de nomes e termos. Clique em qualquer conclusão ou tarefa para voltar direto às falas originais. Pressione `⌘F` para buscar — até homófonos reconhecidos errado aparecem.

Com um serviço de IA conectado, nomes e termos ouvidos errado são corrigidos na hora: homófonos são corrigidos imediatamente, enquanto nomes desconhecidos são perguntados uma vez e corrigidos automaticamente depois que você confirma. Você pode colar termos comuns em **Lista de palavras** nas Configurações com antecedência. Depois da reunião, selecione **Editar linha…** para corrigir em lote a mesma palavra ouvida errado em toda a sessão, com suporte completo a desfazer.

### Legendas ao vivo e detecção de idioma

O Cicada detecta o idioma falado em segundos e o traduz para o idioma do seu sistema; pressione `⌃⌥S` para alternar os modos de exibição. A barra de legendas só aparece quando alguém fala e fica translúcida sob o ponteiro para não atrapalhar. No macOS 26 com Apple silicon, o Cicada também escuta de novo no dispositivo para refinar cada linha de 15 a 30 segundos depois, corrigindo erros de digitação e palavras perdidas.

### Reuniões presenciais e híbridas

Clique em **Ligar o microfone** para captar as pessoas que falam na sala. As reuniões híbridas usam este mesmo botão: o áudio do computador é marcado como **Online** e o áudio do microfone como **Na sala**, combinados em um único registro (no macOS 14 e 15, ligar o microfone escuta apenas a sala). Com alto-falantes, o Cicada remove automaticamente o áudio duplicado; com fones de ouvido, os dois lados podem falar ao mesmo tempo e ambos são mantidos. Windows e Linux seguem as mesmas regras.

No Mac, a pequena seta ao lado do botão escolhe qual microfone usar (um iPhone ou um microfone de conferência, por exemplo) sem alterar o padrão do sistema. O que o microfone ouve vai apenas para as notas, nunca para a reunião; para o outro lado ouvir você, use a interpretação simultânea abaixo.

### Interpretação simultânea

Mantenha pressionada a tecla `⌥` direita e fale para que o outro lado ouça a sua voz traduzida no aplicativo da reunião.

No Mac, você também pode ativar o **Mãos livres** em **Configurações › Interpretação**: basta começar a falar enquanto escuta uma reunião, o áudio da reunião diminui automaticamente e a sua voz traduzida sai após 1 segundo de pausa. Ele pausa enquanto o microfone está ligado, e recomendamos voltar para a tecla de fala quando houver outras pessoas por perto, para que as vozes delas não sejam confundidas com a sua.

No Windows, **Interpretar enquanto você fala** (ativado por padrão, em **Configurações › Interpretação**) corta sua fala a cada pausa e envia cada frase, com a sua voz clonada se você a escolheu, enquanto a tecla ainda está pressionada. **Ouvir a tradução deles** fala, só para você, o que a outra pessoa diz já traduzido, mesmo que ela não use o Cicada; recomendamos fones de ouvido.

Ativar a interpretação troca o microfone do sistema para o BlackHole 2ch, um driver virtual que você pode baixar e instalar com um clique. Com uma chave de API Ling, você pode usar vozes naturais ou clonar a sua própria voz a partir de uma gravação de 8 a 30 segundos; sem chave, você ainda pode usar as vozes integradas do macOS. A interpretação no Windows e no Linux, e o modo Presencial do Android, também podem usar a sua própria voz, clonada a partir de uma gravação de 10 a 15 segundos com uma chave Ling.

<p align="center">
  <img src="docs/interpreting.png" width="640" alt="Configurações de interpretação mostrando a tecla de fala Option direita, o idioma de destino, prévias de vozes Ming e vozes do macOS">
</p>

### Registros de reunião

Transcrições bilíngues, notas e gravações de áudio originais são salvas no seu dispositivo. Clique em qualquer linha para reproduzir a partir daquele ponto enquanto o texto é destacado e rola junto. O modelo de impressão de voz no dispositivo separa os falantes automaticamente (e preenche os nomes deles quando há uma chave Ling), e você pode renomeá-los ou mesclá-los a qualquer momento se alguém for identificado errado. No Mac, dê um nome a um falante e clique em **Lembrar esta voz** (combine antes com a pessoa) e as próximas reuniões vão reconhecê-la; a impressão de voz fica neste Mac, e **Configurações › Geral › Lembrar falantes** permite gerenciá-la ou excluí-la. Por enquanto, o "você" no registro cobre apenas o que você diz enquanto mantém a tecla de fala pressionada; captar o que você diz diretamente na reunião está no [roteiro](#roteiro).

Depois de uma reunião, você pode gerar notas retroativamente, clicar no resumo, em uma conclusão ou em uma tarefa na janela principal para corrigi-los ali mesmo, usar **Transcrever novamente** na gravação se o idioma errado foi escolhido, exportar para Markdown, Word e legendas SRT, ou transcrever arquivos locais de áudio e vídeo por **Arquivo › Importar gravação ou vídeo…**. No Mac, **Copiar notas** (⇧⌘C) cola no Feishu, Notion ou Word com seus títulos, listas e a imagem do diagrama de espinha de peixe, e como Markdown em um chat. Ative **Configurações › Geral › Salvar na pasta** e cada reunião também é salva automaticamente como Markdown (com frontmatter no topo para agentes) em um cofre do Obsidian ou outra pasta, atualizando automaticamente sempre que você a renomeia ou gera as notas de novo.

Clique em **Compartilhar…** para gerar um link para as notas (opcionalmente incluindo a transcrição bilíngue completa) com prazo de expiração e senha; antes de enviar, ele bloqueia automaticamente chaves, informações não publicadas da empresa e outros conteúdos sensíveis.

<p align="center">
  <img src="docs/records.png" width="640" alt="Janela de registros de reunião mostrando falantes identificados e uma transcrição linha a linha em inglês e chinês">
</p>

## Privacidade e permissões

**Macs com Apple silicon**: a gravação e o reconhecimento de fala acontecem no seu computador; o áudio nunca sai dele. Apenas o texto reconhecido é enviado (para tradução e notas de reunião). Exceções: as falas suas durante a interpretação com uma chave Ling configurada, clicar em **Usar o Ling por enquanto** ou mudar para um serviço próprio em **Configurações › Serviço de IA** enviam áudio ao serviço correspondente. Sem uma chave de API, legendas ao vivo, tradução, registros de reunião e interpretação funcionam de graça. Notas ao vivo, tradução de voz em uma etapa e clonagem de voz exigem a sua própria chave de API do Ling (serviço de LLM da Ant Group). Uma hora de reunião custa aproximadamente ¥0,15 a ¥1 RMB, e o Ling oferece ¥10 de crédito gratuito por mês, o suficiente para 10 a 50 horas.

**iPhone e iPad**: como nos Macs com Apple silicon, a gravação e o reconhecimento de fala acontecem no dispositivo; apenas o texto reconhecido é enviado (para tradução e notas). Legendas, tradução e registros de reunião funcionam sem chave; as notas ao vivo precisam de uma chave Ling ou de outro serviço de IA.

**Macs Intel, Windows, Linux, Android**: o reconhecimento de fala acontece na nuvem e exige uma chave de serviço de IA; o áudio é enviado em segmentos para o Ming do Ling ou para o serviço que você escolher (OpenRouter, ZenMux etc.). As gravações e os registros de reunião continuam ficando apenas no seu dispositivo.

O app para Mac só pede uma permissão quando você usa o recurso correspondente, e todo o resto funciona normalmente se você recusar:

| Permissão | Para que serve | Sem ela |
|---|---|---|
| Gravação de áudio do sistema (Gravação de Tela e Áudio do Sistema) | Escuta o áudio do sistema para as legendas; nunca grava a tela | Legendas e notas não funcionam |
| Microfone | Segurar para falar ou **Mãos livres** na interpretação; clique em **Ligar o microfone** para escutar a sala de reunião | Não é possível falar para traduzir nem escutar a sala |
| Monitoramento de entrada | Detecta a tecla `⌥` direita (não bloqueia nem registra outras teclas) | Troque por um atalho `⌃`/`⌘` para dispensar esta permissão |
| Senha de administrador | Instala o microfone virtual BlackHole 2ch (pedida uma vez) | O outro lado não ouve a interpretação; todo o resto funciona |

- **Rede transparente**: só se conecta à internet para tradução (`translate.googleapis.com`), para o serviço de IA que você configurou (como `api.ant-ling.com`), para baixar o driver BlackHole notarizado pela Apple (verificado com SHA-256) e para checar atualizações no GitHub uma vez por dia. Sem análises, sem rastreamento e sem servidor próprio.
- **Armazenamento local**: registros e gravações ficam em `~/Library/Application Support/LiveSubs`. Sua chave e sua amostra de voz só podem ser lidas pela sua conta atual do sistema e ficam fora do Time Machine e dos logs.
- **Oculto na captura de tela**: no Mac, compartilhamento de tela, gravações de tela e capturas de tela não conseguem captar a janela de notas. Você pode ativar manualmente **Mostrar no compartilhamento de tela** ao gravar uma demonstração.

## Modelos

A tabela abaixo mostra a configuração em Macs com Apple silicon. Ao usar um serviço próprio (**Outro (compatível com OpenAI)**), você pode ativar **Enviar áudio e texto apenas ao seu serviço** em **Configurações › Serviço de IA** para dispensar completamente o Google.

| Recurso | Com uma chave Ling | Sem chave / alternativa |
|---|---|---|
| Reconhecimento de fala e detecção de idioma | Apple `SpeechAnalyzer` / `SpeechTranscriber` (no dispositivo); o macOS 14.4–15 usa `SFSpeechRecognizer` (no dispositivo, precisa do Ditado) | Igual |
| Tradução de frases concluídas | Ling `Ling-3.1-flash` (pode ser trocado por `Ling-3.0-flash` em Configurações › Serviço de IA) | Google Tradutor → Apple `Translation` (no dispositivo, somente macOS 26) |
| Tradução da frase ainda em andamento | Google Tradutor | Mostra o texto original até ser substituído pela tradução da frase completa |
| Notas ao vivo e versão completa pós-reunião | Ling `Ling-3.1-flash` | Indisponível |
| Verificação se a chave funciona | Ling `Ling-3.0-tiny` (1 token) | — |
| Interpretação: ouvir e traduzir | Ming `Ming-3.0-audio-flash` (em uma etapa) | Reconhecimento no dispositivo da Apple + a cadeia de tradução acima |
| Interpretação: saída de voz e clonagem de voz | Ming `Ming-3.0-tts-0.5B` | Vozes integradas do Mac (`AVSpeechSynthesizer`), sem clonagem |
| Identificação de falantes | WeSpeaker ResNet34-LM (incluído, roda no dispositivo via Core ML) | Igual |

## Configurando uma chave de API do Ling

1. Cadastre-se e entre na [plataforma aberta do Ling](https://chat.ant-ling.com/platform/api), crie um token e copie a chave que começa com `sk-`.
2. Abra **Configurações › Serviço de IA** no Cicada (ou o banner no topo da janela de notas), cole a chave e salve.

**Não consegue se cadastrar no Ling?** No canto superior direito de **Configurações › Serviço de IA** (ou clicando em **Não pode usar o Ling?** durante a introdução), você pode mudar para OpenRouter, ZenMux, OpenAI ou qualquer serviço compatível com OpenAI (incluindo serviços locais ou de rede local como Ollama, vLLM, SGLang, Qwen3-ASR e Whisper).

Depois da troca, as notas ao vivo e a tradução de frases completas continuam funcionando, e OpenRouter e ZenMux também podem usar vozes naturais do Gemini na interpretação; a tradução de voz em uma etapa e a clonagem de voz são suportadas apenas pelo Ling. Com um serviço próprio, as notas e a nomeação de falantes podem usar um modelo mais forte dele mesmo, ou se conectar a outro serviço (informe o endereço e a chave dele); busque modelos na lista ou digite um diretamente se ele não for encontrado. Quando Windows, Linux ou Android trocam para outro serviço, a escuta do outro lado também passa pelo novo serviço, então as legendas ficam 1–2 segundos atrás do Ling. Se uma conexão falhar, as Configurações informam diretamente se o problema é a chave, o modelo ou o proxy (veja a [página de configuração](https://cicada.indaloop.app/en/start/#proxy) para detalhes sobre proxy).

## Requisitos e instalação

Os instaladores estão na [página de Releases](https://github.com/wquguru/cicada/releases/latest) e no [site](https://cicada.indaloop.app), e você pode verificar os checksums SHA-256 com o `checksums.txt` em Releases. Se tiver dúvidas, fale com o autor [@wquguru](https://x.com/wquguru) no X.

### Mac

Requer macOS 14.4+ (Apple silicon e Intel). Em Apple silicon com macOS 14.4–15, primeiro vá em **Ajustes do Sistema › Teclado** para ativar o **Ditado** e adicionar os idiomas que você quer ouvir; o macOS 26 usa diretamente o novo modelo no dispositivo, sem precisar do Ditado; Macs Intel usam o reconhecimento Ming na nuvem e exigem uma chave Ling.

Baixe `Cicada-<version>-macOS-AppleSilicon.dmg` ou `Cicada-<version>-macOS-Intel.dmg` e arraste o Cicada para Aplicativos (verifique com `shasum -a 256 Cicada-*.dmg`). O app é assinado e notarizado pela Apple, então abre com um clique duplo. Siga o guia de introdução para conceder as permissões e experimentar a reunião de exemplo.

<p align="center">
  <img src="docs/onboarding.png" width="640" alt="Etapa 2 da introdução reproduzindo uma reunião de exemplo entre duas pessoas com legendas bilíngues ao vivo">
</p>

### Windows

Requer Windows 10 2004+ (x64 ou Snapdragon ARM64). Baixe o instalador e dê um clique duplo para instalar sem direitos de administrador. Se o SmartScreen bloquear, clique em **Mais informações › Executar assim mesmo**. Quando você usar a interpretação, o guia o leva pela instalação do microfone virtual gratuito VB-Cable.

### Linux

Requer Ubuntu 22.04 ou 24.04 desktop (x86_64 ou arm64). Baixe `Cicada-<version>-Linux.tar.gz` e execute `tar xzf Cicada-<version>-Linux.tar.gz && cicada-linux/install.sh` em um terminal. A interpretação cria automaticamente um "Cicada Microphone", sem driver para instalar. As janelas no Linux não podem se ocultar do compartilhamento de tela, então a janela de notas indica que está visível ao compartilhar a tela. Para ativar **Configurações › Geral › Salvar áudio da reunião**, primeiro instale os formatos de mídia de terceiros do sistema (como `ubuntu-restricted-extras`) para obter um codificador AAC. Ativar **Configurações › Lista de palavras › Corrigir palavras ouvidas errado ao vivo** envia uma requisição de texto extra por frase.

### Android

Requer Android 10+. Baixe e instale `Cicada-<version>-Android.apk`; no Android 15 e posteriores, permita as configurações restritas em Informações do app na primeira vez que ativar as legendas flutuantes. Ele também inclui impressões de voz no dispositivo para separar falantes e corrige palavras ouvidas errado ao vivo enquanto escuta. Aplicativos de chamada e de reunião bloqueiam a captura do áudio interno no Android — basta colocar a chamada no viva-voz e mudar para **Presencial**.

### iPhone e iPad

Requer iOS / iPadOS 26+. O app está em beta público: instale o TestFlight pela App Store e depois abra [o link de convite](https://testflight.apple.com/join/6qzpqJQf) no seu iPhone ou iPad. A fala é reconhecida no dispositivo, e a **Detecção automática** escolhe o idioma. Legendas, tradução e registros de reunião funcionam sem chave; as notas ao vivo precisam de uma chave Ling, OpenRouter, ZenMux ou do seu próprio serviço.

Ele escuta a sala pelo microfone, e a **Interpretação Presencial** fala a tradução pelo alto-falante (também com mãos livres). Para ouvir outro app, como um X Space ou um vídeo, escolha **Som do telefone** em **Fonte de áudio** e inicie a transmissão de tela; apps de chamada com cancelamento de eco chegam em silêncio, e o que você diz em um Space não é incluído. Ele não consegue falar dentro de outros apps. Gravações e vídeos são importados de Arquivos, Fotos ou da folha de compartilhamento. Os registros usam o formato do Mac e são exportados para Markdown, Word e SRT ou por um link de compartilhamento, e ele pode lembrar pessoas pela voz. Enquanto escuta, aparece em uma Live Activity e na Dynamic Island; o Botão de Ação, a Central de Controle e a Siri o iniciam.

## Roteiro

Em ordem aproximada de prioridade; fique à vontade para abrir uma Issue com o que você gostaria de ver. Veja [docs/ROADMAP.md](docs/ROADMAP.md) para detalhes.

- **Assinatura de código no Windows**: assinatura oficial do instalador do Windows para eliminar o aviso de segurança (o app para Mac já é notarizado) e chaves de IA de volta ao chaveiro do sistema.
- **Reconhecimento de falantes nas outras plataformas**: o Mac já lembra as vozes de colegas frequentes e os reconhece em reuniões futuras; Windows, Linux e Android vêm em seguida.
- **Notas sem chave**: gerar notas de reunião em Macs compatíveis usando os modelos no dispositivo da Apple.
- **Android nas lojas de aplicativos**: chega de instalar o APK manualmente.
- **iPhone e iPad na App Store**: o app está em beta público no TestFlight agora; a publicação na App Store vem em seguida.

## Desinstalação

Feche o Cicada e arraste-o da pasta Aplicativos para a Lixeira. Os registros de reunião e as gravações ficam em `~/Library/Application Support/LiveSubs` e podem ser excluídos manualmente se não forem mais necessários. Para limpar as configurações, execute:

```bash
defaults delete com.wquguru.cicada
```

## Desenvolvimento

O app para Mac só requer as Xcode Command Line Tools (`xcode-select --install`) e não tem dependências de terceiros. No macOS 27, se `SwiftUIMacros` for informado como ausente, instale o Xcode completo e execute `sudo xcode-select -s /Applications/Xcode.app`. Para compilar em outras plataformas, veja [windows/README.md](windows/README.md), [linux/README.md](linux/README.md) e [android/README.md](android/README.md).

```bash
scripts/build.sh            # dev build → build/Cicada.app ("Cicada Dev", runs alongside the release app)
open build/Cicada.app
scripts/package.sh          # package release DMG, zip, and SHA-256 checksums
```

Veja [AGENTS.md](AGENTS.md) para a arquitetura do código. O código-fonte do site está em `site/` (gerado por `scripts/site.py`), e o histórico de versões está em [CHANGELOG.md](CHANGELOG.md) ou no [changelog do site](https://cicada.indaloop.app/changelog/).

## Licença

Este projeto é licenciado sob [Apache-2.0](LICENSE). O driver do microfone virtual BlackHole 2ch é licenciado sob a GPL; ele não é incluído no instalador e é baixado da URL oficial quando você clica em instalar. O modelo de impressão de voz incluído é o ResNet34-LM do [WeSpeaker](https://github.com/wenet-e2e/wespeaker) treinado no VoxCeleb (CC BY 4.0), convertido para Core ML por `scripts/convert-voiceprint.py`.
