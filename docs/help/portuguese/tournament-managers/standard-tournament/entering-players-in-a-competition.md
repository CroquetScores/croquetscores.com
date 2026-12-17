# Inscrever jogadores em uma competição

A página de uma competição é aberta pelo seu nome na aba Competições, ou pela barra verde-escura. Tem como cabeçalho o nome da competição, com duas abas abaixo: **Jogadores** e **Resultados**. Um mata-mata tem uma terceira, **Perdedores**, descrita em [Um mata-mata dos perdedores](competitions.md#losers-knockout). Abre em Jogadores, porque os jogadores são inscritos antes que algo seja disputado.

Um jogador de uma competição é um dos jogadores do torneio, então os jogadores são inscritos escolhendo-os, e não digitando-os. Tudo sobre eles, exceto a sua posição na competição e o que transferem para ela, é alterado na aba Jogadores do torneio.

![A aba Jogadores de um grupo, com quatro jogadores inscritos](images/competition-players-tab.png)

## Adicionar um jogador

Acima da lista, uma lista suspensa oferece todos os jogadores do torneio que ainda não estão na competição, na ordem do torneio. Escolha um e pressione **Adicionar jogador**. O jogador é colocado na ordem do torneio entre os já inscritos, a lista suspensa deixa de oferecê-lo, e o cursor volta à lista suspensa para que o próximo possa ser escolhido pelo teclado. Quando todos os jogadores do torneio estão na competição, a lista suspensa não é mostrada e a aba diz isso.

Os jogadores arquivados do torneio não são oferecidos.

## Adicionar vários jogadores {#adding-several}

Para montar uma competição depressa, pressione **Adicionar vários**, ao lado de **Adicionar jogador**. Ele é oferecido quando há dois ou mais jogadores para escolher. Abre uma caixa de diálogo que lista todos os jogadores do torneio que ainda não estão na competição, na ordem do torneio, cada um com uma caixa para marcar. A caixa acima da lista marca todos.

![A caixa de diálogo Adicionar jogadores, com dois jogadores marcados](images/add-players-dialog.png)

Marque os jogadores que você quer e pressione **Adicionar selecionados**. Todos são inscritos de uma vez e colocados na ordem do torneio, seja qual for a ordem em que você os marcou. Pressione **Cancelar** para fechar a caixa de diálogo sem adicionar ninguém. Pressionar **Adicionar selecionados** sem ninguém marcado não faz nada.

Às vezes um jogador marcado não pode ser inscrito: outra pessoa pode tê-lo colocado na competição enquanto a caixa de diálogo estava aberta, ou um mata-mata pode ter menos vagas do que jogadores marcados. Nesse caso, ninguém é inscrito. Uma segunda caixa de diálogo lista os jogadores que não podem ser adicionados, cada um com o motivo, e pergunta se os demais jogadores marcados devem ser adicionados. Pressione **Adicionar os restantes** para inscrever os que podem ser, ou **Cancelar** para voltar às marcações, que ficam como você as deixou, e alterá-las. Quando nenhum dos jogadores marcados pode ser inscrito, não há o que decidir, e os motivos aparecem acima da lista.

Os byes de um mata-mata não fazem parte disso. Eles são adicionados um de cada vez pela lista suspensa, como descreve [Byes em um mata-mata](#byes-in-a-knockout).

## Byes em um mata-mata {#byes-in-a-knockout}

Um mata-mata só é disputado depois que todas as vagas da sua chave estão preenchidas, e as vagas que os jogadores deixam sobrar são preenchidas com byes. Por isso, em um mata-mata a lista suspensa oferece **Bye** primeiro, antes dos jogadores, e continua a oferecê-lo por mais byes que sejam adicionados, porque uma chave pode precisar de vários.

![Um mata-mata de quatro vagas com três jogadores e um bye](images/knockout-players.png)

Um bye é colocado na chave como um jogador: pode ser subido, descido e removido, mas não pode ser retirado, porque não joga nada. Um jogador inscrito em um mata-mata cujas vagas estão todas preenchidas é recusado, e a aba diz isso abaixo da lista suspensa.

A ordem dos jogadores de um mata-mata é a sua chave. As duas primeiras vagas se enfrentam na primeira partida, as duas seguintes na seguinte, e assim por diante. Coloque os jogadores na ordem em que a chave será disputada antes que algum resultado seja inserido, porque depois que o mata-mata tem um jogo em uso os seus jogadores ficam fixos: ninguém pode ser adicionado, removido ou movido. Um jogador ainda pode ser retirado.

![Um mata-mata depois que um jogo foi inserido: ninguém pode ser adicionado, movido ou removido](images/knockout-players-fixed.png)

## Os jogadores de um mata-mata dos perdedores

Os jogadores de um mata-mata dos perdedores não são inscritos à mão. Eles entram à medida que as partidas cujos perdedores ele recebe são decididas, então a sua aba **Jogadores** apenas os lista, e diz por quê.

## Ordem

Os jogadores são listados na ordem da competição, que é a ordem em que um mata-mata é sorteado e em que um grupo é listado na sua página pública. **Subir** e **Descer** movem um jogador uma posição. Para mover um jogador várias posições de uma vez, arraste-o pela pega no início da sua linha, ⠿, com o rato ou com o dedo, e solte-o onde deve ficar. Soltá-lo onde começou, ou premir Escape, não move ninguém. Um bye é arrastado como um jogador; um jogador retirado não pode ser.

## Transferir {#carry-forward}

**Transferir** diz o que um jogador traz para uma competição de jogos cujo resultado não foi registrado nela: os resultados de uma fase anterior, ou de jogos disputados antes de a competição ter os seus resultados registrados aqui. É oferecido em um grupo e em um suíço, que têm uma classificação em que isso conta, e não em um mata-mata.

![O diálogo Transferir](images/carry-forward-dialog.png)

O diálogo pede seis contagens: partidas ganhas e perdidas, jogos ganhos e perdidos, e arcos a favor e contra. Numa competição jogada como Advantage, pede o saldo de SF% em vez dos arcos, que não contam nos seus pontos percentuais, e o saldo de SF% pode ser abaixo de 0. Todas são opcionais. Uma contagem deixada vazia não transfere nada, o que não é o mesmo que transferir 0, para que quem a alterar depois a veja como foi deixada. Pressione **Salvar** para guardá-las.

Na grade do grupo, sempre que alguém no grupo transfere alguma coisa, o que cada jogador transfere aparece num grupo de colunas próprio com o título **Transportado**, ao lado dos totais em que é contado, para que o que foi jogado no grupo possa ser lido à parte. Uma contagem transferida como 0 aparece como 0, e uma deixada vazia fica em branco. O que um jogador desistente transfere aparece riscado, como os seus jogos, já que não conta.

## Remover um jogador {#removing-a-player}

**Remover** tira um jogador inscrito por engano. Ele continua sendo um dos jogadores do torneio, e volta a ser oferecido na lista suspensa, mas nada da sua posição na competição é guardado, então Remover pergunta antes.

![A pergunta feita antes de remover um jogador](images/remove-player-asks.png)

Um jogador que tem algum jogo em uso na competição não pode ser removido, porque os jogos passariam a ser contra alguém que não está mais lá, e não recebe Remover. Um jogador cujos únicos jogos estão arquivados pode ser, e os seus resultados arquivados vão com ele.

## Retirar um jogador {#withdrawing-a-player}

**Retirar** é para um jogador que não jogará mais nada da competição. Ele continua nela, com os jogos que disputou, e é listado sob **Jogadores que desistiram**, depois dos que continuam jogando. Em um mata-mata, o seu adversário em uma partida ainda não decidida avança.

Retirar pergunta antes, porque muda o desfecho da competição: os jogos que o jogador não disputou são decididos sem ele.

![A pergunta feita antes de retirar um jogador](images/withdraw-player-asks.png)

Um jogador retirado oferece apenas **Recolocar**, que o põe de volta entre os que jogam, depois dos que ficaram, sem perguntar.

![Um grupo com um jogador retirado](images/competition-players-withdrawn.png)

A seguir: [Resultados](scores.md).
