# Resultat

Fliken **Resultat** på en tävlings sida är där dess partier skrivs in, rättas och läggs undan. En resultatförare ser bara den här fliken, och kan göra allt på den som en arrangör kan.

![Ett blocks flik Resultat, med resultat i bruk, ett tillbakadraget resultat och ett arkiverat](images/scores-tab.png)

## Skriva in ett resultat {#entering-a-score}

Tryck på **Lägg till resultat**, ovanför listan. Dialogrutan läses som ett resultat sägs högt: vinnaren och dennes resultat, sedan "slog", sedan förloraren och dennes resultat.

![Dialogrutan Lägg till resultat, ifylld](images/add-score-dialog.png)

Vinnaren och förloraren väljs var för sig bland tävlingens spelare som spelar, i tävlingens ordning. Ingen är vald från början, så att ett parti aldrig skrivs på en spelare du inte valde. I en utslagning väljer valet av vinnare den som vinnaren är lottad mot som förlorare, där du kan se det och välja en annan.

Ett resultat skrivs som resultatföraren skrev ned det: dess antal poäng, och det som följer, vilket behålls och visas som det skrevs, som "26tp" för 26 bågar och en triple peel. Antalet är de siffror resultatet börjar med; ett resultat som inte börjar med en siffra godtas inte.

Ett parti som vunnits på lika poäng, som när det stoppas av tiden och avgörs på något annat sätt, säger vem som vann genom en markering efter vinnarens resultat: "6w" slog "6". På Croquet Scores är markeringarna "w", "won" och "winner"; Gateball Scores tar också "cb" och "so". En vinnares resultat måste vara högre än förlorarens, eller markerat, såvida inte turneringen tillåter oavgjorda resultat, i vilket fall lika poäng utan markering sparas som oavgjort.

Tryck på **Lägg till parti**. Partiet läggs till, dialogrutan säger vilket, och fälten töms för nästa, eftersom resultaten kommer i en bunt läst från en tavla i slutet av en rond. Tryck på **Avbryt** när alla är inlagda.

![Dialogrutan efter att ett parti har lagts till](images/add-score-dialog-added.png)

Om dialogrutan inte kan läsa tävlingens spelare säger den "Spelarna kunde inte läsas in. Stäng den här dialogrutan och öppna den igen." Gör det.

Det som inte godtas sägs under det fält det gäller: en vinnare eller förlorare som inte valts, ett resultat som inte skrivits eller inte börjar med en siffra, samma spelare som båda, en förlorares resultat markerat som vunnet, eller en vinnares resultat lägre än förlorarens. I en utslagning godtas inte två spelare som inte är lottade att mötas, och det sägs ovanför fälten.

## Skriva in ett resultat i en Advantage-tävling {#entering-an-advantage-score}

I en tävling som spelas som **Advantage Golfcroquet** spelar varje spelare till ett eget mål. **Lägg till resultat** frågar därför efter bågarna varje spelare gjorde och målet de spelade till, i stället för poäng. Du väljer spelarna, lägger till partiet och stänger dialogrutan som ovan.

![Dialogrutan Lägg till resultat i en Advantage-tävling, ifylld](images/add-advantage-score-dialog.png)

Varje spelare har en egen rad: **Vinnare**, **Bågar** och **Mål**, sedan "slog", sedan **Förlorare**, **Bågar** och **Mål**. Alla fyra talen behövs, och de är heltal: inte fler bågar än målet, och ett mål på minst 1. Ett parti som stoppas av tiden skrivs in på samma sätt, med de bågar som var gjorda när spelet stoppades.

Du skriver aldrig någon procentsats. Webbplatsen räknar ut varje spelares SF%, bågarna som procent av målet, till närmaste heltal, och visar den med bågarna och målet bredvid. 5 bågar med målet 6 slår 5 med målet 8 och visas som "83% (5/6)" och "63% (5/8)". Vinnaren är spelaren med högst SF%, och det är inte alltid den med flest bågar.

Där båda spelarna har samma SF%, som när 3 av 6 och 4 av 8 båda är 50%, skriver du ett litet "w" efter vinnarens bågar eller mål, som "3w", för att säga vem som vann. Det är den enda markering som godtas här, och den godtas inte där vinnaren redan ligger före. Utan "w" godtas partiet inte, utom i ett block eller en schweizer som tillåter oavgjorda resultat, där det sparas som oavgjort.

**Redigera** öppnar dialogrutan med bågarna och målen som de skrevs.

## En utslagnings lottning måste fyllas först {#draw-filled-first}

En utslagning spelas först när varje plats i dess lottning har en spelare eller en bye. Till dess förklarar Lägg till resultat varför resultat inte kan läggas till, i stället för att öppna dialogrutan.

![Vad Lägg till resultat säger i en utslagning vars lottning inte är fylld](images/draw-not-filled.png)

## Listan över resultat

Resultaten i bruk listas i den ordning de skrevs in, äldst först, så att listan läses som tävlingen spelades. Listan är en tabell med en rad för varje parti, och utan kolumnrubriker. En rad säger partiets nummer, vinnaren och dennes resultat, ordet "slog", sedan förloraren och dennes resultat, och erbjuder **Redigera** och **Arkivera**.

Ett partis nummer är dess plats bland de partier som skrivits in, där det första är 1, arkiverade partier inräknade. Att arkivera ett parti ändrar inget annat partis nummer, så ett hål i numren säger att ett parti har arkiverats.

## Rätta ett resultat {#correcting-a-score}

**Redigera** öppnar samma dialogruta på det resultatet, med rubriken Redigera resultat, med dess spelare valda och dess resultat som de skrevs. Tryck på **Spara** för att spara rättelsen och stänga dialogrutan.

![Dialogrutan Redigera resultat](images/edit-score-dialog.png)

En rättelse behåller utgången: ett vunnet parti förblir vunnet, och ett oavgjort parti förblir oavgjort. Ett parti vars utgång var fel arkiveras och skrivs in igen.

Där ett resultat skulle kunna arkiveras kan dess spelare ändras likaväl som dess siffror. I en utslagning behåller ett resultat vars vinnare redan har spelat i nästa rond sina spelare, eftersom en ändring av vem som vann skulle lämna nästa parti spelat av någon som inte hade kommit dit; bara siffrorna kan rättas.

## Arkivera ett resultat

**Arkivera** lägger undan ett resultat så att det inte räknas. Det listas under **Arkiverade resultat**, överstruket, och erbjuder bara **Återställ**. Ingetdera frågar först, eftersom vart och ett ångrar det andra.

I en utslagning går en matchs vinnare vidare till nästa rond, så ett resultat i en match vars vinnare har spelat i nästa rond erbjuds inte Arkivera. Partiet i nästa rond arkiveras först, och sedan kan de före det arkiveras. Där en rond spelas bäst av 3 eller 5 hålls varje parti i matchen på samma sätt. Ett block och en schweizer har inga ronder som beror på varandra, så varje resultat i dem kan arkiveras.

## Dra tillbaka ett resultat

En spelare som lämnar en tävling dras vanligen tillbaka från den, på fliken Spelare, och det är allt som behövs: spelaren spelar inte mer, och de partier spelaren spelade står kvar men räknas inte längre med i vinster/förluster och bågar. Att dra tillbaka ett resultat är för det ovanligare fallet där ett parti som spelades inte ska räknas. I Australian President's Eights, till exempel, står den första rondens resultat kvar när en spelare drar sig ur, och bara spelarens partier i den andra ronden tas ur räkningen: dra tillbaka de partierna.

I ett block eller en schweizer dras ett resultat som spelades men inte ska räknas tillbaka i stället för att arkiveras. **Dra tillbaka** behåller det bland resultaten i bruk, på sin plats, men överstruket och utan att räknas på de offentliga sidorna. **Återinsätt** får det att räknas igen. Ingetdera frågar först. En utslagnings resultat erbjuds inte Dra tillbaka, eftersom ett resultat där avgör mer än ställningen.

Nästa: [Anteckningar](notes.md).
