# Kas jauns

## Izlaists 2027-01-02

- **Spēlētāja meklēšana ir ātrāka.** Viena burta meklēšana varēja ilgt divas sekundes, jo tika nolasīts katrs turnīrs visiem, kurus tā varētu atrast. Tagad vārdi tiek glabāti gatavi meklēšanai. Ātrāk atveras arī spēlētāja paša lapa ar turnīriem, kuros viņš ir spēlējis. Tiek atrasts tas pats, kas iepriekš.

## Izlaists 2026-12-31

- **Divreiz nospiesta poga izdara darbu vienreiz.** Dubultklikšķis veidlapā varēja to nosūtīt divreiz, tāpēc tika izveidotas divas API atslēgas un parādīta tikai otrā vai autors nenonāca pie tikko sāktās reportāžas. Otrais spiediens tagad tiek izlaists. Ja nospiežat ko citu, piemēram, citu motīvu, tas joprojām darbojas uzreiz.

- **Lai pieprasītu ceļu atpakaļ savā kontā, jābūt ieslēgtiem skriptiem.** Lapa tagad izmanto Google reCAPTCHA, lai atšķirtu cilvēku no programmas, tāpat kā reģistrēšanās, tāpēc to nevar izmantot, lai sūtītu e-pastus svešiem cilvēkiem. Ja skripti ir izslēgti, to uzzināsiet, pirms kaut ko aizpildāt. Jaunas paroles iestatīšanai ar saiti, ko saņemat e-pastā, tie nav vajadzīgi. Vairāk stāsta lapa [Skripti un sīkdatnes](readers/scripting-and-cookies.md).

- **Sākumlapa atveras ātrāk.** Neseno rezultātu atrašana varēja ilgt vairāk nekā sekundi, jo tam tika nolasīta katra jebkad saglabātā partija. Tagad tiek nolasītas tikai pēdējās nedēļas partijas.

- **Palīdzība stāsta, kā turnīru paturēt pa rokai ar grāmatzīmi,** [pārlūkā Chrome Android ierīcē](readers/home-screen.md#a-bookmark-on-android) un [pārlūkā Safari iPhone tālrunī vai iPad planšetē](readers/home-screen.md#a-bookmark-on-an-iphone), jo vietnes ikona sākuma ekrānā vienmēr atver sākumlapu.

### Lietotņu izstrādātājiem

- **To, ko lasa turnīra pārvaldnieki, var lasīt arī lietotne:** [pārvaldnieka piezīmes, rezultātu ievadītājus, komandas un katras komandas spēlētājus](api/get-endpoints.md#managers-only). Atbildi saņem pārvaldnieka atslēga vai pieteicies pārvaldnieks, un neviens cits.

- **Lietotne var pajautāt [paša izsaucēja turnīrus](api/get-endpoints.md#callers-own),** kurus viņš gada laikā pārvalda vai kuriem ievada rezultātus, un gadus, kuros viņam kāds ir. Tā var arī pajautāt vietnes turnīru un sacensību nosaukumus, lai tos ieteiktu rakstīšanas laikā.

- **Var labot vairāk.** [POST galapunkti](api/post-endpoints.md) tagad labo un dzēš pārvaldnieka piezīmi, labo spēlētāju, komandu, komandas spēlētāju un testu, maina sacensības vai pārveido tās citā veidā un nosaka, ko spēlētājs pārnes.

- **Grupa norāda, cik kārtās to spēlē,** kā `rounds`: cik reižu satiekas katri divi tās spēlētāji.

- **Lietotne var pajautāt, [vai tiek piedāvāts Advantage Golf Croquet](api/get-endpoints.md#advantage)** vietnē, kurai tā jautā, pirms tā nosūta sacensības, kas tiktu noraidītas.

## Izlaists 2026-12-20

- **Šī gada turnīri ir viena pieskāriena attālumā no jebkuras lapas.** **Turnīri**, starp saitēm aiz **Sākums**, ved uz šī gada turnīriem. Mobilajā ierīcē tā ir arī piespraustajā joslā, starp mājiņu un izvēlnes pogu, tāpēc turnīrs, kas vēl tālu priekšā vai sen beidzies, vairs nav tālu lejā sākumlapā.

- **Piezīme vai reportāža, kuras rinda sākas ar diviem gājienu numuriem, tiek parādīta.** Rinda kā "1. 1. Sam roquets Alex" neļāva parādīt visu piezīmi. Tagad tā tiek parādīta tāda, kāda uzrakstīta.

- **[Privātuma paziņojums](privacy.md) runā gan ar spēlētājiem, gan ar kontu īpašniekiem.** Tam ir trīs daļas: kontu īpašniekiem, ikvienam, kas spēlējis turnīrā, un ikvienam lasītājam. Katra saka, kas tiek glabāts, kas to var redzēt un kā to var labot vai noņemt. Spēlētājs tagad var lūgt, lai viņa vārdu noņem.

- **Par vietnes drošības problēmu var ziņot privāti.** Vietnes drošības fails `/.well-known/security.txt` saka, kā to darīt, kā to sagaida tie, kas šādas problēmas atrod.

### Lietotņu izstrādātājiem

- **Turnīru var atrast pēc tā adreses,** `/api/v1/tournaments/at/{year}/{sport}/{slug}`, ar vienu pieprasījumu, nevis pārlapojot visu tā gadu. Turnīra lasījums arī norāda tā sporta veida `usualMaximumHoops` un `countsTowardsWorldRankings`, no kuriem vietnes forma sāk jaunas sacensības.

- **Turnīru var mainīt** ar [`PATCH /api/v1/tournaments/{id}`](api/post-endpoints.md#change-tournament). Tas pieņem laukus, ko pieņem turnīra izveide, un tikai tos, kuri jāmaina. Pārdēvēts turnīrs saglabā savu adresi.

- **Sacensību partijas saka, vai to spēlētājus var mainīt,** kā `playersChangeable`, pārvaldniekam vai rezultātu ievadītājam, kas tās drīkst labot, lai lietotne iepriekš zinātu, vai labojums, kas nosauc citus spēlētājus, tiks noraidīts.

- **Uz [Ko atslēga drīkst darīt](api/get-endpoints.md#permissions) atbild arī pieteiktam lietotājam,** ja atslēga netiek sūtīta, lai lietotne, kas strādā ar lasītāja paša pieteikšanos, varētu pajautāt, vai viņš drīkst ievadīt rezultātus.

- **Pieteikts lietotājs, kas nesūta atslēgu, tiek skaitīts pēc sava konta,** ar pieprasījuma bez atslēgas limitu, nevis pēc savas adreses, lai cilvēkiem, kas pieteikušies vienā lietotnē no vienas adreses, katram būtu savs limits.

- **IPv6 adrese tiek skaitīta pēc tās tīkla,** tās pirmajiem 64 bitiem, pieprasījuma bez atslēgas limitam. IPv4 adrese tiek skaitīta visa, kā līdz šim.

- **Jauna parole aptur konta API atslēgas.** Ja to iestata ar saiti, ko sūta aizmirstas paroles gadījumā, vai maina pieteiktā stāvoklī, katra konta atslēga tiek atsaukta. Lapa vai e-pasts pēc tam to pasaka, un atslēgas paliek konta sarakstā, atzīmētas kā atsauktas.

## Izlaists 2026-12-18

- **Turnīra nosaukums aizritas kopā ar lapu.** Tas atrodas joslā zem piespraustās zaļās joslas, kopā ar turnīra apakšvirsrakstu, nevis pašā joslā, tāpēc garš nosaukums vairs neaizņem divas vai trīs rindas katrā ekrānā. Joslā ir vietnes nosaukums, meklēšana, izvēlne un jūsu konts, un tā ir viena rinda katrā lapā. Meklēšanas un spēlētāju lapām nosaukums arī ir šajā joslā.

- **Mobilajā ierīcē ceļš uz sākumu ir blakus izvēlnes pogai.** Mājiņa, kas ved uz turnīru sarakstu, bija aiz pogas. Tagad tā ir arī piespraustajā joslā, kur vien saites atrodas aiz pogas, tāpēc tā paliek redzama, kamēr lapa ritinās.

- **Turnīru var noņemt no sadaļas Jūsu nesenie turnīri.** Katras rindas beigās ir krustiņš, kas noņem šo turnīru no saraksta, saglabājot jūsu filtru un kārtošanu, tāpēc turnīrs, kas atvērts kļūdas dēļ, vairs nepaliek, kamēr to nenostumj pieci citi.

- **Saite zem gaidāmajiem turnīriem ved uz gadiem, kuros tie sākas.** Vienmēr veda uz šo gadu, tāpēc vēlā gada laikā, kad gaidāmie turnīri ir nākamā gada, tā veda uz lapu, kurā tie nav uzskaitīti. Tagad ir saite katram gadam, kurā sākas gaidāmie turnīri, vispirms agrākajam.

- **Meklēšanas un spēlētāja turnīri mobilajā ierīcē ir datēti tāpat kā citi saraksti.** Datumi, kas pāriet citā mēnesī, tiek lauzti pirms domuzīmes, un gads, kas nav šis gads, parādās zem datumiem, lai nosaukumiem būtu vairāk vietas.

- **Grupas tabula rāda, ko katrs spēlētājs ir pārnesis.** Ja kāds grupā kaut ko pārnes, starp spēlētāju kolonnām un kopsummām ir kolonnu grupa ar virsrakstu **Pārnests**, kurā redzams, kas tiek pārnests katrā kopsummā, tāpēc kopsumma mīnus pārnestais ir nospēlētais. Atsaukta spēlētāja pārnestais ir pārsvītrots, tāpat kā viņa partijas.

- **Grupa, kurā spēlē atsevišķas partijas, rāda mačus, kā arī uzvaras, kur tie atšķiras.** Vietas nosaka mača uzvaras, arī pārnestās, tāpēc, kur spēlētājs pārnes mača uzvaras, kas nav viņa partiju uzvaras, tabula rāda **Mači**, **Uzvaras** un **Vārtiņu starpība** un saka, kāpēc spēlētājs ir savā vietā.

- **Advantage sacensība pārnes SF% starpību, nevis vārtiņus.** Pārnests vārtiņš nav procentpunkts, tāpēc tas vairs neskaitās SF% starpībai Advantage grupā vai Šveices sistēmā. SF% starpību var pārnest tā vietā, un Advantage grupas tabula to rāda zem **SF% starpība**.

- **Spānijas reģioni ir tās autonomās kopienas,** kur iepriekš bija provinces, jo spāņu kroketu organizē pēc kopienām. Turnīrs, kas notiek provincē, pieder šīs provinces kopienai.

### Lietotņu izstrādātājiem

- **Grupas kopvērtējums saka, kurā tās tabulas rindā ir katrs spēlētājs,** kā `displayOrder`, pirmā ir 1, lai lietotne varētu izkārtot spēlētājus tāpat kā grupas lapa. Kopvērtējums joprojām ir vietu secībā.

- **Turnīra spēlētāji tiek uzskaitīti turnīra pašu secībā,** katrs ar `position`, viņa vieta starp spēlētājiem, kas tiek izmantoti, skaitot no 1. Iepriekš tie bija uzskaitīti pēc vārda.

- **Sacensības spēlētājus un bye var nolasīt** pie `/api/v1/tournaments/{tournament}/competitions/{competition}/players`, sacensības secībā, katrs ar savu vietu, skaitot no 1. Spēlētāju vai bye var ievadīt vietā un pārvietot tieši uz citu ar `move?place=n`, lai lietotne varētu novietot izslēgšanas turnīra bye tur, kur to paredz tās izloze. Turnīra spēlētājus un sacensības var pārvietot uz vietu tādā pašā veidā.

- **Sporta veids, ko vietne nepiedāvā, tiek noraidīts kā nezināms.** Pieprasījums croquetscores.com ar `sport=gb` vai gateballscores.com ar `sport=ac` tika atbildēts ar 500. Tagad tas tiek atbildēts ar 400 un `Tournaments.SportUnknown`.

## Izlaists 2026-12-14

- **Vietne ir pārveidota no TypeScript uz Rust, lai tā darbotos labāk.**

- **Administratoram varat rakstīt no kājenes.** Vārds autortiesību rindā atver jaunu e-pastu personai, kas uztur vietni, jautājumam, kas nav kļūda. **Ziņot par kļūdu** joprojām ir pieejams kļūdām.

- **Jūsu nesenie turnīri sākumlapā ir virs filtra.** Piezīme zem virsraksta saka, ka filtrs tos nemaina.

- **No bez Līdz parāda katru turnīru, sākot ar to dienu.** Iepriekš tas tika uzskatīts par vienu dienu. Līdz, kas ir agrāk par No, aptur pati veidlapa un pasaka to blakus Līdz, nevis aizsūta jūs uz lapu, kas to noraida.

- **Valsts reģioni tiek piedāvāti, tiklīdz izvēlaties valsti** filtrā, nenospiežot vispirms **Filtrēt**. 2026. un 2027. gada lapas, kad izvēlēts reģions, saka, ka turnīriem, kas pievienoti pirms 2026. gada novembra, tā var nebūt.

- **Spēlētāja vārds un tas, kas par viņu zināms, katrs paliek vesels.** Handikaps, ko spēlētājs pārstāv, un karogs nekad netiek dalīti pa rindām, un arī vārds ne. Tālrunī tie ir rindā zem vārda; uz jebkā platāka tie ir blakus vārdam, kur ir vieta. Spēlētājam, kurš izstājies, tas viss ir pārsvītrots.

- **Izslēgšanas sacensības tālrunī rāda bultas tikai virs un zem režģa**, nevis arī malu vidū.

- **Ja abi izslēgšanas mača spēlētāji izstājušies, lapa virza tālāk to, kurš izstājās vēlāk,** tāpat kā sacensības. Iepriekš tā virzīja to, kurš bija izlozēts otrais.

- **Palīdzība pastāsta, kā atrast citu turnīru un kur jautāt par pasaules rangu.** Abi ir starp populārajiem jautājumiem palīdzības pirmajā lapā. Jautājumi par to, kā rangs tiek aprēķināts, jāuzdod Pasaules kroketa federācijai.

### Lietotņu izstrādātājiem

- **Lietotne var lasīt Golf Croquet pasaules ranga spēlētājus un viņu spēles,** adresē `/api/v1/gc/world-ranking-players`, tāpat kā Association Croquet spēlētājus adresē `/api/v1/ac/world-ranking-players`.

## Izlaists 2026-11-25

- **Tālrunī lapai ir vairāk vietas.** Baltais panelis, kas satur lapu, stiepjas no vienas ekrāna malas līdz otrai, un teksts un joslas virs un zem tā ir 10 pikseļu attālumā no malas, nevis 41. Veidlapa uz zaļās lapas saglabā savu malu. Platāki ekrāni ir tādi, kādi bija.

- **Vārds izslēgšanas turnīra kopsavilkumā nekad netiek pārtraukts vārda vidū.** Tas lauzās tikai pie atstarpēm. Ja vārds ir platāks par vietu blakus rezultātiem, kopsavilkums ritinās uz sāniem lapas iekšienē, nevis bīda lapu ārā.

## Izlaists 2026-11-24

- **Bloka kopsavilkums norāda arī partiju starpību.** Ja bloka mači ir labākie no vairāk nekā vienas partijas, tā kopsavilkums norāda uzvaras, zaudējumus, partiju starpību un vārtiņu starpību, jo partiju starpība neizšķirtu rezultātu izšķir pirms vārtiņiem. Bloks ar vienām partijām norāda uzvaras, zaudējumus un vārtiņu starpību kā agrāk. Kopsavilkums vairs nesaka, kā tā spēlētāji tiek ranžēti.

- **Sacensību flīzīte sadaļu joslā ir tikpat plata kā tās nosaukums.** Īss nosaukums, piemēram, "Block A", bija ar tikpat platu flīzīti kā garš, tāpēc joslai vieta beidzās ātrāk, nekā vajadzēja.

- **Tālrunī sākumlapas datumi aizņem mazāk vietas.** Datumu kolonna ir tik plata kā nedēļas nogales datumi, piemēram, "19-21 Nov", un nosaukumiem ir pārējais. Datumi, kas iet no viena mēneša otrā, tiek pārnesti pirms defises, tāpēc otra rinda ar to sākas. Sadaļā **Jūsu nesenie turnīri** šā gada turnīrs gadu nenorāda, bet cita gada turnīrs to norāda zem saviem datumiem.

### Lietotņu izstrādātājiem

- **Lietotne var kaut ko mainīt ar atslēgu, kas izveidota rakstīšanai.** To, ko maina pašas vietnes lapas, maina tās pašas adreses `/api/v0`: izveidot turnīru, tā sacensības, spēlētājus, komandas un partijas, un to, kas to drīkst pārvaldīt un ievadīt rezultātus. Atslēga drīkst darīt to, ko drīkst konts, kam tā izveidota, un rezultātu ievadītāja atslēga drīkst darīt to, ko dara ar rezultātiem, un neko citu. Lapa **API POST galapunkti** palīdzībā saka, ko katra adrese pieņem un atbild. Tie vēl tiek nostiprināti, un daži tiks noņemti.

- **Lietotne var pajautāt, kas var būt turnīrs.** Sporta veidi, formāti un valstis ar to reģioniem ir `/api/v0/tournaments/sports`, `/api/v0/tournaments/formats` un `/api/v0/countries`, valodā, ko lietotne pieprasa, tāpēc tas, ar ko tā izveido turnīru, ir tas, ko piedāvā vietne.

- **Lietotne var lasīt pasaules ranga spēlētājus un viņu partijas.** Association Croquet spēlētāji, ko pazīst pasaules ranga saraksti, ir `/api/v0/ac/world-ranking-players`, un katra spēlētāja partijas, secībā, kādā tās pievienotas, ir adresē, ko norāda spēlētājs. Vārdi tiek atjaunināti no rangu sarakstiem, kad saraksts tiek pieprasīts no sākuma, ne biežāk kā reizi stundā.

- **API galapunkti palīdzībā ir divas lapas, viena GET galapunktiem un viena POST galapunktiem,** katrā valodā.

### Pasaules ranga atbildīgie

- **Association Croquet ranga spēlētāju tur pēc numura, ko viņam dod ranga saraksti.** Spēlētājs, ko ranga saraksti pārdēvē, ir tas pats spēlētājs, tas, kas izkrīt no saraksta, tiek arhivēts un netiek aizmirsts, un tas, kas atkal tiek uzskaitīts, vairs nav arhivēts. Saraksts, kas vienu vārdu piešķir diviem spēlētājiem vai vienu numuru diviem vārdiem, tiek noraidīts pilnībā un nekas netiek mainīts, un administrators tiek informēts pa e-pastu.

## Izlaists 2026-11-22

- **Sākumlapa atceras turnīrus, ko nesen skatījāties.** Kad atverat turnīru, tas kļūst par pirmo sadaļā **Jūsu nesenie turnīri**, starp filtru un nesenajiem rezultātiem, līdz pieciem, lai varētu atgriezties pie tiem, kurus sekojat, nemeklējot tos sarakstos. Tie tiek glabāti jūsu pašu ierīcē sīkdatnē, kurā ir tikai turnīru adreses, un saraksts netiek rādīts vispār, līdz esat atvēruši kādu. Palīdzība pasaka, kas ir šī sīkdatne.

- **Gaidāmajos turnīros ir arī tie, kas sākās pēdējās divās dienās.** Turnīrs, kas ir sācies un nav beidzies, tiek rādīts līdz dienai, kad tas beidzas, ja tas sākās ne agrāk kā pirms divām dienām, tāpēc dienās, kad to spēlē, to var atrast, pirms kāds tajā ir ierakstījis partiju. Tie, kas sākās agrāk, ir nesenajos rezultātos, kad ir pievienota partija.

- **Izslēgšanas turnīrs norāda, no cik partijām ir katras kārtas mači.** Virs katras kārtas izslēgšanas turnīra režģī un zem katras kārtas nosaukuma tā kopsavilkumā ir teikts „Labākais no 3” vai tas, ko turnīra pārvaldnieks izvēlējies šai kārtai.

- **Rezultāts ietilpst savā rūtiņā izslēgšanas turnīra kopsavilkumā, un vārds paliek kopā grupas kopsavilkumā.** Šaurā ekrānā Advantage rezultāts, kas rakstīts kā „83% (5/6)”, izlīda no savas rūtiņas pāri vārdiem, un vārds grupas kopsavilkumā varēja tikt pārnests aiz vārda. Pāris paliek kopā katrā & zīmes pusē.

- **Vietni var pievienot tālruņa sākuma ekrānam.** Poga lapas kājenē to piedāvā, kad to var jūsu pārlūks, un **Vietnes pievienošana sākuma ekrānam** palīdzībā pasaka, kā to izdarīt iPhone un Android tālrunim. Croquet Scores un Gateball Scores ir katrai sava ikona, lai jūs tās varētu atšķirt.

- **Ir norādīti Jaunzēlandes kroketa reģioni.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury un pārējos reģionus, kādos tiek dalīti Jaunzēlandes nacionālie turnīri, var izvēlēties kā turnīra reģionu.

### Lietotņu izstrādātājiem

- **Ir atklāta API.** Lietotne var lasīt viena gada turnīrus, turnīru ar tā sacensībām un spēlētājiem, sacensību partijas un kārtību, turnīrus, kas mainījuši gadu, un turnīrus, kas arhivēti, kā JSON adresē `/api/v0`. Tā ir `v0`, kamēr tā tiek izstrādāta. Lasīt drīkst ikviens, un lietotnei, kas sūta atslēgu, kas izveidota sadaļā **API atslēgas** jūsu kontā, ir sava kvota, sākumā 60 pieprasījumu minūtē un 10 000 dienā. Lietotne bez atslēgas dala kvotu pēc savas adreses, 10 minūtē un 500 dienā.

- **Atslēga ļauj lietotnei darboties jūsu vārdā bez jūsu paroles.** Izveidojiet atslēgu savā kontā, pasakiet, kam tā paredzēta, un atsauciet to, kad vairs nevēlaties, lai to lieto. Atslēgu var izveidot tikai lasīšanai vai lasīšanai un rakstīšanai, un to var ierobežot ar vienu turnīru. API pagaidām tikai lasa. Tiek glabāts tikai atslēgas jaucējkods (hash), tāpēc atslēga tiek parādīta vienu reizi, kad to izveidojat.

- **Atbildei var pievienot laukus bez jaunas versijas.** Lietotnei jāignorē lauks, ko tā nepazīst. Izmaiņa, kas salauztu lietotni, tiek izdarīta kā jauna versija blakus vecajai, lai lietotne, kas rakstīta `v1`, turpinātu darboties, kad parādīsies `v2`. **Palīdzība lietotņu izstrādātājiem** un **API galapunkti** palīdzībā pasaka, ko katra adrese pieņem un atbild, visās valodās.

- **Handikaps API ir skaitlis.** Tas ir `4.5`, nevis `"4.5"`, un `null`, ja spēlētājam tā nav.

### Pasaules ranga atbildīgie

- **Otrā Golf Croquet partiju izklājlapa satur dienu, kad katra partija tika ierakstīta.** Pievienojiet adresei `rankings2` tur, kur ir `rankings`, un I kolonna norāda dienu, kad katra partija tika ierakstīta, kā Excel datumu, tās vietas laikā, kur turnīrs tiek spēlēts. Cilne Rangi to piedāvā kā **Lejupielādēt partijas pasaules rangam ar partijas datumu**. Pirmā izklājlapa ir tāda, kāda bija, jo atbildīgo programmatūra to lasa pēc pozīcijas.

## Izlaists 2026-11-15

- **Dubultspēļu pāris meklēšanā ir viens spēlētājs, neatkarīgi no tā, kurš no abiem spēlētājiem nosaukts pirmais.** "Sam Someone & Alex Another" un "Alex Another & Sam Someone" spēlētāju lapā bija divi ieraksti, tāpat kā "Peter & Rosie Landrebe" un "Rosie & Peter Landrebe". Tagad tie ir viens, vienā adresē, norādīts ar nosaukumu, ko rakstīja pēdējais turnīrs.

- **Dubultspēļu pāri var rakstīt arī ar slīpsvītru, plusa zīmi vai angļu vārdu "and", ne tikai ar &.** "Sam Someone / Alex Another", "Sam Someone + Alex Another" un "Sam Someone and Alex Another" visi tiek lasīti kā pāris. Vārds "and" tiek ņemts vērā tikai tad, ja stāv viens pats, tāpēc tādu vārdu kā "Sam Anderson" nepieņem par pāri.

- **Pāris Šveices sistēmas rezultātos un grupu tabulās tiek nosaukts īsi.** Šveices sistēmas rezultātā bija pirmā spēlētāja vārda pirmais burts un otrā spēlētāja uzvārds. Tagad tajā nosaukts katrs spēlētājs, kā "T. Murphy & A. Sharpe", un uzvārds, kas abiem ir kopīgs, tiek nosaukts vienreiz, kā "R. & P. Landrebe". Grupas tabulas kolonnu virsraksti ir katra spēlētāja iniciāļi, savienoti ar &, piemēram, "TM&AS", vai "RL&PL" kopīga uzvārda gadījumā.

- **Gvatemala ir iekļauta valstīs, kurās nesen neviens nav spēlējis.** Agrāk tā bija norādīta kopā ar valstīm, kurās turnīri notikuši kopš 2025. gada.

- **Vietne skaita, cik lasītāju nāk un kuras lapas viņi lasa.** Tā izmanto Cloudflare tīmekļa analītiku katrā lapā, ko redz lasītāji. Lapas, kurās strādā pārvaldnieki, netiek skaitītas. Tā neizmanto sīkdatnes un lietotāju neidentificē citādi kā pēc viņa IP adreses.

- **Turnīri tiek publicēti kā faili, ko var izmantot ikviens.** Katrs publiskais turnīrs, gan kroketa, gan gateball, tiek ierakstīts savā failā ar saviem spēlētājiem un sacensībām vai ar komandām un testiem tur, kur spēlē komandas, iekļaujot atsauktās partijas, kas atzīmētas kā atsauktas. Tie glabājas Git repozitorijā `CroquetScores/data.croquetscores.com`, ko atjaunina katru stundu, tāpēc varat sakārtot rezultātus vai kaut ko no tiem izveidot, un labojums parādās kā izmaiņa ar datumu. Failā nav neviena konta, e-pasta adreses, piezīmes vai komentāra, nav arī nekā arhivēta vai no izmēģinājuma vietnes.

### Ārkārtas gadījumā

- **Ir lapa tam, kam jāpārņem vietne.** Ja tas, kas vada vietni, to nevar, jo ir slims vai ilgi prombūtnē, ikviens pieteicies var admin sadaļā atvērt **In case of emergency**, pateikt, kas viņš ir un kāpēc pārņem vietni, un nospiest **Send**. Pēc apstiprinājuma tas, ko viņš pateicis, tiek nosūtīts pa e-pastu cilvēkiem, kuri zina paroli piezīmei ar visu, kas vietnei vajadzīgs, un atbildes nonāk pie sūtītāja. Konts var lūgt vienreiz 48 stundās, un tam pasaka, kad var lūgt atkal. Lapa sākas ar brīdinājumu to neizmantot, ja administratoram nav nosūtīts e-pasts un viņš 48 stundu laikā nav atbildējis, un to netestēt. Tiklīdz ziņa nosūtīta, lapa to pasaka un vairs neko neprasa.

## Izlaists 2026-11-11

- **Izvēlni tālrunī var aizvērt, nospiežot ārpus tās.** Izvēlne aiz pogas šaura ekrāna augšā aizveras, kad nospiežat jebkur citur lapā, tāpat kā tad, kad vēlreiz nospiežat pogu vai atverat saiti.

- **Konta izvēlni var aizvērt, nospiežot ārpus tās.** Cilvēka ikona galvenes galā, kas atver reģistrēšanos, pierakstīšanos un pārējo, aizveras, kad nospiežat jebkur citur lapā, tāpat kā tad, kad to nospiežat vēlreiz.

- **Savelciet un izpletiet pirkstus, lai mainītu teksta izmēru.** Skārienekrānā savelciet divus pirkstus, lai teksts kļūtu mazāks, un izpletiet tos, lai tas kļūtu lielāks, līdz izmēram no puses līdz divkāršam parastajam. Atšķirībā no pārlūka paša tālummaiņas lapa paliek tikpat plata kā ekrāns, tāpēc rindas lasīšanai nekad nav jāritina uz sāniem. Izmērs tiek atcerēts, tāpēc tas ir vienāds katrā lapā un katrā apmeklējumā. Viens pirksts joprojām ritina kā agrāk.

- **Izvēlne tālrunī ritinās.** Zemā ekrānā izvēlne nav augstāka par ekrānu un ritinās tā iekšienē, tāpēc var aizsniegt katru vienumu, un lapa aiz tās paliek vietā, līdz izvēlne tiek aizvērta.

- **Pedro Echeguren ir uzlabojis spāņu valodu.** Pedro pārskatīja vietnes spāņu vārdus un tos izlaboja. Paldies, Pedro.

## Izlaists 2026-11-10

Croquet Scores ir pilnībā uzrakstīts no jauna. Ceru, ka jaunā versija jums patiks.

### Atrast vajadzīgo

- **Meklēšana.** Katras lapas augšā ir meklēšanas lauks. Ierakstiet vārdu vai nosaukumu un nospiediet Meklēt, lai atrastu turnīrus, sacensības un spēlētājus.

- **Turnīru sašaurināšana pēc valsts, štata vai provinces un sporta veida.** Sākumlapā izvēlieties valsti, lai redzētu tikai tajā aizvadītos turnīrus. Kad valsts izvēlēta, var izvēlēties arī tās štatu vai provinci, kā arī sporta veidu. Jūsu tālrunis vai dators atceras izvēlēto un nākamreiz sāk no tā. **Izvēloties štatu vai provinci, tiek atrasti tikai jauni turnīri.** Vecākiem turnīriem štats vai province netika norādīta, tāpēc tie pēc šādas izvēles netiek rādīti.

- **Turnīru sašaurināšana pēc dienām.** Norādiet pirmo un pēdējo dienu kopā, un tiks parādīti tikai turnīri, kas sākas starp tām. Abas dienas ir iekļautas.

- **Gada lapā redzami tā mēneši.** Katrs mēnesis ir aizvērts, un tajā teikts, cik turnīru tajā sākas. Nospiediet mēnesi, lai atvērtu tā turnīrus, un varat atvērt cik vēlaties. **+ Rādīt visu** atver visus mēnešus.

- **Garie saraksti ir pa lapām.** Turnīru saraksts vienlaikus rāda simts turnīru, tāpēc plaša meklēšana vairs neielādē visas rindas uzreiz.

- **Palīdzība atrod atbildi pēc nozīmes.** Uzdodiet jautājumu palīdzības pirmās lapas meklēšanas laukā, un tā atradīs rakstu arī tad, ja rakstā ir citi vārdi ar to pašu nozīmi. Pirmā lapa piedāvā arī populārus jautājumus un tēmas kā kartītes.

### Turnīra sekošana

- **Pārvaldnieku piezīmes.** Turnīra pārvaldnieki tagad var rakstīt piezīmes, lai pateiktu spēlētājiem, kas viņiem jāzina turnīra laikā: formātu, spēļu secības izmaiņu, pusdienu laiku. Tās ir turnīra jaunajā sadaļā Piezīmes, jaunākās pirmās, un pie katras norādīts, cik sen tā uzrakstīta.

- **Zvaigznīte (\*) atzīmē nelasīto.** Piezīmei tā ir, kamēr to neatverat, un atkal, ja piezīme mainīta pēc tam, kad to izlasījāt. Kamēr kāda piezīme ir nelasīta, arī sadaļai Piezīmes tā ir, katrā turnīra lapā, tāpēc redzat, ka ir jaunumi, un nav jāiet skatīties. Reportāžu atzīmē tāpat. Jūsu pārlūks atceras, ko esat izlasījis, tāpēc nav jāpierakstās. Citā tālrunī vai datorā nekas nav atzīmēts kā izlasīts.

- **Reportāžu ir vieglāk sekot.** Agrāk katrs jauns komentārs aizsvieda lapu līdz pašai apakšai, tāpēc tas, kurš pārlasīja agrākos komentārus, pazaudēja vietu. Tagad lapa uz jaunu komentāru noritina tikai tad, ja jau esat apakšā un lasāt jaunāko. Ja esat atritinājis atpakaļ, lai lasītu agrākos komentārus, lapa paliek tur, kur esat.

- **Grupā redzams, kurā vietā katrs spēlētājs.** Pēdējā kolonnā ir katra spēlētāja vieta: 1 vai =2, ja spēlētājus nevar nošķirt un viņi dala otro vietu. Ja spēlētājiem ir vienāds uzvarēto maču skaits, zemāk esošā rindiņa saka, kā viņi tika nošķirti.

- **Spēļu secību var kārtot.** Nospiediet Partija, lai kārtotu partijas pēc uzvarētāja vārda, vai Datums, lai kārtotu pēc tā, kad katra pievienota. Nospiediet vēlreiz, lai apgrieztu kārtību. Vietne atceras, kā kārtojāt, katrām sacensībām un arī turnīru sarakstiem, un saite zem saraksta, Atpakaļ uz parasto kārtību, to aizmirst.

- **Tiek rādīta handikapa vērtība.** Ja spēlētājam ir handikaps, tas ir aiz viņa vārda kopā ar to, ko viņš pārstāv, piemēram, Tim Murphy (4, Australia).

- **Sacensības saka, līdz cik vārtiņiem tajās spēlē,** ja tas nav parastais skaits šim sporta veidam, kā "Spēlē līdz 14 vārtiņiem".

### Vietne

- **Jūsu valoda.** Vietne tagad ir divpadsmit valodās: afrikandu, arābu (Ēģipte), čehu, angļu, vācu, grieķu, latviešu, norvēģu, portugāļu, spāņu, zviedru un velsiešu. Jums tiek rādīta pirmā valoda, ko jūsu pārlūks pieprasa un kas vietnei ir, vai angļu valoda, ja tādas nav. Lai izvēlētos citu, izmantojiet sarakstu kājenē jebkuras lapas apakšā un nospiediet pogu blakus tam. Ja vēlaties, lai pievieno kādu valodu, rakstiet uz <croquetscores@gmail.com>.

- **Gaišs vai tumšs.** Arī kājenē: izvēlieties Gaišs, Tumšs vai Sistēmas. Sistēmas motīvs seko jūsu tālrunim vai datoram. Vietne jūsu izvēli atceras katrā lapā un katrā apmeklējumā.

- **Kāda versija jums ir.** Kājenē tagad redzama vietnes versija, ko skatāties, piemēram, v234. Ja ziņojat par problēmu, lūdzu, norādiet, kura versija tā bija.

- **Jūsu dati.** Lapa /data-deletion-policy saka, kā panākt, lai dzēš to, ko vietne par jums glabā, kas tiek dzēsts un kas tiek saglabāts.

### Atvērtais kods

Kods tagad ir atvērts saskaņā ar GNU Affero General Public License 3. versiju (AGPL-3.0). Ikviens drīkst to lasīt, lietot un mainīt, un ikvienam, kas mainītu versiju palaiž kā vietni, savas izmaiņas jādala ar to pašu licenci.
