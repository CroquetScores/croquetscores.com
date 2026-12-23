# Los puntos finales GET de la API

Estas direcciones leen y no cambian nada; las que cambian algo están en [los puntos finales POST](post-endpoints.md). Cada dirección de aquí está bajo `/api/v1` en el sitio, y cada respuesta es JSON. Lo que vale para todas, como las claves, los límites, los errores y cómo preguntar con economía, está en la [ayuda para desarrolladores de aplicaciones](index.md). Pueden añadirse campos a cualquier respuesta sin una versión nueva (consulta [pueden añadirse campos](index.md#fields-may-be-added)), así que ignora lo que no conozcas.

Un torneo, o una competición, se nombra en una dirección con la parte de su id que va después de la barra: para `tournament/4f2a…`, la dirección dice `4f2a…`. Cada respuesta dice en un `href` dónde encontrar aquello de lo que habla, y en una `uri` dónde lo muestra el sitio, como una ruta que empieza con una barra.

## Los torneos de un año {#tournaments}

`GET /api/v1/tournaments?year=2026`

Acepta:

- `year`, obligatorio, un número entero como `2026`.
- `sport`, el código de un deporte (consulta [los deportes](#sports)), para listar solo ese deporte. Sin él, un año de todos los deportes es una sola petición.
- `changedSince`, un instante escrito como `2026-03-01T10:00:00Z`, para listar solo lo que cambió después.
- `page` y `pageSize`, donde una página tiene 100 como máximo.

Responde con `tournaments`, cada uno con:

- `id`, `name`, `starts`, `finishes`, `country`, `region` (o `null`), `sport`
- `uri` y `href`
- `national` e `international`, si el organizador las marcó
- `changedAt`, cuándo se guardó por última vez algo del torneo o de alguna de sus competiciones
- `etag`, hecho de lo que dice el torneo, para que veas cuáles de los torneos de una lista modificada cambiaron

y `total`, `page`, `pageSize` y `next`, que dice dónde está la página siguiente, o `null` en la última. El id sigue siendo el mismo por mucho que el torneo cambie de nombre o de sitio. La lista se vuelve a preguntar con el `ETag` que envió y se responde con `304` donde nada ha cambiado.

## Un torneo {#tournament}

`GET /api/v1/tournaments/{id}`

Dice lo que dice la lista de él y, además:

- `competitions`: cada una con `id`, `name`, `kind` (`block`, `swiss`, `knockout` o `test`), `uri`, `href`, `changedAt` y `etag`.
- `players`, en un torneo que juegan jugadores: cada uno con `id`, `name`, `worldRankingName`, `handicap` como un número (o `null`), `representing` (o `null`), `position`, su lugar en el orden del torneo, contado entre los jugadores listados, siendo el primero 1, y `etag`. Se listan en el orden del torneo, que es su siembra, y ya no por nombre.
- `teams`, en un torneo que juegan equipos, que no tiene jugadores propios: cada uno con `id`, `name`, `shortName` y sus `players`, cada uno con `id`, `name` y `worldRankingName`.

Una clave hecha para un torneo lee ese y ningún otro, y se rechaza para cualquier otro con `ApiKey.LimitedToAnotherTournament`. La respuesta es `304` donde el `ETag` o el `Last-Modified` enviado sigue vigente.

## Lo que puede ser un torneo {#choices}

Tres listas dicen lo que puede ser un torneo en el sitio consultado: sus deportes, sus formatos y los países en los que puede jugarse. Son lo que ofrece el formulario del propio sitio para un torneo nuevo, así que un torneo hecho con un código de una de ellas lo acepta [crear un torneo](post-endpoints.md#create-tournament). No necesitan clave. Cada una recibe `language`, la etiqueta de un idioma como `de`, para nombrar sus opciones en ese idioma; una etiqueta que el sitio no ofrece se rechaza con `400`, y su `code` dice qué lista la rechazó: `Sports.LanguageNotOffered`, `Formats.LanguageNotOffered` o `Countries.LanguageUnknown`. Sin ella, los deportes y los países se nombran en inglés, y los formatos en el idioma que dice el navegador o la cookie del sitio; así que indica un `language` donde se muestren los nombres. Cada respuesta lleva un `ETag` y se responde `304` donde no ha cambiado.

### Los deportes {#sports}

`GET /api/v1/tournaments/sports`

Responde con `sports`, cada uno con `code` y `name`. El `sport` que dice un torneo, y por el que se puede pedir una lista, es uno de estos códigos. Croquet Scores ofrece `ac` (Association Croquet), `gc` (Golf Croquet), `a6w` (American 6 Wicket), `rc` (Ricochet) y `gb` (Gateball); Gateball Scores ofrece solo Gateball. Puede añadirse un deporte en el futuro, como puede añadirse un campo (consulta [los campos pueden añadirse](index.md#fields-may-be-added)), así que una app debe aguantar un código que no conoce.

### Los formatos {#formats}

`GET /api/v1/tournaments/formats`

Responde con `formats`, cada uno con `code`, el nombre con el que se hace un torneo, `name`, `teams`, si se juega por equipos, y `drawsLevelTests`, si un torneo en él sortea una prueba de desempate a menos que diga que no.

### Los países {#countries}

`GET /api/v1/countries`

Responde con `countries`, cada uno con `code` (como `au`), `name` y `regions`, cada una con `code` y `name`. Están en el orden de sus nombres en el idioma pedido. Una región se nombra como se registró, en su mayoría en el idioma de su propio país. Un país que no está dividido tiene una región, que es él mismo.

## Una competición {#competition}

`GET /api/v1/tournaments/{id}/competitions/{id}`

Dice el `name`, el `kind`, el `href`, la `uri` y el `changedAt` de la competición, y dónde habla la API de sus partidas (`games`), de sus jugadores (`players`), que una prueba no dice porque sus jugadores son los de sus equipos, y, en un bloque y un suizo, que son los únicos que la tienen, de su clasificación (`standings`).

Un bloque dice también `rounds`, las rondas en que se juega: cuántas veces se enfrentan cada dos de sus jugadores. Ningún otro tipo de competición lo dice.

## Los jugadores de una competición {#competition-players}

`GET /api/v1/tournaments/{id}/competitions/{id}/players`

Dice la competición y `players`, cada jugador y bye en el orden de la competición, que en una eliminatoria es su cuadro. Cada uno dice su `place`, siendo el primero 1, contando a los jugadores retirados y los byes; `id`, su id en la competición; `bye`, si es un bye; `tournamentPlayerId` y `name` (`null` para un bye); `withdrawn`; y `order`. Todo bye tiene el mismo id, así que es su `order` lo que lo nombra para las [acciones sobre los jugadores de una competición](post-endpoints.md#competition-player-actions).

## La clasificación de un bloque o de un suizo {#standings}

`GET /api/v1/tournaments/{id}/competitions/{id}/standings`

Dice la competición y `standings`: de cada jugador `playerId`, `name`, `withdrawn`, `played`, `won`, `netHoops`, `position` (o `null`) y `shared`, si el puesto se comparte. Un bloque añade `lost`, `gamesWon` y `netGames`, y `displayOrder`, la fila de la cuadrícula del bloque en la que está el jugador, siendo la primera 1; nada de esto lo dice un suizo.

## Las partidas de una competición {#games}

`GET /api/v1/tournaments/{id}/competitions/{id}/games`

Dice la competición y sus partidas. Cada partida tiene un `id`, un `winner` y un `loser`, `drawn`, `withdrawn` (jugada, pero que no cuenta para nada), `round` (de una eliminatoria, donde la primera es 1, y `null` en las demás) y `changedAt`. Cada lado dice el `playerId` del jugador, su `name` y su `score` tal como se tecleó, como `26tp`. Donde una partida quedó en tablas, solo el orden en que se teclearon decide qué lado se llama ganador.

Un test, el partido entre dos equipos, dice `matches` y no `games`: cada partido con los dos `players`, uno de cada equipo, y los `games` entre ellos.

## Qué puede hacer una clave {#permissions}

`GET /api/v1/tournaments/{id}/permissions`

Necesita una clave y dice qué puede hacer esa clave en el torneo: `part`, que es el papel de su cuenta (`manager`, `scorer` o `neither`), `mayRead` y `mayWrite`. Una aplicación puede decir por qué se rechazaría una escritura antes de enviar una. La respuesta es para la clave que preguntó, así que nunca se guarda (`Cache-Control: no-store`). Si la pregunta sin clave una aplicación con la sesión iniciada en el sitio, dice lo mismo de la cuenta con la sesión iniciada; si además se envía una clave, la respuesta es para la clave.

## Lo que solo leen los gestores de un torneo {#managers-only}

A diferencia del resto de esta página, estos se responden solo a los gestores del torneo: a una clave cuya cuenta lo gestiona, incluida una hecha solo para leer, o, sin clave, a un gestor con la sesión iniciada en el sitio web. Cualquier otra persona, incluidos sus anotadores, se rechaza con `Tournament.NotAManager`, una petición sin clave de nadie con la sesión iniciada con `ApiKey.Missing`, y una clave hecha para otro torneo con `ApiKey.LimitedToAnotherTournament`. Una respuesta es para quien preguntó, así que nunca se guarda (`Cache-Control: no-store`).

### Las notas de gestor de un torneo {#notes}

`GET /api/v1/tournaments/{id}/notes`

Lista las notas, la escrita más recientemente primero, cada una con `id`, `title`, `slug`, `writtenAt` y `changedAt`, y sin lo que dice. Un torneo que no existe se rechaza con `ManagerNotesOfTournament.NoSuchTournament`.

### Una nota de gestor {#note}

`GET /api/v1/tournaments/{id}/notes/{note}`

Dice el `title` de la nota y su `description`, que se omite cuando la nota no dice nada. El `note` es la parte del id de la nota después de `manager-note/`. Una nota que el torneo no tiene, o una que se borró, se rechaza con `ManagerNoteToEdit.NoSuchManagerNote`.

### Los anotadores de un torneo {#scorers}

`GET /api/v1/tournaments/{id}/scorers`

Lista los anotadores en el orden en que se añadieron, cada uno con `id` y `name`. Los gestores no están entre ellos. Un torneo que no existe se rechaza con `ScorersOfTournament.NoSuchTournament`.

### Los equipos de un torneo {#teams}

`GET /api/v1/tournaments/{id}/teams`

Lista los equipos de un torneo por equipos en el orden del torneo, incluidos los archivados, cada uno con `id`, `name`, `shortName`, `slug`, que es dónde está su página bajo la del torneo, `archived`, `inATest`, si juega en un test, ya que uno que juega no se puede archivar, y `flag`, dónde está la bandera que lleva, que se omite si no lleva ninguna. Un torneo que no existe se rechaza con `TeamsOfTournament.NoSuchTournament`.

### Los jugadores de un equipo {#team-players}

`GET /api/v1/tournaments/{id}/teams/{team}/players`

Lista los jugadores de un equipo en el orden del equipo, incluidos los archivados, cada uno con `id`, `name`, `archived`, `hasPlayed`, si ha jugado alguna partida, y `worldRankingName` y `worldRankingPlayerId` si los tiene. `team` es la parte del id del equipo después de `team/`. Un torneo que no existe se rechaza con `PlayersOfTeam.NoSuchTournament`.

## Lo que es del propio solicitante {#callers-own}

Estos se responden para la clave enviada, incluida una hecha solo para leer, o, sin clave, para la persona con la sesión iniciada en el sitio web, y para nadie más: una petición sin ninguna de las dos se rechaza con `ApiKey.Missing`. Una respuesta es para quien preguntó, así que nunca se guarda (`Cache-Control: no-store`).

### Los torneos de los que se ocupa un solicitante {#my-tournaments}

`GET /api/v1/my/tournaments?year=2026`

Lista los torneos del año pedido que el solicitante gestiona o en los que anota, primero el que empieza más tarde, los que empiezan el mismo día por nombre y los archivados después del resto. Cada uno tiene `id`, `name`, `starts`, `finishes`, `address`, que es dónde lo muestra el sitio, `archived`, `country`, `region`, que se omite si no tiene, `worldRankings`, `national`, `international` y `part`, que es `manager`, `scorer` o `rankingOfficer`. Junto a ellos, `administrator` dice si el solicitante es administrador. A un administrador se le dice cada torneo del sitio web, y a un responsable del ranking mundial cada torneo del deporte del que se ocupa. A una clave se le dice lo que se le diría a su cuenta, y a una clave hecha para un torneo, solo ese. Un año que no son cuatro cifras, o que no se envía, se rechaza con `400` y `MyTournaments.YearUnreadable`.

`GET /api/v1/my/tournament-years`

Lista, como `years`, los años en que el solicitante tiene algún torneo, el más reciente primero, cada uno una vez.

### Los nombres que sugiere un formulario {#names}

`GET /api/v1/tournaments/names`

`GET /api/v1/tournaments/{id}/competition-names`

Listan, como `names`, los nombres de los torneos del sitio web y de sus competiciones, para que un formulario pueda sugerir uno mientras se escribe. Se responde cada nombre, sea quien sea quien se ocupa de lo que lo lleva: compararlos con lo escrito le toca a la aplicación. Una clave hecha para un torneo se rechaza para los nombres de competiciones de otro con `ApiKey.LimitedToAnotherTournament`.

## Si se ofrece Advantage Golf Croquet {#advantage}

`GET /api/v1/advantage-golf-croquet`

Responde `offered`, `true` o `false`: si el sitio preguntado acepta una competición jugada como Advantage Golf Croquet. Una competición que dice ser Advantage se rechaza con `Advantage.NotOffered` donde no se ofrece. No necesita clave y nunca se guarda, porque la respuesta puede cambiar.

## Torneos que han cambiado de año {#changed-year}

`GET /api/v1/tournaments/changed-year`

Lista los torneos que han pasado a un año distinto de aquel en el que estaban, para que una aplicación pueda mover lo que guarda. Acepta `changedSince`, `page` y `pageSize`. Cada uno tiene `tournamentId`, `previousYear` y `newYear`.

## Torneos que se han archivado {#archived}

`GET /api/v1/tournaments/archived`

Lista los torneos que se han archivado, para que una aplicación pueda dejar de mostrarlos. Acepta `archivedSince`, escrito como `2026-03-01T10:00:00Z`, `page` y `pageSize`. Cada uno tiene `tournamentId` y `archivedAt`.

## Jugadores del ranking mundial {#world-ranking-players}

`GET /api/v1/ac/world-ranking-players` para Association Croquet y `GET /api/v1/gc/world-ranking-players` para Golf Croquet

Lista los jugadores de ese deporte que conocen los rankings mundiales, en el orden de sus nombres. Los dos se piden y se responden igual, salvo donde aquí se dice otra cosa. Cada uno acepta `changedSince`, escrito como `2026-03-01T10:00:00Z`, `page` y `pageSize`, donde una página tiene 100 como máximo. Responde con `worldRankingPlayers`, cada uno con:

- `id`, y `worldRankingId`, el número que los rankings dan al jugador
- `name`, como lo nombran los rankings
- `country`, de dónde es el jugador, como el código propio del sitio para ello, uno de los códigos de [los países](#countries). Un jugador de Golf Croquet siempre lo tiene, y dos jugadores de Golf Croquet pueden tener el mismo nombre en países distintos. Un jugador de Association Croquet lo tiene una vez que la lista de los rankings se ha leído desde que se añadió, y hasta entonces se omite
- `games`, donde la API habla de las partidas del jugador (consulta [las partidas de un jugador](#world-ranking-player-games))
- `archivedAt`, cuándo se archivó al jugador, o `null`
- `changedAt`, y `etag`, hecho de lo que dice el jugador

y `total`, `page`, `pageSize` y `next`, como los torneos de un año. La lista se pide de nuevo con el `ETag` que envió, y se responde `304` donde nada ha cambiado. Un jugador que los rankings dejan de listar sigue listado, con `archivedAt`, para que una app que lo guardó pueda saber que se ha ido. El `id` es lo que hay que guardar: los rankings pueden cambiar el número de un jugador, y el `id` es lo que sigue siendo del mismo jugador.

Pedida sin `page`, la lista primero pone al día los nombres desde el propio sitio de los rankings mundiales, como máximo una vez por hora para cada deporte. Pedida una página por número, la primera incluida, solo dice lo que el sitio ha guardado, de modo que una app que sigue las páginas no hace que se lea el sitio de los rankings por cada una. Donde el sitio de los rankings no se puede leer, los nombres son los de la última vez que se pusieron al día.

Una petición rechazada se rechaza con un `code` que empieza por `WorldRankingPlayers.` en Association Croquet, como `WorldRankingPlayers.PageNotWhole`, y por `GolfCroquetWorldRankingPlayers.` en Golf Croquet, y un `field`.

## Las partidas de un jugador del ranking mundial {#world-ranking-player-games}

`GET /api/v1/ac/world-ranking-players/{id}/games` y `GET /api/v1/gc/world-ranking-players/{id}/games`

El `id` es la parte del `id` del jugador que va después de la barra, como la da `games` en la lista de arriba. Lista las partidas de ese deporte que ha jugado el jugador, sea en un grupo, un sistema suizo, una eliminatoria o una prueba, y haya jugado por sí mismo o por un equipo. Acepta `changedSince`, `page` y `pageSize` como la lista de jugadores, y responde con `games`, en el orden en que se añadieron, cada una desde el lado del jugador:

- `id`, `tournamentId` y `competitionId`
- `won`, si el jugador ganó, que es `false` en unas tablas, y `drawn`
- `score`, la del jugador, y `opponentScore`, ambas tal como se tecleó, como `26tp`
- `opponentName`, como lo nombran los rankings donde el rival es un jugador del ranking mundial y, si no, como lo guarda el torneo, y `opponentId`, el `id` del rival en la lista de arriba, o `null` donde no lo es
- `archived` y `withdrawn`: una partida de una competición o un torneo archivado, o una partida archivada o retirada, se lista y lo dice, para que una app que la guardó pueda dejar de contarla
- `addedAt`, o `null` en una partida añadida antes de que el sitio guardara cuándo, y `changedAt`
- `etag`

y `total`, `page`, `pageSize` y `next`. Una partida es del jugador cuando él es un jugador de un torneo de ese deporte. El sitio averigua cuál es el jugador del ranking mundial de un jugador de torneo por el nombre con que lo conocen los rankings. Donde los rankings dan ese nombre a dos jugadores, como hace la lista de Golf Croquet con jugadores de países distintos, los distingue por a quién representa el jugador del torneo, cuando es uno de sus países, y si no, por el país donde se juega el torneo. Un jugador de torneo al que esto no distingue no es de nadie, ni lo son sus partidas, y un rival al que no distingue se nombra sin `opponentId`.

Un jugador que el sitio no conoce se rechaza con `404` y `WorldRankingPlayers.NotFound`, o `GolfCroquetWorldRankingPlayers.NotFound` en Golf Croquet, que no es lo mismo que un jugador sin partidas, que tiene una lista vacía. Una petición rechazada por su página se rechaza con un `code` que empieza por `WorldRankingPlayerGames.`, o `GolfCroquetWorldRankingPlayerGames.` en Golf Croquet, y un `field`.
