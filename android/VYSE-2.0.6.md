# Vyse 2.0.6

## Movimento e vidro

No PC, a entrada da capa nas letras voltou à curva de 680 ms da primeira versão. O caminho inverso continua disponível na seta, no Esc e no clique no fundo quando ativado. Os dois ajustes de clique ficam em Aparência.

No Windows, o material dos controles tem refração nas bordas, reflexo direcional e transparência ajustada ao fundo. No Android, o vidro reage ao toque. A barra de navegação, a capa do miniplayer e a troca entre player e letras ganharam movimento. A refração por AGSL depende de Android 13 ou superior e do suporte gráfico. O efeito é uma aproximação do Liquid Glass com renderização própria de cada plataforma.

## PC

Extraia o ZIP em uma pasta nova, feche a versão anterior e abra Vyse.exe. Mantenha as DLLs e o auxiliar de login na mesma pasta. O perfil existente é reutilizado.

O player expandido oculta a busca e preenche o canto superior esquerdo. Quando o álbum oferece uma capa animada compatível no catálogo Apple Music, o Vyse tenta reproduzir até seis segundos em repetição, sem áudio. O computador precisa de FFmpeg no PATH. Se a busca ou a decodificação falhar, ou se o sistema estiver com movimento reduzido, permanece a capa. O vídeo completo selecionado manualmente tem prioridade.

## Android

O APK universal é uma compilação de depuração. A atualização no mesmo pacote requer a mesma assinatura.

## Perfis e atualizações

Em **Configurações → Conta Vyse**, crie um perfil só para este aparelho. Os perfis compartilham o chat local. Cada perfil tem sua lista de músicas curtidas. Use uma senha própria. Os dados da Conta Vyse ficam no dispositivo e a desinstalação pode apagá-los. A conta Google continua separada.

Em **Configurações → Sobre**, confira as atualizações do repositório [Alvesq/Vyse](https://github.com/Alvesq/Vyse/releases). O APK de depuração só é oferecido às instalações de depuração. Atualizações precisam da mesma assinatura e de uma versão superior. No Windows, abra o link da versão e execute o instalador manualmente.
