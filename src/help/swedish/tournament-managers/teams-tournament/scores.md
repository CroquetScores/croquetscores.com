# Resultat

En landskamps sida öppnas från dess namn på fliken Landskamper, eller från det mörkgröna fältet. Den har lagens fullständiga namn som rubrik, som "Australia v New Zealand", med hur många matcher den förväntas ha och vad var och en spelas bäst av under. Dess resultat är sidan, utan flikar. En arrangör och en resultatförare ser samma sida, eftersom en resultatförare kan göra allt med ett resultat som en arrangör kan.

![En landskamps sida, med dess resultat](images/test-page-panel.png)

## Så är resultaten uppställda

Resultaten är uppställda lag för lag i stället för efter vem som vann, i en tabell med det första lagets kortnamn, "v" och det andra lagets som rubrik. Varje resultat är en rad: det första lagets spelare, sedan båda resultaten med det första lagets först, som "26tp - 14", sedan det andra lagets spelare, vem av dem som än vann. De arkiverade resultaten är uppställda på samma sätt under.

## Skriva in ett resultat {#entering-a-score}

Tryck på **Lägg till resultat**, ovanför listan. Dialogrutan läses som ett resultat sägs högt: vinnaren och dennes resultat, sedan "slog", sedan förloraren och dennes resultat.

![Dialogrutan Lägg till resultat på en landskamps sida](images/add-test-score-dialog.png)

Vinnaren väljs bland båda lagens spelare i bruk, under varje lags namn, det första lagets spelare först och varje lags i lagets ordning. Ingen är vald från början. När vinnaren är vald erbjuds förloraren bara från det andra laget, eftersom ett parti mellan två spelare i samma lag inte är ett parti mellan lagen. En arkiverad spelare erbjuds inte.

Ett resultat skrivs som resultatföraren skrev ned det: dess antal poäng, och det som följer, vilket behålls och visas som det skrevs, som "26tp" för 26 bågar och en triple peel. Antalet är de siffror resultatet börjar med; ett resultat som inte börjar med en siffra godtas inte.

Ett parti som vunnits på lika poäng, som när det stoppas av tiden och avgörs på något annat sätt, säger vem som vann genom en markering efter vinnarens resultat: "6w" slog "6". Markeringarna är "w", "won" och "winner". En vinnares resultat måste vara högre än förlorarens, eller markerat, såvida inte turneringen tillåter oavgjorda resultat, i vilket fall lika poäng utan markering sparas som oavgjort.

Tryck på **Lägg till parti**. Partiet läggs till, dialogrutan säger vilket, och fälten töms för nästa, eftersom resultaten kommer i en bunt läst från en tavla i slutet av ett spelpass. Tryck på **Avbryt** när alla är inlagda.

Om spelarna inte kan läsas säger dialogrutan det ovanför fälten, med "Spelarna kunde inte läsas in. Stäng den här dialogrutan och öppna den igen.", i stället för att erbjuda ingen. Gör som den säger.

## Skriva in ett resultat i en Advantage-landskamp {#entering-an-advantage-score}

En landskamp spelas som Advantage när **Advantage Golfcroquet** är förbockat i dialogrutan som lägger till eller ändrar den, på fliken **Landskamper**. Varje spelare spelar då till ett eget mål, så **Lägg till resultat** frågar efter bågarna varje spelare gjorde och målet de spelade till, i stället för poäng. Du väljer spelarna, lägger till partiet och stänger dialogrutan som ovan.

Varje spelare har en egen rad: **Vinnare**, **Bågar** och **Mål**, sedan "slog", sedan **Förlorare**, **Bågar** och **Mål**. Alla fyra talen behövs, och de är heltal: inte fler bågar än målet, och ett mål på minst 1. Ett parti som stoppas av tiden skrivs in på samma sätt, med de bågar som var gjorda när spelet stoppades.

Du skriver aldrig någon procentsats. Webbplatsen räknar ut varje spelares SF%, bågarna som procent av målet, till närmaste heltal, och visar den med bågarna och målet bredvid. 5 bågar med målet 6 slår 5 med målet 8 och visas som "83% (5/6)" och "63% (5/8)". Vinnaren är spelaren med högst SF%, och det är inte alltid den med flest bågar.

Där båda spelarna har samma SF%, som när 3 av 6 och 4 av 8 båda är 50%, skriver du ett litet "w" efter vinnarens bågar eller mål, som "3w", för att säga vem som vann. Det är den enda markering som godtas här, och den godtas inte där vinnaren redan ligger före. Utan "w" godtas partiet inte, utom i en landskamp som tillåter oavgjorda resultat, där det sparas som oavgjort.

**Redigera** öppnar dialogrutan med bågarna och målen som de skrevs.

## Matcher

Två spelare som möts spelar en match på landskampens bäst av. Partierna mellan dem är den matchens partier, och ett parti mellan två spelare vars match redan är avgjord godtas inte: en av dem har vunnit fler partier än den andra fortfarande kan vinna, eller varje parti i den har spelats.

En match startas när dess två spelare har ett parti i bruk. En landskamp startar inte fler matcher än den förväntas ha: när så många har startat godtas inte ett parti mellan två spelare som inte har mötts, medan ännu ett parti i en match som redan startat godtas. Där landskampen ska ha fler matcher, ändra den på fliken Landskamper till att förvänta dem.

## Rätta ett resultat {#correcting-a-score}

**Redigera** öppnar samma dialogruta på det resultatet, med rubriken Redigera resultat, med dess spelare valda och dess resultat som de skrevs. Dess spelare kan ändras likaväl som dess siffror, valda som när man lägger till. Tryck på **Spara** för att spara rättelsen och stänga dialogrutan. En rättelse behåller utgången: ett vunnet parti förblir vunnet, och ett oavgjort parti förblir oavgjort. Ett parti vars utgång var fel arkiveras och skrivs in igen.

## Ordna resultaten

Resultaten kommer i den ordning de skrivs in, så varje resultat i bruk erbjuder **Upp** och **Ner**, som byter plats på det och resultatet bredvid, så att listan kan läggas i den ordning partierna spelades.

## Arkivera ett resultat

**Arkivera** lägger undan ett resultat så att det inte räknas. Det listas under **Arkiverade resultat**, överstruket, och erbjuder bara **Återställ**. Ingetdera frågar först, eftersom vart och ett ångrar det andra. Varje resultat i en landskamp kan arkiveras, eftersom en landskamp inte har några ronder som beror på varandra.

Ett resultat vars spelare har arkiverats sedan dess återställs inte förrän spelaren är det, och sidan säger det.

Nästa: [Anteckningar](notes.md).
