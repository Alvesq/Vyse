# Vyse para Windows

## Abrir

Na pasta do projeto, abra **target/Vyse-2.0.5/Vyse.exe**. Mantenha o executável, **vyse-login.exe** e **libmpv-2.dll** juntos. A pasta pode ser movida como uma unidade. A versão 2.0.5 traz os shaders do DirectX dentro do executável, inclusive no perfil fastdev. Esta compilação local x64 usa o perfil fastdev e não é assinada. Se recebeu o ZIP, extraia todo o conteúdo antes de abrir o aplicativo. O servidor opcional fica separado do ZIP. Os dados ficam em %APPDATA%/com.vyse.desktop, separados dos dados do aplicativo de origem.

O projeto parte da [base original 2.0.1](https://github.com/SimoHypers/limusic/tree/ca6876eb) e conserva o histórico Git. A identidade visual usa o símbolo branco e cinza fornecido, a fonte SF Pro Rounded Semibold e o conjunto [Keyline](https://keylineicons.com/). Confirme os direitos sobre a fonte e a marca antes de redistribuir o pacote.

## Reprodução na versão 2.0.5

* Em **Aparência → Fundo com capa**, ative a capa desfocada com movimento suave no player e nas letras. O papel de parede do Início é independente.
* Em uma playlist, selecione **Ordem aleatória**. Para voltar à ordem original, selecione de novo o mesmo modo. A escolha fica salva por conta e playlist neste computador.
* O Vyse consulta o catálogo público da Apple pelo nome dos artistas em destaque na Home e nas páginas de artista. Os cartões usam o logo quando disponível. A página do artista também procura a animação editorial do perfil. Para a animação silenciosa de até seis segundos é preciso ter o FFmpeg no PATH. Sem correspondência ou sem rede, o Vyse preserva a imagem e o título do YouTube Music. O logo do ILLIT também está incluído localmente.
* O nome enviado pelo Rich Presence é Vyse. Para usar um registro próprio no Discord, defina VYSE_DISCORD_APP_ID com o identificador público numérico do aplicativo antes de abrir o Vyse.

## Reunir playlists

Em **Criar playlist → Importar de serviços**, dê um nome à lista e cole um link por serviço. Pode preencher apenas os serviços desejados. Use links públicos do Spotify e do Apple Music e uma playlist acessível à sua conta do YouTube Music. O Vyse lê os metadados disponíveis e usa a busca do YouTube Music para identificar as faixas externas. Se o serviço informar que a lista está incompleta, o Vyse pede outro link antes de prosseguir.

Selecione **Revisar músicas**, confira as correspondências e escolha onde salvar. O resultado é uma playlist única. Cada ID do YouTube Music entra uma vez. Gravações com IDs diferentes podem aparecer separadamente. A lista combinada não sincroniza alterações posteriores nas playlists de origem.

## Primeiro acesso e perfil

Use **Entrar com Google** na primeira abertura. O auxiliar WebView2 conclui o login do YouTube Music. A sessão é restaurada nas próximas aberturas enquanto o Google a considerar válida. A conta da comunidade é opcional.

Clique no nome ou na foto na página Início ou abra o perfil no menu da conta. A página pessoal exibe o banner, a foto, os emblemas e a bio. Em **Configurações → Perfil**, use foto e banner PNG, JPEG ou WebP, ou animações GIF, MP4, MOV e WebM de até sete segundos. As mídias são armazenadas localmente por canal e têm limite de 50 MB por arquivo. A conversão de animações requer FFmpeg e FFprobe no PATH. O aplicativo descarta o áudio. A foto e o banner são aplicados ao escolher os arquivos. Use **Salvar** para aplicar a cor, o nome de exibição (de 1 a 32 caracteres) e a bio (até 240 caracteres em seis linhas). O nome vale no Vyse deste computador. O nome do canal do Google e o identificador de entrada da comunidade permanecem iguais.

## Busca personalizada

A partir de duas letras, a busca sugere até três músicas conhecidas, mesmo antes da resposta do YouTube Music. O Vyse dá prioridade aos títulos compatíveis com a consulta e aos artistas mais ouvidos. Por exemplo, se você ouve ILLIT, “Midnight Fiction” pode aparecer ao digitar “midnight” quando estiver no seu histórico, nas suas curtidas ou nos resultados disponíveis. O critério vale para qualquer artista. Digite o título e o artista para restringir a busca.

O índice é calculado neste computador. Ele considera as reproduções da conta Google ativa, o histórico e as curtidas acessíveis pelo YouTube Music, além das curtidas da sessão da comunidade. Em instalações antigas com várias contas, as reproduções locais sem identificação permanecem nas estatísticas gerais e são excluídas das sugestões pessoais.

## Contas

* Em **Configurações → Conta → Conta Vyse**, crie um nome de 3 a 28 caracteres com letras ASCII, números, hífen ou sublinhado. Use uma senha de pelo menos 10 caracteres. O painel da comunidade lista as curtidas da conta Vyse. O chat mostra até 50 mensagens e se atualiza enquanto está aberto. A sessão dura até 24 horas e o token fica na memória. Ao encerrar o programa será preciso entrar novamente.
* Em **Configurações → Conta → Conta Google**, use a janela do YouTube Music. O auxiliar de entrada depende do WebView2. A barra superior permite alternar ou remover contas Google. O Início usa o feed autenticado do InnerTube e dá preferência a artistas do histórico recente e das curtidas. A classificação adicional é própria do Vyse. Com as duas contas abertas, o coração salva a faixa no perfil Vyse.
* Sem servidor, contas e chat são locais e os perfis deste computador compartilham a mesma sala em community.sqlite. O banco é um arquivo local, sujeito às permissões do usuário do Windows. Nunca use a senha do Google na conta Vyse.

### Servidor opcional

O executável **target/community/debug/vyse-community.exe** cria vyse-community.sqlite no diretório de trabalho. Escuta somente em 127.0.0.1 na porta 7356. Para testar no mesmo computador, inicie o servidor em uma pasta reservada e depois inicie o cliente de outro terminal com estas variáveis.

~~~powershell
$env:VYSE_COMMUNITY_URL = 'http://127.0.0.1:7356'
./target/Vyse-2.0.5/Vyse.exe
~~~

Para usar o chat em outros computadores, o operador deve publicar a rota POST /v1/community em um domínio HTTPS por meio de um proxy reverso e configurar VYSE_COMMUNITY_URL com a origem HTTPS nos clientes. O servidor não foi publicado. Configure limites de requisições e de cadastros, autorização de acesso, políticas de moderação e cópias de segurança antes de expor a sala ao público. Os perfis do servidor são independentes dos locais.

## Interface

* **F11** alterna a tela cheia. Em **Configurações → Aparência**, ative **Barra flutuante em tela cheia** para remover a faixa de fundo. A opção **Controles completos em tela cheia** exibe os demais atalhos além da casinha e da busca. A tela de letras conserva os controles próprios.
* Os atalhos do Início são preenchidos pelo histórico, pela biblioteca e pelas recomendações do feed. Os itens já fixados mantêm suas posições.
* A fila inicia fechada. Clique no botão de fila para abrir ou fechar. Dentro do player também há um botão de fechar. Esc fecha o painel antes de voltar para a página.
* Mova o ponteiro para a lateral esquerda para abrir a biblioteca. Em **Aparência**, ative a ocultação para deixar somente a área de ativação na borda.
* Velocidade e pitch usam passos de 0,02× nos controles manuais. Os efeitos predefinidos mantêm os valores originais.
* Em **Configurações → Discord**, escolha se deseja usar a presença, a capa e o temporizador. A presença vem ativada em perfis sem preferência anterior.
* A conexão com o Last.fm exige chaves de aplicativo. É possível fornecê-las na tela de conexão ou nas variáveis VYSE_LASTFM_API_KEY e VYSE_LASTFM_API_SECRET. Ao serem informadas pela interface, elas são salvas em texto simples em `lastfm.keys` na pasta de configuração do usuário. Se precisar corrigir o par salvo, feche o Vyse e atualize as chaves no arquivo antes de reabrir. Não distribua esse arquivo. A conta do ListenBrainz usa um token pessoal.
* **Início → Editar Início → Capa como papel de parede** usa a arte atual com movimento enquanto a música toca. A prévia compacta no cabeçalho aparece em janelas de 1200 px ou mais. A barra inferior usa a mesma imagem processada.
* **Configurações → Aparência** reúne cores, seletor hexadecimal e HSV, desfoque, opacidade, refração e temas nomeados. Ajuste a paleta, digite um nome e salve. Salvar com o mesmo nome atualiza o tema.
* Ative **Adaptar cores à capa** com uma faixa que tenha arte. O botão com as amostras abre a paleta dominante e subdominante. **Fixar estas cores** copia o par para o tema e encerra o acompanhamento automático.
* O botão de letras abre a tela cheia. Abra **Configurações → Reprodução** para ajustar as letras. A barra de progresso fica abaixo dos dados da música ou na parte inferior se a capa estiver oculta. Mova o cursor até o topo ou use Esc para voltar. As preferências de letras incluem posição da capa, desfoque das linhas inativas, sincronização e giro. O giro requer marcação de tempo e movimento habilitado. Em telas muito estreitas a letra ocupa a largura disponível.
* Os controles de vidro em **Aparência** têm prévia ao vivo. O Vyse usa os materiais e as molas de [rust-glass](https://github.com/MasterKPG/rust-glass.git) e uma adaptação do shader ao Direct3D 11 do GPUI. Outros sistemas usam painéis translúcidos. A animação de entrada das letras começa quando a tela aparece.

## Recompilar

Use Rust estável x64 MSVC, Visual Studio Build Tools com C++ e Windows SDK. No Developer PowerShell x64, na raiz do projeto, execute o script abaixo. A primeira compilação obtém o libmpv definido em native/libmpv-windows.ps1 e verifica o arquivo antes de extrair.

~~~powershell
./scripts/build-vyse.ps1
~~~

Para distribuição local otimizada, use o argumento **-Profile release**. A opção **-PackageOnly** reúne os binários já compilados. Acrescente **-Zip** para gerar o pacote portátil e o arquivo SHA-256. O script verifica cada entrada e preserva um ZIP existente com o mesmo nome. Nesta máquina, se os compiladores temporários da sessão ainda estiverem disponíveis, a opção **-ToolsRoot "$env:TEMP\vyse-tools"** seleciona esse conjunto. O pacote pronto independe desses arquivos temporários.

~~~powershell
$env:LIB = "$PWD\.libmpv;$env:LIB"
$env:PATH = "$PWD\.libmpv;$env:PATH"
cargo test -p vyse-community --features server
cargo test -p vyse-core
Set-Location native
cargo fmt --check
cargo test --profile fastdev
~~~

Para inspecionar uma cena silenciosa no perfil fastdev, com a aplicação fechada, use um banco de teste separado. A cena adiciona texto fictício e uma imagem local somente aos modelos da interface. Não abre um fluxo de áudio.

~~~powershell
$env:VYSE_DATA_DIR = Join-Path $env:TEMP 'vyse-preview'
$env:VYSE_MULTI = '1'
$env:VYSE_FRAME_PROBE = '1'
$env:RUST_LOG = 'warn,vyse_native::probe=info'
$env:VYSE_PREVIEW_COVER = (Resolve-Path ./assets/icons/icon.png).Path
./target/Vyse-2.0.5/Vyse.exe
~~~

O projeto preserva endereços externos de serviços compatíveis, atribuições, migrações antigas e os bytes de uma assinatura de teste. A atualização pelo canal original está desativada. O selo opcional do Discord só aparece se a imagem tiver sido hospedada pelo responsável e a URL HTTPS for definida em VYSE_DISCORD_BADGE_URL durante a compilação. A publicação de um canal próprio e o uso de chaves de distribuição exigem configuração do mantenedor.

