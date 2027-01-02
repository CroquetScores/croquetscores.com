# Novidades

## Lançado em 2027-01-02

- **Pesquisar um jogador está mais rápido.** Uma pesquisa por uma única letra podia levar dois segundos, porque eram lidos todos os torneios de todos os que ela pudesse encontrar. Agora os nomes ficam guardados já prontos para a pesquisa. A página de cada jogador, com os torneios em que jogou, também abre mais rápido. O que se encontra é o mesmo de antes.

## Lançado em 2026-12-31

- **Um botão pressionado duas vezes faz a coisa uma vez só.** Um clique duplo em um formulário podia enviá-lo duas vezes, de modo que duas chaves de API eram criadas e só a segunda era mostrada, ou quem escrevia não era levado ao comentário que tinha acabado de começar. O segundo toque agora é ignorado. Pressionar outra coisa, como outro tema, continua funcionando na hora.

- **Pedir um jeito de voltar à sua conta exige scripts ativados.** A página agora usa o Google reCAPTCHA para distinguir uma pessoa de um programa, como o cadastro já fazia, para que não possa ser usada para enviar e-mails a desconhecidos. Se os scripts estiverem desativados, você fica sabendo antes de preencher qualquer coisa. Definir a nova senha, pelo link que você recebe por e-mail, não precisa deles. [Scripts e cookies](readers/scripting-and-cookies.md) diz mais.

- **A página inicial abre mais rápido.** Encontrar os resultados recentes podia levar mais de um segundo, porque todos os jogos já guardados eram lidos para isso. Agora só os da última semana são lidos.

- **A ajuda diz como manter um torneio à mão com um marcador,** [no Chrome em Android](readers/home-screen.md#a-bookmark-on-android) e [no Safari num iPhone ou num iPad](readers/home-screen.md#a-bookmark-on-an-iphone), já que o ícone do site na sua tela inicial sempre abre na página inicial.

### Para desenvolvedores de aplicativos

- **O que os organizadores de um torneio leem pode ser lido por um aplicativo:** [as notas de organizador, os anotadores, as equipes e os jogadores de cada equipe](api/get-endpoints.md#managers-only). A resposta é dada à chave de um organizador, ou a um organizador conectado, e a mais ninguém.

- **Um aplicativo pode pedir [os torneios de quem chama](api/get-endpoints.md#callers-own),** aqueles que a pessoa organiza ou anota em um ano, e os anos em que ela tem algum. Também pode pedir os nomes dos torneios e das competições do site, para sugerir enquanto se digita.

- **Mais coisas podem ser corrigidas.** [Os endpoints POST](api/post-endpoints.md) agora editam e apagam uma nota de organizador, corrigem um jogador, uma equipe, um jogador de equipe e um teste, mudam uma competição ou fazem dela outro tipo, e dizem o que um jogador traz de antes.

- **Um bloco diz em quantas rodadas é jogado,** como `rounds`: quantas vezes cada dois dos seus jogadores se enfrentam.

- **Um aplicativo pode perguntar [se o Advantage Golf Croquet é oferecido](api/get-endpoints.md#advantage)** pelo site a que ele pergunta, antes de enviar uma competição que seria recusada.

## Lançado em 2026-12-20

- **Os torneios deste ano estão a um toque de qualquer página.** **Torneios**, entre os links depois de **Início**, leva aos torneios deste ano. No celular, também está na barra fixada, entre o ícone de casa e o botão do menu, para que um torneio ainda distante ou terminado há muito tempo não fique mais lá embaixo na página inicial.

- **Uma nota ou um comentário com uma linha que começa com dois números de jogada é mostrado.** Uma linha como "1. 1. Sam roquets Alex" impedia que a nota inteira fosse mostrada. Agora ela é mostrada como foi escrita.

- **A [declaração de privacidade](privacy.md) fala com os jogadores tanto quanto com os titulares de conta.** Ela tem três partes: para titulares de conta, para quem já jogou em um torneio e para todo leitor. Cada uma diz o que é guardado, quem pode ver e como pedir que seja corrigido ou retirado. Um jogador agora pode pedir que seu nome seja retirado.

- **Um problema de segurança do site pode ser comunicado em particular.** O arquivo de segurança do site, em `/.well-known/security.txt`, diz como, como esperam aqueles que encontram esses problemas.

### Para desenvolvedores de aplicativos

- **Um torneio pode ser encontrado pelo seu endereço,** em `/api/v1/tournaments/at/{year}/{sport}/{slug}`, com uma só requisição, em vez de percorrer o ano dele. A leitura de um torneio também diz `usualMaximumHoops` e `countsTowardsWorldRankings` do seu esporte, a partir dos quais o próprio formulário do site começa uma nova competição.

- **Um torneio pode ser alterado,** com [`PATCH /api/v1/tournaments/{id}`](api/post-endpoints.md#change-tournament). Ele aceita os campos que criar um torneio aceita, e só os que vão mudar. Um torneio renomeado mantém seu endereço.

- **Os jogos de uma competição dizem se seus jogadores podem ser trocados,** como `playersChangeable`, a um organizador ou anotador que pode corrigi-los, para que um aplicativo saiba antes se uma correção que nomeia outros jogadores será recusada.

- **[O que uma chave pode fazer](api/get-endpoints.md#permissions) é respondido para quem está conectado,** quando nenhuma chave é enviada, para que um aplicativo que funciona com o login do próprio leitor possa perguntar se ele pode lançar resultados.

- **Quem está conectado e não envia chave é contado pela sua conta,** com o limite de uma requisição sem chave, e não pelo seu endereço, para que pessoas conectadas a um aplicativo a partir de um mesmo endereço tenham cada uma o seu limite.

- **Um endereço IPv6 é contado pela sua rede,** seus primeiros 64 bits, para o limite de uma requisição sem chave. Um endereço IPv4 é contado inteiro, como antes.

- **Uma nova senha faz as chaves de API de uma conta pararem de funcionar.** Definir uma pelo link que uma senha esquecida envia, ou alterá-la estando conectado, revoga todas as chaves da conta. A página ou o e-mail que vem em seguida diz isso, e as chaves continuam na lista da conta, marcadas como revogadas.

## Lançado em 2026-12-18

- **O nome de um torneio desliza com a página.** Fica numa faixa por baixo da barra verde fixada no topo da janela, com o subtítulo do torneio, e não na barra, de modo que um nome longo deixa de ocupar duas ou três linhas em cada ecrã. A barra tem o nome do site, a pesquisa, o menu e a sua conta, e é uma só linha em todas as páginas. As páginas da pesquisa e dos jogadores também têm os seus nomes na faixa.

- **No telemóvel, o caminho para casa fica ao lado do botão do menu.** O ícone de casa que leva à lista de torneios ficava atrás do botão. Agora fica também na barra fixada, onde quer que as ligações estejam atrás do botão, para continuar visível enquanto a página desliza.

- **Pode retirar um torneio de Os seus torneios recentes.** Cada linha termina com uma cruz que retira esse torneio da lista, mantendo o seu filtro e a ordenação, de modo que um aberto por engano deixa de ficar até que cinco outros o empurrem para fora.

- **A ligação por baixo dos próximos torneios vai para os anos em que começam.** Ia sempre para este ano, por isso, no fim do ano, quando os próximos torneios são do ano seguinte, levava a uma página que não os listava. Há agora uma ligação para cada ano em que os próximos torneios começam, o mais cedo primeiro.

- **Os torneios da pesquisa e de um jogador têm as datas como as outras listas no telemóvel.** As datas que passam para outro mês quebram antes do hífen, e um ano que não seja este fica por baixo das datas, para que os nomes tenham mais espaço.

- **A grelha de um bloco mostra o que cada jogador transportou.** Onde alguém do bloco transporta algo, um grupo de colunas com o cabeçalho **Transportado** fica entre as colunas dos jogadores e os totais, com o que é transportado para cada total, de modo que um total menos o que é transportado é o que foi jogado. O transporte de um jogador que desistiu fica riscado, como os seus jogos.

- **Um bloco de jogos individuais mostra partidas além de vitórias quando as duas diferem.** As suas classificações contam as vitórias por partidas, incluindo as transportadas, por isso, onde um jogador transporta vitórias por partidas diferentes das vitórias em jogos, a grelha mostra **Partidas**, **Vitórias** e **Saldo de arcos**, e diz porque é que um jogador está onde está.

- **Uma competição Advantage conta o SF% líquido transportado, e não os arcos.** Um arco transportado não é um ponto percentual, por isso deixa de contar para o saldo de SF% de um bloco Advantage ou suíço. O saldo de SF% pode ser transportado em vez disso, e a grelha de um bloco Advantage mostra-o por baixo de **Saldo de SF%**.

- **As regiões da Espanha são as suas comunidades autónomas,** onde antes eram províncias, já que o croquet espanhol é organizado por comunidade. Um torneio realizado numa província fica na comunidade dessa província.

### Para desenvolvedores de aplicativos

- **A classificação de um bloco diz em que linha da sua grelha está cada jogador,** como `displayOrder`, sendo a primeira 1, para que um aplicativo possa dispor os jogadores como a página do bloco. A classificação continua na ordem das posições.

- **Os jogadores de um torneio são listados na ordem do próprio torneio,** cada um com `position`, a sua posição entre os jogadores em uso, contada a partir de 1. Antes eram listados por nome.

- **Os jogadores e os byes de uma competição podem ser lidos** em `/api/v1/tournaments/{tournament}/competitions/{competition}/players`, na ordem da competição, cada um com a sua posição contada a partir de 1. Um jogador ou um bye pode ser inserido numa posição e movido diretamente para uma com `move?place=n`, para que um aplicativo possa pôr os byes de um mata-mata onde o seu sorteio os tem. Os jogadores e as competições de um torneio podem ser movidos para uma posição da mesma forma.

- **Um esporte que o site não oferece é recusado como desconhecido.** Pedir a croquetscores.com `sport=gb`, ou a gateballscores.com `sport=ac`, recebia a resposta 500. Agora recebe 400 com `Tournaments.SportUnknown`.

## Lançado em 2026-12-14

- **O site foi convertido de TypeScript para Rust, para um melhor desempenho.**

- **Pode escrever ao administrador a partir do rodapé.** O nome na linha de direitos de autor abre um novo email para a pessoa que gere o site, para uma pergunta que não seja um erro. **Relatar um erro** continua lá para os erros.

- **Os seus torneios recentes estão acima do filtro na página inicial.** Uma nota por baixo do título diz que o filtro não os altera.

- **Um De sem Até lista todos os torneios a partir desse dia.** Antes, era tomado como esse único dia. Um Até anterior ao De é travado pelo próprio formulário, que o diz junto de Até, em vez de o enviar para uma página que o recusa.

- **As regiões de um país são oferecidas assim que escolhe o país** no filtro, sem carregar primeiro em **Filtrar**. As páginas de 2026 e 2027 dizem, quando uma região está escolhida, que os torneios adicionados antes de novembro de 2026 podem não ter uma.

- **O nome de um jogador e o que se sabe dele ficam cada um inteiro.** O handicap, o que representa e a bandeira nunca são partidos entre linhas, e o nome também não. No telemóvel ficam numa linha por baixo do nome; em qualquer ecrã mais largo ficam ao lado dele, onde houver espaço. Um jogador que desistiu tem tudo riscado.

- **Uma eliminatória no telemóvel mostra as setas apenas por cima e por baixo da grelha**, e já não também a meio das margens.

- **Quando os dois jogadores de um jogo de eliminatória desistiram, a página faz avançar o que desistiu mais tarde,** como faz a competição. Fazia avançar quem tinha sido sorteado em segundo.

- **A ajuda diz como encontrar outro torneio e onde perguntar sobre o ranking mundial.** Ambas estão entre as perguntas populares na primeira página da ajuda. As perguntas sobre como o ranking é calculado vão para a World Croquet Federation.

### Para desenvolvedores de aplicativos

- **Um aplicativo pode ler os jogadores do ranking mundial de Golf Croquet e os seus jogos,** em `/api/v1/gc/world-ranking-players`, tal como os de Association Croquet em `/api/v1/ac/world-ranking-players`.

## Lançado em 2026-11-25

- **No telemóvel a página tem mais espaço.** O painel branco que contém uma página vai de uma margem do ecrã à outra, e o texto e as barras por cima e por baixo dele ficam a 10 pixéis da margem, onde ficavam a 41. Um formulário na página verde mantém a sua margem. Os ecrãs mais largos ficam como estavam.

- **Um nome no resumo de um eliminatório nunca é partido a meio de uma palavra.** Só muda de linha nos espaços. Onde uma palavra é mais larga do que o espaço ao lado dos resultados, o resumo desloca-se para o lado dentro da página, em vez de empurrar a página para fora.

## Lançado em 2026-11-24

- **O resumo de um bloco diz também o saldo de jogos.** Onde as partidas de um bloco são a melhor de mais de um jogo, o resumo diz vitórias, derrotas, saldo de jogos e saldo de arcos, já que o saldo de jogos desempata antes dos arcos. Um bloco de jogos únicos diz vitórias, derrotas e saldo de arcos como antes. O resumo já não diz como os seus jogadores são classificados.

- **O bloco de uma competição na barra de seções é tão largo quanto o seu nome.** Um nome curto como "Block A" tinha um bloco tão largo quanto o de um nome longo, e a barra ficava sem espaço mais cedo do que o necessário.

- **No celular as datas da página inicial ocupam menos espaço.** A coluna das datas é tão larga quanto as datas de um fim de semana, como "19-21 Nov", e os nomes ficam com o resto. As datas que passam de um mês para o seguinte quebram antes do hífen, de modo que a segunda linha começa com ele. Em **Os seus torneios recentes**, um torneio deste ano não diz o ano, e um de outro ano o diz embaixo das suas datas.

### Para desenvolvedores de aplicativos

- **Um aplicativo pode mudar coisas, com uma chave feita para escrever.** O que as próprias páginas do site mudam é mudado pelos mesmos endereços em `/api/v0`: fazer um torneio, as suas competições, jogadores, equipes e jogos, e quem pode geri-lo e anotar os resultados. Uma chave pode fazer o que a conta para a qual foi feita pode fazer, e a chave de um anotador pode fazer o que se faz com os resultados e nada mais. **Os endpoints POST da API**, na ajuda, dizem o que cada endereço recebe e responde. Ainda estão sendo acertados, e alguns serão retirados.

- **Um aplicativo pode perguntar o que um torneio pode ser.** Os esportes, os formatos e os países com as suas regiões estão em `/api/v0/tournaments/sports`, `/api/v0/tournaments/formats` e `/api/v0/countries`, no idioma que o aplicativo pedir, de modo que aquilo com que ele faz um torneio é o que o site oferece.

- **Um aplicativo pode ler os jogadores do ranking mundial e os seus jogos.** Os jogadores de Association Croquet que os rankings mundiais conhecem estão em `/api/v0/ac/world-ranking-players`, e os jogos de cada jogador, na ordem em que foram adicionados, estão no endereço que o jogador diz. Os nomes são atualizados a partir dos rankings quando a lista é pedida desde o início, no máximo uma vez por hora.

- **Os endpoints da API são duas páginas na ajuda, uma para os endpoints GET e uma para os endpoints POST,** em todos os idiomas.

### Responsáveis pelo ranking mundial

- **Um jogador dos rankings de Association Croquet é guardado pelo número que os rankings lhe dão.** Um jogador que os rankings renomeiam é o mesmo jogador, o que sai da lista é arquivado e não esquecido, e o que volta a ser listado deixa de estar arquivado. Uma lista que dá um nome a dois jogadores, ou um número a dois nomes, é recusada por inteiro e nada é mudado, e o administrador é avisado por e-mail.

## Lançado em 2026-11-22

- **A página inicial guarda os torneios que você viu recentemente.** Ao abrir um torneio, ele passa a ser o primeiro em **Os seus torneios recentes**, entre o filtro e os resultados recentes, até cinco deles, para que você possa voltar aos que acompanha sem procurá-los nas listas. Eles ficam guardados no seu próprio aparelho, num cookie que contém apenas os endereços dos torneios, e a lista nem aparece até você abrir um. A ajuda diz o que é o cookie.

- **Os próximos torneios incluem os que começaram nos últimos dois dias.** Um torneio que já começou e ainda não terminou aparece até o dia em que termina, desde que tenha começado há no máximo dois dias, de modo que nos dias em que é jogado ele pode ser encontrado antes de alguém lançar um jogo nele. Os que começaram há mais tempo ficam nos resultados recentes quando um jogo é acrescentado.

- **Um mata-mata diz de quantos jogos são as partidas de cada rodada.** Acima de cada rodada na grade de um mata-mata, e abaixo do nome de cada rodada no seu resumo, aparece "Melhor de 3", ou o que o organizador do torneio escolheu para essa rodada.

- **Um placar cabe na sua caixa no resumo de um mata-mata, e um nome fica junto no resumo de um bloco.** Numa tela estreita, um placar Advantage escrito como "83% (5/6)" saía da sua caixa por cima dos nomes, e um nome no resumo de um bloco podia quebrar depois do primeiro nome. Uma dupla fica junta de cada lado do "&".

- **Você pode colocar o site no ecrã principal do seu telefone.** Um botão no rodapé oferece isso quando o seu navegador consegue, e **Adicionar o site ao ecrã principal** na ajuda diz como, para um iPhone e para um telefone Android. O Croquet Scores e o Gateball Scores têm um ícone cada, para que você os distinga.

- **As regiões de croquet da Nova Zelândia estão na lista.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury e as outras regiões em que os torneios nacionais da Nova Zelândia se dividem podem ser escolhidas como a região de um torneio.

### Para desenvolvedores de aplicativos

- **Há uma API pública.** Um aplicativo pode ler os torneios de um ano, um torneio com as suas competições e jogadores, os jogos e a classificação de uma competição, os torneios que mudaram de ano e os torneios que foram arquivados, como JSON, em `/api/v0`. Ela é `v0` enquanto está em desenvolvimento. Qualquer pessoa pode ler, e um aplicativo que envia uma chave criada em **Chaves de API** na sua conta tem uma cota própria, de início 60 requisições por minuto e 10.000 por dia. Um aplicativo sem chave divide uma cota pelo seu endereço, 10 por minuto e 500 por dia.

- **Uma chave deixa um aplicativo agir por você sem a sua senha.** Crie uma chave na sua conta, diga para que serve e revogue-a quando não quiser mais que seja usada. Uma chave pode ser criada só para ler, ou para ler e escrever, e pode ser limitada a um torneio. Por enquanto a API só lê. Apenas um hash da chave é guardado, então a chave é mostrada uma vez, quando você a cria.

- **Campos podem ser acrescentados a uma resposta sem uma nova versão.** Um aplicativo deve ignorar um campo que não conhece. Uma mudança que quebraria um aplicativo é feita como uma nova versão ao lado da antiga, de modo que um aplicativo escrito para a `v1` continua funcionando quando a `v2` chegar. **Ajuda para desenvolvedores de aplicativos** e **Os endpoints da API** na ajuda dizem o que cada endereço aceita e responde, em todos os idiomas.

- **Um handicap na API é um número.** É `4.5` e não `"4.5"`, e `null` onde o jogador não tem um.

### Responsáveis pelo ranking mundial

- **Uma segunda planilha de jogos de Golf Croquet tem o dia em que cada um foi lançado.** Acrescente `rankings2` ao endereço, onde está `rankings`, e a coluna I diz o dia em que cada jogo foi lançado, como uma data do Excel, no horário do lugar onde o torneio é jogado. A aba Rankings a oferece como **Baixar jogos para o ranking mundial com a data do jogo**. A primeira planilha continua como era, porque o programa dos responsáveis a lê pela posição.

## Lançado em 2026-11-15

- **Uma dupla é um único jogador na busca, seja qual for dos dois jogadores o primeiro citado.** "Sam Someone & Alex Another" e "Alex Another & Sam Someone" eram dois registros na página de jogadores, assim como "Peter & Rosie Landrebe" e "Rosie & Peter Landrebe". Agora são um só, em um só endereço, listado com o nome que o torneio mais recente escreveu.

- **Uma dupla pode ser escrita com barra, com sinal de mais ou com a palavra inglesa "and", e não só com o "&".** "Sam Someone / Alex Another", "Sam Someone + Alex Another" e "Sam Someone and Alex Another" são todos lidos como uma dupla. A palavra "and" só conta quando está sozinha, então um nome como "Sam Anderson" não é tomado por uma dupla.

- **Uma dupla é dita de forma curta nos resultados do suíço e nas tabelas dos grupos.** Um resultado do suíço dava a inicial do nome do primeiro jogador e o sobrenome do segundo. Agora diz cada jogador, como "T. Murphy & A. Sharpe", e um sobrenome que os dois compartilham é dito uma vez, como "R. & P. Landrebe". As colunas da tabela de um grupo têm como título as iniciais de cada jogador unidas por "&", como "TM&AS", ou "RL&PL" quando o sobrenome é comum.

- **A Guatemala está listada com os países onde ninguém jogou recentemente.** Antes aparecia com os países onde houve torneios desde 2025.

- **O site conta quantos leitores chegam e quais páginas leem.** Faz isso com a análise da web da Cloudflare, em todas as páginas que os leitores veem. As páginas em que os organizadores trabalham não são contadas. Não usa cookies e não identifica o usuário de nenhuma outra forma além do endereço IP.

- **Os torneios são publicados como arquivos que qualquer pessoa pode usar.** Todo torneio público, de croquet e de gateball, é escrito em um arquivo próprio, com seus jogadores e competições, ou suas equipes e testes onde é jogado por equipes, com as partidas desistidas incluídas e ditas como desistidas. Ficam em um repositório Git, `CroquetScores/data.croquetscores.com`, atualizado a cada hora, para que você possa classificar os resultados ou construir algo com eles, e uma correção apareça como uma mudança com data. Nenhuma conta, endereço de e-mail, nota ou comentário está em um arquivo, nem nada arquivado ou de um site de teste.

### Em caso de emergência

- **Há uma página para quem precisa assumir o site.** Se quem cuida do site não puder, por estar doente ou longe por muito tempo, qualquer pessoa conectada pode abrir **In case of emergency** na administração, dizer quem é e por que está assumindo, e apertar **Send**. Depois de uma confirmação, o que ela disse é enviado por e-mail às pessoas que sabem a senha da nota com tudo de que o site precisa, e as respostas vão para quem enviou. Uma conta pode pedir uma vez a cada 48 horas e é informada de quando poderá pedir de novo. A página abre com um aviso para não usá-la a menos que o administrador tenha recebido um e-mail e não tenha respondido em 48 horas, e para não testá-la. Assim que a mensagem é enviada, a página diz isso e não pede mais nada.

## Lançado em 2026-11-11

- **O menu no celular se fecha ao tocar fora dele.** O menu do botão Menu, no alto de uma tela estreita, se fecha quando você toca em qualquer outro ponto da página, além de quando você toca de novo no botão ou segue um link.

- **O menu Conta se fecha ao tocar fora dele.** A pessoa no fim do cabeçalho, que abre as opções de cadastrar-se, entrar e o resto, se fecha quando você toca em qualquer outro ponto da página, além de quando você toca nela de novo.

- **Faça o gesto de pinça para mudar o tamanho do texto.** Em uma tela sensível ao toque, junte dois dedos para diminuir o texto e afaste-os para aumentá-lo, até um tamanho entre a metade e o dobro do habitual. Ao contrário do zoom do próprio navegador, a página continua tão larga quanto a tela, então você nunca precisa rolar para o lado para ler uma linha. O tamanho é guardado, então é o mesmo em todas as páginas e em todas as visitas. Um dedo continua rolando como antes.

- **O menu no celular rola.** Numa tela baixa, o menu não passa da altura da tela e rola dentro dela, para que dê para chegar a todos os itens, e a página atrás dele fica onde estava até o menu se fechar.

- **Pedro Echeguren melhorou o espanhol.** Pedro revisou as palavras do site em espanhol e as corrigiu. Obrigado, Pedro.

## Lançado em 2026-11-10

O Croquet Scores foi totalmente reescrito. Espero que você goste da nova versão.

### Encontrar as coisas

- **Buscar.** Todas as páginas têm uma caixa de busca no alto. Digite um nome e pressione Buscar para encontrar torneios, competições e jogadores.

- **Restrinja os torneios por país, estado ou província, e esporte.** Na página inicial, escolha um país para ver só os torneios jogados nele. Depois de escolher um país, você pode escolher um estado ou uma província dele, e também pode escolher um esporte. Seu celular ou computador lembra o que você escolheu e começa a partir daí da próxima vez. **Escolher um estado ou uma província só encontra torneios novos.** Os mais antigos não receberam estado nem província, então escolher um os deixa de fora.

- **Restrinja os torneios por dias.** Informe um primeiro dia e um último dia, juntos, e só os torneios que começam entre eles são listados. Os dois dias estão incluídos.

- **A página de um ano mostra os seus meses.** Cada mês aparece fechado, dizendo quantos torneios começam nele. Pressione um mês para abrir os seus torneios, e abra quantos quiser. **+ Mostrar tudo** abre todos os meses.

- **As listas longas são divididas em páginas.** Uma lista de torneios mostra cem por vez, então uma busca ampla não carrega mais todas as linhas de uma só vez.

- **A ajuda encontra uma resposta pelo que você quer dizer.** Faça uma pergunta na caixa de busca da primeira página da ajuda, e ela encontra o artigo mesmo quando o artigo usa outras palavras de mesmo sentido. A primeira página também oferece perguntas populares e os assuntos em cartões.

### Acompanhar um torneio

- **Notas dos organizadores.** Os organizadores de um torneio agora podem escrever notas para avisar os jogadores do que precisam saber durante o torneio: o formato, uma mudança na ordem de jogo, o horário do almoço. Elas ficam na nova seção Notas do torneio, com a mais recente primeiro e há quanto tempo cada uma foi escrita.

- **Um asterisco (\*) marca o que você ainda não leu.** Uma nota o tem até você abri-la, e de novo se for alterada depois de você lê-la. Enquanto alguma nota não estiver lida, a seção Notas também o tem, em todas as páginas do torneio, para que você veja que há novidades sem precisar ir olhar. Os comentários são marcados da mesma forma. Seu navegador lembra o que você leu, então você não precisa entrar. Outro celular ou computador começa sem nada lido.

- **Os comentários ficam mais fáceis de acompanhar.** Antes, cada comentário novo jogava a página para o final, e quem relia comentários anteriores perdia o lugar. Agora a página só desce até um comentário novo se você já estiver no final, lendo o mais recente. Se você voltou para ler comentários anteriores, ela o deixa onde está.

- **Um bloco mostra a colocação de cada jogador.** A última coluna dá a colocação de cada jogador: 1, ou =2 quando não é possível desempatar os jogadores e eles dividem o segundo lugar. Quando jogadores estão empatados em partidas vencidas, uma linha abaixo diz como foram desempatados.

- **A ordem de jogo pode ser ordenada.** Pressione Jogo para ordenar as partidas pelo nome do vencedor, ou Data para ordenar por quando cada uma foi adicionada. Pressione de novo para inverter. O site lembra como você ordenou, em todas as competições e também nas listas de torneios, e um link abaixo da lista, Voltar à ordem habitual, esquece isso.

- **Os handicaps são mostrados.** Quando um jogador tem handicap, ele aparece depois do nome, junto com o que o jogador representa, como em Tim Murphy (4, Australia).

- **Uma competição diz a quantos arcos as suas partidas são jogadas** quando isso não é o habitual do esporte, assim: "Jogado a 14 arcos".

### O site

- **Seu idioma.** O site agora está em doze idiomas: africâner, árabe (Egito), tcheco, inglês, alemão, grego, letão, norueguês, português, espanhol, sueco e galês. Você vê o primeiro idioma que seu navegador pede e que o site tem, ou inglês se não tiver nenhum. Para escolher outro, use a lista no rodapé, no final de qualquer página, e pressione o botão ao lado dela. Se quiser que um idioma seja acrescentado, envie um e-mail para <croquetscores@gmail.com>.

- **Claro ou escuro.** Também no rodapé: escolha Claro, Escuro ou Sistema. Sistema acompanha seu celular ou computador. O site lembra sua escolha em todas as páginas e em todas as visitas.

- **Qual versão você está usando.** O rodapé agora mostra a versão do site que você está vendo, como v234. Se for relatar um problema, diga qual era a versão.

- **Seus dados.** A página /data-deletion-policy diz como fazer com que o que o site guarda a seu respeito seja apagado, o que é apagado e o que é mantido.

### Código aberto

O código agora é aberto, sob a GNU Affero General Public License versão 3 (AGPL-3.0). Qualquer pessoa pode lê-lo, usá-lo e alterá-lo, e quem executar uma versão alterada como um site deve compartilhar suas alterações sob a mesma licença.
