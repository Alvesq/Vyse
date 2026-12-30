# Vyse 2.0.5 para Android e Windows

## Instalação de teste

No Android, use o APK universal de produção assinado do Vyse (`com.vyse.android`, Android 8.0 ou superior). Se instalou a versão debug, faça backup dos dados antes de removê-la para trocar de assinatura. Este identificador cria um aplicativo separado da base Android anterior. A instalação não importa dados de outro pacote. No Windows, extraia o ZIP para uma pasta nova e abra `Vyse.exe` com `vyse-login.exe` e `libmpv-2.dll` na mesma pasta. Feche o Vyse antigo antes de iniciar esta versão. O aplicativo de PC usa o perfil local existente do Vyse. Faça uma cópia do perfil antes de testar se quiser poder voltar à versão anterior com o mesmo banco.

## Sincronização

1. Abra as duas versões deste conjunto. Entre separadamente no YouTube Music e selecione o mesmo canal nos dois aparelhos. Um canal de marca e o canal pessoal de uma mesma conta são identidades diferentes.
2. No PC, abra **Configurações → Dispositivos → Vincular celular**. No celular, abra **Dispositivos**, digite o código exibido no PC e confirme. Mantenha o mesmo servidor de sincronização nos dois aplicativos.
3. Ative **Sincronizar dados da conta** para o outro aparelho nos dois lados. Confira se o celular indica a mesma conta e a sincronização ativa. A vinculação para controle remoto e a autorização de histórico são opções separadas.
4. Mantenha os dois aplicativos abertos e conectados durante a troca. Reproduza uma faixa até ela entrar no histórico e curta outra. Atualize o início no outro aparelho para recalcular as escolhas rápidas. Repita no sentido inverso. Ao trocar de canal, confirme a autorização correspondente a esse canal.

A conexão usa o protocolo de dispositivos já presente nas duas bases, com mensagens `sync_hello`, `sync_plays`, `sync_pull`, `sync_taste`  , `sync_searches` e `sync_import`. O endereço padrão herdado é `wss://sync.limusic.app/ws`. Esta entrega depende de um retransmissor compatível e da conexão simultânea dos aparelhos. Alterações feitas offline ficam locais até o próximo reencontro. Não foi criado um servidor de contas do Vyse. A identificação usa um resumo do @ do canal ou do identificador da página quando o @ falta. Isso é uma conferência de correspondência, não uma comprovação independente da identidade pelo servidor. Vincule apenas aparelhos de confiança. Os dados musicais passam pelo retransmissor. O fluxo de sincronização não transfere cookies, senhas, arquivos de áudio ou credenciais.

- **Histórico** — cada aparelho envia suas próprias reproduções identificadas, por páginas, e evita reenviar como próprias as que recebeu. Registros antigos sem dono identificável não são atribuídos automaticamente a um novo canal. As buscas de visitante no Android e as buscas antigas do perfil anterior do PC ficam locais.
- **Gostos** — são consideradas até 200 avaliações por aparelho. Vale o registro mais recente por faixa, inclusive ao retirar uma curtida. A biblioteca do YouTube continua usando a conta do serviço. Receber uma avaliação não faz uma nova ação no YouTube.
- **Recomendações** — os dois lados compartilham até 24 sugestões por aparelho e usam afinidade com artistas, faixas e reproduções para reordenar as escolhas rápidas oferecidas pelo YouTube. O catálogo e as outras seções podem diferir entre PC e celular.
- **Interrupção** — desligue o compartilhamento em qualquer um dos aparelhos para interromper novas trocas. Os registros já recebidos permanecem locais.

## Conta e importações

O login do Google no YouTube Music seleciona o perfil ativo. Nome, foto e identificador vêm desse perfil. As estatísticas são calculadas por canal nos bancos locais. O histórico, as avaliações e os sinais de recomendação são compartilhados com os aparelhos vinculados e autorizados enquanto conectados. Não há backup independente em nuvem. Perfil e foto são carregados pelo login de cada aparelho.

O compartilhamento da conta também inclui novas playlists importadas localmente com o canal ativo. O PC e o celular trocam os metadados das faixas identificadas no YouTube em lotes de até 60 e guardam cópias locais. O processo permite acrescentar faixas e evita repetições ao reconectar. Não replica exclusões, renomeações ou a ordem de edições posteriores. Importações de visitante ou anteriores a esta versão não são atribuídas automaticamente. Uma playlist criada diretamente no YouTube Music já pertence à biblioteca online do canal.

## Player

O estilo imersivo é o padrão em perfis novos. Os cinco controles são aleatório, anterior, reproduzir/pausar, próxima e repetição. Toque novamente em repetição para alternar os modos de fila, faixa e desligado. A qualidade do áudio permanece nas configurações. Deslize para cima no player imersivo ou sobre a capa nos outros estilos para ver a letra. Use a seta superior para voltar ao player. O arraste fica reservado à rolagem da letra. As barras do sistema ficam ocultas no player e nas letras. A disponibilidade das letras depende da faixa e do provedor.

Em **Configurações → Aparência**, use **Liquid Glass** para ligar ou desligar o efeito e **Vidro mais transparente** para ajustar a transparência. A opção de arte animada controla o vídeo do perfil do artista. Nos artistas relacionados, a foto é quadrada e o nome em texto permanece disponível quando o logotipo não carregar.

O player, a barra de navegação e o miniplayer usam [PrismalAGSL v1.0.9](https://github.com/styropyr0/PrismalAGSL/tree/v1.0.9). A refração com AGSL exige Android 13 ou mais recente. Em versões anteriores o efeito é simplificado. O catálogo Android inclui os 235 SVGs Keyline do PC. Os comandos específicos do celular sem equivalente no catálogo mantêm símbolos próprios.

## Desenvolvimento

A base Android é [limusic-android](https://github.com/SimoHypers/limusic-android) no commit `5bcd2e0306bb80c607d78076244720162e057d2c`. Os pacotes Kotlin internos e as integrações de terceiros mantêm nomes técnicos de origem. As licenças Keyline e Prismal estão em `composeApp/src/commonMain/composeResources/files`. Consulte também `LICENSE` e os avisos de terceiros do desktop.

Use JDK 21, Android SDK 37 e o Gradle Wrapper da raiz. Configure `sdk.dir` em `local.properties`. O Gradle resolve a biblioteca Prismal pelo JitPack.

```powershell
.\gradlew.bat :androidApp:assembleDebug :data:testAndroidHostTest :composeApp:testAndroidHostTest :listenTogether:testAndroidHostTest --max-workers=1 -Pkotlin.compiler.execution.strategy=in-process
python scripts/vyse-icons.py D:/A/Vyse
```

O script Python só é necessário quando o catálogo do desktop mudar. O código do PC está em `D:/A/Vyse`. No ambiente de compilação do Vyse para Windows com Rust, MSVC e libmpv disponíveis, execute na raiz do desktop e depois em `native` os comandos abaixo.

```powershell
cargo test -p vyse-core --locked --lib --target-dir target/community
Set-Location native
cargo build --locked --profile fastdev --jobs 2
```

O APK usa assinatura de desenvolvimento. Nenhuma chave de publicação está incluída.
