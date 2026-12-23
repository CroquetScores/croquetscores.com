# API:ets GET-slutpunkter

De här adresserna läser och ändrar ingenting; de som ändrar något finns i [POST-slutpunkterna](post-endpoints.md). Varje adress här ligger under `/api/v1` på webbplatsen, och varje svar är JSON. Det som gäller dem alla, som nycklar, kvoter, fel och hur man frågar billigt, står i [hjälpen för apputvecklare](index.md). Fält kan läggas till i vilket svar som helst utan en ny version (se [fält kan läggas till](index.md#fields-may-be-added)), så strunta i det du inte känner till.

En turnering, eller en tävling, anges i en adress med den del av dess id som står efter snedstrecket: för `tournament/4f2a…` står det `4f2a…` i adressen. Varje svar säger var det som det handlar om finns i en `href`, och var webbplatsen visar det i en `uri`, en sökväg som börjar med ett snedstreck.

## Ett års turneringar {#tournaments}

`GET /api/v1/tournaments?year=2026`

Tar:

- `year`, obligatoriskt, ett heltal som `2026`.
- `sport`, en sports kod (se [sporterna](#sports)), för att bara lista den sporten. Utan den är ett år med alla sporter en enda förfrågan.
- `changedSince`, ett ögonblick skrivet som `2026-03-01T10:00:00Z`, för att bara lista det som ändrats efter det.
- `page` och `pageSize`, där en sida är högst 100.

Det svarar med `tournaments`, var och en med:

- `id`, `name`, `starts`, `finishes`, `country`, `region` (eller `null`), `sport`
- `uri` och `href`
- `national` och `international`, om arrangören kryssade i dem
- `changedAt`, när något sist sparades om turneringen eller någon av dess tävlingar
- `etag`, gjord av det turneringen säger, så att du kan se vilka turneringar i en ändrad lista som ändrats

och `total`, `page`, `pageSize` och `next`, som är var nästa sida finns, eller `null` på den sista. Id:t är detsamma hur turneringen än byter namn eller flyttas. Listan frågas igen med den `ETag` den skickade, och besvaras med `304` där inget ändrats.

## En turnering {#tournament}

`GET /api/v1/tournaments/{id}`

Säger det listan säger om den, och:

- `competitions`: var och en med `id`, `name`, `kind` (`block`, `swiss`, `knockout` eller `test`), `uri`, `href`, `changedAt` och `etag`.
- `players`, för en turnering som spelas av spelare: var och en med `id`, `name`, `worldRankingName`, `handicap` som ett tal (eller `null`), `representing` (eller `null`), `position`, platsen i turneringens ordning, räknad bland de spelare som listas, där den första är 1, och `etag`. De listas i turneringens ordning, som är dess seedning, och inte längre efter namn.
- `teams`, för en turnering som spelas av lag, som inte har några egna spelare: var och ett med `id`, `name`, `shortName` och sina `players`, var och en med `id`, `name` och `worldRankingName`.

En nyckel som gjorts för en turnering läser den och ingen annan, och avvisas för varje annan med `ApiKey.LimitedToAnotherTournament`. Svaret blir `304` där den `ETag` eller `Last-Modified` som skickades är aktuell.

## Vad en turnering kan vara {#choices}

Tre listor säger vad en turnering kan vara på webbplatsen som frågas: dess sporter, dess format och de länder den kan spelas i. Det är vad webbplatsens eget formulär för en ny turnering erbjuder, så en turnering som skapas med en kod från en av dem godtas av [att skapa en turnering](post-endpoints.md#create-tournament). De behöver ingen nyckel. Var och en tar `language`, ett språks kod som `de`, för att namnge sina val på det språket; en kod som webbplatsen inte erbjuder nekas med `400`, och dess `code` säger vilken lista som nekade den: `Sports.LanguageNotOffered`, `Formats.LanguageNotOffered` eller `Countries.LanguageUnknown`. Utan den namnges sporterna och länderna på engelska, och formaten på det språk som webbläsaren eller webbplatsens kaka säger; ange alltså ett `language` där namnen visas. Varje svar bär ett `ETag` och besvaras med `304` där det är oförändrat.

### Sporterna {#sports}

`GET /api/v1/tournaments/sports`

Svarar med `sports`, var och en med `code` och `name`. Den `sport` en turnering säger, och den en lista kan efterfrågas för, är en av de här koderna. Croquet Scores erbjuder `ac` (Association Croquet), `gc` (Golf Croquet), `a6w` (American 6 Wicket), `rc` (Ricochet) och `gb` (Gateball); Gateball Scores erbjuder bara Gateball. En sport kan läggas till i framtiden, liksom ett fält kan (se [fält kan läggas till](index.md#fields-may-be-added)), så en app bör klara en kod den inte känner till.

### Formaten {#formats}

`GET /api/v1/tournaments/formats`

Svarar med `formats`, var och en med `code`, namnet en turnering skapas med, `name`, `teams`, om det spelas av lag, och `drawsLevelTests`, om en turnering i det lottar ett avgörande test om den inte säger att den inte gör det.

### Länderna {#countries}

`GET /api/v1/countries`

Svarar med `countries`, var och en med `code` (som `au`), `name` och `regions`, var och en med `code` och `name`. De står i ordning efter sina namn på det språk som efterfrågas. En region namnges så som den registrerades, för det mesta på sitt eget lands språk. Ett land som inte är indelat har en region, som är landet självt.

## En tävling {#competition}

`GET /api/v1/tournaments/{id}/competitions/{id}`

Säger tävlingens `name`, `kind`, `href`, `uri`, `changedAt`, och var API:et berättar om dess partier (`games`), om dess spelare (`players`), vilket ett test inte säger eftersom dess spelare är dess lags, och, för ett block och en schweizer, som är de enda som har det, om dess ställning (`standings`).

Ett block säger också `rounds`, ronderna det spelas i: hur många gånger varje två av dess spelare möts. Ingen annan sorts tävling säger det.

## En tävlings spelare {#competition-players}

`GET /api/v1/tournaments/{id}/competitions/{id}/players`

Säger tävlingen och `players`, varje spelare och bye i tävlingens ordning, som i en utslagning är dess lottning. Var och en säger sin `place`, där den första är 1, med utgångna spelare och byes medräknade; `id`, dess id i tävlingen; `bye`, om det är en bye; `tournamentPlayerId` och `name` (`null` för en bye); `withdrawn`; och `order`. Varje bye har samma id, så det är dess `order` som namnger den för [åtgärderna på en tävlings spelare](post-endpoints.md#competition-player-actions).

## Ställningen i ett block eller en schweizer {#standings}

`GET /api/v1/tournaments/{id}/competitions/{id}/standings`

Säger tävlingen, och `standings`: för varje spelare `playerId`, `name`, `withdrawn`, `played`, `won`, `netHoops`, `position` (eller `null`) och `shared`, om placeringen delas. Ett block lägger till `lost`, `gamesWon` och `netGames`, och `displayOrder`, den rad i blockets tabell som spelaren står på, där den första är 1; inget av det säger en schweizer.

## En tävlings partier {#games}

`GET /api/v1/tournaments/{id}/competitions/{id}/games`

Säger tävlingen och dess partier. Varje parti har ett `id`, en `winner` och en `loser`, `drawn`, `withdrawn` (spelat men räknas för ingenting), `round` (i en utslagning, där den första är 1, och `null` på andra håll) och `changedAt`. Varje sida säger spelarens `playerId`, deras `name` och deras `score` så som den skrevs, till exempel `26tp`. Där ett parti blev oavgjort är det bara i vilken ordning de skrevs som avgör vilken sida som kallas vinnare.

Ett test, matchen mellan två lag, säger `matches` och inte `games`: varje match med de två `players`, en från varje lag, och de `games` som spelades mellan dem.

## Vad en nyckel får göra {#permissions}

`GET /api/v1/tournaments/{id}/permissions`

Kräver en nyckel och säger vad nyckeln får göra i turneringen: `part`, som är den roll dess konto har (`manager`, `scorer` eller `neither`), `mayRead` och `mayWrite`. En app kan säga varför en skrivning skulle avvisas innan den skickar en. Svaret är till för den nyckel som frågade, så det sparas aldrig (`Cache-Control: no-store`). Frågar en app som är inloggad på webbplatsen utan nyckel säger den detsamma om det inloggade kontot; skickas också en nyckel gäller svaret nyckeln.

## Det bara en turnerings arrangörer läser {#managers-only}

Till skillnad från resten av den här sidan besvaras de här bara till turneringens arrangörer: till en nyckel vars konto arrangerar den, även en som bara skapats för att läsa, eller, utan nyckel, till en arrangör som är inloggad på webbplatsen. Alla andra, även dess resultatförare, avvisas med `Tournament.NotAManager`, en förfrågan utan nyckel från ingen inloggad med `ApiKey.Missing`, och en nyckel skapad för en annan turnering med `ApiKey.LimitedToAnotherTournament`. Ett svar är till för den som frågade, så det sparas aldrig (`Cache-Control: no-store`).

### En turnerings arrangörsanteckningar {#notes}

`GET /api/v1/tournaments/{id}/notes`

Listar anteckningarna, den senast skrivna först, var och en med `id`, `title`, `slug`, `writtenAt` och `changedAt`, och utan det den säger. En turnering som inte finns avvisas med `ManagerNotesOfTournament.NoSuchTournament`.

### En arrangörsanteckning {#note}

`GET /api/v1/tournaments/{id}/notes/{note}`

Säger anteckningens `title` och dess `description`, som utelämnas där anteckningen inte säger något. `note` är den del av anteckningens id som står efter `manager-note/`. En anteckning som turneringen inte har, eller en som tagits bort, avvisas med `ManagerNoteToEdit.NoSuchManagerNote`.

### En turnerings resultatförare {#scorers}

`GET /api/v1/tournaments/{id}/scorers`

Listar resultatförarna i den ordning de lades till, var och en med `id` och `name`. Arrangörerna är inte bland dem. En turnering som inte finns avvisas med `ScorersOfTournament.NoSuchTournament`.

### En turnerings lag {#teams}

`GET /api/v1/tournaments/{id}/teams`

Listar en lagturnerings lag i turneringens ordning, de arkiverade medräknade, vart och ett med `id`, `name`, `shortName`, `slug`, som är var dess sida ligger under turneringens, `archived`, `inATest`, om det spelar i en landskamp, eftersom ett lag som gör det inte kan arkiveras, och `flag`, var flaggan det för finns, utelämnad där det inte för någon. En turnering som inte finns avvisas med `TeamsOfTournament.NoSuchTournament`.

### Ett lags spelare {#team-players}

`GET /api/v1/tournaments/{id}/teams/{team}/players`

Listar ett lags spelare i lagets ordning, de arkiverade medräknade, var och en med `id`, `name`, `archived`, `hasPlayed`, om spelaren har spelat något parti, och `worldRankingName` och `worldRankingPlayerId` där spelaren har dem. `team` är den del av lagets id som står efter `team/`. En turnering som inte finns avvisas med `PlayersOfTeam.NoSuchTournament`.

## Det som är den frågandes eget {#callers-own}

De här besvaras för den nyckel som skickas, även en som bara skapats för att läsa, eller, utan nyckel, för den som är inloggad på webbplatsen, och för ingen annan: en förfrågan med ingetdera avvisas med `ApiKey.Missing`. Ett svar gäller den som frågade och sparas därför aldrig (`Cache-Control: no-store`).

### De turneringar den som frågar sköter {#my-tournaments}

`GET /api/v1/my/tournaments?year=2026`

Listar de turneringar under det efterfrågade året som den som frågar arrangerar eller för resultat i, den som börjar senast först, de som börjar samma dag efter namn och de arkiverade efter resten. Var och en har `id`, `name`, `starts`, `finishes`, `address`, som är där webbplatsen visar den, `archived`, `country`, `region`, utelämnad där den saknar en, `worldRankings`, `national`, `international` och `part`, som är `manager`, `scorer` eller `rankingOfficer`. Bredvid dem säger `administrator` om den som frågar är administratör. En administratör får veta varje turnering på webbplatsen, och en världsrankingansvarig varje turnering i den sport den sköter. En nyckel får veta det dess konto skulle få veta, och en nyckel för en turnering bara den. Ett år som inte är fyra siffror, eller som inte skickas, avvisas med `400` och `MyTournaments.YearUnreadable`.

`GET /api/v1/my/tournament-years`

Listar, som `years`, de år den som frågar har någon turnering i, det senaste först, vart och ett en gång.

### De namn ett formulär föreslår {#names}

`GET /api/v1/tournaments/names`

`GET /api/v1/tournaments/{id}/competition-names`

Listar, som `names`, namnen på webbplatsens turneringar och på dess tävlingar, så att ett formulär kan föreslå ett medan man skriver. Varje namn besvaras, vem som än sköter det som bär det: att matcha dem mot det som skrivs är appens sak. En nyckel för en turnering avvisas för en annans tävlingsnamn med `ApiKey.LimitedToAnotherTournament`.

## Om Advantage Golf Croquet erbjuds {#advantage}

`GET /api/v1/advantage-golf-croquet`

Svarar `offered`, `true` eller `false`: om den tillfrågade webbplatsen tar emot en tävling som spelas som Advantage Golf Croquet. En tävling som säger att den är Advantage avvisas med `Advantage.NotOffered` där det inte erbjuds. Ingen nyckel behövs, och svaret sparas aldrig, eftersom det kan ändras.

## Turneringar som bytt år {#changed-year}

`GET /api/v1/tournaments/changed-year`

Listar de turneringar som hamnat i ett annat år än det de var i, så att en app kan flytta det den sparar. Tar `changedSince`, `page` och `pageSize`. Var och en har `tournamentId`, `previousYear` och `newYear`.

## Turneringar som arkiverats {#archived}

`GET /api/v1/tournaments/archived`

Listar de turneringar som har arkiverats, så att en app kan sluta visa dem. Tar `archivedSince`, skriven som `2026-03-01T10:00:00Z`, `page` och `pageSize`. Var och en har `tournamentId` och `archivedAt`.

## Spelare i världsrankingen {#world-ranking-players}

`GET /api/v1/ac/world-ranking-players` för Association Croquet och `GET /api/v1/gc/world-ranking-players` för Golf Croquet

Listar de spelare i den sporten som världsrankingarna känner till, i ordning efter deras namn. De två efterfrågas och besvaras lika, utom där detta säger något annat. Var och en tar `changedSince`, skrivet som `2026-03-01T10:00:00Z`, `page` och `pageSize`, där en sida är högst 100. Svarar med `worldRankingPlayers`, var och en med:

- `id` och `worldRankingId`, numret rankingarna ger spelaren
- `name`, så som rankingarna namnger dem
- `country`, varifrån spelaren kommer, som webbplatsens egen kod för det, en av koderna i [länderna](#countries). En Golf Croquet-spelare har alltid ett, och två Golf Croquet-spelare kan ha samma namn i olika länder. En Association Croquet-spelare har ett när rankingarnas lista har lästs sedan det lades till, och tills dess utelämnas det
- `games`, där API:et berättar om spelarens partier (se [en spelares partier](#world-ranking-player-games))
- `archivedAt`, när spelaren arkiverades, eller `null`
- `changedAt` och `etag`, gjort av det spelaren säger

och `total`, `page`, `pageSize` och `next`, som ett års turneringar har. Listan efterfrågas igen med det `ETag` den skickade, och besvaras med `304` där inget har ändrats. En spelare som rankingarna slutar lista listas fortfarande, med `archivedAt`, så att en app som har behållit den kan få veta att den är borta. `id` är det som ska behållas: rankingarna kan ändra en spelares nummer, och `id` är det som förblir samma spelares.

Efterfrågad utan `page` för listan först namnen à jour från världsrankingarnas egen webbplats, högst en gång i timmen för varje sport. Efterfrågad med en sida med nummer, den första inräknad, säger den bara vad webbplatsen har behållit, så att en app som följer sidorna inte får rankingarnas webbplats läst för var och en av dem. Där rankingarnas webbplats inte kan läsas är namnen de från förra gången de uppdaterades.

En förfrågan som nekas, nekas med en `code` som för Association Croquet börjar med `WorldRankingPlayers.`, som `WorldRankingPlayers.PageNotWhole`, och för Golf Croquet med `GolfCroquetWorldRankingPlayers.`, och ett `field`.

## En spelares partier i världsrankingen {#world-ranking-player-games}

`GET /api/v1/ac/world-ranking-players/{id}/games` och `GET /api/v1/gc/world-ranking-players/{id}/games`

`id` är den del av spelarens `id` som står efter snedstrecket, så som `games` i listan ovan ger det. Listar de partier i den sporten som spelaren har spelat, vare sig i ett block, ett schweiziskt system, en utslagning eller ett test, och vare sig de spelade för sig själva eller för ett lag. Tar `changedSince`, `page` och `pageSize` som listan över spelare, och svarar med `games`, i den ordning de lades till, var och en från spelarens sida:

- `id`, `tournamentId` och `competitionId`
- `won`, om spelaren vann, vilket är `false` vid oavgjort, och `drawn`
- `score`, spelarens, och `opponentScore`, båda så som de skrevs, till exempel `26tp`
- `opponentName`, så som rankingarna namnger dem där motståndaren är en spelare i världsrankingen och annars så som turneringen för dem, och `opponentId`, motståndarens `id` i listan ovan, eller `null` där de inte är en
- `archived` och `withdrawn`: ett parti i en arkiverad tävling eller turnering, eller ett arkiverat eller återkallat parti, listas och säger det, så att en app som har behållit det kan sluta räkna det
- `addedAt`, eller `null` för ett parti som lades till innan webbplatsen noterade när, och `changedAt`
- `etag`

och `total`, `page`, `pageSize` och `next`. Ett parti är spelarens när spelaren är en av turneringens spelare i den sporten. Webbplatsen tar reda på vilken spelare i världsrankingen en turneringsspelare är med hjälp av det namn rankingarna känner dem under. Där rankingarna ger det namnet åt två spelare, som Golf Croquet-listan gör för spelare i olika länder, skiljer den dem åt efter vem turneringsspelaren representerar, där det är ett av deras länder, och annars efter landet där turneringen spelas. En turneringsspelare som detta inte skiljer åt tillhör ingen, och det gör inte heller deras partier, och en motståndare som det inte skiljer åt namnges utan `opponentId`.

En spelare som webbplatsen inte känner till nekas med `404` och `WorldRankingPlayers.NotFound`, eller `GolfCroquetWorldRankingPlayers.NotFound` för Golf Croquet, vilket inte är detsamma som en spelare utan partier, som har en tom lista. En förfrågan som nekas på grund av sin sida nekas med en `code` som börjar med `WorldRankingPlayerGames.`, eller `GolfCroquetWorldRankingPlayerGames.` för Golf Croquet, och ett `field`.
