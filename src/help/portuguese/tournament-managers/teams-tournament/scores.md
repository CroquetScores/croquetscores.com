# Resultados

A página de um teste é aberta pelo seu nome na aba Testes, ou pela barra verde-escura. Tem como cabeçalho os nomes completos das suas equipes, como "Australia x New Zealand", com quantas partidas se espera que ele tenha e de quantos jogos é cada uma abaixo. Os seus resultados são a página, sem abas. Um organizador e um anotador veem a mesma página, porque um anotador pode fazer com um resultado tudo o que um organizador pode.

![A página de um teste, com os seus resultados](images/test-page-panel.png)

## Como os resultados são dispostos

Os resultados são dispostos por equipe, e não por quem ganhou, em uma tabela encabeçada pelo nome abreviado da primeira equipe, "x" e o da segunda. Cada resultado é uma linha: o jogador da primeira equipe, depois os dois resultados com o da primeira equipe primeiro, como "26tp - 14", depois o jogador da segunda equipe, seja qual deles tenha ganhado. Os resultados arquivados são dispostos do mesmo jeito abaixo.

## Inserir um resultado {#entering-a-score}

Pressione **Adicionar resultado**, acima da lista. O diálogo se lê como um resultado se diz em voz alta: o vencedor e o seu resultado, depois "venceu", depois o perdedor e o seu resultado.

![O diálogo Adicionar resultado na página de um teste](images/add-test-score-dialog.png)

O vencedor é escolhido entre os jogadores em uso das duas equipes, sob o nome de cada equipe, os jogadores da primeira equipe primeiro e os de cada equipe na ordem da equipe. Ninguém vem escolhido de início. Depois que o vencedor é escolhido, o perdedor é oferecido só da outra equipe, porque um jogo entre dois jogadores da mesma equipe não é um jogo entre as equipes. Um jogador arquivado não é oferecido.

Um resultado é digitado como o anotador o anotou: o seu número de pontos e o que vier depois, que é guardado e mostrado como foi digitado, como "26tp" para 26 arcos e um triple peel. O número são os dígitos com que o resultado começa; um resultado que não começa com um dígito é recusado.

Um jogo ganho com pontos iguais, como quando é interrompido pelo tempo e decidido de outra forma, diz quem o ganhou com uma marca depois do resultado do vencedor: "6w" venceu "6". As marcas são "w", "won" e "winner". O resultado do vencedor precisa ser maior que o do perdedor, ou marcado, a menos que o torneio permita resultados empatados, caso em que pontos iguais sem marca são guardados como empate.

Se não for possível ler os jogadores, o diálogo diz isso acima dos campos, com "Não foi possível ler os jogadores. Feche esta janela e abra-a de novo.", em vez de não oferecer ninguém. Faça o que ele diz.

Pressione **Adicionar jogo**. O jogo é adicionado, o diálogo diz qual, e os campos são esvaziados para o próximo, porque os resultados chegam em lote, lidos de um quadro no fim de uma sessão. Pressione **Cancelar** quando todos estiverem inseridos.

## Inserir um resultado em um teste Advantage {#entering-an-advantage-score}

Um teste é jogado como Advantage quando **Advantage Croquet de Golfe** está marcado no diálogo que o adiciona ou altera, na aba **Testes**. Cada jogador joga então até uma meta própria, por isso **Adicionar resultado** pede os arcos que cada jogador fez e a meta até a qual jogava, em vez de pontos. Escolher os jogadores, adicionar o jogo e fechar o diálogo funcionam como acima.

Cada jogador tem a sua própria linha: **Vencedor**, **Arcos** e **Meta**, depois "venceu", depois **Perdedor**, **Arcos** e **Meta**. Os quatro números são necessários e são inteiros: os arcos não passam da meta, e a meta é de pelo menos 1. Um jogo interrompido pelo tempo é inserido do mesmo modo, com os arcos feitos até o jogo parar.

Você nunca digita uma percentagem. O site calcula o SF% de cada jogador, os seus arcos como percentagem da sua meta, arredondado ao número inteiro mais próximo, e o mostra com os arcos e a meta ao lado. 5 arcos de uma meta de 6 vencem 5 de 8, mostrados como "83% (5/6)" e "63% (5/8)". O vencedor é o jogador com o SF% mais alto, que nem sempre é o que fez mais arcos.

Quando os dois jogadores têm o mesmo SF%, como 3 de 6 e 4 de 8, que são ambos 50%, digite um "w" minúsculo depois dos arcos ou da meta do vencedor, como "3w", para dizer quem ganhou. É a única marca aceita aqui, e é recusada quando o vencedor já está à frente. Sem "w" o jogo é recusado, exceto em um teste que permite empates, onde é guardado como empate.

**Editar** abre o diálogo com os arcos e as metas como foram digitados.

## Partidas

Dois jogadores que se enfrentam disputam uma partida do melhor de do teste. Os jogos entre eles são os jogos dessa partida, e um jogo entre dois jogadores cuja partida já está decidida é recusado: um deles ganhou mais jogos do que o outro ainda poderia ganhar, ou todos os jogos dela foram disputados.

Uma partida começa quando os seus dois jogadores têm um jogo em uso. Um teste não começa mais partidas do que deve ter: depois que tantas começaram, um jogo entre dois jogadores que não se enfrentaram é recusado, enquanto outro jogo de uma partida já começada é aceito. Quando o teste deve ter mais partidas, altere-o na aba Testes para prevê-las.

## Corrigir um resultado {#correcting-a-score}

**Editar** abre o mesmo diálogo nesse resultado, com o título Editar resultado, com os seus jogadores escolhidos e os seus resultados como foram digitados. Os seus jogadores podem ser alterados, além dos resultados, escolhidos como ao adicionar. Pressione **Salvar** para guardar a correção e fechar o diálogo. Uma correção mantém o resultado: um jogo ganho continua ganho, e um jogo empatado continua empatado. Um jogo cujo resultado estava errado é arquivado e inserido de novo.

## Colocar os resultados em ordem

Os resultados chegam na ordem em que são inseridos, então cada resultado em uso oferece **Subir** e **Descer**, que o trocam de lugar com o resultado vizinho, para que a lista possa ficar na ordem em que os jogos foram disputados.

## Arquivar um resultado

**Arquivar** põe um resultado de lado para que ele não conte para nada. Ele é listado sob **Resultados arquivados**, riscado, e oferece apenas **Restaurar**. Nenhum dos dois pergunta antes, porque cada um desfaz o outro. Todos os resultados de um teste podem ser arquivados, porque um teste não tem rodadas que dependam umas das outras.

Um resultado cujo jogador foi arquivado depois não é restaurado até que o jogador seja, e a página diz isso.

A seguir: [Notas](notes.md).
