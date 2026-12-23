# API GET galapunkti

Šīs adreses lasa un neko nemaina; tās, kas kaut ko maina, ir [POST galapunktos](post-endpoints.md). Katra adrese šeit atrodas zem `/api/v1` vietnē, un katra atbilde ir JSON. Kas attiecas uz visām, piemēram, atslēgas, limiti, kļūdas un lēta pieprasīšana, ir rakstīts [palīdzībā lietotņu izstrādātājiem](index.md). Jebkurai atbildei var tikt pievienoti lauki bez jaunas versijas (skatiet [lauki var tikt pievienoti](index.md#fields-may-be-added)), tāpēc ignorējiet to, ko nepazīstat.

Turnīrs vai sacensību grupa adresē tiek nosaukta ar to sava id daļu, kas ir aiz slīpsvītras: `tournament/4f2a…` adresē ir `4f2a…`. Katra atbilde laukā `href` pasaka, kur atrast to, par ko tā stāsta, un laukā `uri`, kur to rāda vietne, kā ceļu, kas sākas ar slīpsvītru.

## Viena gada turnīri {#tournaments}

`GET /api/v1/tournaments?year=2026`

Pieņem:

- `year`, obligāts, vesels skaitlis, piemēram, `2026`.
- `sport`, sporta veida kods (skatiet [sporta veidus](#sports)), lai uzskaitītu tikai to. Bez tā viena gada visu sporta veidu turnīri ir viens pieprasījums.
- `changedSince`, laika brīdis, rakstīts kā `2026-03-01T10:00:00Z`, lai uzskaitītu tikai to, kas mainījies pēc tā.
- `page` un `pageSize`, kur lapā ir ne vairāk kā 100 ieraksti.

Atbild ar `tournaments`, katrs ar:

- `id`, `name`, `starts`, `finishes`, `country`, `region` (vai `null`), `sport`
- `uri` un `href`
- `national` un `international`, vai organizators tos atzīmējis
- `changedAt`, kad pēdējo reizi kaut kas tika saglabāts par turnīru vai kādu no tā sacensībām
- `etag`, veidots no tā, ko turnīrs saka, lai varētu redzēt, kuri mainīta saraksta turnīri ir mainījušies

un `total`, `page`, `pageSize` un `next`, kas norāda, kur ir nākamā lapa, vai `null` pēdējā. Id paliek tas pats, lai arī kā turnīrs tiktu pārdēvēts vai pārcelts. Sarakstu pieprasa vēlreiz ar `ETag`, ko tas nosūtīja, un atbild ar `304`, ja nekas nav mainījies.

## Viens turnīrs {#tournament}

`GET /api/v1/tournaments/{id}`

Saka to, ko saraksts saka par to, un:

- `competitions`: katra ar `id`, `name`, `kind` (`block`, `swiss`, `knockout` vai `test`), `uri`, `href`, `changedAt` un `etag`.
- `players`, turnīram, ko spēlē atsevišķi spēlētāji: katrs ar `id`, `name`, `worldRankingName`, `handicap` kā skaitli (vai `null`), `representing` (vai `null`), `position`, viņa vieta turnīra secībā, skaitot starp uzskaitītajiem spēlētājiem, pirmā ir 1, un `etag`. Tie ir uzskaitīti turnīra secībā, kas ir tā izlikšana, un vairs ne pēc vārda.
- `teams`, turnīram, ko spēlē komandas un kuram nav savu spēlētāju: katra ar `id`, `name`, `shortName` un savus `players`, katrs ar `id`, `name` un `worldRankingName`.

Atslēga, kas izveidota vienam turnīram, lasa to un nevienu citu, un jebkuram citam tiek noraidīta ar `ApiKey.LimitedToAnotherTournament`. Atbilde ir `304`, ja nosūtītais `ETag` vai `Last-Modified` ir aktuāls.

## Kas var būt turnīrs {#choices}

Trīs saraksti saka, kas var būt turnīrs vietnē, kas tiek jautāta: tās sporta veidi, formāti un valstis, kurās tas var notikt. Tas ir tas, ko piedāvā vietnes pašas veidlapa jaunam turnīram, tāpēc turnīru, kas izveidots ar kodu no kāda no tiem, [Izveidot turnīru](post-endpoints.md#create-tournament) pieņem. Tiem atslēga nav vajadzīga. Katrs pieņem `language`, valodas birku, piemēram, `de`, lai nosauktu savas izvēles šajā valodā; birka, ko vietne nepiedāvā, tiek noraidīta ar `400`, un tās `code` saka, kurš saraksts to noraidīja: `Sports.LanguageNotOffered`, `Formats.LanguageNotOffered` vai `Countries.LanguageUnknown`. Bez tās sporta veidi un valstis tiek nosaukti angliski, bet formāti valodā, ko norāda pārlūks vai vietnes sīkdatne; tāpēc norādiet `language` tur, kur nosaukumi tiek rādīti. Katra atbilde nes `ETag`, un uz to atbild ar `304`, ja tā nav mainījusies.

### Sporta veidi {#sports}

`GET /api/v1/tournaments/sports`

Atbild ar `sports`, katrs ar `code` un `name`. `sport`, ko turnīrs min un kuram var pieprasīt sarakstu, ir viens no šiem kodiem. Croquet Scores piedāvā `ac` (Association Croquet), `gc` (Golf Croquet), `a6w` (American 6 Wicket), `rc` (Ricochet) un `gb` (Gateball); Gateball Scores piedāvā tikai Gateball. Sporta veids nākotnē var tikt pievienots, tāpat kā lauks (skatiet [lauki var tikt pievienoti](index.md#fields-may-be-added)), tāpēc lietotnei jāprot tikt galā ar kodu, ko tā nepazīst.

### Formāti {#formats}

`GET /api/v1/tournaments/formats`

Atbild ar `formats`, katrs ar `code`, nosaukumu, ar kādu turnīru izveido, `name`, `teams`, vai to spēlē komandas, un `drawsLevelTests`, vai turnīrs tajā izlozē neizšķirta rezultāta testu, ja tas nesaka, ka to nedara.

### Valstis {#countries}

`GET /api/v1/countries`

Atbild ar `countries`, katra ar `code` (piemēram, `au`), `name` un `regions`, katrs ar `code` un `name`. Tās ir to nosaukumu secībā pieprasītajā valodā. Reģions tiek nosaukts tā, kā tas tika ierakstīts, parasti savas valsts valodā. Valstij, kas nav sadalīta, ir viens reģions, kas ir pati valsts.

## Viena sacensību grupa {#competition}

`GET /api/v1/tournaments/{id}/competitions/{id}`

Saka sacensību `name`, `kind`, `href`, `uri` un `changedAt`, un kur API stāsta par tās partijām (`games`), par tās spēlētājiem (`players`), ko tests nesaka, jo tā spēlētāji ir tā komandu spēlētāji, un, grupai un Šveices sistēmai, kurām vienīgajām tas ir, par tās kārtību (`standings`).

Grupa saka arī `rounds`, kārtas, kurās tā tiek spēlēta: cik reizes tiekas katri divi tās spēlētāji. Neviens cits sacensību veids to nesaka.

## Sacensību spēlētāji {#competition-players}

`GET /api/v1/tournaments/{id}/competitions/{id}/players`

Saka sacensības un `players`, katru spēlētāju un bye sacensību secībā, kas izslēgšanas sacensībās ir to izloze. Katrs saka savu `place`, kur pirmā ir 1, skaitot arī izstājušos spēlētājus un bye; `id`, savu id sacensībās; `bye`, vai tas ir bye; `tournamentPlayerId` un `name` (`null` bye gadījumā); `withdrawn`; un `order`. Katram bye ir tas pats id, tāpēc [darbībām ar sacensību spēlētājiem](post-endpoints.md#competition-player-actions) to nosauc tā `order`.

## Grupas vai Šveices sistēmas kārtība {#standings}

`GET /api/v1/tournaments/{id}/competitions/{id}/standings`

Saka sacensības un `standings`: katram spēlētājam `playerId`, `name`, `withdrawn`, `played`, `won`, `netHoops`, `position` (vai `null`) un `shared`, vai vieta ir dalīta. Grupa pievieno `lost`, `gamesWon` un `netGames`, kā arī `displayOrder`, grupas tabulas rindu, kurā ir spēlētājs, pirmā ir 1; neko no tā Šveices sistēma nesaka.

## Sacensību partijas {#games}

`GET /api/v1/tournaments/{id}/competitions/{id}/games`

Saka sacensības un to partijas. Katrai partijai ir `id`, `winner` un `loser`, `drawn`, `withdrawn` (nospēlēta, bet neskaitās), `round` (izslēgšanas turnīra, kur pirmā ir 1, un `null` citur) un `changedAt`. Katra puse saka spēlētāja `playerId`, viņa `name` un `score`, kā tas tika ievadīts, piemēram, `26tp`. Ja partija bija neizšķirta, tikai ievadīšanas secība nosaka, kuru pusi sauc par uzvarētāju.

Tests, divu komandu mačs, saka `matches`, nevis `games`: katrs mačs ar diviem `players`, pa vienam no katras komandas, un to `games`.

## Ko atslēga drīkst darīt {#permissions}

`GET /api/v1/tournaments/{id}/permissions`

Prasa atslēgu un saka, ko šī atslēga drīkst turnīrā: `part`, kas ir tās konta loma (`manager`, `scorer` vai `neither`), `mayRead` un `mayWrite`. Lietotne tā var pateikt, kāpēc rakstīšana tiktu noraidīta, pirms tā to nosūta. Atbilde ir domāta atslēgai, kas jautāja, tāpēc to nekad neglabā (`Cache-Control: no-store`). Ja bez atslēgas jautā vietnē pieteikusies lietotne, tā saka to pašu par pieteikušos kontu; ja tiek sūtīta arī atslēga, atbilde ir par atslēgu.

## Ko lasa tikai turnīra pārvaldnieki {#managers-only}

Atšķirībā no pārējās lapas uz šiem atbild tikai turnīra pārvaldniekiem: atslēgai, kuras konts to pārvalda, arī tādai, kas izveidota tikai lasīšanai, vai bez atslēgas vietnē pieteikušamies pārvaldniekam. Jebkuru citu, arī tā rezultātu ievadītājus, noraida ar `Tournament.NotAManager`, pieprasījumu bez atslēgas, kad neviens nav pieteicies, ar `ApiKey.Missing`, un atslēgu, kas izveidota citam turnīram, ar `ApiKey.LimitedToAnotherTournament`. Atbilde ir domāta tam, kas jautāja, tāpēc to nekad neglabā (`Cache-Control: no-store`).

### Turnīra pārvaldnieka piezīmes {#notes}

`GET /api/v1/tournaments/{id}/notes`

Uzskaita piezīmes, pēdējo uzrakstīto pirmo, katru ar `id`, `title`, `slug`, `writtenAt` un `changedAt`, bet bez tās teksta. Turnīru, kura nav, noraida ar `ManagerNotesOfTournament.NoSuchTournament`.

### Viena pārvaldnieka piezīme {#note}

`GET /api/v1/tournaments/{id}/notes/{note}`

Pasaka piezīmes `title` un tās `description`, ko izlaiž, ja piezīme neko nesaka. `note` ir piezīmes id daļa aiz `manager-note/`. Piezīmi, kuras turnīram nav, vai izdzēstu piezīmi noraida ar `ManagerNoteToEdit.NoSuchManagerNote`.

### Turnīra rezultātu ievadītāji {#scorers}

`GET /api/v1/tournaments/{id}/scorers`

Uzskaita rezultātu ievadītājus tādā secībā, kādā tie pievienoti, katru ar `id` un `name`. Pārvaldnieki nav viņu vidū. Turnīru, kura nav, noraida ar `ScorersOfTournament.NoSuchTournament`.

### Turnīra komandas {#teams}

`GET /api/v1/tournaments/{id}/teams`

Uzskaita komandu turnīra komandas turnīra secībā, arī arhivētās, katru ar `id`, `name`, `shortName`, `slug`, kas ir vieta, kur tās lapa atrodas zem turnīra lapas, `archived`, `inATest`, vai tā spēlē testā, jo tādu nevar arhivēt, un `flag`, kur atrodas karogs, ar ko tā spēlē, ko izlaiž, ja tai tāda nav. Turnīru, kura nav, noraida ar `TeamsOfTournament.NoSuchTournament`.

### Komandas spēlētāji {#team-players}

`GET /api/v1/tournaments/{id}/teams/{team}/players`

Uzskaita komandas spēlētājus komandas secībā, arī arhivētos, katru ar `id`, `name`, `archived`, `hasPlayed`, vai spēlētājs ir spēlējis kādu partiju, un `worldRankingName` un `worldRankingPlayerId`, ja tādi ir. `team` ir komandas id daļa aiz `team/`. Turnīru, kura nav, noraida ar `PlayersOfTeam.NoSuchTournament`.

## Kas pieder pašam izsaucējam {#callers-own}

Uz šiem atbild nosūtītajai atslēgai, arī tādai, kas izveidota tikai lasīšanai, vai bez atslēgas tam, kas vietnē ir pieteicies, un nevienam citam: pieprasījumu bez abiem noraida ar `ApiKey.Missing`. Atbilde ir tam, kas jautāja, tāpēc to nekad neglabā (`Cache-Control: no-store`).

### Turnīri, par kuriem rūpējas izsaucējs {#my-tournaments}

`GET /api/v1/my/tournaments?year=2026`

Uzskaita prasītā gada turnīrus, kurus izsaucējs pārvalda vai kuros ievada rezultātus, vispirms to, kas sākas vēlāk, tos, kas sākas tajā pašā dienā, pēc nosaukuma, un arhivētos pēc pārējiem. Katram ir `id`, `name`, `starts`, `finishes`, `address`, kas ir vieta, kur vietne to rāda, `archived`, `country`, `region`, ko izlaiž, ja tā nav, `worldRankings`, `national`, `international` un `part`, kas ir `manager`, `scorer` vai `rankingOfficer`. Blakus tiem `administrator` saka, vai izsaucējs ir administrators. Administratoram nosauc katru vietnes turnīru, un pasaules ranga atbildīgajam katru turnīru tajā sporta veidā, par kuru tas rūpējas. Atslēgai nosauc to, ko nosauktu tās kontam, un atslēgai, kas izveidota vienam turnīram, tikai to. Gadu, kas nav četri cipari vai netiek nosūtīts, noraida ar `400` un `MyTournaments.YearUnreadable`.

`GET /api/v1/my/tournament-years`

Uzskaita kā `years` gadus, kuros izsaucējam ir kāds turnīrs, jaunāko vispirms, katru vienreiz.

### Nosaukumi, ko iesaka veidlapa {#names}

`GET /api/v1/tournaments/names`

`GET /api/v1/tournaments/{id}/competition-names`

Uzskaita kā `names` vietnes turnīru un to sacensību nosaukumus, lai veidlapa varētu kādu ieteikt, kamēr tiek rakstīts. Atbild ar katru nosaukumu, lai kas arī rūpētos par to, kam tas ir: salīdzināt tos ar ierakstīto ir lietotnes darbs. Atslēgu, kas izveidota vienam turnīram, noraida cita turnīra sacensību nosaukumiem ar `ApiKey.LimitedToAnotherTournament`.

## Vai tiek piedāvāts Advantage Golf Croquet {#advantage}

`GET /api/v1/advantage-golf-croquet`

Atbild ar `offered`, `true` vai `false`: vai jautātā vietne pieņem sacensības, ko spēlē kā Advantage Golf Croquet. Sacensības, kas saka, ka ir Advantage, noraida ar `Advantage.NotOffered`, kur tas netiek piedāvāts. Atslēga nav vajadzīga, un atbildi nekad neglabā, jo tā var mainīties.

## Turnīri, kas mainījuši gadu {#changed-year}

`GET /api/v1/tournaments/changed-year`

Uzskaita turnīrus, kas nonākuši citā gadā, nekā tajā, kurā tie bija, lai lietotne varētu pārvietot to, ko tā glabā. Pieņem `changedSince`, `page` un `pageSize`. Katram ir `tournamentId`, `previousYear` un `newYear`.

## Arhivētie turnīri {#archived}

`GET /api/v1/tournaments/archived`

Uzskaita turnīrus, kas ir arhivēti, lai lietotne varētu beigt tos rādīt. Pieņem `archivedSince`, rakstītu kā `2026-03-01T10:00:00Z`, `page` un `pageSize`. Katram ir `tournamentId` un `archivedAt`.

## Pasaules ranga spēlētāji {#world-ranking-players}

`GET /api/v1/ac/world-ranking-players` Association Croquet un `GET /api/v1/gc/world-ranking-players` Golf Croquet

Uzskaita šī sporta spēlētājus, ko pazīst pasaules ranga saraksti, viņu vārdu secībā. Abus pieprasa un atbild tāpat, izņemot, ja šeit teikts citādi. Katrs pieņem `changedSince`, rakstītu kā `2026-03-01T10:00:00Z`, `page` un `pageSize`, kur lapā ir ne vairāk kā 100 ieraksti. Atbild ar `worldRankingPlayers`, katrs ar:

- `id` un `worldRankingId`, numuru, ko rangu saraksti dod spēlētājam
- `name`, kā rangu saraksti viņu sauc
- `country`, no kurienes spēlētājs ir, kā vietnes pašas kods tai, viens no kodiem [valstīs](#countries). Golf Croquet spēlētājam tā ir vienmēr, un diviem Golf Croquet spēlētājiem var būt viens un tas pats vārds dažādās valstīs. Association Croquet spēlētājam tā ir, kopš ranga saraksts ir lasīts pēc tās pievienošanas, un līdz tam tā tiek izlaista
- `games`, kur API stāsta par spēlētāja partijām (skatiet [spēlētāja partijas](#world-ranking-player-games))
- `archivedAt`, kad spēlētājs tika arhivēts, vai `null`
- `changedAt` un `etag`, veidotu no tā, ko saka spēlētājs

un `total`, `page`, `pageSize` un `next`, tāpat kā viena gada turnīriem. Sarakstu pieprasa vēlreiz ar `ETag`, ko tas nosūtīja, un atbild ar `304`, ja nekas nav mainījies. Spēlētājs, ko rangu saraksti vairs neuzskaita, tomēr tiek uzskaitīts, ar `archivedAt`, lai lietotnei, kas viņu paturēja, varētu pateikt, ka viņa vairs nav. `id` ir tas, kas jāpatur: rangu saraksti var mainīt spēlētāja numuru, un `id` paliek tā paša spēlētāja.

Pieprasot bez `page`, saraksts vispirms atjaunina vārdus no pasaules ranga pašu vietnes, ne biežāk kā reizi stundā katram sportam. Pieprasot lapu pēc numura, arī pirmo, tas saka tikai to, ko vietne ir paturējusi, tāpēc lietotne, kas seko lapām, nelasa ranga vietni katrai no tām. Ja ranga vietni nevar nolasīt, vārdi ir no pēdējās reizes, kad tie tika atjaunināti.

Noraidīts pieprasījums tiek noraidīts ar `code`, kas Association Croquet sākas ar `WorldRankingPlayers.`, piemēram, `WorldRankingPlayers.PageNotWhole`, bet Golf Croquet ar `GolfCroquetWorldRankingPlayers.`, un ar `field`.

## Pasaules ranga spēlētāja partijas {#world-ranking-player-games}

`GET /api/v1/ac/world-ranking-players/{id}/games` un `GET /api/v1/gc/world-ranking-players/{id}/games`

`id` ir spēlētāja `id` daļa aiz slīpsvītras, kā to dod `games` iepriekšējā sarakstā. Uzskaita šī sporta partijas, ko spēlētājs ir nospēlējis, vai nu grupā, vai Šveices sistēmā, vai izslēgšanas turnīrā, vai testā, un vai viņš spēlēja par sevi, vai par komandu. Pieņem `changedSince`, `page` un `pageSize` kā spēlētāju saraksts un atbild ar `games`, secībā, kādā tās pievienotas, katra no spēlētāja puses:

- `id`, `tournamentId` un `competitionId`
- `won`, vai spēlētājs uzvarēja, kas neizšķirtai ir `false`, un `drawn`
- `score`, spēlētāja, un `opponentScore`, abi, kā tie tika ievadīti, piemēram, `26tp`
- `opponentName`, kā rangu saraksti viņu sauc, ja pretinieks ir pasaules ranga spēlētājs, un citādi tā, kā viņu tur turnīrs, un `opponentId`, pretinieka `id` iepriekšējā sarakstā, vai `null`, ja viņš tāds nav
- `archived` un `withdrawn`: arhivētu sacensību vai turnīra partija vai arhivēta vai atsaukta partija tiek uzskaitīta un to saka, lai lietotne, kas to paturēja, varētu to beigt skaitīt
- `addedAt`, vai `null` partijai, kas pievienota, pirms vietne ierakstīja, kad, un `changedAt`
- `etag`

un `total`, `page`, `pageSize` un `next`. Partija ir spēlētāja, ja viņš ir šī sporta turnīra spēlētājs. Vietne atrod, kurš pasaules ranga spēlētājs ir turnīra spēlētājs, pēc vārda, ar kādu viņu pazīst rangu saraksti. Ja rangu saraksti šo vārdu dod diviem spēlētājiem, kā Golf Croquet saraksts dara spēlētājiem dažādās valstīs, tā tos atšķir pēc tā, ko turnīra spēlētājs pārstāv, ja tā ir viena no viņu valstīm, un citādi pēc valsts, kurā turnīrs notiek. Turnīra spēlētājs, ko tas neatšķir, nav neviena, un viņa partijas arī ne, un pretinieks, ko tas neatšķir, tiek nosaukts bez `opponentId`.

Spēlētājs, ko vietne nepazīst, tiek noraidīts ar `404` un `WorldRankingPlayers.NotFound`, vai Golf Croquet ar `GolfCroquetWorldRankingPlayers.NotFound`, kas nav tas pats, kas spēlētājs bez partijām, kuram ir tukšs saraksts. Pieprasījums, kas noraidīts lapas dēļ, tiek noraidīts ar `code`, kas sākas ar `WorldRankingPlayerGames.`, vai Golf Croquet ar `GolfCroquetWorldRankingPlayerGames.`, un ar `field`.
