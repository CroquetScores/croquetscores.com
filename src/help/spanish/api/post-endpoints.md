# Los puntos finales POST de la API

Estas direcciones cambian algo. Las que solo leen están en [los puntos finales GET](get-endpoints.md). Cada dirección de aquí está bajo `/api/v1` en el sitio, y lo que cambian las propias páginas del sitio lo cambian esas mismas direcciones, de modo que una aplicación no tiene un conjunto menor que el del sitio. Lo que vale para todas, como las claves, los límites y los errores, está en la [ayuda para desarrolladores de aplicaciones](index.md); quién puede escribir está [más abajo](#who-may-write).

Un torneo, una competición y el resto se nombran en una dirección con la parte de su id que va después de la barra: para `tournament/4f2a…` la dirección dice `4f2a…`. Un cuerpo nombra otras cosas del mismo modo, como hace `player` más abajo, salvo donde dice que es el id completo.

Envía el cuerpo como JSON, con `Content-Type: application/json`. Un campo omitido es lo mismo que uno vacío, y se rechaza como tal. Lo que se envíe y esta página no nombre se ignora. Una respuesta lleva `Cache-Control: no-store`.

## Quién puede escribir {#who-may-write}

Una petición que cambia algo la hace una clave creada para escribir (consulta [claves](index.md#keys)) o una persona que ha iniciado sesión en el sitio. Una clave puede hacer lo que puede hacer la cuenta para la que se creó, y nada más:

- Una clave creada solo para leer se rechaza con `ApiKey.ReadOnly`.
- Una clave creada para un torneo solo puede cambiar ese torneo. Para otro se rechaza con `ApiKey.LimitedToAnotherTournament`, y no puede crear un torneo, que no pertenece a ninguno.
- Los gestores de un torneo pueden cambiar todo lo que le concierne.
- Los anotadores de un torneo pueden hacer lo que se hace con los resultados, y nada más: añadir una partida, corregirla, moverla, archivarla, restaurarla, retirarla y deshacer su retirada. Cualquier otra cosa del torneo se les rechaza con `Tournament.NotAManager`.
- Cualquier otra persona se rechaza con `Tournament.NotAManager`, o con `Tournament.NotAManagerOrScorer` donde se habría admitido a un anotador.

`GET /api/v1/tournaments/{id}/permissions` dice qué papel tiene una clave en un torneo (consulta [qué puede hacer una clave](get-endpoints.md#permissions)), para que una aplicación pueda decir por qué se rechazaría una escritura antes de enviarla.

## Qué es una respuesta {#answers}

Una petición que crea algo se responde con `201` y el `id` de lo nuevo, que es su id completo, como lo dicen los puntos finales GET. Una petición que cambia algo que ya existe se responde con `204`, sin nada en el cuerpo. Una petición rechazada se responde como cualquier error (consulta [errores](index.md#errors)): con su `code`, en el que se apoya una aplicación, y con el `field` al que se refería, donde lo hubo.

Enviar una petición dos veces no es lo mismo que enviarla una: una partida añadida dos veces son dos partidas. Una aplicación a la que no se le dice si una petición llegó debería leer lo que cambió antes de volver a enviarla.

## Torneos {#tournaments}

### Crear un torneo {#create-tournament}

`POST /api/v1/tournaments`

Recibe `name`, `starts` y `finishes` (escritos como `2026-10-03T00:00:00Z`), `format` (un código, consulta [los formatos](get-endpoints.md#formats)), `sport` (un código, consulta [los deportes](get-endpoints.md#sports)), `country` (un código como `au`, consulta [los países](get-endpoints.md#countries)) y, si quieres, `region` (un código del país, de la misma lista), `subtitle`, `levelTestsDrawn`, `national` e `international`, cada uno de los tres últimos `true` o `false`. Responde `201` con `id` y `address`, que es donde el sitio lo muestra.

### Cambiar un torneo {#change-tournament}

`PATCH /api/v1/tournaments/{id}`

Recibe los campos que recibe crear un torneo, y solo los que han de cambiar: a diferencia de las demás peticiones de esta página, un campo omitido se queda como estaba, para que una app no necesite saber todo de un torneo para cambiarle el nombre. Un torneo conserva su dirección cuando se le cambia el nombre, así que puede crearse con un nombre que dé la dirección que se quiere y luego renombrarse; un cambio del año en que empieza o de su deporte lo mueve. Responde `200` con `id` y `address`, que es donde el sitio lo muestra ahora.

Un `country` enviado sin `region` deja el torneo en ninguna de las regiones de ese país. Un cambio que no envía ninguno de estos campos se rechaza con `UpdateTournament.NothingSent`, para que uno en el que todos los campos están mal escritos no se responda como si se hubiera hecho.

### Archivar o restaurar un torneo {#tournament-actions}

`POST /api/v1/tournaments/{id}/archive`

`POST /api/v1/tournaments/{id}/restore`

No reciben cuerpo y responden `204`.

### Añadir una nota de gestor {#notes}

`POST /api/v1/tournaments/{id}/notes`

Recibe `title` y `description`. Responde `201` con el `id` de la nota. Una descripción puede tener hasta 750 000 caracteres, y la petición puede ser tan grande como eso requiera.

### Editar o borrar una nota de gestor {#edit-note}

`POST /api/v1/tournaments/{id}/notes/{note}/edit`

Recibe `title` y `description`, como añadir una nota, y los pone en lugar de lo que tenía la nota. Responde `204`.

`POST /api/v1/tournaments/{id}/notes/{note}/delete`

No recibe cuerpo y responde `204`.

El `note` es la parte del id de la nota después de `manager-note/`, como lo dan [las notas listadas](get-endpoints.md#notes). Una nota que el torneo no tiene se rechaza con `EditManagerNote.NoSuchManagerNote` o `DeleteManagerNote.NoSuchManagerNote`, y una ya borrada con `ManagerNote.Deleted`.

## Las personas que tienen un papel en un torneo {#people}

`POST /api/v1/tournaments/{id}/scorers`

`POST /api/v1/tournaments/{id}/managers`

Hacen a alguien anotador o gestor. Reciben `emailAddress`, la dirección de correo electrónico de su cuenta, y responden `204`.

`POST /api/v1/tournaments/{id}/scorers/{account}/remove`

`POST /api/v1/tournaments/{id}/managers/{account}/remove`

Quitan a un anotador o a un gestor. No reciben cuerpo y responden `204`. El `account` es la parte del id de la cuenta que va después de `account/`.

## Competiciones {#competitions}

### Añadir una competición {#add-competition}

`POST /api/v1/tournaments/{id}/competitions`

Recibe `kind`, uno de `block`, `swiss`, `knockout` o `losers-knockout`, y un `name`, y luego lo que tiene su tipo:

- Un bloque recibe `bestOf` y `rounds` (cuántas veces juega cada uno contra cada uno) y puede recibir `tieBreak`.
- Un suizo recibe `bestOf`.
- Una eliminatoria recibe `places` y `rounds`, una lista con el al mejor de cuántas de cada ronda, y puede recibir `losers`, una lista de eliminatorias de perdedores que se crean con ella, cada una con un `name` y una `round`.
- Una eliminatoria de perdedores recibe `from`, la competición cuyos perdedores toma, y la `round` de la que los toma.

Un bloque, un suizo y una eliminatoria también pueden recibir cómo se juegan y se cuentan: `handicap`, `drawsAllowed`, `worldRankings` y `advantage`, cada uno `true` o `false`, y `maximumHoops`, un número, o `null` para ningún máximo. Una competición que dice `advantage` se rechaza con `Advantage.NotOffered` mientras el sitio no ofrezca Advantage Golf Croquet. Responde `201` con el `id` de la competición.

### Añadir un test {#add-test}

`POST /api/v1/tournaments/{id}/tests`

Un test es el partido entre dos equipos de un torneo por equipos. Recibe `firstTeam` y `secondTeam`, cada uno el id de un equipo después de `team/`, `starts` y `finishes`, `expectedMatches`, `bestOf`, `group` y las mismas reglas que puede recibir una competición. Responde `201` con su `id`, que es el de una competición.

### Corregir un test {#correct-test}

`POST /api/v1/tournaments/{id}/tests/{test}/correct`

Recibe todo lo que recibe añadir un test, dicho de nuevo, en lugar de lo que tenía el test. `test` es la parte de su id después de `competition/`. Los equipos de un test no se cambian una vez que tiene partidas. Responde `204`.

### Cambiar una competición {#change-competition}

`POST /api/v1/tournaments/{id}/competitions/{competition}/change`

Recibe lo que recibe añadir una competición de su tipo, incluido su `kind`, dicho de nuevo, en lugar de lo que tenía. Esto no convierte una competición en otro tipo. Responde `204`.

### Convertir una competición en otro tipo {#change-competition-kind}

`POST /api/v1/tournaments/{id}/competitions/{competition}/kind`

Recibe lo que recibe añadir una competición del nuevo tipo y la convierte en ese tipo, cosa que solo se puede hacer con una competición sin partidas. Una competición enviada con su propio tipo se rechaza con `Tournament.CompetitionAlreadyThatKind`, y una con partidas con `Tournament.CompetitionHasGames`. Responde `204`.

### Mover, archivar o restaurar una competición {#competition-actions}

`POST /api/v1/tournaments/{id}/competitions/{competition}/up`

`POST /api/v1/tournaments/{id}/competitions/{competition}/down`

`POST /api/v1/tournaments/{id}/competitions/{competition}/move?place=2`

`POST /api/v1/tournaments/{id}/competitions/{competition}/archive`

`POST /api/v1/tournaments/{id}/competitions/{competition}/restore`

La suben o la bajan un lugar en la lista del torneo, o la archivan, o la restauran. No reciben cuerpo y responden `204`. Un test también se mueve, se archiva y se restaura con estos.

`move` la pone en el lugar que dice `place`, un número entero desde 1, contando las competiciones en uso en el orden del torneo, sin las archivadas. Un lugar que no es un número entero desde 1, o tiene demasiadas cifras para leerse, se rechaza con `Request.Invalid`, y un lugar más allá del último con `Tournament.NoSuchPlace`.

## Los jugadores de una competición {#competition-players}

### Inscribir a un jugador {#enter-player}

`POST /api/v1/tournaments/{id}/competitions/{competition}/players`

Inscribe en la competición a uno de los jugadores del torneo. Recibe `player`, la parte del id del jugador del torneo que va después de `tournament-player/`. Responde `201` con `id`, que es el id del jugador en la competición y no en el torneo.

Un bye de una eliminatoria se inscribe enviando `player` como `00000000-0000-0000-0000-000000000000`.

También puede recibir `place`, un número entero desde 1: el jugador o bye se pone en ese lugar del orden de la competición, y quien estaba allí y todos los que van después pasan un lugar más atrás. Sin él, un jugador va donde lo pone su orden en el torneo y un bye va el último. Un lugar que no es un número entero desde 1 se rechaza con `Request.Invalid`, y un lugar más allá del que sigue al último inscrito con `Competition.NoSuchPlace`. Para hacer un cuadro exactamente como debe ser, inscribe a cada jugador y bye en orden, cada uno con su lugar.

### Mover, retirar, reincorporar o quitar a un jugador {#competition-player-actions}

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/up`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/down`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/move?place=3`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/withdraw`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/unwithdraw`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/remove`

Suben o bajan a un jugador un lugar, lo ponen en otro lugar, lo retiran, deshacen su retirada o lo sacan de la competición. El `player` es la parte de su id en la competición que va después de `competition-player/`. No reciben cuerpo y responden `204`.

`move` pone al jugador o bye en el lugar que dice `place`, un número entero desde 1, contando cada jugador y bye en el orden de la competición, los jugadores retirados también, tal como los listan [los jugadores de la competición](get-endpoints.md#competition-players). Un lugar que no es un número entero desde 1 se rechaza con `Request.Invalid`, y un lugar más allá del último con `Competition.NoSuchPlace`.

Todo bye de una competición tiene el mismo id, así que un bye se distingue por `order`, un número entero que se añade a la dirección como `?order=2`. Cualquier otra cosa se rechaza con `Request.Invalid`.

### Decir lo que arrastra un jugador {#carry-forward}

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/carry-forward`

Recibe las siete cuentas que un jugador puede arrastrar a la competición: `matchWins`, `matchLosses`, `gameWins`, `gameLosses`, `hoopsFor`, `hoopsAgainst` y `netSf`, cada una tal como se escribió, como texto. Las siete se dicen cada vez, y una cuenta dejada vacía no arrastra nada. Cada una es un número entero desde 0, salvo `netSf`, que puede ser menor que 0. Una cuenta que incumple una regla se rechaza con un `code` que empieza por `CarryForward.`, como `CarryForward.MatchWinsBelowZero` o `CarryForward.GameWinsNotWhole`. Responde `204`.

## Las partidas de una competición {#games}

### Añadir una partida {#add-game}

`POST /api/v1/tournaments/{id}/competitions/{competition}/games`

Recibe el `winner` y el `loser`, cada uno la parte del id de un jugador de la competición que va después de `competition-player/`, y los resultados. Los jugadores de un test no son suyos, así que en un test cada uno es el id completo de un jugador de uno de sus equipos, como `team-player/…`.

Los resultados son como los guarda la competición:

- `winnerScore` y `loserScore`, tal como se escribieron, como `26` o `26tp`.
- Para una competición que se juega como Advantage Golf Croquet, en su lugar, `winnerHoops`, `winnerTarget`, `loserHoops` y `loserTarget`: los aros que hizo cada lado y los aros a los que jugaba. Una `w` después de uno, como `"3w"`, dice que ese lado ganó donde las fracciones son iguales.

Una petición con el tipo de resultado que la competición no guarda se rechaza, con `Game.AdvantageScoreTyped` o `Game.HoopsAndTargetsNotAdvantage`. Responde `201` con el `id` de la partida.

### Corregir una partida {#correct-game}

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/correct`

Recibe los resultados como al añadir una partida y, donde cambiaron, `winner` y `loser`. Un jugador que no se envía es el que la partida ya tiene. El `game` es la parte de su id que va después de `game/`. Responde `204`.

### Mover, archivar, restaurar o retirar una partida {#game-actions}

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/up`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/down`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/archive`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/restore`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/withdraw`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/unwithdraw`

Suben o bajan el resultado de un test un lugar, archivan una partida o la restauran, la retiran (se jugó y no cuenta) o deshacen su retirada. No reciben cuerpo y responden `204`. Estos, y los dos de arriba, son lo que puede hacer un anotador.

## Los jugadores de un torneo {#tournament-players}

### Añadir un jugador {#add-tournament-player}

`POST /api/v1/tournaments/{id}/players`

Añade un jugador al torneo. Recibe `name`, y puede recibir `representing`, `handicap`, `flag` y `worldRankingName`; lo que falta o está vacío queda sin decir. Responde `201` con el `id` del jugador, que es su id entero, como lo dicen los puntos finales GET. Se rechaza un jugador sin nombre, o con el nombre de uno que ya está. Un jugador se [inscribe](#enter-player) en una competición con la parte de este `id` que va después de `tournament-player/`.

### Corregir un jugador {#correct-tournament-player}

`POST /api/v1/tournaments/{id}/players/{player}/correct`

Recibe lo que recibe añadir un jugador, dicho de nuevo, en lugar de lo que tenía el jugador, y puede recibir `worldRankingPlayerId`, el id del jugador del ranking mundial que es. `player` es la parte de su id después de `tournament-player/`. Responde `204`.

### Mover, archivar o restaurar un jugador {#tournament-player-actions}

`POST /api/v1/tournaments/{id}/players/{player}/up`

`POST /api/v1/tournaments/{id}/players/{player}/down`

`POST /api/v1/tournaments/{id}/players/{player}/move?place=2`

`POST /api/v1/tournaments/{id}/players/{player}/archive`

`POST /api/v1/tournaments/{id}/players/{player}/restore`

Suben o bajan a uno de los jugadores del torneo un lugar, o lo archivan o lo restauran. El `player` es la parte de su id que va después de `tournament-player/`. No reciben cuerpo y responden `204`.

`move` pone al jugador en el lugar que dice `place`, un número entero desde 1, contando los jugadores en uso en el orden del torneo, sin los archivados. Un lugar que no es un número entero desde 1, o tiene demasiadas cifras para leerse, se rechaza con `Request.Invalid`, y un lugar más allá del último con `Tournament.NoSuchPlace`.

## Los equipos de un torneo {#teams}

### Añadir un equipo {#add-team}

`POST /api/v1/tournaments/{id}/teams`

Recibe `name` y `shortName`, y puede recibir `flag`. Responde `201` con el `id` del equipo.

### Añadir un jugador a un equipo {#add-team-player}

`POST /api/v1/tournaments/{id}/teams/{team}/players`

Recibe `name`, y puede recibir `worldRankingName`. Responde `201` con el `id` del jugador.

### Corregir un equipo {#correct-team}

`POST /api/v1/tournaments/{id}/teams/{team}/correct`

Recibe `name` y `shortName`, y puede recibir `flag`, en lugar de lo que tenía el equipo. `team` es la parte de su id después de `team/`. Responde `204`.

### Corregir a un jugador de un equipo {#correct-team-player}

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/correct`

Recibe `name`, y puede recibir `worldRankingName` y `worldRankingPlayerId`, en lugar de lo que tenía el jugador. `player` es la parte de su id después de `team-player/`. Responde `204`.

### Mover, archivar o restaurar un equipo {#team-actions}

`POST /api/v1/tournaments/{id}/teams/{team}/up`

`POST /api/v1/tournaments/{id}/teams/{team}/down`

`POST /api/v1/tournaments/{id}/teams/{team}/archive`

`POST /api/v1/tournaments/{id}/teams/{team}/restore`

No reciben cuerpo y responden `204`.

### Mover, archivar o restaurar a un jugador de un equipo {#team-player-actions}

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/up`

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/down`

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/archive`

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/restore`

El `player` es la parte de su id que va después de `team-player/`. No reciben cuerpo y responden `204`.
