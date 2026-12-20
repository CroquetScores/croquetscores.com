# API-ets endepunkter

Hver adresse ligger under `/api/v1` på nettstedet, og hvert svar er JSON. Det som gjelder alle, som nøkler, kvoter, feil og hvordan man spør billig, står i [hjelpen for apputviklere](index.md).

Det er to slag, og en side for hvert:

- [GET-endepunktene](get-endpoints.md) leser: et års turneringer, en turnering, en konkurranse, stillingen, partiene og spillerne dens, idrettene, formatene og landene en turnering kan ha, spillerne på verdensrankingen i Association Croquet og Golf Croquet og partiene deres, hva en nøkkel får gjøre, hva som er endret eller arkivert, turneringene den som spør har ansvar for, navnene et skjema foreslår, om Advantage Golf Croquet tilbys, og, for lederne, en turnerings notater, poengførere og lag.
- [POST-endepunktene](post-endpoints.md) endrer noe: å opprette og rette en turnering, dens konkurranser, tester, spillere, lag, partier og notater, hva en spiller tar med seg, og hvem som kan lede den og føre poeng.
