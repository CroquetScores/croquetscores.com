# Hva som er nytt

## Utgitt 2027-01-02

- **Det går raskere å søke etter en spiller.** Et søk etter en enkelt bokstav kunne ta to sekunder, siden hver turnering til alle det kunne finne, ble lest. Nå holdes navnene klare til å søkes i. En spillers egen side, med turneringene de har spilt i, åpnes også raskere. Det som blir funnet, er det samme som før.

## Utgitt 2026-12-31

- **En knapp som trykkes to ganger, gjør det én gang.** Et dobbeltklikk i et skjema kunne sende det to ganger, slik at to API-nøkler ble laget og bare den andre ble vist, eller den som skrev, ikke kom til kommentaren de nettopp hadde startet. Det andre trykket blir nå forbigått. Trykker du på noe annet, for eksempel et annet tema, virker det fortsatt med en gang.

- **Å be om en vei inn igjen i kontoen din trenger skripting.** Siden bruker nå Googles reCAPTCHA for å skille et menneske fra et program, slik registreringen gjør, så den ikke kan brukes til å sende e-post til fremmede. Er skripting av, får du vite det før du fyller ut noe. Å sette det nye passordet, fra lenken du får på e-post, trenger det ikke. [Skripting og informasjonskapsler](readers/scripting-and-cookies.md) sier mer.

- **Forsiden åpnes raskere.** Å finne de siste resultatene kunne ta mer enn et sekund, siden hvert parti som noen gang er lagret, ble lest for dem. Nå leses bare den siste ukens.

- **Hjelpen sier hvordan du har en turnering for hånden med et bokmerke,** [i Chrome på Android](readers/home-screen.md#a-bookmark-on-android) og [i Safari på en iPhone eller en iPad](readers/home-screen.md#a-bookmark-on-an-iphone), siden nettstedets ikon på startskjermen din alltid åpner forsiden.

### For apputviklere

- **Det en turnerings ledere leser, kan leses av en app:** [notatene fra ledere, poengførerne, lagene og spillerne på hvert lag](api/get-endpoints.md#managers-only). Det besvares til en leders nøkkel, eller til en leder som er logget inn, og til ingen andre.

- **En app kan be om [turneringene til den som spør](api/get-endpoints.md#callers-own),** de som vedkommende leder eller fører poeng for i et år, og årene vedkommende har en i. Den kan også be om navnene på nettstedets turneringer og konkurranser, for å foreslå dem mens du skriver.

- **Mer kan rettes.** [POST-endepunktene](api/post-endpoints.md) redigerer og sletter nå et notat fra en leder, retter en spiller, et lag, et lags spiller og en test, endrer en konkurranse eller gjør den om til et annet slag, og sier hva en spiller tar med seg.

- **En blokk sier hvor mange runder den spilles i,** som `rounds`: hvor mange ganger hver to av spillerne møtes.

- **En app kan spørre [om Advantage Golf Croquet tilbys](api/get-endpoints.md#advantage)** av nettstedet den spør, før den sender en konkurranse som ville blitt avvist.

## Utgitt 2026-12-20

- **Årets turneringer er ett trykk unna fra hver side.** **Turneringer**, blant lenkene etter **Hjem**, fører til årets turneringer. På en telefon er den også i den festede linjen, mellom hjem-symbolet og menyknappen, slik at en turnering som er langt fram i tid eller for lengst ferdig, ikke lenger ligger langt nede på forsiden.

- **Et notat eller en kommentar der en linje begynner med to turnummer, vises.** En linje som "1. 1. Sam roquets Alex" hindret hele notatet i å vises. Nå vises den slik den ble skrevet.

- **[Personvernerklæringen](privacy.md) snakker til spillere like mye som til kontoinnehavere.** Den har tre deler: for kontoinnehavere, for alle som har spilt i en turnering, og for alle lesere. Hver del sier hva som lagres, hvem som kan se det, og hvordan du får det rettet eller fjernet. En spiller kan nå be om å få navnet sitt fjernet.

- **Et sikkerhetsproblem med nettstedet kan meldes privat.** Nettstedets sikkerhetsfil, på `/.well-known/security.txt`, sier hvordan, slik de som finner slike problemer, forventer.

### For apputviklere

- **En turnering kan finnes ut fra adressen sin,** på `/api/v1/tournaments/at/{year}/{sport}/{slug}`, i én forespørsel, i stedet for å bla gjennom året den er i. Når en turnering leses, sier den også `usualMaximumHoops` og `countsTowardsWorldRankings` for idretten sin, som nettstedets eget skjema starter en ny konkurranse fra.

- **En turnering kan endres,** med [`PATCH /api/v1/tournaments/{id}`](api/post-endpoints.md#change-tournament). Den tar feltene som det å opprette en turnering tar, og bare de som skal endres. En turnering som får nytt navn, beholder adressen sin.

- **En konkurranses partier sier om spillerne deres kan endres,** som `playersChangeable`, til en leder eller poengfører som kan rette dem, slik at en app vet på forhånd om en retting som nevner andre spillere, blir avvist.

- **[Hva en nøkkel får gjøre](api/get-endpoints.md#permissions) besvares også for den som er logget inn,** når ingen nøkkel sendes, slik at en app som bruker leserens egen innlogging, kan spørre om de får føre inn resultater.

- **Den som er logget inn og ikke sender noen nøkkel, telles etter kontoen sin,** med kvoten for en forespørsel uten nøkkel, og ikke etter adressen sin, slik at folk som er logget inn i én app fra én adresse, har hver sin kvote.

- **En IPv6-adresse telles etter nettverket sitt,** de første 64 bitene, for kvoten for en forespørsel uten nøkkel. En IPv4-adresse telles hel, som før.

- **Et nytt passord stopper en kontos API-nøkler.** Når et passord settes fra lenken et glemt passord sender, eller endres mens du er logget inn, trekkes alle kontoens nøkler tilbake. Siden eller e-posten som følger, sier det, og nøklene blir stående i kontoens liste, merket som tilbakekalt.

## Utgitt 2026-12-18

- **Navnet på en turnering ruller bort med siden.** Det står på en stripe under den grønne linjen som er festet øverst i vinduet, sammen med turneringens undertittel, og ikke i linjen, slik at et langt navn ikke lenger tar to eller tre linjer på hver skjerm. Linjen har nettstedets navn, søket, menyen og kontoen din, og er én rad på alle sider. Sidene for søket og for en spiller har også navnene sine på stripen.

- **På en telefon er veien hjem ved siden av menyknappen.** Hjem-symbolet som fører til listen over turneringer, lå bak knappen. Det er nå også i den festede linjen, der lenkene ellers ligger bak knappen, slik at det er synlig mens siden ruller.

- **En turnering kan fjernes fra Dine nylige turneringer.** Hver rad ender med et kryss som fjerner den turneringen fra listen og beholder filteret og sorteringen din, slik at en turnering åpnet ved en feil ikke blir værende til fem andre skyver den ut.

- **Lenken under de kommende turneringene går til årene de starter i.** Den gikk alltid til dette året, så sent i året, når de kommende turneringene er neste års, førte den til en side som ikke listet dem. Det er nå en lenke for hvert år de kommende turneringene starter i, det tidligste først.

- **Søkets og en spillers turneringer dateres som de andre listene på en telefon.** Datoer som går over i en ny måned, brytes før bindestreken, og et år som ikke er dette, står under datoene, slik at navnene får mer plass.

- **En blokks rutenett viser hva hver spiller har ført videre.** Der noen i blokken fører noe videre, står en gruppe kolonner med overskriften **Overført** mellom spillerkolonnene og totalene, med det som føres inn i hver total, slik at en total minus det som føres videre, er det som ble spilt. Når en spiller har trukket seg, er det de har ført videre gjennomstreket, slik partiene deres er.

- **En blokk med enkeltpartier viser kamper i tillegg til seiere der de to er forskjellige.** Plasseringene teller kampseiere, også de som er ført videre, så der en spiller fører med seg kampseiere som ikke er det samme som partiseirene, viser rutenettet **Kamper**, **Seiere** og **Nettobuer**, og sier hvorfor en spiller står der hen står.

- **En Advantage-konkurranse fører nettoprosent SF% videre, ikke buer.** En bue som føres videre, er ikke et prosentpoeng, så den teller ikke lenger mot en spillers netto SF% i en Advantage-blokk eller sveitsisk. Netto SF% kan føres videre i stedet, og rutenettet til en Advantage-blokk viser den under **Netto SF%**.

- **Spanias regioner er dets autonome samfunn,** der de før var provinser, siden spansk croquet organiseres etter samfunn. En turnering som holdes i en provins, hører til det autonome samfunnet provinsen ligger i.

### For apputviklere

- **En blokks stilling sier hvilken rad i rutenettet hver spiller står i,** som `displayOrder`, der den første er 1, slik at en app kan stille opp spillerne slik blokkens side gjør. Stillingen er fortsatt i rekkefølgen av plasseringene.

- **En turnerings spillere leses i turneringens egen rekkefølge,** hver med `position`, som er deres plass blant spillerne i bruk, talt fra 1. De ble listet etter navn.

- **En konkurransens spillere og Bye-er kan leses** på `/api/v1/tournaments/{tournament}/competitions/{competition}/players`, i konkurransens rekkefølge, hver med sin plass talt fra 1. En spiller eller en Bye kan føres inn på en plass, og flyttes rett til en med `move?place=n`, slik at en app kan sette Bye-ene der utslagningen har dem. En turnerings spillere og konkurranser kan flyttes til en plass på samme måte.

- **Et sport nettstedet ikke tilbyr, avvises som ukjent.** Å be croquetscores.com om `sport=gb`, eller gateballscores.com om `sport=ac`, ble besvart med 500. Det besvares nå med 400 og `Tournaments.SportUnknown`.

## Utgitt 2026-12-14

- **Nettstedet er gjort om fra TypeScript til Rust, for bedre ytelse.**

- **Du kan skrive til administratoren fra bunnteksten.** Navnet i opphavsrettslinjen åpner en ny e-post til den som driver nettstedet, for et spørsmål som ikke er en feil. **Rapporter en feil** er der fortsatt for feil.

- **Dine nylige turneringer står over filteret på forsiden.** En merknad under overskriften sier at filteret ikke endrer den.

- **En Fra uten Til viser alle turneringer fra den dagen av.** Før ble den tatt som bare den ene dagen. En Til som er før Fra, stoppes av skjemaet, som sier det ved siden av Til, i stedet for å sende deg til en side som avviser den.

- **Et lands regioner tilbys så snart du velger landet** i filteret, uten å trykke **Filtrer** først. Sidene for 2026 og 2027 sier, når en region er valgt, at turneringer lagt til før november 2026 kanskje ikke har en.

- **En spillers navn og det som er kjent om dem holdes hver for seg samlet.** Handicapet, hva de representerer og flagget deres brytes aldri over linjer, og heller ikke navnet. På en telefon står de på en rad under navnet; på alt bredere står de ved siden av det der det er plass. En spiller som har trukket seg, har alt sammen gjennomstreket.

- **En utslagsturnering på en telefon viser pilene bare over og under rutenettet**, og ikke også halvveis ned langs kantene.

- **Der begge spillerne i en utslagskamp har trukket seg, sender siden videre den som trakk seg sist,** slik konkurransen gjør. Den sendte videre den som var trukket som nummer to.

- **Hjelpen sier hvordan du finner en annen turnering, og hvor du spør om verdensrankingen.** Begge er blant de populære spørsmålene på hjelpens første side. Spørsmål om hvordan rankingen regnes ut, går til World Croquet Federation.

### For apputviklere

- **En app kan lese Golf Croquet-verdensrankingens spillere og kampene deres,** på `/api/v1/gc/world-ranking-players`, slik den kan lese Association Croquet-spillerne på `/api/v1/ac/world-ranking-players`.

## Utgitt 2026-11-25

- **På en telefon har siden mer plass.** Det hvite panelet som holder en side går fra den ene kanten av skjermen til den andre, og teksten og linjene over og under det står 10 piksler fra kanten der de sto 41. Et skjema på den grønne siden beholder marginen sin. Bredere skjermer er som de var.

- **Et navn i sammendraget til en utslagsturnering brytes aldri midt i et ord.** Det brytes bare ved mellomrommene. Der et ord er bredere enn plassen ved siden av resultatene, ruller sammendraget sideveis innenfor siden i stedet for å skyve siden ut.

## Utgitt 2026-11-24

- **Oversikten for en blokk sier også nettopartier.** Der kampene i en blokk er det beste av mer enn ett parti, sier oversikten seiere, tap, nettopartier og nettobuer, siden nettopartier avgjør en uavgjort stilling før buer. En blokk med enkeltpartier sier seiere, tap og nettobuer som før. Oversikten sier ikke lenger hvordan spillerne rangeres.

- **Flisen til en konkurranse i seksjonslinjen er like bred som navnet.** Et kort navn som "Block A" hadde en flis like bred som et langt, så linjen gikk tom for plass før det var nødvendig.

- **På en telefon tar datoene på startsiden mindre plass.** Datokolonnen er så bred som datoene til en helg, som "19-21 Nov", og navnene får resten. Datoer som går fra én måned til neste, brytes før bindestreken, så den andre linjen begynner med den. Under **Dine nylige turneringer** sier en turnering fra i år ikke noe år, og en fra et annet år sier det under datoene sine.

### For apputviklere

- **En app kan endre ting, med en nøkkel som er laget for å skrive.** Det nettstedets egne sider endrer, endres av de samme adressene under `/api/v0`: å lage en turnering, konkurransene, spillerne, lagene og partiene dens, og hvem som kan lede den og føre resultater. En nøkkel kan gjøre det kontoen den ble laget for kan gjøre, og en poengførers nøkkel kan gjøre det som gjøres med resultater og ingenting annet. Hjelpesiden **API-ets POST-endepunkter** sier hva hver adresse tar og svarer. De settes fortsatt, og noen vil bli tatt bort.

- **En app kan spørre hva en turnering kan være.** Idrettene, formatene og landene med regionene sine er på `/api/v0/tournaments/sports`, `/api/v0/tournaments/formats` og `/api/v0/countries`, på språket appen ber om, så det den lager en turnering med, er det nettstedet tilbyr.

- **En app kan lese spillerne på verdensrankingen og partiene deres.** Association Croquet-spillerne verdensrankingene kjenner, er på `/api/v0/ac/world-ranking-players`, og hver spillers partier, i den rekkefølgen de ble lagt til, er på adressen spilleren oppgir. Navnene oppdateres fra rankingene når listen spørres om fra begynnelsen, høyst én gang i timen.

- **API-ets endepunkter er to sider i hjelpen, én for GET-endepunktene og én for POST-endepunktene,** på alle språk.

### Verdensrangeringsansvarlige

- **En spiller i Association Croquet-rankingene føres etter nummeret rankingene gir dem.** En spiller rankingene gir nytt navn, er samme spiller, en som faller av listen, arkiveres og glemmes ikke, og en som listes igjen, er ikke lenger arkivert. En liste som gir ett navn til to spillere eller ett nummer til to navn, avvises i sin helhet og ingenting endres, og administratoren får beskjed på e-post.

## Utgitt 2026-11-22

- **Startsiden husker turneringene du har sett på i det siste.** Når du åpner en turnering, havner den først under **Dine nylige turneringer**, mellom filteret og de siste resultatene, opptil fem av dem, slik at du kan gå tilbake til de du følger uten å lete i listene. De lagres på din egen enhet, i en informasjonskapsel som bare inneholder turneringenes adresser, og listen vises ikke i det hele tatt før du har åpnet en turnering. Hjelpen sier hva informasjonskapselen er.

- **De kommende turneringene tar med de som startet de siste to dagene.** En turnering som har startet og ikke er ferdig, vises til og med dagen den slutter, så lenge den startet for høyst to dager siden, slik at den kan finnes de dagene den spilles før noen har ført inn et parti i den. De som startet for lengre siden, står blant de siste resultatene når et parti er lagt til.

- **En utslagning sier hva hver runde sine kamper er best av.** Over hver runde i en utslagnings oppsett, og under hver runde sitt navn i oppsummeringen, står det «Best av 3», eller det turneringsarrangøren har valgt for runden.

- **Et resultat er innenfor ruten sin i en utslagnings oppsummering, og et navn holdes samlet i en blokks oppsummering.** På en smal skjerm rant et Advantage-resultat skrevet som «83% (5/6)» ut av ruten sin over navnene, og et navn i en blokks oppsummering kunne brytes etter fornavnet. Et par holdes samlet på hver side av og-tegnet.

- **Du kan legge nettstedet på telefonens hjem-skjerm.** En knapp i bunnteksten tilbyr det når nettleseren din kan, og **Legge nettstedet til på hjem-skjermen** i hjelpen sier hvordan, for en iPhone og for en Android-telefon. Croquet Scores og Gateball Scores har hvert sitt ikon, slik at du kan skille dem fra hverandre.

- **Newzealandske krokketregioner er med.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury og de andre regionene New Zealands nasjonale turneringer deles inn i, kan velges som en turnerings region.

### For apputviklere

- **Det finnes et åpent API.** En app kan lese et års turneringer, en turnering med konkurranser og spillere, en konkurranses partier og stilling, turneringene som har skiftet år og turneringene som er arkivert, som JSON, på `/api/v0`. Det er `v0` så lenge det er under utvikling. Alle kan lese, og en app som sender en nøkkel laget under **API-nøkler** i kontoen din, har en egen kvote, til å begynne med 60 forespørsler i minuttet og 10 000 i døgnet. En app uten nøkkel deler en kvote etter adressen sin, 10 i minuttet og 500 i døgnet.

- **En nøkkel lar en app handle for deg uten passordet ditt.** Lag en nøkkel i kontoen din, si hva den er til, og trekk den tilbake når du ikke vil at den skal brukes lenger. En nøkkel kan lages for bare å lese eller for å lese og skrive, og kan begrenses til én turnering. API-et leser bare foreløpig. Bare en hash av nøkkelen lagres, så nøkkelen vises én gang, når du lager den.

- **Felt kan legges til i et svar uten en ny versjon.** En app må overse et felt den ikke kjenner. En endring som ville ødelagt en app, gjøres som en ny versjon ved siden av den gamle, slik at en app skrevet mot `v1` fortsetter å virke når `v2` kommer. **Hjelp for apputviklere** og **API-ets endepunkter** i hjelpen sier hva hver adresse tar og svarer, på alle språk.

- **En handicap i API-et er et tall.** Den er `4.5` og ikke `"4.5"`, og `null` der en spiller ikke har noen.

### Verdensrangeringsansvarlige

- **Et andre regneark med Golf Croquet-partier har dagen hvert parti ble ført inn.** Legg `rankings2` til adressen, der `rankings` står, så oppgir kolonne I dagen hvert parti ble ført inn, som en Excel-dato, i tiden på stedet der turneringen spilles. Fanen Rangeringer tilbyr det som **Last ned partier til verdensrangering med partidato**. Det første regnearket er som det var, siden de ansvarliges program leser det etter posisjon.

## Utgitt 2026-11-15

- **Et dobbeltpar er én spiller i søket, uansett hvem av de to spillerne som er nevnt først.** «Sam Someone & Alex Another» og «Alex Another & Sam Someone» var to oppføringer på spillersiden, og det samme var «Peter & Rosie Landrebe» og «Rosie & Peter Landrebe». Nå er de én, på én adresse, oppført med navnet den siste turneringen skrev.

- **Et dobbeltpar kan skrives med skråstrek, pluss eller det engelske ordet «and», ikke bare med &.** «Sam Someone / Alex Another», «Sam Someone + Alex Another» og «Sam Someone and Alex Another» leses alle som et par. Ordet «and» teller bare når det står alene, så et navn som «Sam Anderson» regnes ikke som et par.

- **Et par sies kort i resultater fra sveitsisk og i blokktabeller.** Et sveitsisk resultat ga forbokstaven i fornavnet til den første spilleren og etternavnet til den andre. Nå sier det hver spiller, som «T. Murphy & A. Sharpe», og et etternavn som begge deler, sies én gang, som «R. & P. Landrebe». Kolonnene i en blokktabell har som overskrift initialene til hver spiller bundet sammen med &, for eksempel «TM&AS», eller «RL&PL» for et felles etternavn.

- **Guatemala står sammen med landene der ingen har spilt i det siste.** Det sto før sammen med landene der det er spilt turneringer siden 2025.

- **Nettstedet teller hvor mange lesere som kommer og hvilke sider de leser.** Det bruker Cloudflares nettanalyse, på hver side leserne ser. Sidene arrangørene jobber på, telles ikke. Det bruker ingen informasjonskapsler og identifiserer ikke brukeren på annen måte enn med IP-adressen.

- **Turneringene publiseres som filer som hvem som helst kan bruke.** Hver offentlig turnering, i både krokket og gateball, skrives som en egen fil, med spillerne og konkurransene sine, eller lagene og testene sine der den spilles av lag, med trukne partier tatt med og sagt å være trukket. De ligger i et Git-arkiv, `CroquetScores/data.croquetscores.com`, som oppdateres hver time, slik at du kan rangere resultatene eller bygge noe av dem, og en rettelse vises som en endring med dato. Ingen konto, e-postadresse, notat eller kommentar står i en fil, og heller ikke noe som er arkivert eller kommer fra et prøvenettsted.

### I en nødssituasjon

- **Det finnes en side for den som må ta over nettstedet.** Hvis den som driver nettstedet ikke kan, fordi vedkommende er syk eller borte lenge, kan hvem som helst som er logget inn åpne **In case of emergency** i admin, si hvem de er og hvorfor de tar over, og trykke **Send**. Etter en bekreftelse sendes det de sa som e-post til menneskene som har passordet til notatet med alt nettstedet trenger, og svar går til avsenderen. En konto kan spørre én gang per 48 timer, og får vite når den kan spørre igjen. Siden åpner med en advarsel om ikke å bruke den med mindre administratoren har fått e-post og ikke har svart innen 48 timer, og om ikke å teste den. Når meldingen er sendt, sier siden det og spør ikke om mer.

## Utgitt 2026-11-11

- **Menyen på en mobil lukkes når du trykker utenfor den.** Menyen bak «Meny»-knappen øverst på en smal skjerm lukkes når du trykker et annet sted på siden, i tillegg til når du trykker på knappen igjen eller følger en lenke.

- **Kontomenyen lukkes når du trykker utenfor den.** Kontomenyen, personen ytterst i toppen av siden, åpner for å registrere deg, logge inn og mer. Den lukkes når du trykker et annet sted på siden, i tillegg til når du trykker på den igjen.

- **Klyp og dra fra hverandre for å endre størrelsen på teksten.** På en berøringsskjerm klyper du sammen to fingre for å gjøre teksten mindre, og drar dem fra hverandre for å gjøre den større, til en størrelse mellom halvparten og det dobbelte av vanlig størrelse. I motsetning til nettleserens egen zoom er siden fortsatt like bred som skjermen, så du må aldri rulle sidelengs for å lese en linje. Størrelsen huskes, så den er den samme på hver side og ved hvert besøk. Én finger ruller som før.

- **Menyen på en mobil kan rulles.** På en lav skjerm er menyen aldri høyere enn skjermen og kan rulles, slik at du kommer til alle valgene. Siden bak blir stående der den var til menyen lukkes.

- **Pedro Echeguren har forbedret spansken.** Pedro gikk gjennom nettstedets spanske ord og rettet dem. Takk, Pedro.

## Utgitt 2026-11-10

Croquet Scores er skrevet helt om. Jeg håper du liker den nye versjonen.

### Å finne ting

- **Søk.** Hver side har en søkeboks øverst. Skriv et navn og trykk Søk for å finne turneringer, konkurranser og spillere.

- **Begrens turneringene etter land, stat eller provins og idrett.** På hjemmesiden velger du et land for å se bare turneringene som spilles i det. Når du har valgt et land, kan du velge en stat eller provins i det, og du kan velge en idrett også. Telefonen eller datamaskinen din husker hva du valgte, og starter med det neste gang. **Å velge en stat eller provins finner bare nye turneringer.** Eldre fikk ikke stat eller provins, så å velge en utelater dem.

- **Begrens turneringene etter dager.** Oppgi en første og en siste dag, begge to, så vises bare turneringene som starter mellom dem. Begge dagene er med.

- **Et års side viser månedene sine.** Hver måned står lukket, og sier hvor mange turneringer som starter i den. Trykk på en måned for å åpne turneringene i den, og åpne så mange du vil. **+ Vis alle** åpner alle månedene.

- **Lange lister står på sider.** En liste over turneringer viser hundre om gangen, så et bredt søk laster ikke lenger alle radene på én gang.

- **Hjelpen finner svar etter hva du mener.** Still et spørsmål i søkeboksen på hjelpens første side, så finner den artikkelen selv om artikkelen bruker andre ord som betyr det samme. Den første siden viser også populære spørsmål og emnene som kort.

### Å følge en turnering

- **Notater fra lederne.** En turnerings ledere kan nå skrive notater for å fortelle spillerne det de trenger å vite mens den spilles: formatet, en endring i spilleorden, tidspunktet for lunsj. De står i turneringens nye avsnitt Notater, med det nyeste først og hvor lenge siden hvert ble skrevet.

- **En stjerne (\*) merker det du ikke har lest.** Et notat har en til du åpner det, og igjen hvis det endres etter at du leste det. Mens et notat er uleset, har avsnittet Notater en også, på hver side i turneringen, så du kan se at det er nyheter uten å gå og se. Kommentarer merkes på samme måte. Nettleseren din husker hva du har lest, så du trenger ikke logge inn. En annen telefon eller datamaskin begynner uten noe lest.

- **Kommentarer er lettere å følge.** Før kastet hvert nytt innlegg siden helt ned til bunnen, så alle som så tilbake gjennom tidligere innlegg mistet plassen sin. Nå flytter siden seg bare ned til et nytt innlegg hvis du allerede er nederst og leser det siste. Hvis du har rullet tilbake for å lese tidligere innlegg, lar den deg være der du er.

- **En blokk viser hvor hver spiller står.** Den siste kolonnen gir hver spillers plassering: 1, eller =2 der spillere ikke kan skilles og deler andreplassen. Der spillere står likt på kampene de har vunnet, sier en linje under hvordan de ble skilt.

- **Spilleorden kan sorteres.** Trykk på Parti for å sortere partiene etter vinnerens navn, eller på Dato for å sortere etter når hvert ble lagt til. Trykk igjen for å snu dem. Nettstedet husker hvordan du sorterte, for hver konkurranse og for turneringslistene også, og en lenke under en liste, Tilbake til vanlig rekkefølge, glemmer det.

- **Handicap vises.** Der en spiller har handicap, står det etter navnet, sammen med det spilleren representerer, som i Tim Murphy (4, Australia).

- **En konkurranse sier hvor mange buer partiene spilles til** der det ikke er det vanlige for idretten, som «Spilt til 14 buer».

### Nettstedet

- **Språket ditt.** Nettstedet er nå på tolv språk: afrikaans, arabisk (Egypt), tsjekkisk, engelsk, tysk, gresk, latvisk, norsk bokmål, portugisisk, spansk, svensk og walisisk. Du får det første språket nettleseren din ber om som nettstedet har, eller engelsk hvis det ikke har noe. For å velge et annet, bruk listen i bunnteksten nederst på hvilken som helst side og trykk på knappen ved siden av. Hvis du vil ha et språk lagt til, send e-post til <croquetscores@gmail.com>.

- **Lyst eller mørkt.** Også i bunnteksten: velg Lyst, Mørkt eller System. System følger telefonen eller datamaskinen din. Nettstedet husker valget ditt på hver side og hvert besøk.

- **Hvilken versjon du er på.** Bunnteksten viser nå versjonen av nettstedet du ser på, som v234. Hvis du melder fra om et problem, si gjerne hvilken versjon det var.

- **Dine data.** Siden /data-deletion-policy sier hvordan du kan få slettet det nettstedet har lagret om deg, hva som slettes og hva som beholdes.

### Åpen kildekode

Koden er nå åpen kildekode, under GNU Affero General Public License versjon 3 (AGPL-3.0). Hvem som helst kan lese den, bruke den og endre den, og alle som kjører en endret versjon som et nettsted må dele endringene sine under samme lisens.
