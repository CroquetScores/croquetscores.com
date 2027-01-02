# Wat is nuut

## Vrygestel 2027-01-02

- **Dit is vinniger om 'n speler te soek.** 'n Soektog na 'n enkele letter kon twee sekondes neem, omdat elke toernooi van almal wat dit dalk kon vind, gelees is. Die name word nou gereed gehou om deursoek te word. 'n Speler se eie bladsy, met die toernooie waarin hulle gespeel het, maak ook gouer oop. Wat gevind word, is dieselfde as voorheen.

## Vrygestel 2026-12-31

- **'n Knoppie wat twee keer gedruk word, doen die ding een keer.** 'n Dubbelklik op 'n vorm kon dit twee keer stuur, sodat twee API-sleutels gemaak is en net die tweede gewys is, of 'n skrywer nie na die kommentaar geneem is wat hulle pas begin het nie. Die tweede druk word nou verbygegaan. As jy iets anders druk, soos 'n ander tema, werk dit steeds dadelik.

- **Om 'n pad terug in jou rekening te vra, het skrip nodig.** Die bladsy gebruik nou Google reCAPTCHA om 'n mens van 'n program te onderskei, soos registrasie doen, sodat dit nie gebruik kan word om e-posse aan vreemdelinge te stuur nie. As skrip af is, word jy dit gesê voordat jy enigiets invul. Om die nuwe wagwoord te stel, met die skakel wat aan jou ge-e-pos word, het dit nie nodig nie. [Skrip en koekies](readers/scripting-and-cookies.md) sê meer.

- **Die tuisblad maak gouer oop.** Om die onlangse uitslae te vind, kon meer as 'n sekonde neem, omdat elke spel wat nog ooit bewaar is, daarvoor gelees is. Nou word net dié van die laaste week gelees.

- **Die hulp sê hoe om 'n toernooi met 'n boekmerk byderhand te hou,** [in Chrome op Android](readers/home-screen.md#a-bookmark-on-android) en [in Safari op 'n iPhone of 'n iPad](readers/home-screen.md#a-bookmark-on-an-iphone), omdat die webwerf se ikoon op jou tuisskerm altyd by die tuisblad oopmaak.

### Vir toepassingontwikkelaars

- **Wat 'n toernooi se bestuurders lees, kan deur 'n toepassing gelees word:** [sy bestuurdernotas, sy telers, sy spanne en elke span se spelers](api/get-endpoints.md#managers-only). Dit word aan 'n bestuurder se sleutel beantwoord, of aan 'n bestuurder wat aangemeld is, en aan niemand anders nie.

- **'n Toepassing kan vra vir [die vraer se eie toernooie](api/get-endpoints.md#callers-own),** dié wat hulle in 'n jaar bestuur of waarvoor hulle uitslae invoer, en die jare waarin hulle een het. Dit kan ook vra vir die name van die webwerf se toernooie en kompetisies, om voor te stel terwyl een getik word.

- **Meer kan reggestel word.** [Die POST-eindpunte](api/post-endpoints.md) wysig en skrap nou 'n bestuurdernota, korrigeer 'n speler, 'n span, 'n span se speler en 'n toets, verander 'n kompetisie of maak dit 'n ander soort, en sê wat 'n speler oordra.

- **'n Blok sê in hoeveel rondtes dit gespeel word,** as `rounds`: hoeveel keer elke twee van sy spelers mekaar ontmoet.

- **'n Toepassing kan vra [of Advantage Golf Croquet aangebied word](api/get-endpoints.md#advantage)** deur die webwerf wat dit vra, voordat dit 'n kompetisie stuur wat geweier sou word.

## Vrygestel 2026-12-20

- **Hierdie jaar se toernooie is een druk van elke bladsy af.** **Toernooie**, tussen die skakels ná **Tuis**, lei na hierdie jaar se toernooie. Op 'n foon is dit ook in die vasgepende balk, tussen die huisie en die kieslysknoppie, sodat 'n toernooi wat nog ver vorentoe is of lank verby is, nie meer 'n hele ent ondertoe op die tuisblad lê nie.

- **'n Nota of kommentaar waarvan 'n reël met twee beurtnommers begin, word gewys.** 'n Reël soos "1. 1. Sam roquets Alex" het gekeer dat die hele nota gewys word. Dit word nou gewys soos dit geskryf is.

- **Die [privaatheidsverklaring](privacy.md) praat met spelers sowel as met rekeninghouers.** Dit is in drie dele: vir rekeninghouers, vir enigiemand wat in 'n toernooi gespeel het, en vir elke leser. Elke deel sê wat gehou word, wie dit kan sien, en hoe om dit reg te laat stel of te laat verwyder. 'n Speler kan nou vra dat hul naam afgehaal word.

- **'n Sekuriteitsprobleem met die webwerf kan privaat aangemeld word.** Die webwerf se sekuriteitslêer, by `/.well-known/security.txt`, sê hoe, soos dié wat sulke probleme vind, dit verwag.

### Vir toepassingontwikkelaars

- **'n Toernooi kan by sy adres gevind word,** by `/api/v1/tournaments/at/{year}/{sport}/{slug}`, in een versoek, eerder as deur deur sy jaar te blaai. Wanneer 'n toernooi gelees word, sê dit ook `usualMaximumHoops` en `countsTowardsWorldRankings`, dié van sy sport, waarmee die webwerf se eie vorm 'n nuwe kompetisie begin.

- **'n Toernooi kan verander word,** met [`PATCH /api/v1/tournaments/{id}`](api/post-endpoints.md#change-tournament). Dit neem die velde wat die skep van 'n toernooi neem, en net dié wat moet verander. 'n Hernoemde toernooi behou sy adres.

- **'n Kompetisie se spelle sê of hul spelers verander kan word,** as `playersChangeable`, aan 'n bestuurder of teler wat hulle mag regstel, sodat 'n toepassing vooraf weet of 'n regstelling wat ander spelers noem, geweier sal word.

- **[Wat 'n sleutel mag doen](api/get-endpoints.md#permissions) word beantwoord vir iemand wat aangemeld is,** waar geen sleutel gestuur word nie, sodat 'n toepassing wat met 'n leser se eie aanmelding werk, kan vra of hulle uitslae mag invoer.

- **Iemand wat aangemeld is en geen sleutel stuur nie, word volgens hul rekening getel,** met die toelae van 'n versoek sonder 'n sleutel, en nie volgens hul adres nie, sodat mense wat van een adres af by een toepassing aangemeld is, elkeen hul eie toelae het.

- **'n IPv6-adres word volgens sy netwerk getel,** sy eerste 64 bisse, vir die toelae van 'n versoek sonder 'n sleutel. 'n IPv4-adres word soos voorheen in sy geheel getel.

- **'n Nuwe wagwoord laat 'n rekening se API-sleutels ophou werk.** As een gestel word met die skakel wat 'n vergete wagwoord stuur, of verander word terwyl jy aangemeld is, word elke sleutel van die rekening herroep. Die bladsy of die e-pos wat volg, sê so, en die sleutels bly in die rekening se lys, gemerk as herroep.

## Vrygestel 2026-12-18

- **'n Toernooi se naam rol weg met die bladsy.** Dit staan op 'n strook onder die groen balk wat bo-aan die venster vasgepen is, saam met die toernooi se onderskrif, eerder as in die balk, sodat 'n lang naam nie meer twee of drie reëls van elke skerm neem nie. Die balk hou die webwerf se naam, die soektog, die kieslys en jou rekening, en is een ry op elke bladsy. Die soek- en spelersbladsye het hul name ook op die strook.

- **Op 'n foon is die weg huis toe langs die kieslysknoppie.** Die huisie wat na die lys van toernooie lei, was agter die knoppie. Dit is nou ook in die vasgepende balk, waar die skakels agter die knoppie ook is, sodat dit in sig bly soos die bladsy rol.

- **'n Toernooi kan uit Jou onlangse toernooie verwyder word.** Elke ry eindig in 'n kruisie wat daardie toernooi van die lys verwyder en jou filter en sortering behou, sodat een wat per ongeluk oopgemaak is, nie bly staan totdat vyf ander dit wegstoot nie.

- **Die skakel onder die komende toernooie gaan na die jare waarin hulle begin.** Dit het altyd na hierdie jaar gegaan, so laat in die jaar, wanneer die komende toernooie dié van volgende jaar is, het dit na 'n bladsy gelei wat hulle nie lys nie. Daar is nou 'n skakel vir elke jaar waarin die komende toernooie begin, die vroegste eerste.

- **Die soekbladsy en 'n speler se toernooie word op 'n foon gedateer soos die ander lyste.** Datums wat in 'n ander maand loop, breek voor die koppelteken, en 'n jaar anders as hierdie een staan onder die datums, sodat die name meer ruimte kry.

- **'n Blok se rooster wys wat elke speler oorgedra het.** Waar iemand in die blok iets oordra, staan 'n groep kolomme met die kop **Oorgedra** tussen die spelers se kolomme en die totale, wat hou wat in elke totaal oorgedra is, sodat 'n totaal minus wat oorgedra is, is wat gespeel is. Die oordrag van 'n onttrekte speler is deurgehaal, soos hul spelle.

- **'n Blok van enkelspelle wys wedstryde sowel as oorwinnings waar die twee verskil.** Sy plekke tel wedstrydoorwinnings, ook die oorgedragte, so waar 'n speler wedstrydoorwinnings oordra wat nie hul speloorwinnings is nie, gee die rooster **Wedstryde**, **Oorwinnings** en **Netto hoepels**, en sê hoekom 'n speler waar hulle is, geplaas word.

- **'n Advantage-kompetisie tel netto SF% wat oorgedra is, en nie hoepels nie.** 'n Hoepel wat oorgedra is, is nie 'n persentasiepunt nie, so dit tel nie meer na 'n speler se netto SF% in 'n Advantage-blok of Switsers nie. Netto SF% kan eerder oorgedra word, en 'n Advantage-blok se rooster wys dit onder **Netto SF%**.

- **Spanje se streke is sy outonome gemeenskappe,** waar hulle voorheen provinsies was, want Spaanse croquet word volgens gemeenskap georganiseer. 'n Toernooi wat in 'n provinsie gehou word, is in daardie provinsie se gemeenskap.

### Vir toepassingontwikkelaars

- **'n Blok se stand sê in watter ry van sy rooster elke speler is,** as `displayOrder`, die eerste synde 1, sodat 'n toepassing sy spelers kan uitlê soos die blok se bladsy doen. Die stand is steeds in die volgorde van die plekke.

- **'n Toernooi se spelers word in die toernooi se eie volgorde gelys,** elk met `position`, hul plek onder die spelers wat in gebruik is, van 1 af getel. Hulle is voorheen op naam gelys.

- **'n Kompetisie se spelers en byes kan gelees word** by `/api/v1/tournaments/{tournament}/competitions/{competition}/players`, in die kompetisie se volgorde, elk met sy plek van 1 af getel. 'n Speler of 'n bye kan op 'n plek ingevoer word, en reguit na een geskuif word met `move?place=n`, sodat 'n toepassing die byes kan sit waar sy uitklopskema hulle het. 'n Toernooi se spelers en kompetisies kan op dieselfde manier na 'n plek geskuif word.

- **'n Sport wat die webwerf nie aanbied nie, word as onbekend geweier.** Om croquetscores.com vir `sport=gb` te vra, of gateballscores.com vir `sport=ac`, is met 500 beantwoord. Dit word nou met 400 en `Tournaments.SportUnknown` beantwoord.

## Vrygestel 2026-12-14

- **Die webwerf is van TypeScript na Rust omgeskakel, vir beter werkverrigting.**

- **Jy kan uit die voetskrif aan die administrateur skryf.** Die naam in die kopieregreël maak 'n nuwe e-pos oop aan die persoon wat die webwerf bedryf, vir 'n vraag wat nie 'n fout is nie. **Rapporteer 'n fout** is steeds daar vir foute.

- **Jou onlangse toernooie is bo die filter op die tuisblad.** 'n Nota onder sy opskrif sê dat die filter dit nie verander nie.

- **'n Van sonder 'n Tot lys elke toernooi van daardie dag af.** Voorheen is dit as net daardie een dag geneem. 'n Tot wat vroeër as die Van is, word deur die vorm gekeer, wat dit langs Tot sê, eerder as om jou na 'n bladsy te stuur wat dit weier.

- **'n Land se streke word aangebied sodra jy die land kies** in die filter, sonder om eers **Filtreer** te druk. Die bladsye van 2026 en 2027 sê, wanneer 'n streek gekies is, dat toernooie wat voor November 2026 bygevoeg is, dalk nie een het nie.

- **'n Speler se naam en wat van hulle bekend is, word elk heel gehou.** Hul voorgee, wat hulle verteenwoordig en hul vlag word nooit oor reëls gebreek nie, en ook nie hul naam nie. Op 'n foon kom dit op 'n ry onder die naam; op enigiets wyer staan dit langs die naam waar daar plek is. 'n Speler wat onttrek het, het dit alles deurgehaal.

- **'n Uitklopkompetisie op 'n foon wys sy pyle net bo en onder die rooster**, en nie ook halfpad af langs sy kante nie.

- **Waar albei spelers van 'n uitklopwedstryd onttrek het, stuur die bladsy die een deur wat later onttrek het,** soos die kompetisie doen. Dit het gestuur wie ook al tweede getrek is.

- **Die hulp sê hoe om 'n ander toernooi te vind, en waar om oor die wêreldranglys te vra.** Albei is onder die gewilde vrae op die hulp se eerste bladsy. Vrae oor hoe die ranglys bereken word, gaan na die Wêreld Croquetfederasie.

### Vir toepassingontwikkelaars

- **'n Toepassing kan die Golf Croquet-wêreldranglysspelers en hul spelle lees,** by `/api/v1/gc/world-ranking-players`, soos dit die Association Croquet-spelers by `/api/v1/ac/world-ranking-players` kan.

## Vrygestel 2026-11-25

- **Op 'n foon het die bladsy meer plek.** Die wit paneel wat 'n bladsy hou, loop van een kant van die skerm tot die ander, en die teks en die balke bo en onder dit word 10 piksels van die rand af gehou waar dit voorheen 41 was. 'n Vorm op die groen bladsy hou sy rand. Wyer skerms bly soos hulle was.

- **'n Naam in 'n uitskakelingstoernooi se opsomming word nooit halfpad deur 'n woord gebreek nie.** Dit word net by sy spasies gebreek. Waar 'n woord wyer is as die plek langs die tellings, rol die opsomming binne die bladsy opsy eerder as om die bladsy uit te stoot.

## Vrygestel 2026-11-24

- **'n Blok se opsomming gee ook netto spelle.** Waar 'n blok se wedstryde die beste van meer as een spel is, gee sy opsomming oorwinnings, verliese, netto spelle en netto hoepels, want netto spelle besluit 'n gelykopuitslag voor hoepels. 'n Blok van enkelspelle gee oorwinnings, verliese en netto hoepels soos voorheen. Die opsomming sê nie meer hoe sy spelers gerangskik word nie.

- **'n Kompetisie se teël in die afdelingsbalk is so breed soos sy naam.** 'n Kort naam soos "Block A" het 'n teël so breed soos 'n lang een gehad, sodat die balk vroeër ruimte kortgekom het as wat nodig was.

- **Op 'n foon neem die tuisblad se datums minder ruimte in.** Die datumkolom is so breed soos 'n naweek se datums, soos "19-21 Nov", en die name het die res. Datums wat van een maand in die volgende loop, breek voor die koppelteken, sodat die tweede reël daarmee begin. In **Jou onlangse toernooie** sê 'n toernooi van hierdie jaar geen jaar nie, en een van 'n ander jaar sê dit onder sy datums.

### Vir toepassingontwikkelaars

- **'n Toepassing kan dinge verander, met 'n sleutel wat gemaak is om te skryf.** Wat die webwerf se eie bladsye verander, word deur dieselfde adresse by `/api/v0` verander: 'n toernooi maak, sy kompetisies, spelers, spanne en spelle, en wie dit mag bestuur en tellings mag hou. 'n Sleutel mag doen wat die rekening waarvoor dit gemaak is, mag doen, en 'n teler se sleutel mag doen wat met tellings gedoen word en niks anders nie. **Die API se POST-eindpunte** in die hulp sê wat elke adres neem en antwoord. Hulle word nog gevestig, en sommige sal weggeneem word.

- **'n Toepassing kan vra wat 'n toernooi kan wees.** Die sportsoorte, die formate en die lande met hul streke is by `/api/v0/tournaments/sports`, `/api/v0/tournaments/formats` en `/api/v0/countries`, in die taal wat die toepassing vra, sodat wat dit 'n toernooi mee maak, is wat die webwerf bied.

- **'n Toepassing kan die wêreldranglysspelers en hul spelle lees.** Die Association Croquet-spelers wat die wêreldranglyste ken, is by `/api/v0/ac/world-ranking-players`, en elke speler se spelle, in die volgorde waarin hulle bygevoeg is, is by die adres wat die speler sê. Die name word aangevul uit die ranglyste wanneer die lys van die begin af gevra word, hoogstens een keer 'n uur.

- **Die API se eindpunte is twee bladsye in die hulp, een vir die GET-eindpunte en een vir die POST-eindpunte,** in elke taal.

### Wêreldranglysbeamptes

- **'n Speler van die Association Croquet-ranglyste word gehou by die nommer wat die ranglyste hom gee.** 'n Speler wat die ranglyste hernoem, is dieselfde speler, een wat van die lys afval, word geargiveer en nie vergeet nie, en een wat weer gelys word, is nie meer geargiveer nie. 'n Lys wat een naam aan twee spelers gee, of een nommer aan twee name, word heeltemal geweier en niks word verander nie, en die administrateur word per e-pos ingelig.

## Vrygestel 2026-11-22

- **Die tuisblad onthou die toernooie waarna jy onlangs gekyk het.** Wanneer jy 'n toernooi oopmaak, kom dit eerste onder **Jou onlangse toernooie**, tussen die filter en die onlangse uitslae, tot vyf van hulle, sodat jy terug kan gaan na dié wat jy volg sonder om hulle in die lyste te soek. Dit word op jou eie toestel bewaar, in 'n koekie wat net die toernooie se adresse bevat, en die lys word glad nie gewys voordat jy een oopgemaak het nie. Die hulp sê wat die koekie is.

- **Die komende toernooie sluit dié in wat in die laaste twee dae begin het.** 'n Toernooi wat begin het en nie klaar is nie, word gelys tot die dag waarop dit eindig, solank dit nie meer as twee dae gelede begin het nie, sodat dit op die dae waarop dit gespeel word gevind kan word voordat iemand 'n spel daarin aangeteken het. Dié wat langer gelede begin het, is by die onlangse uitslae sodra 'n spel bygevoeg is.

- **'n Uitklopkompetisie sê waarvan elke ronde se wedstryde die beste is.** Bo elke ronde van 'n uitklopkompetisie se rooster, en onder elke ronde se naam in die opsomming, staan "Beste van 3", of wat die toernooibestuurder vir daardie ronde gekies het.

- **'n Telling pas in sy blokkie in 'n uitklopkompetisie se opsomming, en 'n naam bly saam in 'n blok se opsomming.** Op 'n smal skerm het 'n Advantage-telling wat as "83% (5/6)" geskryf is, oor die name uit sy blokkie geloop, en 'n naam in 'n blok se opsomming kon ná die voornaam breek. 'n Paar word aan elke kant van sy ampersand saamgehou.

- **Jy kan die werf by jou foon se tuisskerm voeg.** 'n Knoppie in die voetskrif bied dit aan wanneer jou blaaier dit kan doen, en **Voeg die werf by jou tuisskerm** in die hulp sê hoe, vir 'n iPhone en vir 'n Android-foon. Croquet Scores en Gateball Scores het elk 'n ikoon, sodat jy hulle uitmekaar kan ken.

- **Nieu-Seeland se kroketstreke is gelys.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury en die ander streke waarin Nieu-Seeland se nasionale toernooie verdeel word, kan as die streek van 'n toernooi gekies word.

### Vir toepassingontwikkelaars

- **Daar is 'n openbare API.** 'n Toepassing kan 'n jaar se toernooie lees, 'n toernooi met sy kompetisies en spelers, 'n kompetisie se spelle en stand, die toernooie wat van jaar verander het en die toernooie wat geargiveer is, as JSON, by `/api/v0`. Dit is `v0` solank dit in ontwikkeling is. Enigeen mag lees, en 'n toepassing wat 'n sleutel stuur wat onder **API-sleutels** in jou rekening gemaak is, het 'n eie kwota, aanvanklik 60 versoeke per minuut en 10 000 per dag. 'n Toepassing sonder sleutel deel 'n kwota volgens sy adres, 10 per minuut en 500 per dag.

- **'n Sleutel laat 'n toepassing namens jou optree sonder jou wagwoord.** Maak 'n sleutel in jou rekening, sê waarvoor dit is, en herroep dit wanneer jy nie meer wil hê dit moet gebruik word nie. 'n Sleutel kan gemaak word om net te lees of om te lees en te skryf, en kan tot een toernooi beperk word. Die API lees vir eers net. Net 'n hash van die sleutel word bewaar, so die sleutel word een keer gewys, wanneer jy dit maak.

- **Velde kan sonder 'n nuwe weergawe by 'n antwoord gevoeg word.** 'n Toepassing moet 'n veld ignoreer wat dit nie ken nie. 'n Verandering wat 'n toepassing sou breek, word as 'n nuwe weergawe langs die ou een gemaak, sodat 'n toepassing wat teen `v1` geskryf is, aanhou werk wanneer `v2` kom. **Hulp vir toepassingontwikkelaars** en **Die API se eindpunte** in die hulp sê wat elke adres neem en antwoord, in elke taal.

- **'n Voorgee in die API is 'n getal.** Dit is `4.5` en nie `"4.5"` nie, en `null` waar 'n speler geen het nie.

### Wêreldranglysbeamptes

- **'n Tweede sigblad van Golf Croquet-spelle het die dag waarop elkeen aangeteken is.** Voeg `rankings2` by die adres, waar `rankings` is, en kolom I sê die dag waarop elke spel aangeteken is, as 'n Excel-datum, in die tyd van die plek waar die toernooi gespeel word. Die Ranglyste-oortjie bied dit aan as **Laai spelle af vir die wêreldranglys met speldatum**. Die eerste sigblad is soos dit was, omdat die beamptes se sagteware dit volgens posisie lees.

## Vrygestel 2026-11-15

- **'n Dubbelspelpaar is een speler in die soektog, ongeag watter van sy twee spelers eerste genoem word.** "Sam Someone & Alex Another" en "Alex Another & Sam Someone" was twee inskrywings op die spelersbladsy, net soos "Peter & Rosie Landrebe" en "Rosie & Peter Landrebe". Hulle is nou een, by een adres, gelys onder die naam wat die jongste toernooi geskryf het.

- **'n Dubbelspelpaar kan ook met 'n skuinsstreep, 'n plusteken of die Engelse woord "and" geskryf word, nie net met 'n ampersand nie.** "Sam Someone / Alex Another", "Sam Someone + Alex Another" en "Sam Someone and Alex Another" word almal as 'n paar gelees. Die woord "and" tel net as dit alleen staan, so 'n naam soos "Sam Anderson" word nie vir 'n paar aangesien nie.

- **'n Paar word kort gesê in Switsers-uitslae en blokroosters.** 'n Switsers-uitslag het die eerste voorletter van die eerste speler en die van van die tweede gegee. Dit sê nou elke speler, as "T. Murphy & A. Sharpe", en 'n van wat albei deel, word een keer gesê, as "R. & P. Landrebe". Die kolomme van 'n blokrooster het as opskrif elke speler se voorletters met 'n ampersand verbind, soos "TM&AS", of "RL&PL" vir 'n gedeelde van.

- **Guatemala word gelys by die lande waarin niemand onlangs gespeel het nie.** Dit is vroeër geplaas by die lande waarin toernooie sedert 2025 gespeel is.

- **Die webwerf tel hoeveel lesers kom en watter bladsye hulle lees.** Dit gebruik Cloudflare se webanalise, op elke bladsy wat lesers sien. Die bladsye waarin bestuurders werk, word nie getel nie. Dit gebruik geen koekies nie en identifiseer die gebruiker op geen ander manier as deur hul IP-adres nie.

- **Die toernooie word as lêers gepubliseer wat enigiemand kan gebruik.** Elke openbare toernooi, van croquet en van gateball, word as 'n eie lêer geskryf, met sy spelers en kompetisies, of sy spanne en toetse waar dit deur spanne gespeel word, met onttrekte spelle ingesluit en as onttrek aangedui. Hulle word in 'n Git-bewaarplek, `CroquetScores/data.croquetscores.com`, gehou wat elke uur bygewerk word, sodat jy die uitslae kan rangskik of iets daarmee kan bou, en 'n regstelling as 'n verandering met 'n datum daarop wys. Geen rekening, e-posadres, nota of opmerking is in 'n lêer nie, en ook niks wat geargiveer is of van 'n probeerwebwerf kom nie.

### In geval van 'n noodgeval

- **Daar is 'n bladsy vir iemand wat die webwerf moet oorneem.** As die persoon wat die webwerf bestuur nie kan nie, omdat hy of sy siek of vir 'n lang tyd weg is, kan enigeen wat ingeteken het **In case of emergency** in die admin oopmaak, sê wie hulle is en hoekom hulle dit oorneem, en **Send** druk. Ná 'n bevestiging word wat hulle gesê het per e-pos gestuur aan die mense wat die wagwoord het van die nota met alles wat die webwerf nodig het, en antwoorde gaan na die sender. 'n Rekening kan een keer in 48 uur vra, en word gesê wanneer dit weer kan vra. Die bladsy begin met 'n waarskuwing om dit nie te gebruik nie tensy die administrateur 'n e-pos gestuur is en nie in 48 uur geantwoord het nie, en om dit nie te toets nie. Sodra die boodskap gestuur is, sê die bladsy so en vra niks meer nie.

## Vrygestel 2026-11-11

- **Die kieslys op 'n foon word toegemaak as jy daarbuite druk.** Die kieslys agter die knoppie bo-aan 'n smal skerm gaan toe as jy êrens anders op die bladsy druk, en ook as jy weer op die knoppie druk of 'n skakel volg.

- **Die rekeningkieslys word toegemaak as jy daarbuite druk.** Die persoon aan die einde van die kopstuk maak 'n kieslys oop met onder meer registreer en teken in. Dit gaan toe as jy êrens anders op die bladsy druk, en ook as jy weer daarop druk.

- **Knyp en trek om die grootte van die teks te verander.** Op 'n raakskerm knyp jy met twee vingers om die teks kleiner te maak en trek jy hulle uitmekaar om dit groter te maak, tot 'n grootte tussen die helfte en dubbel van die gewone. Anders as die blaaier se eie zoem bly die bladsy so breed soos die skerm, so jy hoef nooit sywaarts te rol om 'n reël te lees nie. Die grootte word onthou, so dit is dieselfde op elke bladsy en by elke besoek. Een vinger rol steeds soos voorheen.

- **Die kieslys op 'n foon rol.** Op 'n kort skerm is die kieslys nie hoër as die skerm nie en rol binne-in, sodat jy by elke item kan uitkom. Die bladsy daaragter bly waar dit was totdat die kieslys toegemaak word.

- **Pedro Echeguren het die Spaans verbeter.** Pedro het die Spaanse woorde van die webwerf nagegaan en reggestel. Dankie, Pedro.

## Vrygestel 2026-11-10

Croquet Scores is heeltemal herskryf. Ek hoop jy hou van die nuwe weergawe.

### Dinge vind

- **Soek.** Elke bladsy het 'n soekkassie bo-aan. Tik 'n naam en druk Soek om toernooie, kompetisies en spelers te vind.

- **Beperk die toernooie volgens land, staat of provinsie, en sport.** Kies op die tuisbladsy 'n land om net die toernooie te sien wat daarin gespeel word. Sodra jy 'n land gekies het, kan jy 'n staat of provinsie daarvan kies, en jy kan ook 'n sport kies. Jou foon of rekenaar onthou wat jy gekies het, en begin die volgende keer daarmee. **As jy 'n staat of provinsie kies, vind jy net nuwe toernooie.** Ouer toernooie het nie 'n staat of provinsie gekry nie, so as jy een kies, word hulle weggelaat.

- **Beperk die toernooie volgens dae.** Gee 'n eerste dag en 'n laaste dag, saam, en net die toernooie wat tussen hulle begin, word gelys. Albei dae is ingesluit.

- **'n Jaar se bladsy wys sy maande.** Elke maand word toe gelys, met hoeveel toernooie daarin begin. Druk 'n maand om sy toernooie oop te maak, en maak soveel oop as wat jy wil. **+ Wys alles** maak elke maand oop.

- **Lang lyste is in bladsye.** 'n Lys toernooie wys honderd op 'n slag, sodat 'n wye soektog nie meer elke ry in een keer laai nie.

- **Die hulp vind 'n antwoord volgens wat jy bedoel.** Stel 'n vraag in die soekkassie op die hulp se eerste bladsy, en dit vind die artikel selfs waar die artikel ander woorde gebruik wat dieselfde beteken. Die eerste bladsy bied ook gewilde vrae en die onderwerpe as kaarte aan.

### 'n Toernooi volg

- **Notas van die bestuurders.** 'n Toernooi se bestuurders kan nou notas skryf om die spelers te vertel wat hulle moet weet terwyl dit gespeel word: die formaat, 'n verandering in die speelvolgorde, die tyd van middagete. Hulle is in die toernooi se nuwe Notas-afdeling, met die nuutste eerste en hoe lank gelede elkeen geskryf is.

- **'n Asterisk (\*) merk wat jy nog nie gelees het nie.** 'n Nota het een totdat jy dit oopmaak, en weer as dit verander word nadat jy dit gelees het. Solank enige nota ongelees is, het die Notas-afdeling ook een, op elke bladsy van die toernooi, sodat jy kan sien daar is nuus sonder om te gaan kyk. Kommentaar word op dieselfde manier gemerk. Jou blaaier onthou wat jy gelees het, so jy hoef nie in te teken nie. 'n Ander foon of rekenaar begin met niks gelees nie.

- **Kommentaar is makliker om te volg.** Voorheen het elke nuwe opmerking die bladsy heeltemal onderaan toe gegooi, sodat enigeen wat deur vroeëre opmerkings terug gelees het, sy plek verloor het. Nou beweeg die bladsy net af na 'n nuwe opmerking as jy reeds heel onder is en die nuutste lees. As jy teruggeblaai het om vroeëre opmerkings te lees, los dit jou waar jy is.

- **'n Blok wys waar elke speler geplaas is.** Die laaste kolom gee elke speler se plek: 1, of =2 waar spelers nie van mekaar onderskei kan word nie en tweede deel. Waar spelers gelyk is op die wedstryde wat hulle gewen het, sê 'n reël daaronder hoe hulle van mekaar onderskei is.

- **Die speelvolgorde kan gesorteer word.** Druk Wedstryd om die spele volgens die wenner se naam te sorteer, of Datum om te sorteer volgens wanneer elkeen bygevoeg is. Druk weer om dit om te draai. Die webwerf onthou hoe jy gesorteer het, vir elke kompetisie en ook vir die lyste toernooie, en 'n skakel onder 'n lys, Terug na die gewone volgorde, vergeet dit.

- **Voorgee word gewys.** Waar 'n speler voorgee het, is dit ná sy naam, saam met wat hy verteenwoordig, soos in Tim Murphy (4, Australia).

- **'n Kompetisie sê tot hoeveel poorte sy spele gespeel word** waar dit nie die gewone een vir sy sport is nie, as "Gespeel tot 14 poorte".

### Die webwerf

- **Jou taal.** Die webwerf is nou in twaalf tale: Afrikaans, Arabies (Egipte), Tsjeggies, Engels, Duits, Grieks, Letties, Noors, Portugees, Spaans, Sweeds en Kymries. Jy kry die eerste taal te sien wat jou blaaier vra en wat die webwerf het, of Engels as dit geeneen het nie. Om 'n ander te kies, gebruik die lys in die voetskrif onderaan enige bladsy en druk die knoppie langsaan. As jy wil hê 'n taal moet bygevoeg word, stuur 'n e-pos aan <croquetscores@gmail.com>.

- **Lig of donker.** Ook in die voetskrif: kies Lig, Donker of Stelsel. Stelsel volg jou foon of rekenaar. Die webwerf onthou jou keuse op elke bladsy en by elke besoek.

- **Watter weergawe jy gebruik.** Die voetskrif wys nou die weergawe van die webwerf waarna jy kyk, soos v234. As jy 'n probleem rapporteer, sê asseblief watter weergawe dit was.

- **Jou data.** Die bladsy /data-deletion-policy sê hoe jy kan laat uitvee wat die webwerf oor jou bewaar, wat uitgevee word en wat behou word.

### Oopbron

Die kode is nou oopbron, onder die GNU Affero General Public License weergawe 3 (AGPL-3.0). Enigeen mag dit lees, gebruik en verander, en enigeen wat 'n veranderde weergawe as webwerf bedryf, moet hul veranderinge onder dieselfde lisensie deel.
