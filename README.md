<p align="center"><img src="docs/logo.png" width="82" alt=""></p>

<h1 align="center">Vyse</h1>
<p align="center">Um player para Windows e Android com letras sincronizadas, capas em movimento e controles de vidro.</p>
<p align="center"><a href="https://alvesq.github.io/Vyse/"><strong>Conheça o Vyse</strong></a>　·　<a href="https://github.com/Alvesq/Vyse/releases/latest">Última versão</a>　·　<a href="#instalação">Instalação</a>　·　<a href="#créditos-aos-projetos-de-origem">Créditos</a></p>

![Vyse no Windows reproduzindo It's Me, do ILLIT](docs/windows.png)

## Da capa ao refrão

No Windows, abra as letras para ver a capa deslizar para o lado. Ao voltar, ela ocupa o centro da tela de novo. Em Configurações, escolha separadamente se clicar no fundo fecha o player ou leva você das letras de volta à capa.

<p align="center"><img src="docs/letra.gif" width="580" alt="O destaque avança pelas palavras da linha em reprodução no Windows"></p>
<p align="center"><sub>Trecho real do player no Windows · Fastlove, Pt. 1 · George Michael · GIF sem áudio</sub></p>

As letras avançam linha a linha. Quando a faixa tem marcações por palavra, o destaque acompanha a voz dentro de cada verso. A disponibilidade de letras, traduções e vídeos varia por música.

## No Android

<img align="right" src="docs/android.png" width="172" alt="Ajustes de aparência e Liquid Glass no Android">

**Tela cheia.** Deslize para cima no player para abrir as letras. Use a seta para voltar à música. Você pode rolar a letra sem fechar o player. Os controles de repetição e ordem aleatória ficam junto dos botões de reprodução.

**Aparência.** Experimente os estilos Clássico, M3 Expressive e Imersivo. Ajuste a transparência do Liquid Glass ou desligue o efeito. Alguns efeitos dependem da versão do Android.

**Conta Vyse.** Crie um perfil local com usuário e senha. Cada perfil tem suas próprias curtidas e participa do chat do aparelho. O acesso ao Google é separado.

**Biblioteca.** Entre no YouTube Music para acessar suas playlists e curtidas. Importe playlists do Spotify e confira as correspondências encontradas no catálogo.

**Entre dispositivos.** A troca de dados do Vyse usa dispositivos vinculados e conectados. O login sozinho não restaura estatísticas locais em outro aparelho.

<br clear="right">

## No computador

| Recurso | Como usar |
| --- | --- |
| Arquivos locais | Escolha uma pasta de músicas para ouvir também sem internet. |
| Reprodução | Ajuste a qualidade, a normalização e a ordem da fila. |
| Vídeo | Quando disponível, um clipe curto pode ocupar o espaço da capa. |
| Controles | Use o mini player, as teclas de mídia e os atalhos de teclado. |
| Integrações | Configure Discord Rich Presence, Last.fm ou ListenBrainz. |

## Instalação

| Sistema | Baixar pelo site | Observação |
| --- | --- | --- |
| Windows 10 ou superior, x64 | [Instalador EXE](https://alvesq.github.io/Vyse/) | Sem assinatura digital. Escolha a pasta e os atalhos no assistente. |
| Android 8 ou superior | [APK universal](https://alvesq.github.io/Vyse/) | APK final assinado. Salve seus dados locais antes de remover a versão de testes, que usa outra assinatura. |

A cada push na main, o GitHub Actions compila os dois apps, assina o APK e atualiza os downloads após a publicação. Ajuste os nomes dos exemplos abaixo para a versão baixada.

Compare o resultado do PowerShell com [SHA256SUMS.txt](https://github.com/Alvesq/Vyse/releases/latest/download/SHA256SUMS.txt) antes de instalar.

```powershell
Get-FileHash .\Vyse-Setup-2.0.61.exe -Algorithm SHA256
Get-FileHash .\Vyse-2.0.61-universal.apk -Algorithm SHA256
```

## Compilar a partir do código

- **Windows** · Em [desktop](desktop/), use Rust MSVC x64, Visual Studio Build Tools com C++ e Windows SDK. Execute `./scripts/build-vyse.ps1`. Veja o [guia do desktop](desktop/VYSE.md).
- **Android** · Em [android](android/), configure o SDK Android e execute `.\gradlew.bat :androidApp:assembleRelease`. Os APKs ficam em `androidApp/build/outputs/apk/release/`.
- **Instalador** · Compile [Vyse.iss](android/installer/windows/Vyse.iss) com Inno Setup 6, definindo `SourceApp` como a pasta absoluta do pacote Windows.
- **Site** · O GitHub Pages serve a pasta [docs](docs/) da branch principal.

## Licenças

O código mantém a licença GNU GPL v3 e os avisos de autoria dos projetos de origem. Consulte as licenças do [desktop](desktop/LICENSE) e do [Android](android/LICENSE), os [avisos de terceiros](desktop/THIRD-PARTY-NOTICES.md) e os [créditos de recursos do Android](android/composeApp/src/commonMain/composeResources/files/). Fontes, ícones e outros recursos têm condições próprias de distribuição.

## Créditos aos projetos de origem

| Plataforma | Código do Vyse | Projeto de SimoHypers | Revisão de origem |
| --- | --- | --- | --- |
| Windows | [desktop](desktop/) | [Limusic](https://github.com/SimoHypers/limusic) | [ca6876eb](https://github.com/SimoHypers/limusic/commit/ca6876ebaef3c4611cebea8529c10537bd97e6fe) |
| Android | [android](android/) | [Limusic for Android](https://github.com/SimoHypers/limusic-android) | [5bcd2e03](https://github.com/SimoHypers/limusic-android/commit/5bcd2e0306bb80c607d78076244720162e057d2c) |

Obrigado a **SimoHypers** pela base dos dois aplicativos e a **Tuan Minh Nguyen Duc (maxrave-dev)** pelo trabalho anterior creditado na versão Android. Os créditos também aparecem em **Configurações → Sobre** nos dois aplicativos.
