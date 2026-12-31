# Kas jauns turnīru pārvaldniekiem

## Izlaists 2026-12-31

### Turnīrs

- **Divreiz nospiesta poga izdara darbu vienreiz.** Dubultklikšķis uz tādas pogas kā **Arhivēt** vai **Uz augšu** varēja nosūtīt izmaiņu divreiz, un tad vietne teica, ka to nevar saglabāt, lai gan tā bija saglabāta, vai pārvietoja spēlētāju par divām vietām. Otrais spiediens tagad tiek izlaists, līdz pirmais ir pabeigts un saraksts nolasīts no jauna. Ja šķiet, ka poga neko nedara, brīdi pagaidiet un nospiediet to vēlreiz. Ja tā joprojām neko nedara, kā var gadīties, ja savienojums pārtrūcis pusceļā, ielādējiet lapu no jauna.

- **Jautājums netiek uzdots, kamēr notiek kas cits.** **Noņemt** un **Izstādīt** sacensību cilnē **Spēlētāji** un **Arhivēt** tādā pašā turnīra cilnē sagaida, līdz pēdējā izmaiņa ir pabeigta, un tikai tad jautā, vai esat pārliecināts, lai atbilde attiektos uz spēlētāju, pie kura nospiedāt.

### Sacensības

- **Grupas kārtas izvēlas pēc nosaukuma.** **Kārtas** tagad ir izvēle starp **Viena apļa turnīrs**, **Divu apļu turnīrs** un **Trīs apļu turnīrs**, kur agrāk bija jāraksta skaitlis. Grupa, kurai jau ir vairāk nekā trīs kārtas, tās patur, ja vien neizvēlaties kādu no šīm.

- **Spēlētājs, kuru nevar pievienot, paliek izvēlēts,** un zem viņa ir norādīts iemesls, lai redzētu, uz kuru tas attiecas. Nākamo spēlētāju var izvēlēties, kamēr iepriekšējais vēl tiek pievienots, un izvēle vairs nepazūd, kad saraksts atgriežas.

### Rezultāti

- **Vārtiņi un Mērķis ir pilnībā izlasāmi** Advantage sacensību dialogā **Pievienot rezultātu**, kur abi vārdi bija apgriezti. Šaurā tālrunī spēlētājam ir sava rinda virs tiem.

- **Palīdzība stāsta, kā sacensības spēlē kā Advantage Golf Croquet,** lapā [Sacensības](../tournament-managers/standard-tournament/competitions.md), un [kā ievada to rezultātus](../tournament-managers/standard-tournament/scores.md#entering-an-advantage-score).

### Jūsu konts

- **Lai pieprasītu ceļu atpakaļ savā kontā, jābūt ieslēgtiem skriptiem,** tāpat kā reģistrējoties, jo lapa tagad izmanto Google reCAPTCHA, lai atšķirtu cilvēku no programmas.

### Lietotnes

- **Lietotne var darīt vairāk no tā, ko jūs darāt šeit.** Ar jūsu atslēgu tā var lasīt, labot un dzēst pārvaldnieka piezīmes, uzskaitīt rezultātu ievadītājus, komandas un to spēlētājus, labot spēlētājus, komandas un testus, mainīt sacensības vai pārveidot tās citā veidā un noteikt, ko spēlētājs pārnes. Rezultātu ievadītāja atslēga joprojām drīkst tikai to, ko dara ar rezultātiem. Kā to darīt, stāsta [GET galapunkti](../api/get-endpoints.md#managers-only) un [POST galapunkti](../api/post-endpoints.md).

- **Lietotne var uzskaitīt [turnīrus, par kuriem rūpējaties](../api/get-endpoints.md#my-tournaments),** lai jūs varētu izvēlēties vienu, nevis rakstīt tā adresi.

## Izlaists 2026-12-20

### Jūsu konts

- **Jauna parole aptur jūsu API atslēgas.** Ja iestatāt paroli ar saiti, ko sūta aizmirstas paroles gadījumā, vai maināt to savā profilā, katra jūsu konta API atslēga tiek atsaukta, tāpēc lietotnei, kurai iedevāt atslēgu, jāiedod jauna. Lapa vai e-pasts pēc tam to pasaka, un atslēgas paliek jūsu sarakstā, atzīmētas kā atsauktas.

- **[Privātuma paziņojums](../privacy.md) saka, kas redz jūsu vārdu:** pārējie jūsu turnīru pārvaldnieki, to sporta veida pasaules ranga atbildīgie un vietnes administratori, un reportāžā, ko rakstāt, visi.

### Ko redz sabiedrība

- **Šī gada turnīri ir viena pieskāriena attālumā no jebkuras lapas,** ar **Turnīri** starp saitēm, un mobilajā ierīcē piespraustajā joslā blakus mājiņai.

- **Piezīme vai reportāža, kuras rinda sākas ar diviem gājienu numuriem, tiek parādīta.** Rinda kā "1. 1. Sam roquets Alex" neļāva parādīt visu piezīmi. Tagad tā tiek parādīta tāda, kāda uzrakstīta.

- **[Privātuma paziņojums](../privacy.md) runā arī ar spēlētājiem,** sakot, kas par viņiem tiek glabāts un kas to redz, un kā spēlētājs var lūgt, lai viņa vārdu noņem.

### Lietotnes

- **Lietotne var atrast turnīru pēc tā adreses un mainīt tā datus.** `GET .../tournaments/at/{year}/{sport}/{slug}` atbild ar turnīru šajā adresē, un [`PATCH .../tournaments/{id}`](../api/post-endpoints.md#change-tournament) maina tikai nosūtītos laukus, tāpēc ar vienu nosaukumu izveidotu turnīru var pārdēvēt, un tas saglabā savu adresi.

- **Lietotne, kas strādā ar jūsu pašu pieteikšanos, var pajautāt, ko jūs drīkstat darīt** turnīrā, un tās lasījumi tiek skaitīti jūsu kontam, nevis dalīti ar visiem tās adresē.

- **Sacensību partijas saka pārvaldniekam vai rezultātu ievadītājam, vai to spēlētājus var mainīt,** kā `playersChangeable`, lai lietotne iepriekš zinātu, vai labojums tiks noraidīts.

## Izdots 2026-12-18

### Turnīrs

- **Spēlētājus un sacensības var pavilkt kārtībā.** Turnīra cilnēs **Spēlētāji** un **Sacensības** un sacensības cilnē **Spēlētāji** rindas sākumā esošs rokturis velk to ar peli vai pirkstu citā vietā vienā kustībā, nevis nospiežot katrai vietai **Uz augšu** vai **Uz leju**. Atlaižot tajā pašā vietā, no kurienes sākts, vai nospiežot Escape, nekas nepārvietojas. Rokturis ir visur, kur ir **Uz augšu** un **Uz leju**, un tie joprojām ir pieejami ar tastatūru.

### Spēlētāji

- **Katrs piedāvātais pasaules ranga spēlētājs norāda valsti, no kuras ir,** tāpēc divus vienāda vārda spēlētājus var atšķirt, un divus golfa kroketa spēlētājus ar vienādu vārdu piedāvā kā divus.

- **Pasaules ranga vārds seko vārdam, kas mainīts uz cita spēlētāja vārdu.** Ja mainiet spēlētāja vārdu uz tādu, kuram nav neviena kopīga vārda ar iepriekšējo, neatkarīgi no lielajiem burtiem un garumzīmēm, pasaules ranga vārds seko, kā tas jau sekoja vārda labojumam, ko pasaules rangs nepazīst. Tas atgriežas, kad vārds atkal ir labojums, un pasaules ranga vārdu, ko esat ievadījis pats, nekad nemaina.

- **Pasaules ranga vārds, kas izvēlēts no piedāvājumiem, ir piesaistīts šim pasaules ranga spēlētājam,** tāpēc, kad pasaules rangs viņu pārdēvē, katrs ar viņu saistītais spēlētājs tiek pārdēvēts kopā ar viņu. Cilnē **Rangi** ir uzskaitīta katra pārdēvēšana, ko veica vietne, ar vārdiem pirms un pēc un dienu, lai turnīra pārvaldnieks, kas redz pasaules ranga vārdu nomainītu, varētu saprast, kāpēc.

### Sacensības

- **Cilne Rangi sākas ar to, kuras sacensības pasaules ranga fails neiekļauj un kāpēc:** tās, kas spēlētas ar handikapu, atļauj neizšķirtus rezultātus, ir Advantage golfa krokets vai nav atzīmētas kā skaitāmas pasaules rangā. Ja neiekļauj nevienu, tur rakstīts «Visas sacensības ir iekļautas.» Pasaules ranga atbildīgais, kuram nerāda cilni **Sacensības**, tagad var atšķirt kļūdu no izvēles.

- **Grupas tabula rāda, ko katrs spēlētājs ir pārnesis,** kolonnu grupā ar virsrakstu **Pārnests** starp spēlētāju kolonnām un kopsummām, ja kāds grupā kaut ko pārnes. Pārnests skaitlis 0 rādās kā 0, bet tas, ko nekad nav pārnests, ir tukšs. Grupā, kurā spēlē atsevišķas partijas, un kur spēlētājs pārnes mača uzvaras, kas nav viņa partiju uzvaras, tabula rāda **Mači**, **Uzvaras** un **Vārtiņu starpība**.

- **Advantage sacensība pārnes SF% starpību, nevis vārtiņus.** Pārnests vārtiņš nav procentpunkts, tāpēc tas vairs neskaitās SF% starpībai Advantage grupā vai Šveices sistēmā. Sacensības dialogā **Pārnests** tiek prasīta SF% starpība vārtiņu vietā; tā var būt arī zem 0, un Advantage grupas tabula to rāda zem **SF% starpība**. Dialoga saglabāšana patur katru skaitli, ko tas neprasa.

### Ko redz sabiedrība

- **Turnīra nosaukums aizritas kopā ar lapu,** joslā zem piespraustās zaļās joslas, lai garš nosaukums vairs neaizņemtu divas vai trīs rindas katrā ekrānā.

- **Mobilajā ierīcē ceļš uz sākumu ir blakus izvēlnes pogai,** piespraustajā joslā.

- **Lasītāji var noņemt turnīru no sadaļas Jūsu nesenie turnīri,** ar krustiņu rindas beigās.

- **Spānijas reģioni ir tās autonomās kopienas,** kur iepriekš bija provinces. Turnīrs, kas notiek provincē, pieder šīs provinces kopienai.

### Lietotnes

- **Sacensības spēlētāji un bye var nolasīt un ievietot vietā.** `GET .../competitions/{competition}/players` tos uzskaita sacensības secībā, katru ar savu vietu, skaitot no 1. Spēlētāju vai bye var ievadīt vietā, un pārvietot tieši uz vietu ar `move?place=n`, lai lietotne, kas veido savu izslēgšanas turnīru, varētu novietot bye tur, kur to paredz tās izloze. Turnīra spēlētājus un sacensības var pārvietot uz vietu tādā pašā veidā.

- **Turnīra spēlētāji tiek nolasīti turnīra secībā,** katrs ar `position`, un grupas kopvērtējums saka, kurā tabulas rindā ir katrs spēlētājs, kā `displayOrder`.

## Izdots 2026-12-14

- **Vietne ir pārveidota no TypeScript uz Rust, lai tā darbotos labāk.**

### Sacensības

- **Sacensību veidu var mainīt, kamēr tajās nav saglabāta partija.** **Labot** tagad prasa veidu, tāpēc grupu, izslēgšanas turnīru vai Šveices sistēmu var padarīt par jebkuru no pārējiem ar jauno formu, nevis arhivēt un pievienot no jauna. Tiklīdz tajās ir saglabāta partija, izmaiņa tiek atteikta. Zaudētāju izslēgšanas turnīra veids netiek piedāvāts.

- **Par walkover tiek jautāts, lai kā tas būtu uzrakstīts.** "wo", "walkover", "walk over" un "walk-over" rezultātā tagad atver dialogu, kas jautā, vai izstāt pretinieku, tāpat kā "w/o". Tie ir angļu vārdi, ko vietne meklē. Vārdi, kas šos burtus tikai satur, piemēram, "two" vai "won", to nedara.

- **Cilne Rezultāti tālrunī rāda Labot zīmuli un Arhivēt atkritumu tvertni.** Pogas tika zīmētas kā tukši lodziņi.

### Ko redz sabiedrība

- **Spēlētāja vārds un tas, kas par viņu zināms, katrs paliek vesels.** Handikaps, ko spēlētājs pārstāv, un karogs nekad netiek dalīti pa rindām. Tālrunī tie ir rindā zem vārda; uz jebkā platāka tie ir blakus vārdam, kur ir vieta. Spēlētājam, kurš izstājies, tas viss ir pārsvītrots.

- **Ja abi izslēgšanas mača spēlētāji izstājušies, publiskā lapa virza tālāk to, kurš izstājās vēlāk,** tāpat kā sacensības.

- **Lasītāji var rakstīt administratoram no kājenes,** ar vārdu autortiesību rindā, jautājumam, kas nav kļūda.

## Izdots 2026-11-25

### Turnīrs

- **Pirms turnīra, kura nosaukums izskatās pēc testa, tiek jautāts.** Veidojot turnīru, kura nosaukumā ir viss vārds „test“, „testing“, „trial“, „fake“ vai „dummy“, vispirms atveras dialogs, kas saka, ka turnīrs tiks saglabāts un uzskaitīts visiem, un kas ved uz izmēģinājuma vietni, kur testam ir īstā vieta. **Saglabāt šo turnīru** to izveido, un **Atcelt** atstāj veidlapu tādu, kādu to ievadījāt. Izmēģinājuma vietnē neprasa, nedz arī tad, kad turnīru maina.

### Sacensības

- **Rezultātā ierakstīta nespēlēta uzvara jautā, vai pretinieku izstādīt.** Nospiežot **Pievienot partiju** pie rezultāta ar „w/o“, atveras dialogs, kas nosauc zaudētāju: **Izstādīt pretinieku**, **Pievienot rezultātu** vai **Atcelt**. Pretinieka izstādīšana nepievieno partiju un iztukšo rezultāta dialogu nākamajam. Izstādīts spēlētājs vairs nespēlē, un partijas, ko viņš nav izspēlējis, tiek izšķirtas bez viņa, kas skaitās labāk nekā partija, kas nekad nav notikusi. Jautā tikai par jaunu rezultātu un ne testa vai Advantage sacensībās.

### Lietotnes

- **API tagad ir `v1`.** Lietotnes adreses ir `/api/v1` tur, kur tās bija `/api/v0`. Lietotni, kas joprojām izsauc `/api/v0`, pāradresācija nosūta uz jauno adresi, tāpēc tā turpina darboties, taču tā jāmaina, jo pāradresāciju var noņemt.

## Izdots 2026-11-24

### Sacensības

- **Bloka kopsavilkums norāda arī partiju starpību.** Ja bloka mači ir labākie no vairāk nekā vienas partijas, kopsavilkums norāda uzvaras, zaudējumus, partiju starpību un vārtiņu starpību, jo partiju starpība neizšķirtu rezultātu izšķir pirms vārtiņiem. Kopsavilkums vairs nesaka, kā tā spēlētāji tiek ranžēti.

- **Sacensību flīzīte sadaļu joslā ir tikpat plata kā tās nosaukums.** Īsam nosaukumam vairs nav tikpat platas flīzītes kā garam.

### Lietotnes

- **Atslēga tagad var kaut ko mainīt.** Atslēga, kas izveidota lasīšanai un rakstīšanai, turnīrā drīkst darīt to, ko drīkst konts, kam tā izveidota: pārvaldnieka atslēga visu, rezultātu ievadītāja atslēga to, ko dara ar rezultātiem, un neko citu. Izveidojiet vienu sadaļā **API atslēgas** savā kontā, ja vēlaties, ierobežojiet to ar vienu turnīru un atsauciet to jebkurā laikā. Lapa **API POST galapunkti** palīdzībā saka, ko lietotne drīkst sūtīt. Tie vēl tiek nostiprināti, un daži tiks noņemti. Glabājiet atslēgu tikpat slepenībā kā paroli.

## Izdots 2026-11-22

### Turnīrs

- **Var izvēlēties Jaunzēlandes kroketa reģionus.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury un pārējie reģioni, kādos tiek dalīti Jaunzēlandes nacionālie turnīri, ir norādīti kā turnīra reģions blakus provincēm.

- **E-pasts par noņemtu nacionālo vai starptautisko statusu to pasaka.** Kad administrators noņem turnīram statusu, e-pasts tā pārvaldniekiem tagad saka, ka tas ir noņemts, un lūdz jūs pateikt, kāpēc nepiekrītat, ja nepiekrītat. Tas kā nacionāla pasākuma piemēru min Australian Open un kā starptautiska piemēru WCF Association Croquet Singles.

### Spēlētāji

- **Vārds pasaules rangā, ko pasaules rangs nepazīst, seko labotajam vārdam.** Vārda labošana atstāja **Spēlētāja vārds pasaules rangā** tādu, kāds tas bija, tāpēc spēlētājs, kas pievienots kā „aaa” un laboīts uz „Tim Murphy”, rangā joprojām bija pazīstams kā „aaa”. Ja rangs nepazīst vārdu, ar kādu spēlētājs tika atvērts, tas tagad kļūst par labojumu vārdu, kamēr jūs to rakstāt, līdz paši sākat rakstīt pasaules ranga vārdā. Tāds, ko rangs pazīst, ko parāda atzīme blakus, tiek saglabāts.

- **Handikaps tiek rādīts kā skaitlis, kāds tas ir.** Spēlētāju saraksts rāda „4” handikapam, ko ierakstījāt kā „4.0”, un „4” handikapam „+4”. Handikaps ar daļu, piemēram, „-1.5”, tiek rādīts tāds, kāds tas ir. To joprojām var ierakstīt ar zīmi vai punktu.

### Lietotnes

- **Lietotne var lasīt jūsu turnīrus no vietnes API.** Vietnei ir atklāta API (skatiet **Palīdzība lietotņu izstrādātājiem**), kas pagaidām tikai lasa. Varat izveidot atslēgu sadaļā **API atslēgas** savā kontā, lai lietotnei dotu savu kvotu: to var izveidot tikai lasīšanai vai lasīšanai un rakstīšanai, to var ierobežot ar vienu turnīru, un jūs to varat atsaukt jebkurā laikā. Glabājiet atslēgu tikpat slepenībā kā paroli.

### Ko redz sabiedrība

- **Gaidāmie turnīri sākumlapā ietver turnīru, kas sākās pēdējās divās dienās.** Turnīrs tiek rādīts no sešdesmit dienām pirms tā sākuma līdz dienai, kad tas beidzas, bet tāds, kas sākās pirms vairāk nekā divām dienām, tiek izlaists. Tātad dienās, kad to spēlē, to var atrast, pirms kāds tajā ir ierakstījis partiju, un pēc pirmajām divām dienām tas ir nesenajos rezultātos, kad ir pievienota partija.

- **Izslēgšanas turnīrs norāda, no cik partijām ir katras kārtas mači.** Virs katras kārtas izslēgšanas turnīra režģī un zem katras kārtas nosaukuma tā kopsavilkumā tagad ir teikts „Labākais no 3” vai tas, ko esat izvēlējies šai kārtai, lai nevienam nebūtu jāskaita rezultātu rūtiņas, lai to uzzinātu. Skatiet [Ko redz sabiedrība](../tournament-managers/standard-tournament/what-the-public-sees.md).

## Izdots 2026-11-15

### Turnīrs

- **Divas atzīmes nacionāla un starptautiska līmeņa pasākumam ir ievietotas rāmī ar nosaukumu "Neobligāti".** Lapā, kas izveido vai maina turnīru, **Nacionāla līmeņa pasākums** un **Starptautiska līmeņa pasākums** bija vienīgie, par ko jautāja zem apakšvirsraksta, un daži tos uzskatīja par izvēli, kas jāizdara. Turnīram nav jābūt nevienam no tiem, un rāmis to tagad saka. Vārds ir pievienots katrā vietnes valodā, un tulkojumiem, kas nav angļu valodā, vajadzīga dzimtās valodas lasītāja acs.

- **Turnīru, kas izveidots tikai kā tests, administrators var arhivēt, un viņš jūs informē.** Kas apgūst vietni, dažkārt izveido īstajā vietnē turnīru, kas vienmēr bija tikai tests. Administrators to tagad var arhivēt un nosūtīt e-pastu tā pārvaldniekiem, norādot izmēģinājuma vietni, kurā vingrināties. Nekas netiek dzēsts, tāpēc arhivētu turnīru var atjaunot. Pārvaldnieki, kas aizmirsuši savus kontus, un rezultātu ievadītāji e-pastu nesaņem.

### Spēlētāji

- **Dubultspēļu pāri var rakstīt arī ar slīpsvītru, plusa zīmi vai angļu vārdu "and", ne tikai ar &.** "Sam Someone / Alex Another" ir tas pats pāris, kas "Sam Someone & Alex Another". Vārds "and" tiek ņemts vērā tikai tad, ja stāv viens pats, tāpēc tādu vārdu kā "Sam Anderson" nepieņem par pāri. Kur pāris spēlē Šveices sistēmā vai grupā, to nosauc "T. Murphy & A. Sharpe" Šveices sistēmas rezultātā un "TM&AS" grupas tabulas augšā.

## Izdots 2026-11-11

### Turnīrs

- **Turnīra nosaukums piedāvā nosaukumus, kas vietnei jau ir.** Turnīrs bieži ir daļa no sērijas, ko katru gadu spēlē ar gandrīz tādu pašu nosaukumu. Tāpēc, kamēr lapā, kas izveido vai maina turnīru, rakstāt laukā **Nosaukums**, tiek piedāvāti vietnes turnīru nosaukumi. Nosaukums tiek piedāvāts, ja tajā ir katrs jūsu uzrakstītais vārds, jebkurā secībā un ar jebkādiem burtiem, tāpēc "CNSW Bronze" atrod "CNSW AC Bronze Medal". Izvēlieties kādu ar klikšķi vai ar bulttaustiņiem un taustiņu Enter un mainiet to, kā vēlaties. Taustiņš Escape aizver piedāvājumus. Nosaukums tiek piedāvāts vienu reizi neatkarīgi no tā, cik turnīriem tas ir, un turnīram, ko maināt, tā paša nosaukums netiek piedāvāts.

### Sacensības

- **Sacensības atveras cilnē Rezultāti, līdzko ir ievadīta kāda partija.** Atgriežoties sacensībās, lai ievadītu vēl rezultātus, vairs nav katru reizi jānospiež **Rezultāti**. Sacensības, kurās nav neviena lietojamas partijas, arī tādas, kurās vienīgā partija ir arhivēta, joprojām atveras cilnē **Spēlētāji**. Rezultātu ievadītājam tiek rādīta tikai cilne **Rezultāti**, kā agrāk.

- **Arhivējot sacensības vai testu, aiz to nosaukuma tiek pievienots numurs, lai nosaukumu varētu izmantot vēlreiz.** Sacensības, kas izveidotas ar nepareizu veidu, ir jāarhivē un jāpievieno no jauna, un jaunajām tagad var dot to pašu nosaukumu, kāds bija vecajām. Arhivējot "Block A", tās kļūst par "Block A (1)", izmantojot pirmo numuru, ar kuru neviena cita sacensību nosaukums nebeidzas. To adrese paliek tāda, kāda bija, un atjaunotas sacensības saglabā jauno nosaukumu. Arhivēts tests tiek numurēts tāpat, un, mainot komandas īsais nosaukums, tas paliek nemainīts. Skatiet [Sacensības](../tournament-managers/standard-tournament/competitions.md).

## Izdots 2026-11-10

Šīs ir galvenās izmaiņas tiem, kas vada turnīrus. [Palīdzībā turnīru pārvaldniekiem](../tournament-managers/index.md) ir visas detaļas.

### Spēlētāji

- **Spēlētāji tiek ievadīti vienreiz, turnīrā.** Agrāk spēlētāji tika pievienoti katrās sacensībās atsevišķi. Tagad turnīra cilne **Spēlētāji** ir vieta, kur tos pievienot, labot, sakārtot un arhivēt, un tur izlabots spēlētājs ir izlabots katrās sacensībās, kurās viņš ir, un katrā publiskajā lapā. Skatiet [Spēlētāji](../tournament-managers/standard-tournament/players.md).

- **Daudzus spēlētājus var pievienot uzreiz.** Cilnē **Spēlētāji** nospiediet **Pievienot spēlētājus**, blakus **Pievienot spēlētāju**, un ielīmējiet sarakstu, kurā katram spēlētājam ir sava rinda. Tiek pievienots katrs saraksta spēlētājs. Saraksta pirmajā rindā ir lauku nosaukumi.

- **Dubultspēļu pāri var izveidot no diviem jau ievadītiem spēlētājiem.** Cilnē **Spēlētāji** nospiediet **Pievienot pāri**, izvēlieties pirmo un otro spēlētāju un vēlreiz nospiediet **Pievienot pāri**. Pāris tiek nosaukts "Sam Someone & Alex Another" vai "Peter & Rosie Landrebe", ja abiem ir viens un tas pats uzvārds. Dialogs paliek atvērts, lai varētu izveidot nākamo pāri. Skatiet [Spēlētāji](../tournament-managers/standard-tournament/players.md#adding-a-pair).

- **Spēlētājam var būt handikaps**, piemēram, 4, +4 vai -1.5. Tas tiek rādīts aiz spēlētāja vārda kopā ar to, ko viņš pārstāv, ja tāds ir, kā Tim Murphy (4, Australia).

- **Tas, ko spēlētājs pārstāv, tiek ieteikts.** Rakstot to, tiek ieteikti klubi un valstis, ko spēlētāji ir pārstāvējuši, pievienojot viņus jebkurā turnīrā un jebkurā sporta veidā. Lai sāktu, uzrakstiet divus burtus.

### Sacensības

- **Viena poga pievieno sacensības.** Atsevišķo pogu jaunai grupai, jaunai Šveices sistēmai un jaunam izslēgšanas turnīram vietā nospiediet **Pievienot sacensības**. Dialogs prasa nosaukumu un veidu (grupa, izslēgšanas turnīrs vai Šveices sistēma) un tad to, ko šis veids prasa: kāds katrs mačs ir labākais no, un izslēgšanas turnīram vietas tā izlozē. Tas paliek atvērts, lai varētu pievienot vairākas uzreiz. Sacensību veidu pēc tam nevar mainīt: arhivējiet tās un pievienojiet vēlreiz. Skatiet [Sacensības](../tournament-managers/standard-tournament/competitions.md).

- **Izslēgšanas turnīrs var pārņemt cita izslēgšanas turnīra kārtas zaudētājus.** Izslēgšanas turnīra dialogā nospiediet **Pievienot zaudētāju izslēgšanas turnīru**, nosauciet to un izvēlieties kārtu, kuras zaudētāji tajā spēlē tālāk. Tā spēlētāji tur tiek ielikti, līdzko katrs mačs ir izšķirts, tāpēc jums nav jāievada viņi ar roku.

- **Grupai var norādīt, kā tiek izšķirti spēlētāji ar vienādu uzvarēto maču skaitu.** Grupas dialogā izvēlieties tās **Neizšķirta rezultāta izšķiršana**: partiju starpība, tad vārtiņu starpība, tad kurš kuru uzvarēja; tikai kurš kuru uzvarēja; vai cits, kas nozīmē, ka nav zināmas metodes, tāpēc spēlētāji paliek vienādi un dala vietu. Jauna grupa sākas ar partiju starpību, tad vārtiņu starpību, tad kurš kuru uzvarēja.

- **Sacensībās var norādīt lielāko vārtiņu skaitu, līdz kuram tiek spēlētas partijas.** Sacensību dialogā **Maksimālais vārtiņu skaits** pieņem veselu skaitli, kas ir vismaz 1. Atstājiet to tukšu, ja maksimuma nav, un sacensībām būs sava sporta veida parastais skaits: 26 vai 13 golfa kroketa gadījumā.

### Spēlētāji sacensībās

- **Spēlētāji tiek ielikti sacensībās no saraksta.** Sacensību lapā izvēlieties turnīra spēlētāju nolaižamajā sarakstā un nospiediet **Pievienot spēlētāju**. Nolaižamais saraksts piedāvā tikai spēlētājus, kas vēl nav sacensībās. Izslēgšanas turnīrā tas piedāvā arī **Bye** pāri palikušajām vietām. Skatiet [Spēlētāju ievadīšana sacensībās](../tournament-managers/standard-tournament/entering-players-in-a-competition.md).

- **Vairākus spēlētājus var pievienot sacensībām uzreiz.** Sacensību cilnē **Spēlētāji** nospiediet **Pievienot vairākus**, blakus **Pievienot spēlētāju**, atzīmējiet vajadzīgos spēlētājus vai lodziņu virs saraksta, lai atzīmētu visus, un nospiediet **Pievienot atlasītos**. Viņi tiek ielikti turnīra kārtībā. Ja kādu nevar pievienot, otrs dialogs pasaka, kuru un kāpēc, un jautā, vai pievienot pārējos. Skatiet [Spēlētāju ievadīšana sacensībās](../tournament-managers/standard-tournament/entering-players-in-a-competition.md#adding-several).

### Turnīrs

- **Jauns turnīrs sākas šajā mēnesī.** Tā sākums ir šī mēneša pirmais datums un beigas ir tā pati diena, un beigu datums seko sākuma datumam, līdz izvēlaties savu.

- **Valsti, štatu vai provinci un sporta veidu izvēlieties no sarakstiem.** Turnīram vajadzīga valsts un sporta veids. Izvēloties citu valsti, štats vai province tiek notīrīta. Spēlētāja vai komandas karogs tiek izvēlēts no saraksta, kurā pirmās ir visbiežāk izmantotās valstis.

- **Sadaļu josla seko sacensībām.** Pēc sacensību vai testa pievienošanas, mainīšanas, pārvietošanas, arhivēšanas vai atjaunošanas josla turnīra lapā piedāvā to, kas turnīrā tagad ir, bez lapas atkārtotas atvēršanas.

- **Palīdzības ikona vairākās administrēšanas lapās.** Apaļā jautājuma zīme ir lapās, kas izveido un maina turnīru, turnīra un sacensību cilņu rindā un blakus turnīru sarakstam. Katra ved uz palīdzību par to, ko skatāties, citā cilnē, lai lapa paliktu atvērta.

### Piezīmes

- **Pārvaldnieka piezīmes: izmantojiet tās reportāžas vietā, lai pateiktu spēlētājiem, kas viņiem jāzina.** Formāts, izmaiņa spēļu kārtībā, pusdienu laiks. Piezīme tiek rakstīta turnīra cilnē **Piezīmes**, ar nosaukumu un aprakstu Markdown formātā, un pirms pievienošanas varat to priekšskatīt. Spēlētāji piezīmes atrod turnīra publiskajā lapā Piezīmes. Piezīme, ko viņi nav izlasījuši, ir atzīmēta ar zvaigznīti, un tāpat ir sadaļa Piezīmes katrā turnīra lapā, līdz viņi to atver. Piezīme, ko labojat, tiek atzīmēta vēlreiz visiem, kas to bija izlasījuši. Skatiet [Piezīmes](../tournament-managers/standard-tournament/notes.md).

- **Tas, kas agrāk bija turnīra Piezīmes, tagad ir tā Apakšvirsraksts.** Tas, ko tur rakstījāt, tiek paturēts kā turnīra apakšvirsraksts un joprojām tiek rādīts zem turnīra nosaukuma katrā publiskajā lapā. Tas tiek rakstīts Markdown formātā un var būt līdz 2000 rakstzīmēm. Tas ir paredzēts tam, kas lasītājiem jāzina neatkarīgi no tā, kurā lapā viņi ir. Izmantojiet piezīmi jaunumiem, kas mainās, turnīram ritot.

### Ko redz publika

- **Grupā ir redzams, kurā vietā ir katrs spēlētājs**, pēdējā slejā ar virsrakstu #, ar rindu zem tabulas, kas saka, kā tika izšķirti spēlētāji ar vienādu uzvarēto maču skaitu.

- **Starpvalstu vairogs tiek sarindots pēc maču starpības.** Komandas tiek sarindotas pēc testiem: uzvarētie mači mīnus zaudētie mači.
