# Koncové body API pro POST

Tyto adresy něco mění. Ty, které jen čtou, jsou v [koncových bodech pro GET](get-endpoints.md). Každá adresa zde je pod `/api/v1` na webu a to, co mění stránky samotného webu, mění tytéž adresy, takže aplikace nemá menší sadu než web. Co platí pro všechny, jako klíče, limity a chyby, je v [nápovědě pro vývojáře aplikací](index.md); kdo smí zapisovat, je [níže](#who-may-write).

Turnaj, soutěž a ostatní se v adrese pojmenují částí svého id za lomítkem: u `tournament/4f2a…` je v adrese `4f2a…`. Tělo požadavku pojmenovává jiné věci stejně, jako to dělá `player` níže, kromě případů, kdy se říká, že jde o celé id.

Tělo posílejte jako JSON s hlavičkou `Content-Type: application/json`. Pole, které chybí, je totéž jako pole prázdné a je tak i odmítnuto. Co se pošle a tato stránka to nezmiňuje, se ignoruje. Odpověď nese `Cache-Control: no-store`.

## Kdo smí zapisovat {#who-may-write}

Požadavek, který něco mění, posílá klíč vytvořený k zápisu (viz [klíče](index.md#keys)) nebo přihlášený člověk. Klíč smí to, co smí účet, pro který vznikl, a nic víc:

- Klíč vytvořený jen ke čtení je odmítnut s `ApiKey.ReadOnly`.
- Klíč vytvořený pro jeden turnaj smí měnit jen ten turnaj. Pro jiný je odmítnut s `ApiKey.LimitedToAnotherTournament` a nesmí vytvořit turnaj, který nepatří žádnému.
- Organizátoři turnaje smějí měnit všechno, co se ho týká.
- Zapisovatelé turnaje smějí dělat to, co se dělá se skóre, a nic jiného: přidat hru, opravit ji, posunout ji, archivovat ji, obnovit ji, neuznat ji a zrušit neuznání. Cokoli jiného v turnaji je jim odmítnuto s `Tournament.NotAManager`.
- Kdokoli jiný je odmítnut s `Tournament.NotAManager` nebo s `Tournament.NotAManagerOrScorer` tam, kde by zapisovatel prošel.

`GET /api/v1/tournaments/{id}/permissions` říká, jakou roli má klíč v turnaji (viz [co smí klíč](get-endpoints.md#permissions)), aby aplikace mohla říct, proč by byl zápis odmítnut, ještě než ho pošle.

## Jak vypadá odpověď {#answers}

Požadavek, který něco vytváří, se odpovídá `201` s `id` nové věci, což je celé její id tak, jak je říkají koncové body pro GET. Požadavek, který mění něco, co existuje, se odpovídá `204` a bez těla. Odmítnutý požadavek se odpovídá jako každá chyba (viz [chyby](index.md#errors)): jeho `code`, na který se aplikace spoléhá, a `field`, kterého se týkal, pokud nějaké bylo.

Poslat požadavek dvakrát není totéž jako jednou: hra přidaná dvakrát jsou dvě hry. Aplikace, které se neřeklo, zda požadavek prošel, si má před dalším odesláním přečíst, co změnil.

## Turnaje {#tournaments}

### Vytvoření turnaje {#create-tournament}

`POST /api/v1/tournaments`

Přijímá `name`, `starts` a `finishes` (zapsané jako `2026-10-03T00:00:00Z`), `format` (kód, viz [formáty](get-endpoints.md#formats)), `sport` (kód, viz [sporty](get-endpoints.md#sports)), `country` (kód, například `au`, viz [země](get-endpoints.md#countries)) a podle potřeby `region` (kód regionu dané země ze stejného seznamu), `subtitle`, `levelTestsDrawn`, `national` a `international`, z nichž každé z posledních tří je `true` nebo `false`. Odpovídá `201` s `id` a `address`, což je místo, kde ho web ukazuje.

### Změna turnaje {#change-tournament}

`PATCH /api/v1/tournaments/{id}`

Přijímá pole, která přijímá vytvoření turnaje, a jen ta, která se mají změnit: na rozdíl od ostatních požadavků na této stránce pole, které chybí, zůstává, jak bylo, takže aplikace nemusí znát vše o turnaji, aby ho přejmenovala. Turnaj si při přejmenování ponechává svou adresu, takže ho lze vytvořit pod názvem, který dá požadovanou adresu, a pak přejmenovat; změna roku, kdy začíná, nebo jeho sportu ho přesune. Odpovídá `200` s `id` a `address`, což je místo, kde ho web nyní ukazuje.

Pole `country` poslané bez `region` umístí turnaj do žádného z regionů dané země. Změna, která nepošle žádné z těchto polí, je odmítnuta s `UpdateTournament.NothingSent`, aby změna, jejíž každé pole bylo napsáno špatně, nebyla zodpovězena, jako by byla provedena.

### Archivace nebo obnovení turnaje {#tournament-actions}

`POST /api/v1/tournaments/{id}/archive`

`POST /api/v1/tournaments/{id}/restore`

Nepřijímají tělo a odpovídají `204`.

### Přidání poznámky organizátora {#notes}

`POST /api/v1/tournaments/{id}/notes`

Přijímá `title` a `description`. Odpovídá `201` s `id` poznámky. Popis smí mít až 750 000 znaků a požadavek smí být tak velký, jak je k tomu třeba.

### Úprava nebo smazání poznámky organizátora {#edit-note}

`POST /api/v1/tournaments/{id}/notes/{note}/edit`

Přijímá `title` a `description` jako přidání poznámky a nahradí jimi to, co poznámka měla. Odpovídá `204`.

`POST /api/v1/tournaments/{id}/notes/{note}/delete`

Nepřijímá tělo a odpovídá `204`.

`note` je část id poznámky za `manager-note/`, jak ji uvádějí [vypsané poznámky](get-endpoints.md#notes). Poznámka, kterou turnaj nemá, je odmítnuta s `EditManagerNote.NoSuchManagerNote` nebo `DeleteManagerNote.NoSuchManagerNote` a už smazaná s `ManagerNote.Deleted`.

## Lidé, kteří mají v turnaji roli {#people}

`POST /api/v1/tournaments/{id}/scorers`

`POST /api/v1/tournaments/{id}/managers`

Udělají z někoho zapisovatele nebo organizátora. Přijímají `emailAddress`, e-mailovou adresu jeho účtu, a odpovídají `204`.

`POST /api/v1/tournaments/{id}/scorers/{account}/remove`

`POST /api/v1/tournaments/{id}/managers/{account}/remove`

Zapisovatele nebo organizátora odeberou. Nepřijímají tělo a odpovídají `204`. `account` je část id účtu za `account/`.

## Soutěže {#competitions}

### Přidání soutěže {#add-competition}

`POST /api/v1/tournaments/{id}/competitions`

Přijímá `kind`, jedno z `block`, `swiss`, `knockout` nebo `losers-knockout`, a `name`, a pak to, co má její druh:

- Blok přijímá `bestOf` a `rounds` (kolikrát hraje každý s každým) a může přijmout `tieBreak`.
- Švýcarský systém přijímá `bestOf`.
- Pavouk přijímá `places` a `rounds`, seznam s tím, na kolik her se hraje v každém kole, a může přijmout `losers`, seznam pavouků poražených, které se vytvoří spolu s ním, každý s `name` a `round`.
- Pavouk poražených přijímá `from`, soutěž, jejíž poražené bere, a `round`, z něhož je bere.

Blok, švýcarský systém a pavouk mohou také přijmout, jak se hrají a počítají: `handicap`, `drawsAllowed`, `worldRankings` a `advantage`, každé `true` nebo `false`, a `maximumHoops`, číslo, nebo `null` pro žádné maximum. Soutěž, která říká `advantage`, je odmítnuta s `Advantage.NotOffered`, dokud web Advantage Golf Croquet nenabízí. Odpovídá `201` s `id` soutěže.

### Přidání testu {#add-test}

`POST /api/v1/tournaments/{id}/tests`

Test je zápas mezi dvěma týmy v týmovém turnaji. Přijímá `firstTeam` a `secondTeam`, každé id týmu za `team/`, `starts` a `finishes`, `expectedMatches`, `bestOf`, `group` a stejná pravidla jako soutěž. Odpovídá `201` s jeho `id`, což je id soutěže.

### Oprava testu {#correct-test}

`POST /api/v1/tournaments/{id}/tests/{test}/correct`

Přijímá vše, co přijímá přidání testu, řečené znovu, místo toho, co test měl. `test` je část jeho id za `competition/`. Týmy testu se nemění, jakmile má hry. Odpovídá `204`.

### Změna soutěže {#change-competition}

`POST /api/v1/tournaments/{id}/competitions/{competition}/change`

Přijímá to, co přijímá přidání soutěže jejího druhu, včetně jejího `kind`, řečené znovu, místo toho, co měla. Jiným druhem se soutěž tímto nestane. Odpovídá `204`.

### Změna soutěže na jiný druh {#change-competition-kind}

`POST /api/v1/tournaments/{id}/competitions/{competition}/kind`

Přijímá to, co přijímá přidání soutěže nového druhu, a změní ji na tento druh, což jde jen u soutěže bez her. Soutěž poslaná s vlastním druhem je odmítnuta s `Tournament.CompetitionAlreadyThatKind` a soutěž s hrami s `Tournament.CompetitionHasGames`. Odpovídá `204`.

### Posunutí, archivace nebo obnovení soutěže {#competition-actions}

`POST /api/v1/tournaments/{id}/competitions/{competition}/up`

`POST /api/v1/tournaments/{id}/competitions/{competition}/down`

`POST /api/v1/tournaments/{id}/competitions/{competition}/move?place=2`

`POST /api/v1/tournaments/{id}/competitions/{competition}/archive`

`POST /api/v1/tournaments/{id}/competitions/{competition}/restore`

Posunou ji v seznamu turnaje o místo nahoru nebo dolů, archivují ji nebo ji obnoví. Nepřijímají tělo a odpovídají `204`. Test se těmito také posouvá, archivuje a obnovuje.

`move` ji dá na místo, které určuje `place`, celé číslo od 1, počítaje soutěže, které se používají, v pořadí turnaje, archivované vynechány. Místo, které není celé číslo od 1 nebo má příliš mnoho číslic na přečtení, je odmítnuto s `Request.Invalid` a místo za posledním s `Tournament.NoSuchPlace`.

## Hráči soutěže {#competition-players}

### Přihlášení hráče {#enter-player}

`POST /api/v1/tournaments/{id}/competitions/{competition}/players`

Přihlásí do soutěže jednoho z hráčů turnaje. Přijímá `player`, část id hráče turnaje za `tournament-player/`. Odpovídá `201` s `id`, což je id hráče v soutěži, ne v turnaji.

Bye do pavouka se přihlásí tak, že se pošle `player` jako `00000000-0000-0000-0000-000000000000`.

Může přijmout i `place`, celé číslo od 1: hráč nebo bye se dá na to místo v pořadí soutěže a ten, kdo tam byl, i všichni za ním se posunou o místo dál. Bez něj jde hráč tam, kam ho staví jeho pořadí v turnaji, a bye jde na konec. Místo, které není celé číslo od 1, je odmítnuto s `Request.Invalid` a místo za tím, které následuje po posledním přihlášeném, s `Competition.NoSuchPlace`. Chcete-li rozlosování udělat přesně tak, jak má být, přihlaste každého hráče a bye popořadě, každého s jeho místem.

### Posunutí, odstoupení, vrácení nebo odebrání hráče {#competition-player-actions}

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/up`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/down`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/move?place=3`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/withdraw`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/unwithdraw`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/remove`

Posunou hráče o místo nahoru nebo dolů, dají ho na jiné místo, nechají ho odstoupit, zruší jeho odstoupení nebo ho odeberou ze soutěže. `player` je část jeho id v soutěži za `competition-player/`. Nepřijímají tělo a odpovídají `204`.

`move` dá hráče nebo bye na místo, které určuje `place`, celé číslo od 1, počítaje každého hráče a bye v pořadí soutěže, odstoupivší hráče také, tak jak je uvádějí [hráči soutěže](get-endpoints.md#competition-players). Místo, které není celé číslo od 1, je odmítnuto s `Request.Invalid` a místo za posledním s `Competition.NoSuchPlace`.

Každý bye v soutěži má stejné id, takže bye se rozlišuje podle `order`, celého čísla připojeného k adrese jako `?order=2`. Cokoli jiného je odmítnuto s `Request.Invalid`.

### Co si hráč přenáší {#carry-forward}

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/carry-forward`

Přijímá sedm údajů, které si hráč může přenést do soutěže: `matchWins`, `matchLosses`, `gameWins`, `gameLosses`, `hoopsFor`, `hoopsAgainst` a `netSf`, každý tak, jak byl napsán, jako text. Všech sedm se říká pokaždé a údaj ponechaný prázdný nepřenáší nic. Každý je celé číslo od 0, kromě `netSf`, který smí být pod 0. Údaj, který porušuje pravidlo, je odmítnut s `code` začínajícím `CarryForward.`, například `CarryForward.MatchWinsBelowZero` nebo `CarryForward.GameWinsNotWhole`. Odpovídá `204`.

## Hry soutěže {#games}

### Přidání hry {#add-game}

`POST /api/v1/tournaments/{id}/competitions/{competition}/games`

Přijímá `winner` a `loser`, každého jako část id hráče soutěže za `competition-player/`, a skóre. Hráči testu nejsou jeho vlastní, takže u testu je každý celým id hráče z jednoho z jeho týmů, jako `team-player/…`.

Skóre je takové, jaké soutěž vede:

- `winnerScore` a `loserScore`, tak jak byly zadány, například `26` nebo `26tp`.
- U soutěže hrané jako Advantage Golf Croquet místo nich `winnerHoops`, `winnerTarget`, `loserHoops` a `loserTarget`: branky, které každá strana získala, a branky, do kterých se hrálo. `w` za jedním z nich, jako `"3w"`, říká, že ta strana vyhrála tam, kde jsou zlomky stejné.

Požadavek s druhem skóre, který soutěž nevede, je odmítnut s `Game.AdvantageScoreTyped` nebo `Game.HoopsAndTargetsNotAdvantage`. Odpovídá `201` s `id` hry.

### Oprava hry {#correct-game}

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/correct`

Přijímá skóre jako přidání hry a tam, kde se změnili, `winner` a `loser`. Hráč, který není poslán, je ten, který ve hře už je. `game` je část jejího id za `game/`. Odpovídá `204`.

### Posunutí, archivace, obnovení nebo neuznání hry {#game-actions}

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/up`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/down`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/archive`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/restore`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/withdraw`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/unwithdraw`

Posunou skóre testu o místo nahoru nebo dolů, archivují hru nebo ji obnoví, neuznají ji (byla odehrána a nic se nepočítá) nebo zruší její neuznání. Nepřijímají tělo a odpovídají `204`. Tyto a dva výše smí zapisovatel.

## Hráči turnaje {#tournament-players}

### Přidání hráče {#add-tournament-player}

`POST /api/v1/tournaments/{id}/players`

Přidá do turnaje hráče. Přijímá `name` a může přijmout `representing`, `handicap`, `flag` a `worldRankingName`; co chybí nebo je prázdné, zůstane neuvedeno. Odpovídá `201` s `id` hráče, což je celé jeho id, jak ho uvádějí koncové body pro GET. Hráč bez jména nebo se jménem hráče, který už v turnaji je, je odmítnut. Hráč se do soutěže [přihlásí](#enter-player) částí tohoto `id` za `tournament-player/`.

### Oprava hráče {#correct-tournament-player}

`POST /api/v1/tournaments/{id}/players/{player}/correct`

Přijímá to, co přijímá přidání hráče, řečené znovu, místo toho, co hráč měl, a může přijmout `worldRankingPlayerId`, id hráče světového žebříčku, kterým je. `player` je část jeho id za `tournament-player/`. Odpovídá `204`.

### Posunutí, archivace nebo obnovení hráče {#tournament-player-actions}

`POST /api/v1/tournaments/{id}/players/{player}/up`

`POST /api/v1/tournaments/{id}/players/{player}/down`

`POST /api/v1/tournaments/{id}/players/{player}/move?place=2`

`POST /api/v1/tournaments/{id}/players/{player}/archive`

`POST /api/v1/tournaments/{id}/players/{player}/restore`

Posunou jednoho z hráčů turnaje o místo nahoru nebo dolů, nebo ho archivují či obnoví. `player` je část jeho id za `tournament-player/`. Nepřijímají tělo a odpovídají `204`.

`move` dá hráče na místo, které určuje `place`, celé číslo od 1, počítaje hráče, kteří se používají, v pořadí turnaje, archivované vynechány. Místo, které není celé číslo od 1 nebo má příliš mnoho číslic na přečtení, je odmítnuto s `Request.Invalid` a místo za posledním s `Tournament.NoSuchPlace`.

## Týmy turnaje {#teams}

### Přidání týmu {#add-team}

`POST /api/v1/tournaments/{id}/teams`

Přijímá `name` a `shortName` a může přijmout `flag`. Odpovídá `201` s `id` týmu.

### Přidání hráče do týmu {#add-team-player}

`POST /api/v1/tournaments/{id}/teams/{team}/players`

Přijímá `name` a může přijmout `worldRankingName`. Odpovídá `201` s `id` hráče.

### Oprava týmu {#correct-team}

`POST /api/v1/tournaments/{id}/teams/{team}/correct`

Přijímá `name` a `shortName` a může přijmout `flag`, místo toho, co tým měl. `team` je část jeho id za `team/`. Odpovídá `204`.

### Oprava hráče týmu {#correct-team-player}

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/correct`

Přijímá `name` a může přijmout `worldRankingName` a `worldRankingPlayerId`, místo toho, co hráč měl. `player` je část jeho id za `team-player/`. Odpovídá `204`.

### Posunutí, archivace nebo obnovení týmu {#team-actions}

`POST /api/v1/tournaments/{id}/teams/{team}/up`

`POST /api/v1/tournaments/{id}/teams/{team}/down`

`POST /api/v1/tournaments/{id}/teams/{team}/archive`

`POST /api/v1/tournaments/{id}/teams/{team}/restore`

Nepřijímají tělo a odpovídají `204`.

### Posunutí, archivace nebo obnovení hráče týmu {#team-player-actions}

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/up`

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/down`

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/archive`

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/restore`

`player` je část jeho id za `team-player/`. Nepřijímají tělo a odpovídají `204`.
