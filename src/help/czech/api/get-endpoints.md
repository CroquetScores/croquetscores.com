# Koncové body API pro GET

Tyto adresy čtou a nic nemění; ty, které něco mění, jsou v [koncových bodech pro POST](post-endpoints.md). Každá adresa zde je pod `/api/v1` na webu a každá odpověď je JSON. Co platí pro všechny, jako klíče, limity, chyby a levné dotazování, je v [nápovědě pro vývojáře aplikací](index.md). Do kterékoli odpovědi mohou přibýt pole bez nové verze (viz [pole mohou přibýt](index.md#fields-may-be-added)), takže ignorujte, co neznáte.

Turnaj nebo soutěž se v adrese pojmenuje částí svého id za lomítkem: u `tournament/4f2a…` je v adrese `4f2a…`. Každá odpověď říká v `href`, kde najdete to, o čem vypráví, a v `uri`, kde to ukazuje web, jako cestu začínající lomítkem.

## Turnaje jednoho roku {#tournaments}

`GET /api/v1/tournaments?year=2026`

Přijímá:

- `year`, povinný, celé číslo jako `2026`.
- `sport`, kód sportu (viz [sporty](#sports)), aby se vypsal jen tento sport. Bez něj je rok všech sportů jediný požadavek.
- `changedSince`, okamžik zapsaný jako `2026-03-01T10:00:00Z`, aby se vypsalo jen to, co se od té doby změnilo.
- `page` a `pageSize`, kde stránka má nejvýše 100 položek.

Odpovídá polem `tournaments`, u každého turnaje:

- `id`, `name`, `starts`, `finishes`, `country`, `region` (nebo `null`), `sport`
- `uri` a `href`
- `national` a `international`, zda je organizátor zaškrtl
- `changedAt`, kdy se naposledy uložilo cokoli o turnaji nebo o některé jeho soutěži
- `etag`, vytvořený z toho, co turnaj říká, abyste poznali, které turnaje změněného seznamu se změnily

a dále `total`, `page`, `pageSize` a `next`, což je adresa další stránky, nebo `null` u poslední. Id zůstává stejné, ať se turnaj přejmenuje nebo přesune jakkoli. Seznam se dotazuje znovu s `ETag`, který poslal, a odpovídá se `304`, pokud se nic nezměnilo.

## Jeden turnaj {#tournament}

`GET /api/v1/tournaments/{id}`

Říká to, co seznam, a navíc:

- `competitions`: u každé `id`, `name`, `kind` (`block`, `swiss`, `knockout` nebo `test`), `uri`, `href`, `changedAt` a `etag`.
- `players`, u turnaje hraného jednotlivci: u každého `id`, `name`, `worldRankingName`, `handicap` jako číslo (nebo `null`), `representing` (nebo `null`), `position`, jeho místo v pořadí turnaje počítané mezi uvedenými hráči, první je 1, a `etag`. Hráči jsou uvedeni v pořadí turnaje, které je jeho nasazením, a už ne podle jména.
- `teams`, u turnaje hraného družstvy, který nemá vlastní hráče: u každého `id`, `name`, `shortName` a jeho `players`, u každého `id`, `name` a `worldRankingName`.

Klíč vytvořený pro jeden turnaj čte tento turnaj a žádný jiný, a pro jakýkoli jiný je odmítnut s `ApiKey.LimitedToAnotherTournament`. Odpověď je `304`, pokud je `ETag` nebo `Last-Modified`, které se poslaly, stále aktuální.

## Čím může turnaj být {#choices}

Tři seznamy říkají, čím může turnaj být na dotazovaném webu: jeho sporty, jeho formáty a země, ve kterých se může konat. Je to to, co nabízí vlastní formulář webu pro nový turnaj, takže turnaj vytvořený s kódem z některého z nich [Vytvoření turnaje](post-endpoints.md#create-tournament) přijme. Klíč nepotřebují. Každý přijímá `language`, značku jazyka, například `de`, aby své volby pojmenoval v tomto jazyce; značka, kterou web nenabízí, se odmítne s `400` a její `code` říká, který seznam ji odmítl: `Sports.LanguageNotOffered`, `Formats.LanguageNotOffered` nebo `Countries.LanguageUnknown`. Bez ní se sporty a země pojmenují anglicky a formáty v jazyce, který říká prohlížeč nebo cookie webu, takže uveďte `language` tam, kde se názvy zobrazují. Každá odpověď nese `ETag` a odpovídá se `304`, kde je beze změny.

### Sporty {#sports}

`GET /api/v1/tournaments/sports`

Odpovídá polem `sports`, u každého sportu `code` a `name`. `sport`, který turnaj uvádí a pro který lze seznam žádat, je jeden z těchto kódů. Croquet Scores nabízí `ac` (Association Croquet), `gc` (Golf Croquet), `a6w` (American 6 Wicket), `rc` (Ricochet) a `gb` (Gateball); Gateball Scores nabízí jen Gateball. Sport může v budoucnu přibýt, stejně jako pole (viz [pole mohou přibýt](index.md#fields-may-be-added)), takže by aplikace měla zvládnout kód, který nezná.

### Formáty {#formats}

`GET /api/v1/tournaments/formats`

Odpovídá polem `formats`, u každého formátu `code`, což je název, pod kterým se turnaj vytváří, `name`, `teams`, zda se hraje v týmech, a `drawsLevelTests`, zda turnaj v něm losuje rozhodující test, pokud neřekne, že ne.

### Země {#countries}

`GET /api/v1/countries`

Odpovídá polem `countries`, u každé země `code` (například `au`), `name` a `regions`, u každého regionu `code` a `name`. Jsou seřazeny podle svých názvů v dotazovaném jazyce. Region se pojmenuje tak, jak byl zaznamenán, většinou v jazyce vlastní země. Země, která není rozdělena, má jeden region, a tím je ona sama.

## Jedna soutěž {#competition}

`GET /api/v1/tournaments/{id}/competitions/{id}`

Říká `name`, `kind`, `href`, `uri` a `changedAt` soutěže a kde API vypráví o jejích hrách (`games`), o jejích hráčích (`players`), což test neříká, protože jeho hráči jsou hráči jeho týmů, a u bloku a švýcarského systému, které jako jediné je mají, o jejím pořadí (`standings`).

Blok říká také `rounds`, kola, ve kterých se hraje: kolikrát se každí dva jeho hráči utkají. Žádný jiný druh soutěže to neříká.

## Hráči soutěže {#competition-players}

`GET /api/v1/tournaments/{id}/competitions/{id}/players`

Říká soutěž a `players`, každého hráče a bye v pořadí soutěže, které je u pavouka jeho rozlosováním. Každý říká své `place`, kde první je 1, počítaje odstoupivší hráče i bye; `id`, své id v soutěži; `bye`, zda jde o bye; `tournamentPlayerId` a `name` (`null` u bye); `withdrawn`; a `order`. Každý bye má stejné id, takže ho pro [akce s hráči soutěže](post-endpoints.md#competition-player-actions) určuje jeho `order`.

## Pořadí bloku nebo švýcarského systému {#standings}

`GET /api/v1/tournaments/{id}/competitions/{id}/standings`

Říká soutěž a `standings`: u každého hráče `playerId`, `name`, `withdrawn`, `played`, `won`, `netHoops`, `position` (nebo `null`) a `shared`, zda se pozice dělí. Blok přidává `lost`, `gamesWon` a `netGames` a také `displayOrder`, řádek tabulky bloku, ve kterém hráč je, přičemž první je 1; nic z toho švýcarský systém neříká.

## Hry soutěže {#games}

`GET /api/v1/tournaments/{id}/competitions/{id}/games`

Říká soutěž a její hry. Každá hra má `id`, `winner` a `loser`, `drawn`, `withdrawn` (odehraná, ale nic se nepočítá), `round` (u pavouka, kde první je 1, jinde `null`) a `changedAt`. Každá strana říká `playerId` hráče, jeho `name` a jeho `score` tak, jak byl zapsán, například `26tp`. Kde hra skončila remízou, o tom, která strana se jmenuje vítěz, rozhoduje jen pořadí, v jakém byly zapsány.

Test, zápas dvou družstev, říká `matches` a ne `games`: každý zápas s dvěma `players`, po jednom z každého družstva, a `games` mezi nimi.

## Co smí klíč {#permissions}

`GET /api/v1/tournaments/{id}/permissions`

Vyžaduje klíč a říká, co tento klíč smí v turnaji: `part`, což je role jeho účtu (`manager`, `scorer` nebo `neither`), `mayRead` a `mayWrite`. Aplikace tak může říct, proč by byl zápis odmítnut, dříve než nějaký pošle. Odpověď je určena klíči, který se ptal, a proto se nikdy neukládá (`Cache-Control: no-store`). Když se bez klíče ptá aplikace přihlášená na webu, říká totéž o přihlášeném účtu; pokud je poslán i klíč, odpověď platí pro klíč.

## Co čtou jen organizátoři turnaje {#managers-only}

Na rozdíl od zbytku této stránky se tyto odpovídají jen organizátorům turnaje: klíči, jehož účet turnaj řídí, i takovému, který byl vytvořen jen ke čtení, nebo bez klíče organizátorovi přihlášenému na webu. Kdokoli jiný, i zapisovatelé turnaje, je odmítnut s `Tournament.NotAManager`, požadavek bez klíče, u kterého nikdo není přihlášen, s `ApiKey.Missing` a klíč vytvořený pro jiný turnaj s `ApiKey.LimitedToAnotherTournament`. Odpověď je určena tomu, kdo se ptal, a proto se nikdy neukládá (`Cache-Control: no-store`).

### Poznámky organizátora k turnaji {#notes}

`GET /api/v1/tournaments/{id}/notes`

Vypíše poznámky, naposledy napsanou jako první, každou s `id`, `title`, `slug`, `writtenAt` a `changedAt`, ale bez jejího textu. Turnaj, který neexistuje, je odmítnut s `ManagerNotesOfTournament.NoSuchTournament`.

### Jedna poznámka organizátora {#note}

`GET /api/v1/tournaments/{id}/notes/{note}`

Uvádí `title` poznámky a její `description`, který chybí, pokud poznámka nic neříká. `note` je část id poznámky za `manager-note/`. Poznámka, kterou turnaj nemá, nebo smazaná poznámka je odmítnuta s `ManagerNoteToEdit.NoSuchManagerNote`.

### Zapisovatelé turnaje {#scorers}

`GET /api/v1/tournaments/{id}/scorers`

Vypíše zapisovatele v pořadí, v jakém byli přidáni, každého s `id` a `name`. Organizátoři mezi nimi nejsou. Turnaj, který neexistuje, je odmítnut s `ScorersOfTournament.NoSuchTournament`.

### Týmy turnaje {#teams}

`GET /api/v1/tournaments/{id}/teams`

Vypisuje týmy týmového turnaje v pořadí turnaje, včetně archivovaných, každý s `id`, `name`, `shortName`, `slug`, tedy kde je jeho stránka pod stránkou turnaje, `archived`, `inATest`, zda hraje v testu, protože takový tým nelze archivovat, a `flag`, kde je vlajka, pod kterou hraje, vynechanou, kde žádnou nemá. Turnaj, který neexistuje, je odmítnut s `TeamsOfTournament.NoSuchTournament`.

### Hráči týmu {#team-players}

`GET /api/v1/tournaments/{id}/teams/{team}/players`

Vypisuje hráče týmu v pořadí týmu, včetně archivovaných, každého s `id`, `name`, `archived`, `hasPlayed`, zda už odehrál nějakou hru, a `worldRankingName` a `worldRankingPlayerId`, kde je má. `team` je část id týmu za `team/`. Turnaj, který neexistuje, je odmítnut s `PlayersOfTeam.NoSuchTournament`.

## Co patří samotnému volajícímu {#callers-own}

Tyto se odpovídají pro poslaný klíč, i takový, který byl vytvořen jen ke čtení, nebo bez klíče pro toho, kdo je přihlášen na webu, a nikomu jinému: požadavek bez obojího je odmítnut s `ApiKey.Missing`. Odpověď patří tomu, kdo se ptal, proto se nikdy neuchovává (`Cache-Control: no-store`).

### Turnaje, o které se volající stará {#my-tournaments}

`GET /api/v1/my/tournaments?year=2026`

Vypisuje turnaje požadovaného roku, které volající řídí nebo v nichž zapisuje, nejprve ten, který začíná nejpozději, ty, které začínají týž den, podle názvu, a archivované za ostatními. Každý má `id`, `name`, `starts`, `finishes`, `address`, tedy kde ho web ukazuje, `archived`, `country`, `region`, vynechaný, kde žádný nemá, `worldRankings`, `national`, `international` a `part`, což je `manager`, `scorer` nebo `rankingOfficer`. Vedle nich `administrator` říká, zda je volající administrátor. Administrátorovi se řekne o každém turnaji webu a správci světového žebříčku o každém turnaji sportu, o který se stará. Klíči se řekne to, co by se řeklo jeho účtu, a klíči vytvořenému pro jeden turnaj jen o něm. Rok, který nemá čtyři číslice nebo není poslán, je odmítnut s `400` a `MyTournaments.YearUnreadable`.

`GET /api/v1/my/tournament-years`

Vypisuje jako `years` roky, v nichž má volající nějaký turnaj, nejnovější první, každý jednou.

### Názvy, které formulář nabízí {#names}

`GET /api/v1/tournaments/names`

`GET /api/v1/tournaments/{id}/competition-names`

Vypisují jako `names` názvy turnajů webu a jeho soutěží, aby formulář mohl nějaký nabídnout při psaní. Odpovídá se každý název, ať se o to, co ho nese, stará kdokoli: porovnat je s napsaným je věcí aplikace. Klíč vytvořený pro jeden turnaj je pro názvy soutěží jiného odmítnut s `ApiKey.LimitedToAnotherTournament`.

## Zda se nabízí Advantage Golf Croquet {#advantage}

`GET /api/v1/advantage-golf-croquet`

Odpovídá `offered`, `true` nebo `false`: zda dotázaný web přijímá soutěž hranou jako Advantage Golf Croquet. Soutěž, která říká, že je Advantage, je tam, kde se nenabízí, odmítnuta s `Advantage.NotOffered`. Není potřeba klíč a odpověď se nikdy neuchovává, protože se může změnit.

## Turnaje, které změnily rok {#changed-year}

`GET /api/v1/tournaments/changed-year`

Vypisuje turnaje, které se dostaly do jiného roku, než v jakém byly, aby aplikace mohla přesunout, co uchovává. Přijímá `changedSince`, `page` a `pageSize`. Každý má `tournamentId`, `previousYear` a `newYear`.

## Archivované turnaje {#archived}

`GET /api/v1/tournaments/archived`

Vypisuje turnaje, které byly archivovány, aby je aplikace mohla přestat zobrazovat. Přijímá `archivedSince`, zapsané jako `2026-03-01T10:00:00Z`, `page` a `pageSize`. Každý má `tournamentId` a `archivedAt`.

## Hráči světového žebříčku {#world-ranking-players}

`GET /api/v1/ac/world-ranking-players` pro Association Croquet a `GET /api/v1/gc/world-ranking-players` pro Golf Croquet

Vypíše hráče daného sportu, které světové žebříčky znají, v pořadí jejich jmen. Oba se žádají a odpovídají stejně, kromě toho, co se zde říká jinak. Každý přijímá `changedSince`, zapsaný jako `2026-03-01T10:00:00Z`, `page` a `pageSize`, kde stránka má nejvýše 100 položek. Odpovídá polem `worldRankingPlayers`, u každého hráče:

- `id` a `worldRankingId`, číslo, které hráči dávají žebříčky
- `name`, jak ho žebříčky jmenují
- `country`, odkud hráč pochází, jako vlastní kód webu pro ni, jeden z kódů v [zemích](#countries). Hráč Golf Croquet ji má vždy a dva hráči Golf Croquet mohou mít stejné jméno v různých zemích. Hráč Association Croquet ji má, jakmile byl seznam žebříčků od jejího přidání znovu přečten, a do té doby se vynechává
- `games`, kde API vypráví o hrách hráče (viz [hry hráče](#world-ranking-player-games))
- `archivedAt`, kdy byl hráč archivován, nebo `null`
- `changedAt` a `etag`, vytvořený z toho, co hráč říká

a `total`, `page`, `pageSize` a `next`, stejně jako u turnajů jednoho roku. Seznam se žádá znovu s `ETag`, který poslal, a odpovídá se `304`, kde se nic nezměnilo. Hráč, kterého žebříčky přestanou uvádět, se vypíše dál, s `archivedAt`, aby se aplikace, která si ho ponechala, dozvěděla, že zmizel. `id` je třeba si ponechat: žebříčky mohou hráči změnit číslo a `id` zůstává stejného hráče.

Požádán bez `page`, seznam nejprve aktualizuje jména z vlastního webu světových žebříčků, nejvýše jednou za hodinu pro každý sport. Požádán o stránku číslem, včetně první, říká jen to, co web uchoval, takže aplikace, která stránky prochází, nenutí číst web žebříčků kvůli každé z nich. Kde web žebříčků nelze přečíst, jsou to jména z posledního přečtení.

Odmítnutý požadavek se odmítne s `code`, který u Association Croquet začíná `WorldRankingPlayers.`, například `WorldRankingPlayers.PageNotWhole`, a u Golf Croquet `GolfCroquetWorldRankingPlayers.`, a s `field`.

## Hry hráče světového žebříčku {#world-ranking-player-games}

`GET /api/v1/ac/world-ranking-players/{id}/games` a `GET /api/v1/gc/world-ranking-players/{id}/games`

`id` je část `id` hráče za lomítkem, jak ji uvádí `games` v seznamu výše. Vypíše hry daného sportu, které hráč odehrál, ať v bloku, ve švýcarském systému, v pavouku nebo v testu, a ať hrál sám za sebe, nebo za tým. Přijímá `changedSince`, `page` a `pageSize` jako seznam hráčů a odpovídá polem `games`, v pořadí, v jakém byly přidány, u každé hry z pohledu hráče:

- `id`, `tournamentId` a `competitionId`
- `won`, zda hráč vyhrál, což je u remízy `false`, a `drawn`
- `score`, hráčovo, a `opponentScore`, obě tak, jak byla zapsána, například `26tp`
- `opponentName`, jak ho žebříčky jmenují, kde je soupeř hráčem světového žebříčku, a jinak tak, jak ho vede turnaj, a `opponentId`, `id` soupeře ve výše uvedeném seznamu, nebo `null`, kde jím není
- `archived` a `withdrawn`: hra archivované soutěže nebo turnaje, nebo archivovaná či odstoupená hra se vypíše a řekne to, aby aplikace, která si ji ponechala, ji mohla přestat počítat
- `addedAt`, nebo `null` u hry, která byla přidána dříve, než web zaznamenával kdy, a `changedAt`
- `etag`

a `total`, `page`, `pageSize` a `next`. Hra je hráčova, když je hráčem turnaje daného sportu. Web zjistí, který hráč světového žebříčku turnajový hráč je, podle jména, pod kterým ho žebříčky znají. Kde žebříčky dávají toto jméno dvěma hráčům, jako to dělá seznam Golf Croquet u hráčů z různých zemí, rozliší je podle toho, koho turnajový hráč zastupuje, pokud je to jedna z jejich zemí, a jinak podle země, v níž se turnaj hraje. Turnajový hráč, kterého tyto údaje nerozliší, není ničí, a jeho hry také ne, a soupeř, kterého nerozliší, se uvede bez `opponentId`.

Hráč, kterého web nezná, se odmítne s `404` a `WorldRankingPlayers.NotFound`, u Golf Croquet `GolfCroquetWorldRankingPlayers.NotFound`, což není totéž jako hráč bez her, který má prázdný seznam. Požadavek odmítnutý kvůli stránce se odmítne s `code`, který začíná `WorldRankingPlayerGames.`, u Golf Croquet `GolfCroquetWorldRankingPlayerGames.`, a s `field`.
