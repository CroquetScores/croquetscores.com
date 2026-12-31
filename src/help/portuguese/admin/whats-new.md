# Novidades para organizadores de torneios

## Lançado em 2026-12-31

### O torneio

- **Um botão pressionado duas vezes faz a coisa uma vez só.** Um clique duplo em um botão como **Arquivar** ou **Subir** podia enviar a mudança duas vezes, e o site então dizia que ela não podia ser guardada quando já tinha sido, ou movia um jogador duas posições. Um segundo toque agora é ignorado até que o primeiro termine e a lista seja lida de novo. Se um botão parece não fazer nada, espere um momento e pressione de novo. Se ainda assim não fizer nada, como pode acontecer quando a sua conexão caiu no meio, carregue a página de novo.

- **Nenhuma pergunta é feita enquanto outra coisa está sendo feita.** **Remover** e **Retirar**, na aba **Jogadores** de uma competição, e **Arquivar**, na do torneio, esperam a última mudança terminar antes de perguntar se você tem certeza, para que a resposta seja sobre o jogador em que você pressionou.

### Competições

- **As rodadas de um bloco são escolhidas pelo nome.** **Rodadas** agora é uma escolha entre **Round robin simples**, **Round robin duplo** e **Round robin triplo**, onde antes havia um número a digitar. Um bloco que já tem mais de três rodadas fica com elas, a menos que você escolha uma destas.

- **Um jogador que não pode ser adicionado continua escolhido,** com o motivo embaixo, para você ver de quem se trata. O próximo jogador pode ser escolhido enquanto o anterior ainda está sendo adicionado, e não se perde mais quando a lista volta.

### Resultados

- **Arcos e Meta podem ser lidos por inteiro** no diálogo **Adicionar resultado** de uma competição Advantage, onde as duas palavras apareciam cortadas. Em um celular estreito, o jogador tem uma linha só dele acima.

- **A ajuda diz como uma competição é jogada como Advantage Golf Croquet,** em [Competições](../tournament-managers/standard-tournament/competitions.md), e [como os resultados são inseridos](../tournament-managers/standard-tournament/scores.md#entering-an-advantage-score).

### Sua conta

- **Pedir um jeito de voltar à sua conta exige scripts ativados,** como o cadastro, já que a página agora usa o Google reCAPTCHA para distinguir uma pessoa de um programa.

### Aplicativos

- **Um aplicativo pode fazer mais do que você faz aqui.** Com a sua chave, ele pode ler, editar e apagar notas de organizador, listar os anotadores, as equipes e seus jogadores, corrigir jogadores, equipes e testes, mudar uma competição ou fazer dela outro tipo, e dizer o que um jogador traz de antes. A chave de um anotador continua podendo só o que se faz com resultados. [Os endpoints GET](../api/get-endpoints.md#managers-only) e [os endpoints POST](../api/post-endpoints.md) dizem como.

- **Um aplicativo pode listar [os torneios de que você cuida](../api/get-endpoints.md#my-tournaments),** para que você escolha um em vez de digitar o endereço.

## Lançado em 2026-12-20

### Sua conta

- **Uma nova senha faz suas chaves de API pararem de funcionar.** Se você definir uma pelo link que uma senha esquecida envia, ou alterá-la no seu perfil, todas as chaves de API da sua conta são revogadas, então um aplicativo a que você deu uma chave precisa receber uma nova. A página ou o e-mail que vem em seguida diz isso, e as chaves continuam na sua lista, marcadas como revogadas.

- **A [declaração de privacidade](../privacy.md) diz quem vê seu nome:** os outros organizadores dos seus torneios, os responsáveis pelo ranking mundial do esporte deles e os administradores do site, e todos, num comentário que você escreve.

### O que o público vê

- **Os torneios deste ano estão a um toque de qualquer página,** por **Torneios** entre os links, e no celular na barra fixada ao lado do ícone de casa.

- **Uma nota ou um comentário com uma linha que começa com dois números de jogada é mostrado.** Uma linha como "1. 1. Sam roquets Alex" impedia que a nota inteira fosse mostrada. Agora ela é mostrada como foi escrita.

- **A [declaração de privacidade](../privacy.md) também fala com os jogadores,** dizendo o que é guardado sobre eles e quem vê, e como um jogador pode pedir que seu nome seja retirado.

### Aplicativos

- **Um aplicativo pode encontrar um torneio pelo seu endereço e alterar os detalhes dele.** `GET .../tournaments/at/{year}/{sport}/{slug}` responde com o torneio nesse endereço, e [`PATCH .../tournaments/{id}`](../api/post-endpoints.md#change-tournament) altera só os campos enviados, para que um torneio criado com um nome possa ser renomeado e manter seu endereço.

- **Um aplicativo que funciona com o seu próprio login pode perguntar o que você pode fazer** em um torneio, e as leituras dele contam na sua conta em vez de serem divididas com todos no mesmo endereço.

- **Os jogos de uma competição dizem a um organizador ou anotador se os jogadores podem ser trocados,** como `playersChangeable`, para que um aplicativo saiba antes se uma correção será recusada.

## Lançado em 2026-12-18

### O torneio

- **Jogadores e competições podem ser arrastados para a ordem certa.** Nos separadores **Jogadores** e **Competições** do torneio, e no separador **Jogadores** de uma competição, uma alça no início de cada linha arrasta-a com o rato ou o dedo para outro lugar, num só movimento, em vez de carregar em **Subir** ou **Descer** por cada posição. Largar onde começou, ou carregar em Escape, não move nada. A alça é oferecida onde estão **Subir** e **Descer**, e estes continuam lá para o teclado.

### Jogadores

- **Cada jogador do ranking mundial oferecido diz o país de onde é,** para que dois jogadores com o mesmo nome possam ser distinguidos, e dois jogadores de golf croquet com o mesmo nome são oferecidos como dois.

- **Um nome do ranking mundial acompanha um nome mudado para o de outro jogador.** Quando muda o nome de um jogador para um que não tem nenhuma palavra em comum com o nome que tinha, independentemente de maiúsculas e acentos, o nome do ranking mundial acompanha-o, como já acompanhava a correção de um nome que os rankings não conhecem. Volta atrás quando o nome for de novo uma correção, e um nome do ranking mundial que você mesmo tenha escrito nunca é alterado.

- **Um nome do ranking mundial escolhido entre as ofertas fica ligado a esse jogador do ranking mundial,** de modo que, quando os rankings mundiais o renomeiam, todos os jogadores ligados a ele são renomeados com ele. O separador **Rankings** lista cada renomeação que o site fez, com os nomes antes e depois e o dia, para que um organizador que encontre um nome do ranking mundial alterado possa ver porquê.

### Competições

- **O separador Rankings começa por dizer quais competições o ficheiro de rankings deixa de fora, e porquê:** jogadas com handicap, permitindo resultados empatados, Advantage Golf Croquet, ou não marcadas para contar para os rankings mundiais. Quando nenhuma fica de fora, diz "Todas as competições estão incluídas." Um responsável pelo ranking mundial, a quem não é mostrado o separador **Competições**, pode agora distinguir um erro de uma escolha.

- **A grelha de um bloco mostra o que cada jogador transportou,** num grupo de colunas com o cabeçalho **Transportado** entre as colunas dos jogadores e os totais, onde quer que alguém do bloco transporte algo. Uma contagem transportada como 0 aparece como 0, e uma nunca transportada fica em branco. Num bloco de jogos individuais em que um jogador transporta vitórias por partidas diferentes das vitórias em jogos, a grelha mostra **Partidas**, **Vitórias** e **Saldo de arcos**.

- **Uma competição Advantage transporta SF% líquido, e não arcos.** Um arco transportado não é um ponto percentual, por isso deixa de contar para o saldo de SF% num bloco Advantage ou suíço. A caixa de diálogo **Transferir** de uma competição Advantage pede o saldo de SF% em vez de arcos, que pode estar abaixo de 0, e a grelha de um bloco Advantage mostra-o por baixo de **Saldo de SF%**. Guardar a caixa de diálogo mantém qualquer contagem que ela não pergunte.

### O que o público vê

- **O nome de um torneio desliza com a página,** numa faixa por baixo da barra verde fixada, para que um nome longo deixe de ocupar duas ou três linhas em cada ecrã.

- **No telemóvel, o caminho para casa fica ao lado do botão do menu,** na barra fixada.

- **Os leitores podem retirar um torneio de Os seus torneios recentes,** pela cruz no fim da sua linha.

- **As regiões da Espanha são as suas comunidades autónomas,** onde antes eram províncias. Um torneio realizado numa província fica na comunidade dessa província.

### Aplicativos

- **Os jogadores e os byes de uma competição podem ser lidos e postos numa posição.** `GET .../competitions/{competition}/players` lista-os na ordem da competição, cada um com a sua posição contada a partir de 1. Um jogador ou um bye pode ser inserido numa posição e movido diretamente para uma com `move?place=n`, para que um aplicativo que faz o seu próprio mata-mata possa pôr os byes onde o sorteio os tem. Os jogadores e as competições de um torneio podem ser movidos para uma posição da mesma forma.

- **Os jogadores de um torneio são lidos na ordem do torneio,** cada um com `position`, e a classificação de um bloco diz em que linha da grelha está cada jogador, como `displayOrder`.

## Lançado em 2026-12-14

- **O site foi convertido de TypeScript para Rust, para um melhor desempenho.**

### Competições

- **O tipo de uma competição pode ser alterado até que um jogo seja guardado nela.** **Editar** pergunta agora o tipo, por isso um grupo, um mata-mata ou um suíço pode ser transformado em qualquer um dos outros, com a nova forma, em vez de ser arquivado e adicionado de novo. Assim que um jogo é guardado nela, a alteração é recusada. O tipo de um mata-mata de perdedores não é oferecido.

- **Um walkover é perguntado como quer que esteja escrito.** "wo", "walkover", "walk over" e "walk-over" num resultado abrem agora a caixa de diálogo que pergunta se o adversário deve desistir, como fazia "w/o". São as palavras inglesas que o site procura. Palavras que apenas contêm as letras, como "two" ou "won", não o fazem.

- **O separador Resultados mostra o lápis de Editar e o caixote de Arquivar no telemóvel.** Os botões eram desenhados como caixas vazias.

### O que o público vê

- **O nome de um jogador e o que se sabe dele ficam cada um inteiro.** O handicap, o que representa e a bandeira nunca são partidos entre linhas. No telemóvel ficam numa linha por baixo do nome; em qualquer ecrã mais largo ficam ao lado dele, onde houver espaço. Um jogador que desistiu tem tudo riscado.

- **Quando os dois jogadores de um jogo de eliminatória desistiram, a página pública faz avançar o que desistiu mais tarde,** como faz a competição.

- **Os leitores podem escrever ao administrador a partir do rodapé,** pelo nome na linha de direitos de autor, para uma pergunta que não seja um erro.

## Lançado em 2026-11-25

### O torneio

- **Pergunta-se antes de guardar um torneio com nome de teste.** Ao criar um torneio com a palavra inteira "test", "testing", "trial", "fake" ou "dummy" no nome, abre-se primeiro uma caixa que diz que o torneio será guardado e listado para todos, e que liga ao site de experiências, onde um teste deve ficar. **Guardar este torneio** cria-o, e **Cancelar** deixa o formulário como o escreveu. Não se pergunta num site de experiências, nem quando um torneio é alterado.

### Competições

- **Uma vitória por falta de comparência escrita como resultado pergunta se o adversário deve ser retirado.** Ao premir **Adicionar jogo** num resultado com "w/o", abre-se uma caixa que nomeia o perdedor: **Retirar adversário**, **Adicionar resultado** ou **Cancelar**. Retirar o adversário não acrescenta nenhum jogo e esvazia a caixa do resultado para o seguinte. Um jogador retirado não joga mais, e os jogos que não jogou são decididos sem ele, o que conta melhor do que um jogo que nunca se jogou. Só se pergunta para um resultado novo, e não numa competição de teste nem Advantage.

### Aplicativos

- **A API é agora `v1`.** Os endereços de um aplicativo estão em `/api/v1`, onde estavam em `/api/v0`. Um aplicativo que ainda chame `/api/v0` é enviado para o novo endereço por um redirecionamento e por isso continua a funcionar, mas deve ser alterado, pois o redirecionamento pode ser retirado.

## Lançado em 2026-11-24

### Competições

- **O resumo de um bloco diz também o saldo de jogos.** Onde as partidas de um bloco são a melhor de mais de um jogo, o resumo diz vitórias, derrotas, saldo de jogos e saldo de arcos, já que o saldo de jogos desempata antes dos arcos. O resumo já não diz como os seus jogadores são classificados.

- **O bloco de uma competição na barra de seções é tão largo quanto o seu nome.** Um nome curto já não tem um bloco tão largo quanto o de um nome longo.

### Aplicativos

- **Uma chave agora pode mudar coisas.** Uma chave feita para ler e escrever pode fazer, num torneio, o que a conta para a qual foi feita pode fazer: a chave de um organizador tudo, e a de um anotador o que se faz com os resultados e nada mais. Faça uma em **Chaves de API** na sua conta, limite-a a um torneio se quiser e revogue-a quando quiser. **Os endpoints POST da API**, na ajuda, dizem o que um aplicativo pode enviar. Ainda estão sendo acertados, e alguns serão retirados. Guarde uma chave tão em segredo quanto uma senha.

## Lançado em 2026-11-22

### O torneio

- **As regiões de croquet da Nova Zelândia podem ser escolhidas.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury e as outras regiões em que os torneios nacionais da Nova Zelândia se dividem estão na lista como a região de um torneio, ao lado das províncias.

- **O e-mail sobre um status nacional ou internacional que foi removido diz isso.** Quando o administrador tira o status de um torneio, o e-mail para os organizadores agora diz que ele foi removido e pede que você diga por que discorda, se discordar. Ele dá o Australian Open como exemplo de um evento nacional e o WCF Association Croquet Singles como um internacional.

### Jogadores

- **Um nome no ranking mundial que o ranking mundial não conhece acompanha um nome corrigido.** Corrigir um nome deixava o **Nome do jogador no ranking mundial** como estava, então um jogador adicionado como "aaa" e corrigido para "Tim Murphy" continuava conhecido no ranking como "aaa". Onde o ranking não conhece o nome com que o jogador foi aberto, ele agora passa a ser o nome corrigido enquanto você o digita, até você mesmo digitar no nome do ranking mundial. Um que o ranking conhece, mostrado pelo visto ao lado, é mantido.

- **Um handicap é mostrado como o número que é.** A lista de jogadores mostra "4" para um handicap que você digitou como "4.0" e "4" para "+4". Um handicap com fração, como "-1.5", é mostrado como está. Você ainda pode digitá-lo com sinal ou com ponto.

### Aplicativos

- **Um aplicativo pode ler os seus torneios na API do site.** O site tem uma API pública (veja **Ajuda para desenvolvedores de aplicativos**), que por enquanto só lê. Você pode criar uma chave em **Chaves de API** na sua conta para dar a um aplicativo uma cota própria: ela pode ser criada só para ler, ou para ler e escrever, pode ser limitada a um torneio, e você pode revogá-la a qualquer momento. Mantenha uma chave tão secreta quanto uma senha.

### O que o público vê

- **Os próximos torneios na página inicial incluem um torneio que começou nos últimos dois dias.** Um torneio aparece desde sessenta dias antes de começar até o dia em que termina, mas um que começou há mais de dois dias fica de fora. Assim, nos dias em que é jogado, ele pode ser encontrado antes de alguém lançar um jogo nele, e depois dos dois primeiros dias aparece nos resultados recentes quando um jogo é acrescentado.

- **Um mata-mata diz de quantos jogos são as partidas de cada rodada.** Acima de cada rodada na grade de um mata-mata, e abaixo do nome de cada rodada no seu resumo, agora aparece "Melhor de 3", ou o que você escolheu para essa rodada, para que ninguém precise contar as caixas do placar para saber. Veja [O que o público vê](../tournament-managers/standard-tournament/what-the-public-sees.md).

## Lançado em 2026-11-15

### O torneio

- **As duas marcas de evento nacional e internacional ficam em uma caixa sob "Opcional".** Na página que cria ou altera um torneio, **Evento de nível nacional** e **Evento de nível internacional** eram as únicas coisas perguntadas abaixo do subtítulo, e algumas pessoas as tomaram por uma escolha que precisava ser feita. Um torneio não precisa ser nenhum dos dois, e a caixa agora diz isso. A palavra foi acrescentada em todos os idiomas do site, e as traduções que não são em inglês pedem o olhar de um falante nativo.

- **Um torneio feito apenas como teste pode ser arquivado pelo administrador, que avisa você.** Quem está aprendendo o site às vezes cria no site de verdade um torneio que sempre foi só um teste. O administrador agora pode arquivá-lo e enviar um e-mail aos organizadores, citando um site de teste para praticarem. Nada é apagado, então um torneio arquivado pode ser restaurado. Organizadores que esqueceram suas contas e anotadores não recebem e-mail.

### Jogadores

- **Uma dupla pode ser escrita com barra, com sinal de mais ou com a palavra inglesa "and", e não só com o "&".** "Sam Someone / Alex Another" é a mesma dupla que "Sam Someone & Alex Another". A palavra "and" só conta quando está sozinha, então um nome como "Sam Anderson" não é tomado por uma dupla. Onde uma dupla joga em um suíço ou em um grupo, ela é dita "T. Murphy & A. Sharpe" em um resultado do suíço e "TM&AS" no alto da tabela de um grupo.

## Lançado em 2026-11-11

### O torneio

- **O nome de um torneio sugere os nomes que o site já tem.** Um torneio costuma fazer parte de uma série, jogada todo ano com quase o mesmo nome. Por isso, enquanto você digita em **Nome** na página que cria ou altera um torneio, os nomes dos torneios do site são sugeridos. Um nome é sugerido quando tem todas as palavras que você digitou, em qualquer ordem e com maiúsculas ou minúsculas, então "CNSW Bronze" encontra "CNSW AC Bronze Medal". Escolha um com um clique, ou com as setas e a tecla Enter, e altere-o como quiser. Escape fecha as sugestões. Um nome é sugerido uma só vez, por mais torneios que o tenham, e um torneio que você está alterando não recebe o próprio nome como sugestão.

### Competições

- **Uma competição abre na aba Resultados depois que um jogo foi inserido.** Voltar a uma competição para inserir mais resultados já não exige apertar **Resultados** toda vez. Uma competição sem nenhum jogo em uso, inclusive uma cujo único jogo foi arquivado, continua abrindo em **Jogadores**. Um anotador vê só **Resultados**, como antes.

- **Arquivar uma competição ou um teste coloca um número depois do nome, para que o nome possa ser usado de novo.** Uma competição criada com o tipo errado precisa ser arquivada e adicionada de novo, e agora a nova pode receber o nome da antiga. Ao arquivar "Block A", ela passa a se chamar "Block A (1)", com o primeiro número que nenhum outro nome de competição usa no fim. O endereço dela não muda, e uma competição restaurada fica com o novo nome. Um teste arquivado é numerado do mesmo modo e fica como estava quando o nome curto de uma equipe é alterado. Veja [Competições](../tournament-managers/standard-tournament/competitions.md).

## Lançado em 2026-11-10

Estas são as principais mudanças para quem organiza torneios. A [ajuda para organizadores de torneios](../tournament-managers/index.md) tem todos os detalhes.

### Jogadores

- **Os jogadores são inscritos uma só vez, no torneio.** Antes, os jogadores eram adicionados dentro de cada competição. Agora a aba **Jogadores** do torneio é onde você os adiciona, corrige, ordena e arquiva, e um jogador corrigido ali fica corrigido em todas as competições em que está e em todas as páginas públicas. Veja [Jogadores](../tournament-managers/standard-tournament/players.md).

- **Vários jogadores podem ser adicionados de uma vez.** Na aba **Jogadores**, aperte **Adicionar jogadores**, ao lado de **Adicionar jogador**, e cole uma lista com uma linha para cada jogador. Todos os jogadores da lista são adicionados. A primeira linha da lista dá o nome dos campos.

- **Uma dupla pode ser formada com dois jogadores já inscritos.** Na aba **Jogadores**, aperte **Adicionar dupla**, escolha o primeiro e o segundo jogador e aperte **Adicionar dupla** de novo. A dupla recebe o nome "Sam Someone & Alex Another", ou "Peter & Rosie Landrebe" quando os dois têm o mesmo sobrenome. A janela continua aberta para que a próxima dupla possa ser formada. Veja [Jogadores](../tournament-managers/standard-tournament/players.md#adding-a-pair).

- **Um jogador pode ter handicap**, como 4, +4 ou -1.5. Ele aparece depois do nome do jogador, junto com quem ele representa, se houver, como em Tim Murphy (4, Australia).

- **O que um jogador representa é sugerido.** Enquanto você digita, são sugeridos os clubes e países que jogadores já representaram ao serem adicionados, em qualquer torneio e em qualquer esporte. Digite duas letras para começar.

### Competições

- **Um só botão adiciona uma competição.** No lugar dos botões separados de novo grupo, novo suíço e novo mata-mata, aperte **Adicionar competição**. A janela pede o nome, o tipo (um grupo, um mata-mata ou um suíço) e, depois, o que esse tipo precisa: de quantas partidas é cada confronto e, no mata-mata, as vagas da chave. Ela continua aberta para que você possa adicionar várias de uma vez. O tipo de uma competição não pode ser alterado depois: arquive-a e adicione-a de novo. Veja [Competições](../tournament-managers/standard-tournament/competitions.md).

- **Um mata-mata pode receber os perdedores de uma rodada de outro mata-mata.** Na janela de um mata-mata, aperte **Adicionar mata-mata dos perdedores**, dê um nome a ele e escolha a rodada cujos perdedores continuam jogando nele. Os jogadores são colocados ali conforme cada partida é decidida, então você não os inscreve à mão.

- **Um grupo pode definir como se desempatam os jogadores com o mesmo número de partidas vencidas.** Na janela de um grupo, escolha seus **Critérios de desempate**: saldo de jogos, depois saldo de arcos, depois quem venceu quem; só quem venceu quem; ou outro, que é nenhum método conhecido, de modo que os jogadores continuam empatados e dividem a posição. Um grupo novo começa com saldo de jogos, depois saldo de arcos, depois quem venceu quem.

- **Uma competição pode definir o máximo de arcos até o qual seus jogos são disputados.** Na janela de uma competição, **Máximo de arcos** aceita um número inteiro de pelo menos 1. Deixe vazio para não ter máximo, e a competição usa o habitual do seu esporte: 26, ou 13 no croquet de golfe.

### Jogadores em uma competição

- **Os jogadores são colocados em uma competição a partir de uma lista.** Na página de uma competição, escolha na lista suspensa um jogador do torneio e aperte **Adicionar jogador**. A lista suspensa oferece só os jogadores que ainda não estão na competição. Num mata-mata, ela também oferece **Bye** para as vagas que sobram. Veja [Inscrever jogadores em uma competição](../tournament-managers/standard-tournament/entering-players-in-a-competition.md).

- **Vários jogadores podem ser adicionados a uma competição de uma vez.** Na aba **Jogadores** de uma competição, aperte **Adicionar vários**, ao lado de **Adicionar jogador**, marque os jogadores que quer, ou a caixa acima da lista para marcar todos, e aperte **Adicionar selecionados**. Eles são colocados na ordem do torneio. Se algum não puder ser adicionado, uma segunda janela diz quais e por quê, e pergunta se os demais devem ser adicionados. Veja [Inscrever jogadores em uma competição](../tournament-managers/standard-tournament/entering-players-in-a-competition.md#adding-several).

### O torneio

- **Um torneio novo começa no mês atual.** O início é o dia 1º deste mês e o fim é o mesmo dia, e o fim acompanha o início até você escolher um fim próprio.

- **Escolha o país, o estado ou a província e o esporte em listas.** Um torneio precisa de um país e de um esporte. Ao escolher outro país, o estado ou a província é apagado. A bandeira de um jogador ou de uma equipe é escolhida em uma lista, com os países mais frequentes primeiro.

- **A barra de seções acompanha as competições.** Depois de você adicionar, alterar, mover, arquivar ou restaurar uma competição ou um teste, a barra na página do torneio passa a oferecer o que o torneio tem agora, sem precisar abrir a página de novo.

- **Um ícone de ajuda em mais partes da administração.** O ponto de interrogação redondo aparece nas páginas que criam e alteram um torneio, na fileira de abas de um torneio e de uma competição, e ao lado da lista de torneios. Cada um leva à ajuda do que você está vendo, em outra aba, para que a página seja mantida.

### Notas

- **Notas do organizador: use-as no lugar de um comentário para dizer aos jogadores o que eles precisam saber.** O formato, uma mudança na ordem de jogo, o horário do almoço. Uma nota é escrita na aba **Notas** do torneio, com um título e uma descrição em Markdown, e você pode visualizá-la antes de adicioná-la. Os jogadores encontram as notas na página pública de Notas do torneio. Uma nota que eles ainda não leram é marcada com um asterisco, e a seção Notas em todas as páginas do torneio também, até que eles a abram. Uma nota que você edita é marcada de novo para todos que já a tinham lido. Veja [Notas](../tournament-managers/standard-tournament/notes.md).

- **O que antes eram as Notas de um torneio agora é o seu Subtítulo.** O que você escreveu ali é mantido como o subtítulo do torneio e continua aparecendo sob o nome do torneio em todas as páginas públicas. Ele é escrito em Markdown e pode ter até 2000 caracteres. Serve para o que os leitores devem saber em qualquer página em que estejam. Use uma nota para novidades que mudam conforme o torneio avança.

### O que o público vê

- **Um grupo mostra a posição de cada jogador**, em uma última coluna com o título #, com uma linha abaixo dizendo como se desempataram os jogadores com o mesmo número de partidas vencidas.

- **O Interstate Shield é classificado pelo saldo de partidas.** As equipes são classificadas pelos testes, as partidas que venceram menos as partidas que perderam.
