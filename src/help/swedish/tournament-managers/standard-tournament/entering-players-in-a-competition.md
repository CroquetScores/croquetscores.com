# Sätta in spelare i en tävling

En tävlings sida öppnas från dess namn på fliken Tävlingar, eller från det mörkgröna fältet. Den har tävlingens namn som rubrik, med två flikar under: **Spelare** och **Resultat**. En utslagning har en tredje, **Förlorare**, som beskrivs under [En förlorarutslagning](competitions.md#losers-knockout). Den öppnas på Spelare, eftersom spelarna sätts in innan något spelas.

En spelare i en tävling är en av turneringens spelare, så de sätts in genom att väljas i stället för att skrivas. Allt om dem utom deras plats i tävlingen, och det de för vidare in i den, ändras på turneringens flik Spelare.

![Ett blocks flik Spelare, med fyra insatta spelare](images/competition-players-tab.png)

## Lägga till en spelare

Ovanför listan erbjuder en rullgardinslista varje spelare i turneringen som inte redan är med i tävlingen, i turneringens ordning. Välj en och tryck på **Lägg till spelare**. Spelaren sätts in i turneringens ordning bland dem som redan är insatta, rullgardinslistan erbjuder inte längre spelaren, och markören går tillbaka till rullgardinslistan så att nästa kan väljas från tangentbordet. När varje spelare i turneringen är med i tävlingen visas inte rullgardinslistan, och fliken säger det.

Turneringens arkiverade spelare erbjuds inte.

## Lägga till flera spelare {#adding-several}

För att snabbt ställa i ordning en tävling trycker du på **Lägg till flera**, bredvid **Lägg till spelare**. Den erbjuds när det finns två eller fler spelare att välja bland. Den öppnar en dialogruta som listar varje spelare i turneringen som inte är med i tävlingen, i turneringens ordning, var och en med en ruta att kryssa i. Rutan ovanför listan kryssar i alla.

![Dialogrutan Lägg till spelare, med två spelare ikryssade](images/add-players-dialog.png)

Kryssa i de spelare du vill ha och tryck på **Lägg till markerade**. Alla läggs in på en gång och sätts in i turneringens ordning, oavsett i vilken ordning du kryssade i dem. Tryck på **Avbryt** för att stänga dialogrutan utan att lägga till någon. Om du trycker på **Lägg till markerade** utan att någon är ikryssad händer ingenting.

Ibland kan en ikryssad spelare inte läggas in: någon annan kan ha lagt in dem i tävlingen medan dialogrutan var öppen, eller så har en utslagning färre lediga platser än det finns ikryssade spelare. Då läggs ingen in. En andra dialogruta listar de spelare som inte kan läggas till, var och en med orsaken, och frågar om resten av de ikryssade ska läggas till. Tryck på **Lägg till resten** för att lägga in dem som kan läggas in, eller på **Avbryt** för att gå tillbaka till kryssen, som är som du lämnade dem, och ändra dem. Där ingen av de ikryssade spelarna kan läggas in finns inget att avgöra, och orsakerna visas ovanför listan.

En utslagnings byes ingår inte i det här. De läggs till en i taget från rullgardinslistan, så som [Byes i en utslagning](#byes-in-a-knockout) beskriver.

## Byes i en utslagning {#byes-in-a-knockout}

En utslagning spelas först när varje plats i dess lottning är fylld, och de platser spelarna lämnar över fylls med byes. Så i en utslagning erbjuder rullgardinslistan **Bye** först, före spelarna, och fortsätter erbjuda den hur många byes som än läggs till, eftersom en lottning kan behöva flera.

![En utslagning med fyra platser, med tre spelare och en bye](images/knockout-players.png)

En bye placeras i lottningen som en spelare: den kan flyttas upp och ned och tas bort, men den kan inte dras tillbaka, eftersom den inte spelar något. En spelare som sätts in i en utslagning vars alla platser är fyllda godtas inte, och fliken säger det under rullgardinslistan.

Ordningen på en utslagnings spelare är dess lottning. De två första platserna möts i den första matchen, de två nästa i den nästa, och så vidare. Lägg spelarna i den ordning lottningen ska spelas i innan något resultat skrivs in, eftersom spelarna ligger fast när utslagningen har ett parti i bruk: ingen kan läggas till, tas bort eller flyttas. En spelare kan fortfarande dras tillbaka.

![En utslagning när ett parti har skrivits in: ingen kan läggas till, flyttas eller tas bort](images/knockout-players-fixed.png)

## En förlorarutslagnings spelare

En förlorarutslagnings spelare sätts inte in för hand. De läggs in när de matcher vars förlorare den tar avgörs, så dess flik **Spelare** listar dem bara, och säger varför.

## Ordning

Spelarna listas i tävlingens ordning, som är den ordning en utslagning lottas i och ett block listas i på sin offentliga sida. **Upp** och **Ner** flyttar en spelare ett steg. För att flytta en spelare flera steg på en gång drar du spelaren i handtaget först på raden, ⠿, med musen eller fingret, och släpper där spelaren ska stå. Att släppa där spelaren började, eller trycka på Escape, flyttar ingen. En bye dras som en spelare; en spelare som dragits tillbaka kan inte dras.

## Föra vidare {#carry-forward}

**För vidare** säger vad en spelare tar med sig in i en tävling från spel som inte fördes här: resultaten från ett tidigare skede, eller från partier som spelades innan tävlingen fördes här. Det erbjuds i ett block och en schweizer, som har en ställning för det att räknas i, och inte i en utslagning.

![Dialogrutan För vidare](images/carry-forward-dialog.png)

Dialogrutan frågar efter sex tal: vunna och förlorade matcher, vunna och förlorade partier, och bågar för och emot. I en tävling som spelas som Advantage frågar den efter netto-SF% i stället för bågar, som inte räknas i dess procentenheter, och netto-SF% kan vara under 0. Varje tal är frivilligt. Ett tal som lämnas tomt för inte vidare något, vilket inte är detsamma som att föra vidare 0, så att den som ändrar det senare ser det som det lämnades. Tryck på **Spara** för att spara dem.

I blockets rutnät visas det varje spelare för vidare i en egen grupp kolumner med rubriken **Överfört**, bredvid de totaler det räknas in i, när någon i blocket för något vidare, så att det som spelats i blocket kan läsas för sig. Ett tal som förts vidare som 0 visas som 0, och ett som lämnats tomt lämnas tomt. Det en spelare som dragit sig ur för vidare är överstruket, som deras partier, eftersom det inte räknas.

## Ta bort en spelare {#removing-a-player}

**Ta bort** tar ut en spelare som satts in av misstag. Spelaren förblir en av turneringens spelare och erbjuds igen i rullgardinslistan, men ingenting behålls av spelarens plats i tävlingen, så Ta bort frågar först.

![Frågan som ställs innan en spelare tas bort](images/remove-player-asks.png)

En spelare som har något parti i bruk i tävlingen kan inte tas bort, eftersom partierna då skulle vara mot någon som inte längre finns där, och erbjuds inte Ta bort. En spelare vars enda partier är arkiverade kan tas bort, och de arkiverade resultaten följer med.

## Dra tillbaka en spelare {#withdrawing-a-player}

**Dra tillbaka** är för en spelare som inte spelar mer i tävlingen. Spelaren stannar i den, med de partier spelaren har spelat, och listas under **Tillbakadragna spelare** efter dem som fortfarande spelar. I en utslagning går spelarens motståndare i en match som inte är avgjord vidare.

Dra tillbaka frågar först, eftersom det ändrar tävlingens utgång: de partier spelaren inte har spelat avgörs utan spelaren.

![Frågan som ställs innan en spelare dras tillbaka](images/withdraw-player-asks.png)

En tillbakadragen spelare erbjuder bara **Återinsätt**, som sätter spelaren tillbaka bland dem som spelar, efter dem som stannade, utan att fråga.

![Ett block med en tillbakadragen spelare](images/competition-players-withdrawn.png)

Nästa: [Resultat](scores.md).
