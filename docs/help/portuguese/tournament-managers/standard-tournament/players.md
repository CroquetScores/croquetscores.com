# Jogadores

A aba **Jogadores** da página de um torneio é onde os seus jogadores são inscritos, corrigidos, colocados em ordem e postos de lado. É a aba em que a página abre, porque inscrever os jogadores é a primeira coisa que se faz em um torneio.

Os jogadores são inscritos aqui uma vez, no torneio. Em que competições cada um joga é escolhido depois, na página de cada competição, entre os jogadores inscritos aqui. Veja [Inscrever jogadores em uma competição](entering-players-in-a-competition.md).

![A aba Jogadores, com jogadores inscritos e um arquivado](images/players-tab.png)

## Adicionar um jogador {#add-a-player}

Pressione **Adicionar jogador**, acima da lista. Um diálogo abre sobre a página.

![O diálogo Adicionar jogador, preenchido](images/add-player-dialog.png)

**Nome** é obrigatório. É o nome do jogador como será mostrado em todas as páginas, entre 3 e 254 caracteres. Dois jogadores de um mesmo torneio não podem ter o mesmo nome, sejam quais forem as maiúsculas; quando dois jogadores realmente têm o mesmo nome, distinga-os no próprio nome, como "Andrew Hobbs (2)".

**Representando** é aquilo por que o jogador joga, escrito como um leitor o diria: um clube, uma região ou um país, como "Canterbury Croquet Club". É mostrado entre parênteses depois do nome. Pode ficar vazio. Enquanto você digita, são oferecidos os valores com que jogadores de qualquer torneio do site já foram adicionados em que uma palavra começa com o que você digitou, para que um clube seja escrito como já foi escrito antes; a tecla Tab aceita o que aparece depois do cursor.

**Bandeira** é a bandeira mostrada ao lado do nome do jogador. É uma lista suspensa dos lugares pelo nome, com nenhuma em primeiro lugar e depois os lugares em que a maioria dos torneios é disputada; digite o começo de um nome para ir até ele. Pode ficar como nenhuma, como está para a maioria dos jogadores. O que um jogador representa e que bandeira ele leva são coisas separadas, porque um jogador pode jogar por um clube de um país e levar a bandeira de outro.

**Handicap** é o handicap do jogador, se ele tiver um: um sinal, até dois dígitos e uma fração de um dígito, como 4, +4 ou -1.5. É guardado como você o escreve, e é mostrado entre parênteses com o que o jogador representa, antes dele. Pode ficar vazio.

**Nome do jogador no ranking mundial** é o nome pelo qual os rankings mundiais conhecem o jogador. Só é pedido em um torneio de Croquet de Associação ou de Croquet de Golfe, os dois esportes cujos jogadores os rankings mundiais mantêm em uma lista. Os jogadores do Croquet Americano de 6 Arcos são conhecidos nos rankings pelo próprio nome, então ele não é pedido ali, e o nome no ranking mundial de cada jogador é sempre o seu nome. Enquanto você adiciona um jogador, ele acompanha o nome conforme você digita, porque a maioria dos jogadores é conhecida nos rankings pelo próprio nome, e para de acompanhar quando você digita nele. Deixado vazio, é guardado como o nome do jogador.

Conforme você digita um nome, são oferecidos os jogadores que os rankings mundiais conhecem cujos nomes começam daquele jeito, para que você possa tomar o nome como os rankings o escrevem em vez de digitá-lo por inteiro. Ao lado do nome no ranking mundial, uma marca de certo diz que os rankings conhecem o nome, e um ponto de interrogação diz que não: o nome pode estar escrito errado, ou o jogador pode ser novo nos rankings. É só um aviso. Um nome que os rankings não conhecem é guardado tão prontamente quanto um que conhecem.

Pressione **Adicionar**. O jogador é adicionado, o diálogo diz isso, e os seus campos são esvaziados para o próximo jogador, com o cursor de volta no nome. Adicione a lista inteira desse jeito e depois pressione **Cancelar** para fechar o diálogo. Cancelar não guarda nada que ainda não tenha sido adicionado.

![O diálogo depois que um jogador é adicionado](images/add-player-dialog-added.png)

Um jogador nunca se chama "Bye". Os byes de um mata-mata são adicionados no próprio mata-mata, onde os seus jogadores são inscritos, então um nome que é a palavra inglesa "Bye", ou "Bye" com um número, como "Bye 2", "Bye-2" ou "Bye (2)", é recusado, e o diálogo explica por quê.

## Adicionar vários jogadores {#adding-multiple-players}

Para adicionar uma lista inteira de uma vez, pressione **Adicionar jogadores**, ao lado de **Adicionar jogador**. Um diálogo abre sobre a página com uma caixa só, que aceita várias linhas de texto. Você pode copiar a lista de uma planilha e colá-la na caixa.

**A primeira linha dá o nome dos campos** (uma lista cuja primeira linha não dá nome a nenhum é recusada, com "A primeira linha deve conter os nomes dos campos"), separados por vírgulas ou por tabulações: **Name**, e qualquer um entre **Representing**, **Flag**, **Handicap** e **WorldRankingPlayerName**, em qualquer ordem. Esses nomes são digitados em inglês, seja qual for o idioma do site. **Name** precisa ser um deles. **Cada linha depois dela é um jogador**, com um valor para cada campo na mesma ordem, separados do mesmo jeito. Um jogador sem nada para um campo o deixa vazio, mas mantém a vírgula ou a tabulação. Por exemplo, com vírgulas:

```
Name,Representing,Flag
Sam Someone,Canterbury Croquet Club,New Zealand
Alex Another,,England
```

- **Nome, Representando e Nome do jogador no ranking mundial** seguem as mesmas regras de quando você adiciona um jogador só (veja [Adicionar um jogador](players.md#add-a-player)). Um nome tem entre 3 e 254 caracteres, não pode já estar no torneio, sejam quais forem as maiúsculas, e não pode ser "Bye".
- **Bandeira** é o nome do país ou do lugar, no seu idioma, como a lista do diálogo Adicionar jogador o oferece, como Nova Zelândia.
- **Handicap** é um número com sinal, de até dois dígitos e uma fração de um dígito, como 4, +4 ou -1.5.
- Um jogador sem **Nome do jogador no ranking mundial** é conhecido pelo próprio nome, como quando é adicionado um a um.
- **Vírgulas ou tabulações.** As células copiadas de uma planilha são separadas por tabulações, e uma lista digitada à mão costuma ser separada por vírgulas. Qualquer uma funciona. Se a primeira linha tiver uma tabulação, a lista inteira é lida com tabulações, e do contrário com vírgulas.
- Um valor com o separador dentro é escrito entre aspas duplas, como uma planilha o escreve: "Smith, John" em uma lista separada por vírgulas. Uma aspa dentro de um valor é escrita duas vezes.
- Os espaços nas pontas de cada valor são removidos, e uma linha sem nada é ignorada.
- Uma lista tem no máximo 500 jogadores. Adicione o resto em outra lista.

Pressione **Adicionar**. A lista inteira é conferida antes de qualquer parte dela ser guardada, então uma lista com algo errado não adiciona ninguém. O que está errado é dito abaixo da caixa, na linha em que está, contando a primeira linha como linha 1. Todos os erros são listados, não só o primeiro, e o que você digitou fica, para que você possa corrigir. Depois que a lista é guardada, o diálogo fecha e a aba Jogadores lista os novos jogadores, na ordem em que você os escreveu. Ao contrário de **Adicionar jogador**, que fica aberto para o próximo jogador, aqui não há próximo: a lista era o próximo.

O **?** na barra de título do diálogo leva até aqui. Tanto este diálogo quanto Adicionar jogador ficam na janela, até onde quer que a página tenha sido rolada.

## Adicionar uma dupla {#adding-a-pair}

Em um torneio de duplas, uma dupla é um jogador à parte. Há duas maneiras de adicionar uma.

- **Com Adicionar jogador.** Adicione a dupla como se fosse um só jogador e digite o nome dela com um & entre os dois, como "Joe Blow & Jane Doe". Em um torneio só de duplas, essa é a maneira mais rápida, pois ninguém é inscrito duas vezes.
- **Com Adicionar dupla.** Forme a dupla de dois jogadores já inscritos, como descrito abaixo. Se a maioria dos seus jogadores de simples também joga duplas, essa é a maneira mais rápida, pois os jogadores já estão lá para escolher.

É melhor ter um torneio para simples e outro para duplas.

Pressione **Adicionar dupla**, ao lado de **Adicionar jogador**. Ele é oferecido quando há dois jogadores para escolher. Uma caixa de diálogo se abre com **Primeiro jogador** e **Segundo jogador**, cada um escolhido entre os jogadores em uso. A segunda lista deixa de fora o jogador escolhido primeiro, pois um jogador não pode formar dupla consigo mesmo. Pressione **Adicionar dupla** para formar a dupla. A caixa de diálogo continua aberta, diz qual dupla foi adicionada e esvazia as duas escolhas para que a próxima dupla possa ser formada, como **Adicionar jogador** faz. A dupla aparece logo na lista atrás da caixa de diálogo. Pressione **Cancelar** quando tiver formado todas de que precisa.

![A caixa de diálogo Adicionar dupla, com dois jogadores escolhidos](images/add-pair-dialog.png)

A dupla recebe o nome dos dois jogadores, na ordem em que você os escolheu: "Sam Someone & Alex Another". Quando os dois têm o mesmo sobrenome, ela recebe os dois primeiros nomes e o sobrenome uma vez: "Peter & Rosie Landrebe". O sobrenome é a última palavra de um nome, com as palavrinhas antes dele (como em "van der Berg") e uma geração depois dele (como em "Smith Jr"). Uma geração sozinha não é sobrenome.

A dupla representa o que seus jogadores representam. Quando só um deles representa algo, a dupla representa isso. Quando os dois representam a mesma coisa, a dupla a representa uma vez. Quando representam coisas diferentes, a dupla representa as duas, a primeira e depois a segunda, como "Canterbury Croquet Club / Melbourne".

Os dois jogadores ficam como estão e ainda podem ser inscritos em competições próprias. Nada liga a dupla a eles depois: se você corrigir ou arquivar um deles, a dupla mantém o nome e a representação com que foi formada, e é corrigida por conta própria. A dupla é listada com os outros jogadores, inscrita em competições como qualquer um deles e corrigida ou arquivada como qualquer um deles. Uma dupla cujo nome o torneio já tem é recusada: os mesmos dois jogadores na mesma ordem não podem formar uma dupla duas vezes. Os mesmos dois na ordem inversa são outro nome e outra dupla.

## Corrigir um jogador {#correcting-a-player}

Pressione o nome de um jogador, ou o seu **Editar**, para abrir o mesmo diálogo nesse jogador, com o título Editar jogador. Altere o que está errado e pressione **Salvar**, que guarda a alteração e fecha o diálogo. Um jogador cujo nome é corrigido mantém o nome no ranking mundial que tinha, porque os rankings continuam a conhecê-lo por ele. No Croquet Americano de 6 Arcos o nome de um jogador no ranking mundial é sempre o seu nome, então corrigir o nome o corrige também.

![O diálogo Editar jogador](images/edit-player-dialog.png)

Um jogador corrigido aqui é corrigido em todo lugar: em todas as competições em que está, e em todas as páginas públicas.

## Colocar os jogadores em ordem

Os jogadores são listados na ordem do torneio, que é a ordem em que são oferecidos quando são inscritos nas competições, e a ordem em que um mata-mata é sorteado. **Subir** e **Descer**, as setas no fim de cada linha, movem um jogador uma posição. O primeiro jogador não recebe Subir, e o último não recebe Descer. Para mover um jogador várias posições de uma vez, arraste-o pela pega no início da sua linha, ⠿, com o rato ou com o dedo, e solte-o onde deve ficar. Soltá-lo onde começou, ou premir Escape, não move ninguém. Um jogador arquivado não pode ser arrastado, e um jogador solto entre os arquivados fica em último dos que estão em uso.

## Arquivar um jogador {#archiving-a-player}

**Arquivar** põe um jogador de lado: inscrito por engano, ou retirado do torneio inteiro. Um jogador arquivado é listado sob **Jogadores arquivados**, riscado, depois dos jogadores em uso, e oferece apenas **Restaurar**. Um jogador arquivado não está em nenhuma competição e não aparece em nenhuma página pública.

Um jogador que já disputou algum jogo não pode ser arquivado, porque os jogos passariam a ser contra alguém que não está mais lá, então esse jogador não recebe Arquivar. Um jogador cujos únicos jogos estão arquivados pode ser.

Arquivar um jogador que não está em nenhuma competição não pergunta antes, porque restaurá-lo põe tudo de volta no lugar. Arquivar um jogador que está em alguma competição pergunta antes, porque arquivar o remove de todas as competições em que está, e restaurá-lo não o põe de volta nelas.

![A pergunta feita antes de arquivar um jogador que está em competições](images/archive-player-asks.png)

A seguir: [Competições](competitions.md).
