# Wat is nuut vir toernooibestuurders

## Vrygestel 2026-12-31

### Die toernooi

- **'n Knoppie wat twee keer gedruk word, doen die ding een keer.** 'n Dubbelklik op 'n knoppie soos **Argiveer** of **Op** kon die verandering twee keer stuur, en die webwerf het dan gesê dat dit nie bewaar kon word nie, al was dit reeds, of 'n speler twee plekke geskuif. 'n Tweede druk word nou verbygegaan totdat die eerste klaar is en die lys weer gelees is. As 'n knoppie lyk of dit niks doen nie, wag 'n oomblik en druk dit weer. As dit steeds niks doen nie, soos kan gebeur waar jou verbinding halfpad verbreek is, laai die bladsy weer.

- **'n Vraag word nie gevra terwyl iets anders gedoen word nie.** **Verwyder** en **Trek terug** op 'n kompetisie se **Spelers**-oortjie, en **Argiveer** op dié van die toernooi, wag totdat die laaste verandering klaar is voordat hulle vra of jy seker is, sodat die antwoord oor die speler gaan wat jy gedruk het.

### Kompetisies

- **'n Blok se rondtes word op naam gekies.** **Rondtes** is nou 'n keuse tussen **Enkele rondte-robyn**, **Dubbele rondte-robyn** en **Driedubbele rondte-robyn**, waar dit 'n getal was om te tik. 'n Blok wat reeds meer as drie rondtes het, behou hulle tensy jy een van dié kies.

- **'n Speler wat nie bygevoeg kan word nie, bly gekies,** met die rede daaronder, sodat jy kan sien oor wie dit gaan. Die volgende speler kan gekies word terwyl die vorige nog bygevoeg word, en gaan nie meer verlore wanneer die lys terugkom nie.

### Uitslae

- **Poorte en Teiken kan volledig gelees word** in die **Voeg uitslag by**-dialoog van 'n Advantage-kompetisie, waar albei woorde afgesny was. Op 'n smal foon het die speler 'n eie reël daarbo.

- **Die hulp sê hoe 'n kompetisie as Advantage Golf Croquet gespeel word,** in [Kompetisies](../tournament-managers/standard-tournament/competitions.md), en [hoe die uitslae ingevoer word](../tournament-managers/standard-tournament/scores.md#entering-an-advantage-score).

### Jou rekening

- **Om 'n pad terug in jou rekening te vra, het skrip nodig,** soos registrasie, omdat die bladsy nou Google reCAPTCHA gebruik om 'n mens van 'n program te onderskei.

### Toepassings

- **'n Toepassing kan meer doen van wat jy hier doen.** Met jou sleutel kan dit bestuurdernotas lees, wysig en skrap, die telers, die spanne en hul spelers lys, spelers, spanne en toetse korrigeer, 'n kompetisie verander of dit 'n ander soort maak, en sê wat 'n speler oordra. 'n Teler se sleutel mag steeds net doen wat met uitslae gedoen word. [Die GET-eindpunte](../api/get-endpoints.md#managers-only) en [die POST-eindpunte](../api/post-endpoints.md) sê hoe.

- **'n Toepassing kan [die toernooie waarna jy omsien](../api/get-endpoints.md#my-tournaments) lys,** sodat jy een kan kies eerder as om sy adres te tik.

## Vrygestel 2026-12-20

### Jou rekening

- **'n Nuwe wagwoord laat jou API-sleutels ophou werk.** As jy een stel met die skakel wat 'n vergete wagwoord stuur, of dit op jou profiel verander, word elke API-sleutel van jou rekening herroep, sodat 'n toepassing waaraan jy 'n sleutel gegee het, 'n nuwe een moet kry. Die bladsy of die e-pos wat volg, sê so, en die sleutels bly in jou lys, gemerk as herroep.

- **Die [privaatheidsverklaring](../privacy.md) sê wie jou naam sien:** die ander bestuurders van jou toernooie, die wêreldranglysbeamptes van hul sport en die webwerf se administrateurs, en almal, op kommentaar wat jy skryf.

### Wat die publiek sien

- **Hierdie jaar se toernooie is een druk van elke bladsy af,** met **Toernooie** tussen die skakels, en op 'n foon in die vasgepende balk langs die huisie.

- **'n Nota of kommentaar waarvan 'n reël met twee beurtnommers begin, word gewys.** 'n Reël soos "1. 1. Sam roquets Alex" het gekeer dat die hele nota gewys word. Dit word nou gewys soos dit geskryf is.

- **Die [privaatheidsverklaring](../privacy.md) praat ook met spelers,** en sê wat van hulle gehou word en wie dit sien, en hoe 'n speler kan vra dat hul naam afgehaal word.

### Toepassings

- **'n Toepassing kan 'n toernooi by sy adres vind en sy besonderhede verander.** `GET .../tournaments/at/{year}/{sport}/{slug}` antwoord met die toernooi by daardie adres, en [`PATCH .../tournaments/{id}`](../api/post-endpoints.md#change-tournament) verander net die velde wat gestuur word, sodat 'n toernooi wat onder een naam geskep is, hernoem kan word en sy adres behou.

- **'n Toepassing wat met jou eie aanmelding werk, kan vra wat jy mag doen** in 'n toernooi, en wat dit lees, word teen jou rekening getel eerder as om gedeel te word met almal by sy adres.

- **'n Kompetisie se spelle sê vir 'n bestuurder of teler of hul spelers verander kan word,** as `playersChangeable`, sodat 'n toepassing vooraf weet of 'n regstelling geweier sal word.

## Vrygestel 2026-12-18

### Die toernooi

- **Spelers en kompetisies kan in volgorde gesleep word.** Op die toernooi se **Spelers**- en **Kompetisies**-oortjies, en op 'n kompetisie se **Spelers**-oortjie, sleep 'n handvatsel aan die begin van elke ry dit met 'n muis of 'n vinger na 'n ander plek, in een skuif, in plaas van 'n druk op **Op** of **Af** vir elke plek. Los dit waar dit begin het, of druk Escape, en niks skuif nie. Die handvatsel word aangebied waar **Op** en **Af** is, en hulle bly vir die sleutelbord.

### Spelers

- **Elke wêreldranglysspeler wat aangebied word, sê die land waarvandaan hulle is,** sodat twee spelers van dieselfde naam uitmekaar geken kan word, en twee Golf Croquet-spelers van dieselfde naam word as twee aangebied.

- **'n Wêreldranglysnaam volg 'n naam wat tot 'n ander naam verander is.** Waar jy 'n speler se naam verander na een wat geen woord met die naam wat hulle gehad het gemeen het nie, ongeag hoofletters en aksente, volg die wêreldranglysnaam dit, soos dit reeds 'n regstelling van 'n naam wat die ranglyste nie ken, gevolg het. Dit gaan terug sodra die naam weer 'n regstelling is, en 'n wêreldranglysnaam wat jy self ingetik het, word nooit verander nie.

- **'n Wêreldranglysnaam wat uit die aanbiedings gekies is, word aan daardie wêreldranglysspeler gekoppel,** sodat wanneer die wêreldranglyste hulle hernoem, elke speler wat daaraan gekoppel is, saam met hulle hernoem word. Die **Ranglyste**-oortjie lys elke hernoeming wat die webwerf gedoen het, met die name voor en na en die dag, sodat 'n bestuurder wat 'n wêreldranglysnaam verander sien, kan sien hoekom.

### Kompetisies

- **Die Ranglyste-oortjie begin deur te sê watter kompetisies die ranglyslêer uitlaat, en hoekom:** gespeel onder handicap, gelykop uitslae toegelaat, Advantage Golf Croquet, of nie aangekruis om na die wêreldranglyste te tel nie. Waar niks uitgelaat word nie, sê dit "Alle kompetisies is ingesluit." 'n Wêreldranglysbeampte, wat nie die **Kompetisies**-oortjie gewys word nie, kan nou 'n fout onderskei van 'n keuse.

- **'n Blok se rooster wys wat elke speler oorgedra het,** in 'n groep kolomme met die kop **Oorgedra** tussen die spelers se kolomme en die totale, waar iemand in die blok iets oordra. 'n Telling wat as 0 oorgedra is, wys as 0, en een wat nooit oorgedra is nie, is leeg. In 'n blok van enkelspelle waar 'n speler wedstrydoorwinnings oordra wat nie hul speloorwinnings is nie, gee die rooster **Wedstryde**, **Oorwinnings** en **Netto hoepels**.

- **'n Advantage-kompetisie dra netto SF% oor, en nie hoepels nie.** 'n Hoepel wat oorgedra is, is nie 'n persentasiepunt nie, so dit tel nie meer na netto SF% in 'n Advantage-blok of Switsers nie. Die **Dra oor**-dialoog van 'n Advantage-kompetisie vra vir netto SF% in plaas van hoepels, wat onder 0 kan wees, en 'n Advantage-blok se rooster wys dit onder **Netto SF%**. Die stoor van die dialoog behou enige telling wat hy nie vra nie.

### Wat die publiek sien

- **'n Toernooi se naam rol weg met die bladsy,** op 'n strook onder die vasgepende groen balk, sodat 'n lang naam nie meer twee of drie reëls van elke skerm neem nie.

- **Op 'n foon is die weg huis toe langs die kieslysknoppie,** in die vasgepende balk.

- **Lesers kan 'n toernooi uit Jou onlangse toernooie verwyder,** met die kruisie aan die einde van sy ry.

- **Spanje se streke is sy outonome gemeenskappe,** waar hulle voorheen provinsies was. 'n Toernooi wat in 'n provinsie gehou word, is in daardie provinsie se gemeenskap.

### Toepassings

- **'n Kompetisie se spelers en byes kan gelees word, en op 'n plek gesit word.** `GET .../competitions/{competition}/players` lys hulle in die kompetisie se volgorde, elk met sy plek van 1 af getel. 'n Speler of 'n bye kan op 'n plek ingevoer word, en reguit na een geskuif word met `move?place=n`, sodat 'n toepassing wat sy eie uitklopskema maak, die byes kan sit waar die skema hulle het. 'n Toernooi se spelers en kompetisies kan op dieselfde manier na 'n plek geskuif word.

- **'n Toernooi se spelers word in die toernooi se volgorde gelees,** elk met `position`, en 'n blok se stand sê in watter ry van sy rooster elke speler is, as `displayOrder`.

## Vrygestel 2026-12-14

- **Die webwerf is van TypeScript na Rust omgeskakel, vir beter werkverrigting.**

### Kompetisies

- **'n Kompetisie se soort kan verander word totdat 'n spel daarin gehou word.** **Wysig** vra nou die soort, so 'n blok, 'n uitskakeling of 'n Switsers kan enige van die ander gemaak word, met sy nuwe vorm, eerder as om geargiveer en weer bygevoeg te word. Sodra 'n spel daarin gehou word, word die verandering geweier. 'n Verloorders-uitskakeling se soort word nie aangebied nie.

- **Daar word oor 'n walkover gevra, hoe dit ook al geskryf word.** "wo", "walkover", "walk over" en "walk-over" in 'n telling maak nou die dialoog oop wat vra of die opponent onttrek moet word, soos "w/o" gedoen het. Dit is die Engelse woorde wat die webwerf soek. Woorde wat net die letters bevat, soos "two" of "won", doen dit nie.

- **Die Uitslae-oortjie wys Wysig se potlood en Argiveer se asblik op 'n foon.** Die knoppies is as leë blokkies geteken.

### Wat die publiek sien

- **'n Speler se naam en wat van hulle bekend is, word elk heel gehou.** Hul voorgee, wat hulle verteenwoordig en hul vlag word nooit oor reëls gebreek nie. Op 'n foon kom dit op 'n ry onder die naam; op enigiets wyer staan dit langs die naam waar daar plek is. 'n Speler wat onttrek het, het dit alles deurgehaal.

- **Waar albei spelers van 'n uitklopwedstryd onttrek het, stuur die openbare bladsy die een deur wat later onttrek het,** soos die kompetisie doen.

- **Lesers kan uit die voetskrif aan die administrateur skryf,** by die naam in die kopieregreël, vir 'n vraag wat nie 'n fout is nie.

## Vrygestel 2026-11-25

### Die toernooi

- **Daar word gevra voordat 'n toernooi met 'n toetsagtige naam gestoor word.** As jy 'n toernooi maak met die hele woord "test", "testing", "trial", "fake" of "dummy" in sy naam, gaan daar eers 'n dialoog oop wat sê die toernooi sal vir almal bewaar en gelys word, en wat skakel na die probeerwebwerf, waar 'n toets tuishoort. **Stoor hierdie toernooi** maak dit, en **Kanselleer** laat die vorm soos jy dit getik het. Dit word nie op 'n probeerwebwerf gevra nie, en ook nie as 'n toernooi verander word nie.

### Kompetisies

- **'n Walkover wat as 'n uitslag getik is, vra of die teenstander teruggetrek moet word.** As jy **Voeg spel by** druk op 'n uitslag met "w/o" daarin, gaan 'n dialoog oop wat die verloorder noem: **Trek teenstander terug**, **Voeg uitslag by** of **Kanselleer**. Die teenstander terugtrek voeg geen spel by nie en maak die uitslagdialoog leeg vir die volgende een. 'n Teruggetrokke speler speel nie meer nie, en die spelle wat hy nie gespeel het nie word sonder hom besluit, wat beter tel as 'n spel wat nooit gespeel is nie. Daar word net gevra vir 'n nuwe uitslag, en nie in 'n toets- of Advantage-kompetisie nie.

### Toepassings

- **Die API is nou `v1`.** 'n Toepassing se adresse is by `/api/v1` waar hulle by `/api/v0` was. 'n Toepassing wat reeds `/api/v0` roep, word deur 'n aanstuur na die nuwe adres gestuur en werk dus voort, maar dit moet verander word, want die aanstuur kan weggeneem word.

## Vrygestel 2026-11-24

### Kompetisies

- **'n Blok se opsomming gee ook netto spelle.** Waar 'n blok se wedstryde die beste van meer as een spel is, gee die opsomming oorwinnings, verliese, netto spelle en netto hoepels, want netto spelle besluit 'n gelykopuitslag voor hoepels. Die opsomming sê nie meer hoe sy spelers gerangskik word nie.

- **'n Kompetisie se teël in die afdelingsbalk is so breed soos sy naam.** 'n Kort naam het nie meer 'n teël so breed soos 'n lang een nie.

### Toepassings

- **'n Sleutel kan nou dinge verander.** 'n Sleutel wat gemaak is om te lees en te skryf, mag in 'n toernooi doen wat die rekening waarvoor dit gemaak is, mag doen: 'n bestuurder se sleutel alles, en 'n teler se sleutel wat met tellings gedoen word en niks anders nie. Maak een onder **API-sleutels** in jou rekening, beperk dit tot een toernooi as jy wil, en herroep dit enige tyd. **Die API se POST-eindpunte** in die hulp sê wat 'n toepassing mag stuur. Hulle word nog gevestig, en sommige sal weggeneem word. Hou 'n sleutel so geheim soos 'n wagwoord.

## Vrygestel 2026-11-22

### Die toernooi

- **Nieu-Seeland se kroketstreke kan gekies word.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury en die ander streke waarin Nieu-Seeland se nasionale toernooie verdeel word, is as die streek van 'n toernooi gelys, langs die provinsies.

- **Die e-pos oor 'n nasionale of internasionale status wat verwyder is, sê dit.** Wanneer die administrateur die status van 'n toernooi af wegneem, sê die e-pos aan sy bestuurders nou dat dit verwyder is, en vra jou om te sê hoekom jy nie saamstem nie, as jy nie saamstem nie. Dit gee die Australian Open as voorbeeld van 'n nasionale geleentheid, en die WCF Association Croquet Singles as 'n internasionale een.

### Spelers

- **'n Wêreldranglysnaam wat die wêreldranglys nie ken nie, volg 'n gekorrigeerde naam.** As jy 'n naam reggemaak het, het die **Wêreldranglys-spelernaam** soos dit was gebly, so 'n speler wat as "aaa" bygevoeg en na "Tim Murphy" reggemaak is, was steeds in die ranglys as "aaa" bekend. Waar die ranglys nie die naam ken waarmee die speler oopgemaak is nie, word dit nou die gekorrigeerde naam terwyl jy dit tik, totdat jy self in die wêreldranglysnaam tik. 'n Naam wat die ranglys ken, wat deur die regmerkie daarnaas gewys word, bly.

- **'n Voorgee word as die getal gewys wat dit is.** Die lys spelers wys "4" vir 'n voorgee wat jy as "4.0" getik het en "4" vir "+4". 'n Voorgee met 'n breuk, soos "-1.5", word gewys soos dit is. Jy kan dit steeds met 'n teken of 'n punt tik.

### Toepassings

- **'n Toepassing kan jou toernooie uit die werf se API lees.** Die werf het 'n openbare API (kyk **Hulp vir toepassingontwikkelaars**), wat vir eers net lees. Jy kan 'n sleutel onder **API-sleutels** in jou rekening maak om 'n toepassing 'n eie kwota te gee: dit kan gemaak word om net te lees, of om te lees en te skryf, dit kan tot een toernooi beperk word, en jy kan dit te eniger tyd herroep. Hou 'n sleutel so geheim soos 'n wagwoord.

### Wat die publiek sien

- **Die komende toernooie op die tuisblad sluit 'n toernooi in wat in die laaste twee dae begin het.** 'n Toernooi word gelys van sestig dae voordat dit begin tot die dag waarop dit eindig, maar een wat meer as twee dae gelede begin het, word uitgelaat. Dus kan dit op die dae waarop dit gespeel word gevind word voordat iemand 'n spel daarin aangeteken het, en ná die eerste twee dae is dit by die onlangse uitslae sodra 'n spel bygevoeg is.

- **'n Uitklopkompetisie sê waarvan elke ronde se wedstryde die beste is.** Bo elke ronde van 'n uitklopkompetisie se rooster, en onder elke ronde se naam in die opsomming, staan nou "Beste van 3", of wat jy vir daardie ronde gekies het, sodat niemand die tellingblokkies hoef te tel om dit te weet nie. Kyk [Wat die publiek sien](../tournament-managers/standard-tournament/what-the-public-sees.md).

## Vrygestel 2026-11-15

### Die toernooi

- **Die twee merkblokkies vir 'n nasionale of 'n internasionale byeenkoms is onder "Opsioneel" in 'n blokkie geplaas.** Op die bladsy wat 'n toernooi skep of verander, was **Byeenkoms op nasionale vlak** en **Byeenkoms op internasionale vlak** die enigste dinge wat onder die subtitel gevra is, en sommige mense het hulle vir 'n keuse aangesien wat gemaak moes word. 'n Toernooi hoef geen van die twee te wees nie, en die blokkie sê dit nou. Die woord is by elke taal van die webwerf gevoeg, en die vertalings anders as Engels het 'n moedertaalleser se oog nodig.

- **'n Toernooi wat net as 'n toets gemaak is, kan deur die administrateur geargiveer word, wat jou sê.** Iemand wat die webwerf leer ken, maak soms 'n toernooi op die regte webwerf wat nooit meer as 'n toets was nie. Die administrateur kan dit nou argiveer en sy bestuurders per e-pos laat weet, met 'n probeerwebwerf genoem om op te oefen. Niks word uitgevee nie, so 'n geargiveerde toernooi kan herstel word. Bestuurders wat hul rekeninge vergeet het, en puntehouers, kry nie 'n e-pos nie.

### Spelers

- **'n Dubbelspelpaar kan ook met 'n skuinsstreep, 'n plusteken of die Engelse woord "and" geskryf word, nie net met 'n ampersand nie.** "Sam Someone / Alex Another" is dieselfde paar as "Sam Someone & Alex Another". Die woord "and" tel net as dit alleen staan, so 'n naam soos "Sam Anderson" word nie vir 'n paar aangesien nie. Waar 'n paar in 'n Switsers of 'n blok gespeel word, word dit in 'n Switsers-uitslag as "T. Murphy & A. Sharpe" gesê, en as "TM&AS" bo-aan 'n blokrooster.

## Vrygestel 2026-11-11

### Die toernooi

- **Die naam van 'n toernooi stel die name voor wat die webwerf reeds het.** 'n Toernooi is dikwels deel van 'n reeks wat elke jaar onder byna dieselfde naam gespeel word. Terwyl jy dus in **Naam** tik op die bladsy wat 'n toernooi skep of verander, word die name van die webwerf se toernooie voorgestel. 'n Naam word voorgestel waar dit elke woord het wat jy getik het, in enige volgorde en met enige hoofletters of kleinletters, so "CNSW Bronze" vind "CNSW AC Bronze Medal". Kies een met 'n klik, of met die pyltjiesleutels en Enter, en verander dit soos jy wil. Escape maak die voorstelle toe. 'n Naam word een keer voorgestel, hoeveel toernooie dit ook al het, en 'n toernooi wat jy verander, word nie sy eie naam aangebied nie.

### Kompetisies

- **'n Kompetisie maak oop op sy Uitslae-oortjie sodra 'n spel ingevoer is.** As jy na 'n kompetisie terugkom om meer uitslae in te voer, hoef jy nie meer elke keer **Uitslae** te druk nie. 'n Kompetisie met geen spel in gebruik nie, ook een wie se enigste spel geargiveer is, maak steeds op **Spelers** oop. 'n Teller sien soos voorheen net **Uitslae**.

- **Wanneer 'n kompetisie of 'n toets geargiveer word, kry dit 'n nommer na sy naam, sodat sy naam weer gebruik kan word.** 'n Kompetisie wat as die verkeerde soort gemaak is, moet geargiveer en weer bygevoeg word, en die nuwe een kan nou die naam kry wat die ou een gehad het. As "Block A" geargiveer word, word dit "Block A (1)", met die eerste nommer waarmee geen ander kompetisie se naam eindig nie. Sy adres bly soos dit was, en 'n kompetisie wat herstel word, hou die nuwe naam. 'n Toets wat geargiveer word, kry op dieselfde manier 'n nommer, en bly soos dit was wanneer 'n span se kortnaam verander word. Sien [Kompetisies](../tournament-managers/standard-tournament/competitions.md).

## Vrygestel 2026-11-10

Dit is die belangrikste veranderinge vir mense wat toernooie bestuur. Die [hulp vir toernooibestuurders](../tournament-managers/index.md) het al die besonderhede.

### Spelers

- **Spelers word een keer in die toernooi ingevoer.** Voorheen is spelers binne elke kompetisie bygevoeg. Nou is die toernooi se **Spelers**-oortjie waar jy hulle byvoeg, regstel, rangskik en argiveer, en 'n speler wat daar reggestel word, word in elke kompetisie waarin hy is en op elke openbare bladsy reggestel. Sien [Spelers](../tournament-managers/standard-tournament/players.md).

- **Baie spelers kan gelyk bygevoeg word.** Druk op die **Spelers**-oortjie op **Voeg spelers by**, langs **Voeg speler by**, en plak 'n lys met 'n reël vir elke speler. Elke speler op die lys word bygevoeg. Die eerste ry van die lys noem die velde.

- **'n Dubbelspelpaar kan gemaak word uit twee spelers wat reeds ingevoer is.** Druk op die **Spelers**-oortjie op **Voeg paar by**, kies die eerste en die tweede speler, en druk weer **Voeg paar by**. Die paar word "Sam Someone & Alex Another" genoem, of "Peter & Rosie Landrebe" waar altwee dieselfde van het. Die dialoog bly oop sodat die volgende paar gemaak kan word. Sien [Spelers](../tournament-managers/standard-tournament/players.md#adding-a-pair).

- **'n Speler kan 'n voorgee hê**, soos 4, +4 of -1.5. Dit word na die speler se naam gewys, saam met wat hulle verteenwoordig as daar iets is, soos in Tim Murphy (4, Australia).

- **Wat 'n speler verteenwoordig, word voorgestel.** Terwyl jy dit tik, word die klubs en lande voorgestel waarvoor spelers al bygevoeg is, in enige toernooi en in enige sport. Tik twee letters om te begin.

### Kompetisies

- **Een knoppie voeg 'n kompetisie by.** In plaas van die aparte nuwe blok-, nuwe Switsers- en nuwe uitskakelingknoppies, druk **Voeg kompetisie by**. Die dialoog vra vir die naam en die soort (blok, uitskakeling of Switsers), en dan wat daardie soort nodig het: waarvan elke wedstryd die beste is, en vir 'n uitskakeling die plekke in sy trekking. Dit bly oop sodat jy verskeie gelyk kan byvoeg. 'n Kompetisie se soort kan nie daarna verander word nie: argiveer dit en voeg dit weer by. Sien [Kompetisies](../tournament-managers/standard-tournament/competitions.md).

- **'n Uitskakeling kan die verloorders van 'n ander uitskakeling se ronde neem.** Druk in die dialoog van 'n uitskakeling op **Voeg verloorders-uitskakeling by**, gee dit 'n naam, en kies die ronde waarvan die verloorders daarin verder speel. Sy spelers word daar geplaas soos elke wedstryd beslis word, so jy voer hulle nie met die hand in nie.

- **'n Blok kan gesê word hoe spelers wat gelyk is op gewonne wedstryde, onderskei word.** Kies in die dialoog van 'n blok sy **Gelykopbrekers**: netto spelle dan netto hoepels dan wie wie geklop het, wie wie geklop het alleen, of ander, wat geen bekende manier is nie, sodat spelers gelyk bly en 'n plek deel. 'n Nuwe blok begin by netto spelle dan netto hoepels dan wie wie geklop het.

- **'n Kompetisie kan sê tot hoeveel hoepels sy spelle op die meeste gespeel word.** In 'n kompetisie se dialoog neem **Maksimum poorte** 'n heelgetal van minstens 1. Los dit leeg vir geen maksimum, en die kompetisie het die gewone een vir sy sport: 26, of 13 in Golf Croquet.

### Spelers in 'n kompetisie

- **Spelers word uit 'n lys in 'n kompetisie geplaas.** Kies op 'n kompetisie se bladsy 'n speler van die toernooi uit die aftreklys en druk **Voeg speler by**. Die aftreklys bied net spelers aan wat nog nie in die kompetisie is nie. In 'n uitskakeling bied dit ook **Bye** aan vir die plekke wat oorbly. Sien [Hoe om spelers in 'n kompetisie in te skryf](../tournament-managers/standard-tournament/entering-players-in-a-competition.md).

- **Etlike spelers kan gelyk by 'n kompetisie gevoeg word.** Druk op 'n kompetisie se **Spelers**-oortjie op **Voeg etlike by**, langs **Voeg speler by**, merk die spelers wat jy wil hê, of die blokkie bo die lys vir almal, en druk **Voeg gekose by**. Hulle word in die toernooi se volgorde geplaas. As sommige nie bygevoeg kan word nie, sê 'n tweede dialoog watter en hoekom, en vra of die res bygevoeg moet word. Sien [Hoe om spelers in 'n kompetisie in te skryf](../tournament-managers/standard-tournament/entering-players-in-a-competition.md#adding-several).

### Die toernooi

- **'n Nuwe toernooi begin in die maand waarin dit nou is.** Sy begin is die eerste van hierdie maand en sy einde is dieselfde dag, en die einde volg die begin totdat jy self een kies.

- **Kies die land, staat of provinsie, en sport uit lyste.** 'n Toernooi het 'n land en 'n sport nodig. As jy 'n ander land kies, word die staat of provinsie uitgevee. 'n Speler of span se vlag word uit 'n lys gekies, met die land wat die meeste gebruik word eerste.

- **Die balk van afdelings hou tred met die kompetisies.** Nadat jy 'n kompetisie of 'n toets bygevoeg, verander, verskuif, geargiveer of herstel het, bied die balk op die toernooi se bladsy wat die toernooi nou het, sonder dat die bladsy weer oopgemaak word.

- **'n Hulpikoon op meer van die admin.** Die ronde vraagteken is op die bladsye wat 'n toernooi skep en verander, op die ry oortjies van 'n toernooi en van 'n kompetisie, en langs die lys toernooie. Elkeen lei na die hulp vir wat jy nou sien, in 'n ander oortjie sodat die bladsy behou word.

### Notas

- **Bestuurdernotas: gebruik hulle in plaas van 'n kommentaar om spelers te vertel wat hulle moet weet.** Die formaat, 'n verandering in die speelvolgorde, die tyd van middagete. 'n Nota word op die toernooi se **Notas**-oortjie geskryf, met 'n titel en 'n beskrywing in Markdown, en jy kan dit vooraf bekyk voordat jy dit byvoeg. Spelers vind notas op die toernooi se openbare Notas-bladsy. 'n Nota wat hulle nie gelees het nie, is met 'n asterisk gemerk, en so ook die Notas-afdeling op elke bladsy van die toernooi, totdat hulle dit oopmaak. 'n Nota wat jy wysig, word weer gemerk vir almal wat dit gelees het. Sien [Notas](../tournament-managers/standard-tournament/notes.md).

- **Wat voorheen 'n toernooi se notas was, is nou sy Onderskrif.** Wat jy daar geskryf het, word as die toernooi se onderskrif bewaar, en word steeds onder die toernooi se naam op elke openbare bladsy gewys. Dit word in Markdown geskryf en kan tot 2000 karakters wees. Dit is vir wat lesers moet weet op watter bladsy hulle ook al is. Gebruik 'n nota vir nuus wat verander soos die toernooi vorder.

### Wat die publiek sien

- **'n Blok wys waar elke speler geplaas is**, in 'n laaste kolom met die opskrif #, met 'n reël daaronder wat sê hoe spelers wat gelyk was op gewonne wedstryde, onderskei is.

- **Die Interstate Shield word volgens netto wedstryde gerangskik.** Spanne word gerangskik volgens toetse, die wedstryde wat hulle gewen het min die wedstryde wat hulle verloor het.
