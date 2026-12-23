# Terfynbwyntiau GET yr API

Mae'r cyfeiriadau hyn yn darllen ac nid ydynt yn newid dim; mae'r rhai sy'n newid rhywbeth yn y [terfynbwyntiau POST](post-endpoints.md). Mae pob cyfeiriad yma o dan `/api/v1` ar y wefan, ac mae pob ateb yn JSON. Mae'r hyn sy'n wir am bob un, fel allweddi, lwfansau, gwallau a gofyn yn rhad, yn y [cymorth i ddatblygwyr apiau](index.md). Gellir ychwanegu meysydd at unrhyw ateb heb fersiwn newydd (gweler [gellir ychwanegu meysydd](index.md#fields-may-be-added)), felly anwybyddwch yr hyn nad ydych yn ei adnabod.

Enwir twrnamaint, neu gystadleuaeth, mewn cyfeiriad gan y rhan o'i id sy'n dod ar ôl y slaes: ar gyfer `tournament/4f2a…`, mae'r cyfeiriad yn dweud `4f2a…`. Mae pob ateb yn dweud mewn `href` ble i ddod o hyd i'r hyn y mae'n sôn amdano, ac mewn `uri` ble mae'r wefan yn ei ddangos, fel llwybr sy'n dechrau â slaes.

## Twrnameintiau blwyddyn {#tournaments}

`GET /api/v1/tournaments?year=2026`

Mae'n cymryd:

- `year`, angenrheidiol, cyfanrif fel `2026`.
- `sport`, cod camp (gweler [y campau](#sports)), i restru'r gamp honno yn unig. Hebddo, mae blwyddyn o bob camp yn un cais.
- `changedSince`, eiliad wedi'i hysgrifennu fel `2026-03-01T10:00:00Z`, i restru'r hyn a newidiodd ar ei hôl yn unig.
- `page` a `pageSize`, lle mae tudalen yn 100 ar y mwyaf.

Mae'n ateb gyda `tournaments`, pob un â:

- `id`, `name`, `starts`, `finishes`, `country`, `region` (neu `null`), `sport`
- `uri` a `href`
- `national` a `international`, os ticiodd y trefnydd nhw
- `changedAt`, pryd y cadwyd rhywbeth ddiwethaf am y twrnamaint neu un o'i gystadlaethau
- `etag`, wedi'i wneud o'r hyn y mae'r twrnamaint yn ei ddweud, fel y gallwch weld pa dwrnameintiau mewn rhestr a newidiodd

a `total`, `page`, `pageSize` a `next`, sy'n dweud ble mae'r dudalen nesaf, neu `null` ar yr un olaf. Mae'r id yr un fath sut bynnag yr ailenwir y twrnamaint neu y'i symudir. Gofynnir am y rhestr eto gyda'r `ETag` a anfonodd, a'i hateb â `304` lle na newidiodd dim.

## Un twrnamaint {#tournament}

`GET /api/v1/tournaments/{id}`

Mae'n dweud yr hyn y mae'r rhestr yn ei ddweud amdano, a:

- `competitions`: pob un â `id`, `name`, `kind` (`block`, `swiss`, `knockout` neu `test`), `uri`, `href`, `changedAt` ac `etag`.
- `players`, ar gyfer twrnamaint a chwaraeir gan chwaraewyr: pob un ag `id`, `name`, `worldRankingName`, `handicap` fel rhif (neu `null`), `representing` (neu `null`), `position`, eu lle yn nhrefn y twrnamaint, wedi'i gyfrif ymhlith y chwaraewyr a restrir, a'r cyntaf yn 1, ac `etag`. Fe'u rhestrir yn nhrefn y twrnamaint, sef ei hadu, ac nid yn ôl enw mwyach.
- `teams`, ar gyfer twrnamaint a chwaraeir gan dimau, sydd heb chwaraewyr ei hun: pob un ag `id`, `name`, `shortName` a'i `players`, pob un ag `id`, `name` a `worldRankingName`.

Mae allwedd a wnaed ar gyfer un twrnamaint yn darllen hwnnw ac nid unrhyw un arall, ac fe'i gwrthodir ar gyfer unrhyw un arall gydag `ApiKey.LimitedToAnotherTournament`. Yr ateb yw `304` lle mae'r `ETag` neu'r `Last-Modified` a anfonwyd yn gyfredol.

## Yr hyn y gall twrnamaint fod {#choices}

Mae tair rhestr yn dweud yr hyn y gall twrnamaint fod ar y wefan a ofynnir amdani: ei champau, ei fformatau a'r gwledydd y gall fod ynddynt. Dyma'r hyn y mae ffurflen y wefan ei hun ar gyfer twrnamaint newydd yn ei gynnig, felly mae twrnamaint a wneir â chod o un ohonynt yn cael ei dderbyn gan [wneud twrnamaint](post-endpoints.md#create-tournament). Nid oes angen allwedd arnynt. Mae pob un yn cymryd `language`, tag iaith fel `de`, i enwi ei dewisiadau yn yr iaith honno; gwrthodir tag nad yw'r wefan yn ei chynnig â `400`, ac mae ei `code` yn dweud pa restr a'i gwrthododd: `Sports.LanguageNotOffered`, `Formats.LanguageNotOffered` neu `Countries.LanguageUnknown`. Hebddi, enwir y campau a'r gwledydd yn Saesneg, a'r fformatau yn yr iaith y mae'r porwr neu gwci'r wefan yn ei dweud; dywedwch `language` felly lle dangosir yr enwau. Mae pob ateb yn cario `ETag` ac fe'i hatebir â `304` lle nad yw wedi newid.

### Y campau {#sports}

`GET /api/v1/tournaments/sports`

Mae'n ateb gyda `sports`, pob un â `code` ac `name`. Mae'r `sport` y mae twrnamaint yn ei ddweud, ac y gellir gofyn am restr ar ei gyfer, yn un o'r codau hyn. Mae Croquet Scores yn cynnig `ac` (Association Croquet), `gc` (Golf Croquet), `a6w` (American 6 Wicket), `rc` (Ricochet) a `gb` (Gateball); mae Gateball Scores yn cynnig Gateball yn unig. Gellir ychwanegu camp yn y dyfodol, fel y gellir ychwanegu maes (gweler [gellir ychwanegu meysydd](index.md#fields-may-be-added)), felly dylai ap ymdopi â chod nad yw'n ei adnabod.

### Y fformatau {#formats}

`GET /api/v1/tournaments/formats`

Mae'n ateb gyda `formats`, pob un â `code`, yr enw y gwneir twrnamaint ag ef, `name`, `teams`, a yw'n cael ei chwarae gan dimau, a `drawsLevelTests`, a yw twrnamaint ynddo yn tynnu prawf cyfartal oni ddywed nad yw.

### Y gwledydd {#countries}

`GET /api/v1/countries`

Mae'n ateb gyda `countries`, pob un â `code` (fel `au`), `name` a `regions`, pob un â `code` ac `name`. Maent yn nhrefn eu henwau yn yr iaith y gofynnir amdani. Enwir rhanbarth fel y'i cofnodwyd, gan fwyaf yn iaith ei wlad ei hun. Mae gan wlad nad yw wedi'i rhannu un rhanbarth, sef hi ei hun.

## Un gystadleuaeth {#competition}

`GET /api/v1/tournaments/{id}/competitions/{id}`

Mae'n dweud `name`, `kind`, `href`, `uri` a `changedAt` y gystadleuaeth, a ble mae'r API yn sôn am ei gemau (`games`), am ei chwaraewyr (`players`), nad yw prawf yn ei ddweud gan mai chwaraewyr ei dimau yw ei chwaraewyr, ac, ar gyfer bloc a Swistir, sef yr unig rai sydd â hi, am ei safleoedd (`standings`).

Mae bloc hefyd yn dweud `rounds`, y rowndiau y caiff ei chwarae ynddynt: sawl gwaith y mae pob dau o'i chwaraewyr yn cwrdd. Nid oes unrhyw fath arall o gystadleuaeth yn ei ddweud.

## Chwaraewyr cystadleuaeth {#competition-players}

`GET /api/v1/tournaments/{id}/competitions/{id}/players`

Mae'n dweud y gystadleuaeth, a `players`, pob chwaraewr a bye yn nhrefn y gystadleuaeth, sef ei dynnu mewn cnoc-owt. Mae pob un yn dweud ei `place`, gyda'r cyntaf yn 1, gan gyfrif chwaraewyr sydd wedi tynnu'n ôl a byes; `id`, ei id yn y gystadleuaeth; `bye`, a yw'n bye; `tournamentPlayerId` ac `name` (`null` ar gyfer bye); `withdrawn`; ac `order`. Mae gan bob bye yr un id, felly ei `order` sy'n ei enwi i'r [gweithredoedd ar chwaraewyr cystadleuaeth](post-endpoints.md#competition-player-actions).

## Safleoedd bloc neu Swistir {#standings}

`GET /api/v1/tournaments/{id}/competitions/{id}/standings`

Mae'n dweud y gystadleuaeth, a `standings`: ar gyfer pob chwaraewr `playerId`, `name`, `withdrawn`, `played`, `won`, `netHoops`, `position` (neu `null`) a `shared`, a yw'r safle'n cael ei rannu. Mae bloc yn ychwanegu `lost`, `gamesWon` a `netGames`, a `displayOrder`, y rhes o grid y bloc y mae'r chwaraewr ynddi, a'r gyntaf yn 1; nid yw Swistir yn dweud dim o'r rhain.

## Gemau cystadleuaeth {#games}

`GET /api/v1/tournaments/{id}/competitions/{id}/games`

Mae'n dweud y gystadleuaeth a'i gemau. Mae gan bob gêm `id`, `winner` a `loser`, `drawn`, `withdrawn` (chwaraewyd ond heb gyfrif am ddim), `round` (twrnamaint ag ymadael, lle mae'r gyntaf yn 1, a `null` mewn mannau eraill) a `changedAt`. Mae pob ochr yn dweud `playerId` y chwaraewr, ei `name` a'i `score` fel y'i teipiwyd, fel `26tp`. Lle daeth gêm i gyfartal, y drefn y'u teipiwyd yn unig sy'n penderfynu pa ochr a elwir yn enillydd.

Mae prawf, y gêm rhwng dau dîm, yn dweud `matches` ac nid `games`: pob gêm gyda'r ddau `players`, un o bob tîm, a'r `games` rhyngddynt.

## Beth y caiff allwedd ei wneud {#permissions}

`GET /api/v1/tournaments/{id}/permissions`

Mae angen allwedd, ac mae'n dweud beth y caiff yr allwedd honno ei wneud yn y twrnamaint: `part`, sef rôl ei chyfrif (`manager`, `scorer` neu `neither`), `mayRead` a `mayWrite`. Gall ap ddweud pam y byddai ysgrifennu'n cael ei wrthod cyn anfon un. Mae'r ateb ar gyfer yr allwedd a ofynnodd, felly ni chaiff byth ei gadw (`Cache-Control: no-store`). O'i holi heb allwedd gan ap sydd wedi mewngofnodi i'r wefan, mae'n dweud yr un peth am y cyfrif sydd wedi mewngofnodi; lle anfonir allwedd hefyd, mae'r ateb ar gyfer yr allwedd.

## Yr hyn y mae rheolwyr twrnamaint yn unig yn ei ddarllen {#managers-only}

Yn wahanol i weddill y dudalen hon, atebir y rhain i reolwyr y twrnamaint yn unig: i allwedd y mae ei chyfrif yn ei reoli, hyd yn oed un a wnaed i ddarllen yn unig, neu, heb allwedd, i reolwr sydd wedi mewngofnodi i'r wefan. Gwrthodir unrhyw un arall, gan gynnwys ei sgorwyr, gyda `Tournament.NotAManager`, cais heb allwedd gan neb sydd wedi mewngofnodi gyda `ApiKey.Missing`, ac allwedd a wnaed ar gyfer twrnamaint arall gyda `ApiKey.LimitedToAnotherTournament`. Mae ateb ar gyfer pwy bynnag a ofynnodd, felly ni chaiff byth ei gadw (`Cache-Control: no-store`).

### Nodiadau rheolwr twrnamaint {#notes}

`GET /api/v1/tournaments/{id}/notes`

Mae'n rhestru'r nodiadau, yr un a ysgrifennwyd ddiwethaf yn gyntaf, pob un gydag `id`, `title`, `slug`, `writtenAt` a `changedAt`, a heb yr hyn y mae'n ei ddweud. Gwrthodir twrnamaint nad yw yno gyda `ManagerNotesOfTournament.NoSuchTournament`.

### Un nodyn rheolwr {#note}

`GET /api/v1/tournaments/{id}/notes/{note}`

Mae'n dweud `title` y nodyn a'i `description`, a adewir allan lle nad yw'r nodyn yn dweud dim. Y `note` yw'r rhan o id y nodyn ar ôl `manager-note/`. Gwrthodir nodyn nad yw gan y twrnamaint, neu un a ddilëwyd, gyda `ManagerNoteToEdit.NoSuchManagerNote`.

### Sgorwyr twrnamaint {#scorers}

`GET /api/v1/tournaments/{id}/scorers`

Mae'n rhestru'r sgorwyr yn y drefn y cawsant eu gwneud, pob un gydag `id` a `name`. Nid yw'r rheolwyr yn eu plith. Gwrthodir twrnamaint nad yw yno gyda `ScorersOfTournament.NoSuchTournament`.

### Timau twrnamaint {#teams}

`GET /api/v1/tournaments/{id}/teams`

Mae'n rhestru timau twrnamaint timau yn nhrefn y twrnamaint, gan gynnwys y rhai sydd wedi'u harchifo, pob un gydag `id`, `name`, `shortName`, `slug`, sef lle mae ei dudalen o dan dudalen y twrnamaint, `archived`, `inATest`, a yw'n chwarae mewn prawf, gan na ellir archifo un sy'n gwneud hynny, a `flag`, lle mae'r faner y mae'n ei chwifio, a adewir allan lle nad yw'n chwifio un. Gwrthodir twrnamaint nad yw yno gyda `TeamsOfTournament.NoSuchTournament`.

### Chwaraewyr tîm {#team-players}

`GET /api/v1/tournaments/{id}/teams/{team}/players`

Mae'n rhestru chwaraewyr tîm yn nhrefn y tîm, gan gynnwys y rhai sydd wedi'u harchifo, pob un gydag `id`, `name`, `archived`, `hasPlayed`, a yw wedi chwarae gêm, a `worldRankingName` a `worldRankingPlayerId` lle mae ganddo nhw. Y `team` yw'r rhan o id y tîm sy'n dod ar ôl `team/`. Gwrthodir twrnamaint nad yw yno gyda `PlayersOfTeam.NoSuchTournament`.

## Yr hyn sy'n eiddo i'r un sy'n galw {#callers-own}

Atebir y rhain ar gyfer yr allwedd a anfonir, gan gynnwys un a wnaed i ddarllen yn unig, neu, heb allwedd, ar gyfer y sawl sydd wedi mewngofnodi i'r wefan, ac i neb arall: gwrthodir cais heb y naill na'r llall gyda `ApiKey.Missing`. Mae ateb ar gyfer pwy bynnag a ofynnodd, felly ni chedwir ef byth (`Cache-Control: no-store`).

### Y twrnameintiau y mae'r un sy'n galw yn gofalu amdanynt {#my-tournaments}

`GET /api/v1/my/tournaments?year=2026`

Mae'n rhestru twrnameintiau'r flwyddyn y gofynnwyd amdani y mae'r un sy'n galw yn eu rheoli neu'n sgorio ynddynt, yr un sy'n dechrau olaf yn gyntaf, y rhai sy'n dechrau ar yr un diwrnod yn ôl eu henw, a'r rhai sydd wedi'u harchifo ar ôl y gweddill. Mae gan bob un `id`, `name`, `starts`, `finishes`, `address`, sef lle mae'r wefan yn ei ddangos, `archived`, `country`, `region`, a adewir allan lle nad oes un, `worldRankings`, `national`, `international` a `part`, sef `manager`, `scorer` neu `rankingOfficer`. Wrth eu hochr, mae `administrator` yn dweud a yw'r un sy'n galw yn weinyddwr. Dywedir wrth weinyddwr am bob twrnamaint ar y wefan, ac wrth swyddog safleoedd y byd am bob twrnamaint o'r gamp y mae'n gofalu amdani. Dywedir wrth allwedd yr hyn a ddywedid wrth ei chyfrif, ac wrth allwedd a wnaed ar gyfer un twrnamaint am hwnnw yn unig. Gwrthodir blwyddyn nad yw'n bedwar ffigur, neu nas anfonir, gyda `400` a `MyTournaments.YearUnreadable`.

`GET /api/v1/my/tournament-years`

Mae'n rhestru, fel `years`, y blynyddoedd y mae gan yr un sy'n galw dwrnamaint ynddynt, y diweddaraf yn gyntaf, pob un unwaith.

### Yr enwau y mae ffurflen yn eu hawgrymu {#names}

`GET /api/v1/tournaments/names`

`GET /api/v1/tournaments/{id}/competition-names`

Maent yn rhestru, fel `names`, enwau twrnameintiau'r wefan a'i chystadlaethau, fel y gall ffurflen awgrymu un wrth i enw gael ei deipio. Atebir pob enw, pwy bynnag sy'n gofalu am yr hyn sydd â'r enw: gwaith yr ap yw eu cymharu â'r hyn a deipiwyd. Gwrthodir allwedd a wnaed ar gyfer un twrnamaint ar gyfer enwau cystadlaethau twrnamaint arall gyda `ApiKey.LimitedToAnotherTournament`.

## A yw Advantage Golf Croquet yn cael ei gynnig {#advantage}

`GET /api/v1/advantage-golf-croquet`

Mae'n ateb `offered`, `true` neu `false`: a yw'r wefan a holwyd yn derbyn cystadleuaeth a chwaraeir fel Advantage Golf Croquet. Gwrthodir cystadleuaeth sy'n dweud ei bod yn Advantage gyda `Advantage.NotOffered` lle nad yw'n cael ei gynnig. Nid oes angen allwedd, ac ni chedwir yr ateb byth, gan y gall newid.

## Twrnameintiau a newidiodd flwyddyn {#changed-year}

`GET /api/v1/tournaments/changed-year`

Mae'n rhestru'r twrnameintiau a ddaeth i flwyddyn wahanol i'r un yr oeddent ynddi, fel y gall ap symud yr hyn y mae'n ei gadw. Mae'n cymryd `changedSince`, `page` a `pageSize`. Mae gan bob un `tournamentId`, `previousYear` a `newYear`.

## Twrnameintiau a archifwyd {#archived}

`GET /api/v1/tournaments/archived`

Mae'n rhestru'r twrnameintiau a archifwyd, fel y gall ap roi'r gorau i'w dangos. Mae'n cymryd `archivedSince`, wedi'i ysgrifennu fel `2026-03-01T10:00:00Z`, `page` a `pageSize`. Mae gan bob un `tournamentId` ac `archivedAt`.

## Chwaraewyr safleoedd y byd {#world-ranking-players}

`GET /api/v1/ac/world-ranking-players` ar gyfer Association Croquet a `GET /api/v1/gc/world-ranking-players` ar gyfer Golf Croquet

Mae'n rhestru'r chwaraewyr yn y gamp honno y mae safleoedd y byd yn eu hadnabod, yn nhrefn eu henwau. Gofynnir am y ddau ac fe'u hatebir yr un fath, ac eithrio lle mae hwn yn dweud yn wahanol. Mae pob un yn cymryd `changedSince`, wedi'i hysgrifennu fel `2026-03-01T10:00:00Z`, `page` a `pageSize`, lle mae tudalen yn 100 ar y mwyaf. Mae'n ateb gyda `worldRankingPlayers`, pob un â:

- `id`, a `worldRankingId`, y rhif y mae'r safleoedd yn ei roi i'r chwaraewr
- `name`, fel y mae'r safleoedd yn ei enwi
- `country`, o ble mae'r chwaraewr, fel cod y wefan ei hun amdano, un o'r codau yn [y gwledydd](#countries). Mae gan chwaraewr Golf Croquet un bob amser, a gall dau chwaraewr Golf Croquet fod â'r un enw mewn gwledydd gwahanol. Mae gan chwaraewr Association Croquet un unwaith y darllenwyd rhestr y safleoedd ers ei ychwanegu, a than hynny fe'i hepgorir
- `games`, lle mae'r API yn sôn am gemau'r chwaraewr (gweler [gemau chwaraewr](#world-ranking-player-games))
- `archivedAt`, pryd yr archifwyd y chwaraewr, neu `null`
- `changedAt`, ac `etag`, wedi'i wneud o'r hyn y mae'r chwaraewr yn ei ddweud

a `total`, `page`, `pageSize` a `next`, fel sydd gan dwrnameintiau blwyddyn. Gofynnir am y rhestr eto gyda'r `ETag` a anfonodd, a'i hatebir â `304` lle nad oes dim wedi newid. Mae chwaraewr y mae'r safleoedd yn rhoi'r gorau i'w restru yn dal i gael ei restru, gydag `archivedAt`, fel y gellir dweud wrth ap a'i cadwodd ei fod wedi mynd. Yr `id` yw'r hyn i'w gadw: gall y safleoedd newid rhif chwaraewr, a'r `id` yw'r hyn sy'n aros yn eiddo i'r un chwaraewr.

Pan ofynnir amdani heb `page`, mae'r rhestr yn diweddaru'r enwau yn gyntaf o wefan ei hun safleoedd y byd, unwaith yr awr ar y mwyaf ar gyfer pob camp. Pan ofynnir am dudalen yn ôl rhif, y gyntaf yn gynwysedig, dim ond yr hyn y mae'r wefan wedi'i gadw y mae'n ei ddweud, fel nad yw ap sy'n dilyn y tudalennau yn peri darllen gwefan y safleoedd ar gyfer pob un. Lle na ellir darllen gwefan y safleoedd, yr enwau yw rhai'r tro diwethaf y'u diweddarwyd.

Gwrthodir cais a wrthodir â `code` sy'n dechrau â `WorldRankingPlayers.` ar gyfer Association Croquet, fel `WorldRankingPlayers.PageNotWhole`, ac â `GolfCroquetWorldRankingPlayers.` ar gyfer Golf Croquet, a `field`.

## Gemau chwaraewr safleoedd y byd {#world-ranking-player-games}

`GET /api/v1/ac/world-ranking-players/{id}/games` a `GET /api/v1/gc/world-ranking-players/{id}/games`

Y `id` yw'r rhan o `id` y chwaraewr sy'n dod ar ôl y slaes, fel y mae `games` yn y rhestr uchod yn ei rhoi. Mae'n rhestru gemau'r gamp honno y mae'r chwaraewr wedi'u chwarae, boed mewn bloc, system Swisaidd, twrnamaint ag ymadael neu brawf, ac a chwaraeodd drosto'i hun neu dros dîm. Mae'n cymryd `changedSince`, `page` a `pageSize` fel y mae'r rhestr o chwaraewyr, ac yn ateb gyda `games`, yn y drefn yr ychwanegwyd hwy, pob un o ochr y chwaraewr:

- `id`, `tournamentId` a `competitionId`
- `won`, a enillodd y chwaraewr, sy'n `false` am gyfartal, a `drawn`
- `score`, un'r chwaraewr, ac `opponentScore`, y ddau fel y'u teipiwyd, fel `26tp`
- `opponentName`, fel y mae'r safleoedd yn ei enwi lle mae'r gwrthwynebydd yn chwaraewr safleoedd y byd ac fel arall fel y mae'r twrnamaint yn ei gadw, ac `opponentId`, `id` y gwrthwynebydd yn y rhestr uchod, neu `null` lle nad yw'n un
- `archived` a `withdrawn`: rhestrir gêm o gystadleuaeth neu dwrnamaint wedi'i archifo, neu gêm wedi'i harchifo neu ei thynnu'n ôl, ac mae'n dweud hynny, fel y gall ap a'i cadwodd roi'r gorau i'w chyfrif
- `addedAt`, neu `null` am gêm a ychwanegwyd cyn i'r wefan gofnodi pryd, a `changedAt`
- `etag`

a `total`, `page`, `pageSize` a `next`. Mae gêm yn eiddo i'r chwaraewr pan mai'r chwaraewr hwnnw yw un o chwaraewyr twrnamaint yn y gamp honno. Mae'r wefan yn canfod pa chwaraewr safleoedd y byd yw chwaraewr twrnamaint yn ôl yr enw y mae'r safleoedd yn ei adnabod. Lle mae'r safleoedd yn rhoi'r enw hwnnw i ddau chwaraewr, fel y mae rhestr Golf Croquet yn ei wneud i chwaraewyr mewn gwledydd gwahanol, mae'n eu gwahaniaethu yn ôl pwy y mae chwaraewr y twrnamaint yn ei gynrychioli, lle mae hynny'n un o'u gwledydd, ac fel arall yn ôl y wlad y chwaraeir y twrnamaint ynddi. Nid yw chwaraewr twrnamaint na all y rhain eu gwahaniaethu yn eiddo i neb, na'i gemau chwaith, ac enwir gwrthwynebydd na all y rhain ei wahaniaethu heb `opponentId`.

Gwrthodir chwaraewr nad yw'r wefan yn ei adnabod â `404` a `WorldRankingPlayers.NotFound`, neu `GolfCroquetWorldRankingPlayers.NotFound` ar gyfer Golf Croquet, nad yw'r un peth â chwaraewr heb gemau, sydd â rhestr wag. Gwrthodir cais a wrthodir oherwydd ei dudalen â `code` sy'n dechrau â `WorldRankingPlayerGames.`, neu `GolfCroquetWorldRankingPlayerGames.` ar gyfer Golf Croquet, a `field`.
