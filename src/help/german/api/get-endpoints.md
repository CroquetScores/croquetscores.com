# Die GET-Endpunkte der API

Diese Adressen lesen und ändern nichts; die, die etwas ändern, stehen in den [POST-Endpunkten](post-endpoints.md). Jede Adresse hier liegt unter `/api/v1` der Website, und jede Antwort ist JSON. Was für alle gilt, wie Schlüssel, Kontingente, Fehler und sparsames Fragen, steht in der [Hilfe für App-Entwickler](index.md). Jeder Antwort können Felder ohne neue Version hinzugefügt werden (siehe [Felder können hinzukommen](index.md#fields-may-be-added)), ignorieren Sie also, was Sie nicht kennen.

Ein Turnier oder ein Wettbewerb wird in einer Adresse mit dem Teil seiner Id benannt, der nach dem Schrägstrich steht: Für `tournament/4f2a…` steht in der Adresse `4f2a…`. Jede Antwort sagt in einem `href`, wo das zu finden ist, wovon sie erzählt, und in einer `uri`, wo die Website es zeigt, als Pfad, der mit einem Schrägstrich beginnt.

## Die Turniere eines Jahres {#tournaments}

`GET /api/v1/tournaments?year=2026`

Nimmt an:

- `year`, erforderlich, eine ganze Zahl wie `2026`.
- `sport`, der Code einer Sportart (siehe [die Sportarten](#sports)), um nur diese aufzulisten. Ohne ihn ist ein Jahr aller Sportarten eine einzige Anfrage.
- `changedSince`, ein Zeitpunkt, geschrieben als `2026-03-01T10:00:00Z`, um nur aufzulisten, was sich seither geändert hat.
- `page` und `pageSize`, wobei eine Seite höchstens 100 Einträge hat.

Sie antwortet mit `tournaments`, jedes mit:

- `id`, `name`, `starts`, `finishes`, `country`, `region` (oder `null`), `sport`
- `uri` und `href`
- `national` und `international`, ob die Veranstalterin oder der Veranstalter sie angekreuzt hat
- `changedAt`, wann zuletzt etwas über das Turnier oder einen seiner Wettbewerbe gespeichert wurde
- `etag`, gebildet aus dem, was das Turnier sagt, damit Sie erkennen können, welche Turniere einer geänderten Liste sich geändert haben

und `total`, `page`, `pageSize` und `next`, das sagt, wo die nächste Seite ist, oder `null` bei der letzten. Die Id bleibt gleich, wie auch immer das Turnier umbenannt oder verschoben wird. Die Liste wird erneut mit dem `ETag` erfragt, das sie gesendet hat, und mit `304` beantwortet, wo sich nichts geändert hat.

## Ein Turnier {#tournament}

`GET /api/v1/tournaments/{id}`

Sagt, was die Liste darüber sagt, und:

- `competitions`: jeder mit `id`, `name`, `kind` (`block`, `swiss`, `knockout` oder `test`), `uri`, `href`, `changedAt` und `etag`.
- `players`, bei einem Turnier, das von Einzelspielern gespielt wird: jeder mit `id`, `name`, `worldRankingName`, `handicap` als Zahl (oder `null`), `representing` (oder `null`), `position`, sein Platz in der Reihenfolge des Turniers, gezählt unter den aufgeführten Spielern, der erste ist 1, und `etag`. Sie werden in der Reihenfolge des Turniers aufgeführt, die seine Setzliste ist, und nicht mehr nach Namen.
- `teams`, bei einem Turnier, das von Mannschaften gespielt wird und keine eigenen Spieler hat: jede mit `id`, `name`, `shortName` und ihren `players`, jeder mit `id`, `name` und `worldRankingName`.

Ein Schlüssel, der für ein Turnier erstellt wurde, liest dieses und kein anderes und wird für jedes andere mit `ApiKey.LimitedToAnotherTournament` abgewiesen. Die Antwort ist `304`, wo das gesendete `ETag` oder `Last-Modified` aktuell ist.

## Was ein Turnier sein kann {#choices}

Drei Listen sagen, was ein Turnier auf der gefragten Website sein kann: ihre Sportarten, ihre Formate und die Länder, in denen es stattfinden kann. Es sind die Angebote des Formulars der Website für ein neues Turnier, ein Turnier, das mit einem Code aus einer von ihnen angelegt wird, wird also von [Ein Turnier anlegen](post-endpoints.md#create-tournament) angenommen. Sie brauchen keinen Schlüssel. Jede nimmt `language`, den Tag einer Sprache wie `de`, um ihre Auswahl in dieser Sprache zu benennen; ein Tag, den die Website nicht anbietet, wird mit `400` abgewiesen, und sein `code` sagt, welche Liste ihn abgewiesen hat: `Sports.LanguageNotOffered`, `Formats.LanguageNotOffered` oder `Countries.LanguageUnknown`. Ohne ihn werden die Sportarten und die Länder auf Englisch benannt und die Formate in der Sprache, die der Browser oder das Cookie der Website nennt; geben Sie also eine `language` an, wo die Namen angezeigt werden. Jede Antwort trägt ein `ETag` und wird mit `304` beantwortet, wo sie unverändert ist.

### Die Sportarten {#sports}

`GET /api/v1/tournaments/sports`

Antwortet mit `sports`, jede mit `code` und `name`. Die `sport`, die ein Turnier nennt und für die eine Liste erfragt werden kann, ist einer dieser Codes. Croquet Scores bietet `ac` (Association Croquet), `gc` (Golf Croquet), `a6w` (American 6 Wicket), `rc` (Ricochet) und `gb` (Gateball); Gateball Scores bietet nur Gateball. Eine Sportart kann in Zukunft hinzukommen, wie ein Feld (siehe [Felder können hinzukommen](index.md#fields-may-be-added)), eine App sollte also mit einem Code zurechtkommen, den sie nicht kennt.

### Die Formate {#formats}

`GET /api/v1/tournaments/formats`

Antwortet mit `formats`, jedes mit `code`, dem Namen, unter dem ein Turnier angelegt wird, `name`, `teams`, ob es von Mannschaften gespielt wird, und `drawsLevelTests`, ob ein Turnier in diesem Format einen Gleichstandstest auslost, wenn es nicht sagt, dass es das nicht tut.

### Die Länder {#countries}

`GET /api/v1/countries`

Antwortet mit `countries`, jedes mit `code` (wie `au`), `name` und `regions`, jede mit `code` und `name`. Sie stehen in der Reihenfolge ihrer Namen in der gefragten Sprache. Eine Region wird so benannt, wie sie erfasst wurde, meist in der Sprache ihres eigenen Landes. Ein Land, das nicht unterteilt ist, hat eine Region, nämlich sich selbst.

## Ein Wettbewerb {#competition}

`GET /api/v1/tournaments/{id}/competitions/{id}`

Sagt `name`, `kind`, `href`, `uri` und `changedAt` des Wettbewerbs und wo die API von seinen Spielen erzählt (`games`), von seinen Spielern (`players`), was ein Test nicht sagt, da seine Spieler die seiner Teams sind, und, bei einem Block und einem Schweizer System, die als einzige sie haben, von seinem Stand (`standings`).

Ein Block sagt auch `rounds`, die Runden, in denen er gespielt wird: wie oft je zwei seiner Spieler aufeinandertreffen. Keine andere Art von Wettbewerb sagt es.

## Die Spieler eines Wettbewerbs {#competition-players}

`GET /api/v1/tournaments/{id}/competitions/{id}/players`

Sagt den Wettbewerb und `players`, jeden Spieler und jedes Freilos in der Reihenfolge des Wettbewerbs, die bei einem K.-o.-Turnier seine Auslosung ist. Jeder sagt seinen `place`, wobei der erste 1 ist und zurückgezogene Spieler und Freilose mitzählen; `id`, seine ID im Wettbewerb; `bye`, ob er ein Freilos ist; `tournamentPlayerId` und `name` (`null` bei einem Freilos); `withdrawn`; und `order`. Jedes Freilos hat dieselbe ID, daher benennt es seine `order` für die [Aktionen an den Spielern eines Wettbewerbs](post-endpoints.md#competition-player-actions).

## Der Stand eines Blocks oder eines Schweizer Systems {#standings}

`GET /api/v1/tournaments/{id}/competitions/{id}/standings`

Sagt den Wettbewerb und `standings`: für jeden Spieler `playerId`, `name`, `withdrawn`, `played`, `won`, `netHoops`, `position` (oder `null`) und `shared`, ob der Platz geteilt wird. Ein Block fügt `lost`, `gamesWon` und `netGames` hinzu, und `displayOrder`, die Zeile der Tabelle des Blocks, in der der Spieler steht, die erste ist 1; nichts davon sagt ein Schweizer System.

## Die Spiele eines Wettbewerbs {#games}

`GET /api/v1/tournaments/{id}/competitions/{id}/games`

Sagt den Wettbewerb und seine Spiele. Jedes Spiel hat eine `id`, einen `winner` und einen `loser`, `drawn`, `withdrawn` (gespielt, aber ohne Wertung), `round` (bei einem K.-o.-System, wo die erste 1 ist, und sonst `null`) und `changedAt`. Jede Seite sagt die `playerId` des Spielers, seinen `name` und sein `score`, wie es eingegeben wurde, etwa `26tp`. Wo ein Spiel unentschieden endete, entscheidet nur die Reihenfolge der Eingabe, welche Seite der Gewinner heißt.

Ein Test, das Match zwischen zwei Mannschaften, sagt `matches` und nicht `games`: jedes Match mit den zwei `players`, einem aus jeder Mannschaft, und den `games` zwischen ihnen.

## Was ein Schlüssel darf {#permissions}

`GET /api/v1/tournaments/{id}/permissions`

Braucht einen Schlüssel und sagt, was dieser Schlüssel im Turnier darf: `part`, die Rolle seines Kontos (`manager`, `scorer` oder `neither`), `mayRead` und `mayWrite`. Eine App kann so sagen, warum ein Schreibzugriff abgewiesen würde, bevor sie einen sendet. Die Antwort gilt für den Schlüssel, der gefragt hat, und wird deshalb nie aufbewahrt (`Cache-Control: no-store`). Fragt eine auf der Website angemeldete App ohne Schlüssel, sagt sie dasselbe über das angemeldete Konto; wird zusätzlich ein Schlüssel gesendet, gilt die Antwort dem Schlüssel.

## Was nur die Verantwortlichen eines Turniers lesen {#managers-only}

Anders als der Rest dieser Seite werden diese nur den Verantwortlichen des Turniers beantwortet: einem Schlüssel, dessen Konto das Turnier leitet, auch einem, der nur zum Lesen angelegt wurde, oder, ohne Schlüssel, einem auf der Website angemeldeten Verantwortlichen. Alle anderen, auch seine Ergebniserfasser, werden mit `Tournament.NotAManager` abgelehnt, eine Anfrage ohne Schlüssel, bei der niemand angemeldet ist, mit `ApiKey.Missing`, und ein Schlüssel für ein anderes Turnier mit `ApiKey.LimitedToAnotherTournament`. Eine Antwort gilt dem, der gefragt hat, und wird deshalb nie aufbewahrt (`Cache-Control: no-store`).

### Die Notizen für Verantwortliche eines Turniers {#notes}

`GET /api/v1/tournaments/{id}/notes`

Listet die Notizen, die zuletzt geschriebene zuerst, jede mit `id`, `title`, `slug`, `writtenAt` und `changedAt`, aber ohne ihren Text. Ein Turnier, das es nicht gibt, wird mit `ManagerNotesOfTournament.NoSuchTournament` abgelehnt.

### Eine Notiz für Verantwortliche {#note}

`GET /api/v1/tournaments/{id}/notes/{note}`

Nennt den `title` der Notiz und ihre `description`, die wegfällt, wo die Notiz nichts sagt. `note` ist der Teil der Id der Notiz nach `manager-note/`. Eine Notiz, die das Turnier nicht hat, oder eine gelöschte wird mit `ManagerNoteToEdit.NoSuchManagerNote` abgelehnt.

### Die Ergebniserfasser eines Turniers {#scorers}

`GET /api/v1/tournaments/{id}/scorers`

Listet die Ergebniserfasser in der Reihenfolge, in der sie eingetragen wurden, jeden mit `id` und `name`. Die Verantwortlichen sind nicht darunter. Ein Turnier, das es nicht gibt, wird mit `ScorersOfTournament.NoSuchTournament` abgelehnt.

### Die Teams eines Turniers {#teams}

`GET /api/v1/tournaments/{id}/teams`

Listet die Teams eines Teamturniers in der Reihenfolge des Turniers, die archivierten eingeschlossen, jedes mit `id`, `name`, `shortName`, `slug`, also wo seine Seite unter der des Turniers liegt, `archived`, `inATest`, ob es in einem Test spielt, da ein solches nicht archiviert werden kann, und `flag`, wo die Flagge liegt, die es führt, weggelassen, wo es keine führt. Ein Turnier, das es nicht gibt, wird mit `TeamsOfTournament.NoSuchTournament` abgelehnt.

### Die Spieler eines Teams {#team-players}

`GET /api/v1/tournaments/{id}/teams/{team}/players`

Listet die Spieler eines Teams in der Reihenfolge des Teams, die archivierten eingeschlossen, jeden mit `id`, `name`, `archived`, `hasPlayed`, ob er ein Spiel gespielt hat, und `worldRankingName` und `worldRankingPlayerId`, wo er sie hat. `team` ist der Teil der Team-ID nach `team/`. Ein Turnier, das es nicht gibt, wird mit `PlayersOfTeam.NoSuchTournament` abgelehnt.

## Was dem Aufrufer selbst gehört {#callers-own}

Diese werden für den gesendeten Schlüssel beantwortet, auch einen, der nur zum Lesen angelegt wurde, oder, ohne Schlüssel, für die auf der Website angemeldete Person, und für niemanden sonst: Eine Anfrage mit keinem von beiden wird mit `ApiKey.Missing` abgelehnt. Eine Antwort gilt dem, der gefragt hat, und wird daher nie aufbewahrt (`Cache-Control: no-store`).

### Die Turniere, die ein Aufrufer betreut {#my-tournaments}

`GET /api/v1/my/tournaments?year=2026`

Listet die Turniere des gefragten Jahres, die der Aufrufer leitet oder deren Ergebnisse er erfasst, das zuletzt beginnende zuerst, die am selben Tag beginnenden nach Namen und die archivierten nach den übrigen. Jedes hat `id`, `name`, `starts`, `finishes`, `address`, also wo die Website es zeigt, `archived`, `country`, `region`, weggelassen, wo es keine hat, `worldRankings`, `national`, `international` und `part`, also `manager`, `scorer` oder `rankingOfficer`. Daneben sagt `administrator`, ob der Aufrufer Administrator ist. Einem Administrator wird jedes Turnier der Website genannt, einem Weltranglistenbeauftragten jedes Turnier der Sportart, die er betreut. Einem Schlüssel wird gesagt, was seinem Konto gesagt würde, und einem Schlüssel für ein Turnier nur dieses eine. Ein Jahr, das nicht aus vier Ziffern besteht oder nicht gesendet wird, wird mit `400` und `MyTournaments.YearUnreadable` abgelehnt.

`GET /api/v1/my/tournament-years`

Listet als `years` die Jahre, in denen der Aufrufer ein Turnier hat, das neueste zuerst, jedes einmal.

### Die Namen, die ein Formular vorschlägt {#names}

`GET /api/v1/tournaments/names`

`GET /api/v1/tournaments/{id}/competition-names`

Listen als `names` die Namen der Turniere der Website und ihrer Wettbewerbe, damit ein Formular beim Tippen einen vorschlagen kann. Jeder Name wird genannt, wer auch immer betreut, was ihn trägt: Sie mit dem Getippten abzugleichen ist Sache der App. Ein Schlüssel für ein Turnier wird für die Wettbewerbsnamen eines anderen mit `ApiKey.LimitedToAnotherTournament` abgelehnt.

## Ob Advantage Golf Croquet angeboten wird {#advantage}

`GET /api/v1/advantage-golf-croquet`

Antwortet `offered`, `true` oder `false`: ob die gefragte Website einen als Advantage Golf Croquet gespielten Wettbewerb annimmt. Ein Wettbewerb, der sagt, er sei Advantage, wird mit `Advantage.NotOffered` abgelehnt, wo es nicht angeboten wird. Dafür ist kein Schlüssel nötig, und die Antwort wird nie aufbewahrt, da sie sich ändern kann.

## Turniere, die das Jahr gewechselt haben {#changed-year}

`GET /api/v1/tournaments/changed-year`

Listet die Turniere auf, die in ein anderes Jahr gekommen sind als das, in dem sie waren, damit eine App verschieben kann, was sie aufbewahrt. Nimmt `changedSince`, `page` und `pageSize` an. Jedes hat `tournamentId`, `previousYear` und `newYear`.

## Turniere, die archiviert wurden {#archived}

`GET /api/v1/tournaments/archived`

Listet die Turniere auf, die archiviert wurden, damit eine App aufhören kann, sie zu zeigen. Nimmt `archivedSince`, geschrieben als `2026-03-01T10:00:00Z`, `page` und `pageSize` an. Jedes hat `tournamentId` und `archivedAt`.

## Weltranglistenspieler {#world-ranking-players}

`GET /api/v1/ac/world-ranking-players` für Association Croquet und `GET /api/v1/gc/world-ranking-players` für Golf Croquet

Listet die Spieler dieser Sportart auf, die die Weltranglisten kennen, in der Reihenfolge ihrer Namen. Beide werden gleich erfragt und beantwortet, außer wo hier etwas anderes steht. Jede nimmt `changedSince`, geschrieben als `2026-03-01T10:00:00Z`, `page` und `pageSize`, wobei eine Seite höchstens 100 hat. Antwortet mit `worldRankingPlayers`, jeder mit:

- `id` und `worldRankingId`, der Nummer, die die Ranglisten dem Spieler geben
- `name`, wie die Ranglisten ihn nennen
- `country`, woher der Spieler kommt, als der eigene Code der Website dafür, einer der Codes in [den Ländern](#countries). Ein Golf-Croquet-Spieler hat immer einen, und zwei Golf-Croquet-Spieler können in verschiedenen Ländern denselben Namen haben. Ein Association-Croquet-Spieler hat einen, sobald die Liste der Ranglisten seit seiner Einführung gelesen wurde, und bis dahin fehlt er
- `games`, wo die API von den Spielen des Spielers erzählt (siehe [die Spiele eines Spielers](#world-ranking-player-games))
- `archivedAt`, wann der Spieler archiviert wurde, oder `null`
- `changedAt` und `etag`, gebildet aus dem, was der Spieler sagt

und `total`, `page`, `pageSize` und `next`, wie bei den Turnieren eines Jahres. Die Liste wird mit dem `ETag` erneut erfragt, das sie gesendet hat, und mit `304` beantwortet, wo sich nichts geändert hat. Ein Spieler, den die Ranglisten nicht mehr führen, wird weiterhin aufgeführt, mit `archivedAt`, damit eine App, die ihn behalten hat, erfahren kann, dass er weg ist. Die `id` ist das, was zu behalten ist: Die Ranglisten können die Nummer eines Spielers ändern, und die `id` bleibt die desselben Spielers.

Ohne `page` erfragt, bringt die Liste zuerst die Namen von der eigenen Website der Weltranglisten auf den neuesten Stand, höchstens einmal pro Stunde für jede Sportart. Mit einer Seitennummer erfragt, auch der ersten, sagt sie nur, was die Website behalten hat, sodass eine App, die den Seiten folgt, die Website der Ranglisten nicht für jede davon lesen lässt. Wo die Website der Ranglisten nicht gelesen werden kann, sind es die Namen vom letzten Mal, als sie aktualisiert wurden.

Eine abgewiesene Anfrage wird mit einem `code` abgewiesen, der bei Association Croquet mit `WorldRankingPlayers.` beginnt, wie `WorldRankingPlayers.PageNotWhole`, und bei Golf Croquet mit `GolfCroquetWorldRankingPlayers.`, und mit einem `field`.

## Die Spiele eines Weltranglistenspielers {#world-ranking-player-games}

`GET /api/v1/ac/world-ranking-players/{id}/games` und `GET /api/v1/gc/world-ranking-players/{id}/games`

Die `id` ist der Teil der `id` des Spielers nach dem Schrägstrich, wie ihn `games` in der obigen Liste nennt. Listet die Spiele dieser Sportart, die der Spieler gespielt hat, ob in einem Block, einem Schweizer System, einem K.-o.-System oder einem Test, und ob er für sich selbst oder für ein Team spielte. Nimmt `changedSince`, `page` und `pageSize` wie die Liste der Spieler und antwortet mit `games`, in der Reihenfolge, in der sie hinzugefügt wurden, jedes aus der Sicht des Spielers:

- `id`, `tournamentId` und `competitionId`
- `won`, ob der Spieler gewonnen hat, was bei einem Unentschieden `false` ist, und `drawn`
- `score`, die des Spielers, und `opponentScore`, beide wie getippt, etwa `26tp`
- `opponentName`, wie die Ranglisten ihn nennen, wo der Gegner ein Weltranglistenspieler ist, und sonst so, wie das Turnier ihn führt, und `opponentId`, die `id` des Gegners in der obigen Liste, oder `null`, wo er keiner ist
- `archived` und `withdrawn`: Ein Spiel eines archivierten Wettbewerbs oder Turniers oder ein archiviertes oder zurückgezogenes Spiel wird aufgeführt und sagt es, damit eine App, die es behalten hat, aufhören kann, es zu zählen
- `addedAt`, oder `null` bei einem Spiel, das hinzugefügt wurde, bevor die Website festhielt, wann, und `changedAt`
- `etag`

und `total`, `page`, `pageSize` und `next`. Ein Spiel gehört dem Spieler, wenn er ein Spieler eines Turniers dieser Sportart ist. Die Website findet anhand des Namens, unter dem die Ranglisten ihn kennen, heraus, welcher Weltranglistenspieler ein Turnierspieler ist. Wo die Ranglisten diesen Namen zwei Spielern geben, wie es die Golf-Croquet-Liste für Spieler in verschiedenen Ländern tut, unterscheidet sie diese danach, wen der Turnierspieler vertritt, wo das eines ihrer Länder ist, und andernfalls nach dem Land, in dem das Turnier gespielt wird. Ein Turnierspieler, den diese nicht unterscheiden, gehört niemandem, und seine Spiele auch nicht, und ein Gegner, den sie nicht unterscheiden, wird ohne `opponentId` genannt.

Ein Spieler, den die Website nicht kennt, wird mit `404` und `WorldRankingPlayers.NotFound` abgewiesen, bei Golf Croquet mit `GolfCroquetWorldRankingPlayers.NotFound`, was nicht dasselbe ist wie ein Spieler ohne Spiele, der eine leere Liste hat. Eine Anfrage, die wegen ihrer Seite abgewiesen wird, wird mit einem `code` abgewiesen, der mit `WorldRankingPlayerGames.` beginnt, bei Golf Croquet mit `GolfCroquetWorldRankingPlayerGames.`, und mit einem `field`.
