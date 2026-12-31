# Beth sy'n newydd i Reolwyr Twrnameintiau

## Rhyddhawyd 2026-12-31

### Y twrnamaint

- **Mae botwm a gaiff ei bwyso ddwywaith yn gwneud y peth unwaith.** Gallai clic dwbl ar fotwm fel **Archifo** neu **I fyny** anfon y newid ddwywaith, ac yna byddai'r wefan yn dweud na ellid ei gadw er ei fod wedi'i gadw, neu'n symud chwaraewr ddau le. Anwybyddir ail bwysiad bellach nes bod y cyntaf wedi'i orffen a'r rhestr wedi'i darllen eto. Os yw'n ymddangos nad yw botwm yn gwneud dim, arhoswch eiliad a phwyswch ef eto. Os nad yw'n gwneud dim o hyd, fel y gall ddigwydd os collwyd eich cysylltiad hanner ffordd, llwythwch y dudalen eto.

- **Ni ofynnir cwestiwn tra bo rhywbeth arall yn cael ei wneud.** Mae **Tynnu** a **Tynnu'n ôl** ar dab **Chwaraewyr** cystadleuaeth, ac **Archifo** ar dab y twrnamaint, yn aros nes bod y newid diwethaf wedi'i orffen cyn gofyn a ydych yn siŵr, fel bod yr ateb am y chwaraewr y gwnaethoch bwyso arno.

### Cystadlaethau

- **Dewisir rowndiau bloc wrth eu henw.** Mae **Rowndiau** bellach yn ddewis rhwng **Cystadleuaeth gron sengl**, **Cystadleuaeth gron ddwbl** a **Cystadleuaeth gron driphlyg**, lle'r oedd yn rhif i'w deipio. Mae bloc sydd eisoes â mwy na thair rownd yn eu cadw oni bai eich bod yn dewis un o'r rhain.

- **Mae chwaraewr na ellir ei ychwanegu yn aros wedi'i ddewis,** gyda'r rheswm oddi tano, fel y gallwch weld am bwy y mae'n sôn. Gellir dewis y chwaraewr nesaf tra bo'r un diwethaf yn dal i gael ei ychwanegu, ac nid yw'n cael ei golli mwyach pan ddaw'r rhestr yn ôl.

### Sgorau

- **Gellir darllen Cylchau a Targed yn llawn** yn y ddeialog **Ychwanegu sgôr** mewn cystadleuaeth Advantage, lle'r oedd y ddau air wedi'u torri'n fyr. Ar ffôn cul mae gan y chwaraewr ei linell ei hun uwch eu pennau.

- **Mae'r cymorth yn dweud sut y chwaraeir cystadleuaeth fel Advantage Golf Croquet,** yn [Cystadlaethau](../tournament-managers/standard-tournament/competitions.md), a [sut y rhoddir ei chanlyniadau i mewn](../tournament-managers/standard-tournament/scores.md#entering-an-advantage-score).

### Eich cyfrif

- **Mae angen sgriptio i ofyn am ffordd yn ôl i'ch cyfrif,** fel y mae i gofrestru, gan fod y dudalen bellach yn defnyddio Google reCAPTCHA i wahaniaethu person oddi wrth raglen.

### Apiau

- **Gall ap wneud mwy o'r hyn yr ydych chi'n ei wneud yma.** Gyda'ch allwedd gall ddarllen, golygu a dileu nodiadau rheolwr, rhestru'r sgorwyr, y timau a'u chwaraewyr, cywiro chwaraewyr, timau a phrofion, newid cystadleuaeth neu ei gwneud yn fath arall, a dweud yr hyn y mae chwaraewr yn ei gario ymlaen. Dim ond yr hyn a wneir gyda sgorau y caiff allwedd sgoriwr ei wneud o hyd. Mae'r [terfynbwyntiau GET](../api/get-endpoints.md#managers-only) a'r [terfynbwyntiau POST](../api/post-endpoints.md) yn dweud sut.

- **Gall ap restru [y twrnameintiau yr ydych yn gofalu amdanynt](../api/get-endpoints.md#my-tournaments),** fel y gallwch ddewis un yn hytrach na theipio ei gyfeiriad.

## Rhyddhawyd 2026-12-20

### Eich cyfrif

- **Mae cyfrinair newydd yn atal eich allweddi API rhag gweithio.** Os byddwch yn gosod un o'r ddolen y mae cyfrinair anghofiedig yn ei hanfon, neu'n ei newid ar eich proffil, caiff pob allwedd API sydd gan eich cyfrif ei dirymu, felly mae angen un newydd ar ap y rhoesoch allwedd iddo. Mae'r dudalen neu'r e-bost sy'n dilyn yn dweud hynny, ac mae'r allweddi'n aros yn eich rhestr, wedi'u marcio'n ddirymedig.

- **Mae'r [datganiad preifatrwydd](../privacy.md) yn dweud pwy sy'n gweld eich enw:** rheolwyr eraill eich twrnameintiau, swyddogion detholion y byd eu camp a gweinyddwyr y wefan, a phawb, ar sylwebaeth a ysgrifennwch.

### Beth mae'r cyhoedd yn ei weld

- **Mae twrnameintiau eleni un pwys i ffwrdd o bob tudalen,** drwy **Twrnameintiau** ymysg y dolenni, ac ar ffôn yn y bar sydd wedi'i binio wrth ymyl yr eicon hafan.

- **Dangosir nodyn neu sylwebaeth sydd â llinell yn dechrau gyda dau rif tro.** Roedd llinell fel "1. 1. Sam roquets Alex" yn atal y nodyn cyfan rhag cael ei ddangos. Fe'i dangosir bellach fel y'i hysgrifennwyd.

- **Mae'r [datganiad preifatrwydd](../privacy.md) yn siarad â chwaraewyr hefyd,** gan ddweud beth a gedwir amdanynt a phwy sy'n ei weld, a sut y gall chwaraewr ofyn i'w enw gael ei dynnu ymaith.

### Apiau

- **Gall ap ddod o hyd i dwrnamaint yn ôl ei gyfeiriad a newid ei fanylion.** Mae `GET .../tournaments/at/{year}/{sport}/{slug}` yn ateb gyda'r twrnamaint yn y cyfeiriad hwnnw, ac mae [`PATCH .../tournaments/{id}`](../api/post-endpoints.md#change-tournament) yn newid dim ond y meysydd a anfonir, fel y gellir ailenwi twrnamaint a grëwyd dan un enw a'i fod yn cadw ei gyfeiriad.

- **Gall ap sy'n gweithio gyda'ch mewngofnodi chi eich hun ofyn beth gewch chi ei wneud** mewn twrnamaint, a chyfrifir yr hyn y mae'n ei ddarllen yn erbyn eich cyfrif yn hytrach na'i rannu â phawb yn ei gyfeiriad.

- **Mae gemau unigol cystadleuaeth yn dweud wrth reolwr neu sgoriwr a ellir newid eu chwaraewyr,** fel `playersChangeable`, fel bod ap yn gwybod ymlaen llaw a wrthodir cywiriad.

## Rhyddhawyd 2026-12-18

### Y twrnamaint

- **Gellir llusgo chwaraewyr a chystadlaethau i'w trefn.** Ar y tabiau **Chwaraewyr** a **Cystadlaethau** y twrnamaint, ac ar y tab **Chwaraewyr** cystadleuaeth, mae dolen lusgo ar ddechrau pob rhes yn ei llusgo â llygoden neu fys i le arall, mewn un symudiad, yn lle pwyso **I fyny** neu **I lawr** ar gyfer pob lle. Mae gollwng yn y lle y dechreuodd, neu wasgu Escape, yn symud dim. Mae'r ddolen ar gael lle mae **I fyny** a **I lawr**, ac maent yn dal yno ar gyfer y bysellfwrdd.

### Chwaraewyr

- **Mae pob chwaraewr detholion y byd a gynigir yn dweud y wlad y mae ohoni,** fel y gellir gwahaniaethu rhwng dau chwaraewr o'r un enw, ac mae dau chwaraewr Golf Croquet o'r un enw yn cael eu cynnig fel dau.

- **Mae enw detholion y byd yn dilyn enw wedi'i newid i enw chwaraewr arall.** Lle rydych yn newid enw chwaraewr i un heb unrhyw air yn gyffredin â'r enw a oedd ganddo, beth bynnag fo'r llythrennau mawr a bach a'r acenion, mae enw detholion y byd yn dilyn, fel yr oedd eisoes yn dilyn cywiriad i enw nad yw'r detholion yn ei wybod. Mae'n mynd yn ôl unwaith y bydd yr enw yn gywiriad eto, ac ni newidir byth enw detholion y byd a deipiwyd gennych eich hun.

- **Mae enw detholion y byd a ddewisir o'r cynigion wedi'i gysylltu â'r chwaraewr detholion y byd hwnnw,** fel pan fydd y detholion yn ailenwi'r chwaraewr, bod pob chwaraewr sydd wedi'i gysylltu ag ef yn cael ei ailenwi gydag ef. Mae'r tab **Detholion** yn rhestru pob ailenwi a wnaeth y wefan, gyda'r enwau cyn ac ar ôl a'r diwrnod, fel y gall rheolwr sy'n gweld enw detholion y byd wedi'i newid weld pam.

### Cystadlaethau

- **Mae tab Detholion yn dechrau drwy ddweud pa gystadlaethau y mae ffeil detholion y byd yn eu gadael allan, a pham:** chwarae gyda handicapiau; caniatáu canlyniadau cyfartal; Golf Croquet Advantage; neu heb ei thicio i gyfrif tuag at restr detholion y byd. Lle na adewir dim allan, mae'n dweud "Mae pob cystadleuaeth wedi'i chynnwys." Gall swyddog detholion y byd, nad yw'n gweld y tab **Cystadlaethau**, bellach wahaniaethu rhwng camgymeriad a dewis.

- **Mae grid bloc yn dangos yr hyn a gariodd pob chwaraewr ymlaen,** mewn grŵp o golofnau â'r pennawd **Wedi'i gario ymlaen** rhwng colofnau'r chwaraewyr a'r cyfansymiau, lle mae unrhyw un yn y bloc yn cario rhywbeth ymlaen. Mae cyfrif a gariwyd fel 0 yn dangos 0, ac mae un na chariwyd erioed yn wag. Mewn bloc o gemau unigol lle mae chwaraewr yn cario buddugoliaethau gemau ymlaen sy'n wahanol i'w fuddugoliaethau eraill, mae'r grid yn rhoi **Gemau**, **Buddugoliaethau** a **Cylchau net**.

- **Mae cystadleuaeth Advantage yn cario SF% net ymlaen, ac nid cylchau.** Nid yw cylch a gariwyd ymlaen yn bwynt canran, felly nid yw bellach yn cyfrif tuag at SF% net mewn bloc Advantage na Swisaidd. Mae'r ddeialog **Cario ymlaen** cystadleuaeth Advantage yn gofyn am SF% net yn lle cylchau, a all fod yn is na 0, ac mae grid bloc Advantage yn dangos hynny o dan **SF% net**. Mae cadw'r ddeialog yn cadw unrhyw gyfrif nad yw'n gofyn amdano.

### Beth mae'r cyhoedd yn ei weld

- **Mae enw twrnamaint yn sgrolio i ffwrdd gyda'r dudalen,** ar stribed o dan y bar gwyrdd sydd wedi'i binio, fel nad yw enw hir bellach yn cymryd dwy neu dair llinell ar bob sgrin.

- **Ar ffôn mae'r ffordd adref wrth ymyl y botwm dewislen,** yn y bar sydd wedi'i binio.

- **Gall darllenwyr dynnu twrnamaint oddi ar Eich twrnameintiau diweddar,** â'r groes ar ddiwedd ei rhes.

- **Cymunedau ymreolaethol yw rhanbarthau Sbaen,** lle roeddent yn daleithiau. Mae twrnamaint a gynhelir mewn talaith yng nghymuned y dalaith honno.

### Apiau

- **Gellir darllen chwaraewyr a byes cystadleuaeth, a'u rhoi mewn lle.** Mae `GET .../competitions/{competition}/players` yn eu rhestru yn nhrefn y gystadleuaeth, pob un â'i le wedi'i gyfrif o 1. Gellir rhoi chwaraewr neu bye mewn lle, a'i symud yn syth i un gyda `move?place=n`, fel y gall ap sy'n gwneud ei ddraw cnoc-owt ei hun roi'r byes lle mae'r draw yn eu cael. Gellir symud chwaraewyr a chystadlaethau twrnamaint i le yn yr un ffordd.

- **Darllenir chwaraewyr twrnamaint yn nhrefn y twrnamaint,** pob un â `position`, ac mae safleoedd bloc yn dweud y rhes o'i grid y mae pob chwaraewr ynddi, fel `displayOrder`.

## Rhyddhawyd 2026-12-14

- **Mae'r wefan wedi'i throsi o TypeScript i Rust, er mwyn perfformio'n well.**

### Cystadlaethau

- **Gellir newid math cystadleuaeth nes cadw gêm ynddi.** Mae **Golygu** bellach yn gofyn am y math, felly gellir gwneud bloc, cnoc-owt neu Swisaidd yn unrhyw un o'r lleill, â'i siâp newydd, yn lle ei harchifo a'i hychwanegu eto. Unwaith y cedwir gêm ynddi, gwrthodir y newid. Ni chynigir math cnoc-owt y collwyr.

- **Gofynnir am walkover sut bynnag y'i hysgrifennir.** Mae "wo", "walkover", "walk over" a "walk-over" mewn sgôr bellach yn agor y ddeialog sy'n gofyn a ddylid tynnu'r gwrthwynebydd yn ôl, fel y gwnâi "w/o". Dyma'r geiriau Saesneg y mae'r wefan yn chwilio amdanynt. Nid yw geiriau sydd ond yn cynnwys y llythrennau, fel "two" neu "won", yn gwneud hynny.

- **Mae'r tab Sgorau yn dangos pensil Golygu a bin Archifo ar ffôn.** Roedd y botymau'n cael eu tynnu fel blychau gwag.

### Beth mae'r cyhoedd yn ei weld

- **Cedwir enw chwaraewr a'r hyn sy'n hysbys amdanynt yn gyfan, pob un.** Nid yw eu handicap, yr hyn y maent yn ei gynrychioli na'u baner byth yn cael eu torri ar draws llinellau. Ar ffôn maent ar res o dan yr enw; ar unrhyw beth lletach maent wrth ei ymyl lle mae lle. Mae gan chwaraewr sydd wedi tynnu'n ôl y cyfan wedi'i groesi allan.

- **Lle tynnodd dau chwaraewr gêm fwrw allan yn ôl, mae'r dudalen gyhoeddus yn anfon ymlaen yr un a dynnodd yn ôl yn ddiweddarach,** fel y mae'r gystadleuaeth yn ei wneud.

- **Gall darllenwyr ysgrifennu at y gweinyddwr o'r troedyn,** drwy'r enw yn y llinell hawlfraint, ar gyfer cwestiwn nad yw'n nam.

## Rhyddhawyd 2026-11-25

### Y twrnamaint

- **Gofynnir cyn cadw twrnamaint sydd ag enw tebyg i brawf.** Pan fyddwch yn gwneud twrnamaint sydd â'r gair cyfan "test", "testing", "trial", "fake" neu "dummy" yn ei enw, mae deialog yn agor yn gyntaf sy'n dweud y bydd y twrnamaint yn cael ei gadw a'i restru i bawb, ac sy'n cysylltu â'r wefan brofi, lle mae prawf yn perthyn. Mae **Cadw'r twrnamaint hwn** yn ei wneud, ac mae **Diddymu** yn gadael y ffurflen fel y teipioch chi hi. Ni ofynnir ar wefan brofi, nac wrth newid twrnamaint.

### Cystadlaethau

- **Mae walkover a deipiwyd fel sgôr yn gofyn a ddylid tynnu'r gwrthwynebydd yn ôl.** Pan fyddwch yn pwyso **Ychwanegu gêm** ar sgôr sydd â "w/o" ynddi, mae deialog yn agor sy'n enwi'r collwr: **Tynnu'r gwrthwynebydd yn ôl**, **Ychwanegu sgôr** neu **Diddymu**. Nid yw tynnu'r gwrthwynebydd yn ôl yn ychwanegu gêm ac mae'n gwagio'r ddeialog sgôr ar gyfer y nesaf. Nid yw chwaraewr a dynnwyd yn ôl yn chwarae mwy, ac mae'r gemau nad yw wedi'u chwarae yn cael eu penderfynu hebddo, sy'n cyfrif yn well na gêm na chafodd ei chwarae erioed. Gofynnir am sgôr newydd yn unig, ac nid mewn cystadleuaeth brawf nac Advantage.

### Apiau

- **Mae'r API bellach yn `v1`.** Mae cyfeiriadau ap yn `/api/v1` lle roedden nhw yn `/api/v0`. Anfonir ap sy'n dal i alw `/api/v0` i'r cyfeiriad newydd gan ailgyfeiriad ac felly mae'n dal i weithio, ond dylid ei newid, gan y gellir tynnu'r ailgyfeiriad ymaith.

## Rhyddhawyd 2026-11-24

### Cystadlaethau

- **Mae crynodeb bloc yn dweud y gemau net hefyd.** Lle mae gemau bloc yn orau o fwy nag un gêm, mae'r crynodeb yn dweud buddugoliaethau, colledion, gemau net a chylchau net, gan fod gemau net yn penderfynu ar gyfartal cyn cylchau. Nid yw'r crynodeb yn dweud mwyach sut y rhestrir ei chwaraewyr.

- **Mae teilsen cystadleuaeth yn y bar adrannau mor llydan â'i henw.** Nid oes gan enw byr deilsen mor llydan ag un hir mwyach.

### Apiau

- **Gall allwedd newid pethau bellach.** Caiff allwedd a wnaed i ddarllen ac ysgrifennu wneud mewn twrnamaint yr hyn y caiff y cyfrif y gwnaed hi ar ei gyfer ei wneud: allwedd rheolwr bopeth, ac allwedd sgorwr yr hyn a wneir â sgorau, a dim arall. Gwnewch un yn **Allweddi API** yn eich cyfrif, cyfyngwch hi i un twrnamaint os dymunwch, a dirymwch hi unrhyw bryd. Mae'r dudalen **Terfynbwyntiau POST yr API** yn y cymorth yn dweud beth y caiff ap ei anfon. Maent yn dal i gael eu setlo, a bydd rhai yn cael eu tynnu. Cadwch allwedd mor gyfrinachol â chyfrinair.

## Rhyddhawyd 2026-11-22

### Y twrnamaint

- **Gellir dewis rhanbarthau croce Seland Newydd.** Mae Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury a'r rhanbarthau eraill y rhennir twrnameintiau cenedlaethol Seland Newydd iddynt wedi'u rhestru fel rhanbarth twrnamaint, wrth ochr y taleithiau.

- **Mae'r e-bost am statws cenedlaethol neu ryngwladol a dynnwyd yn dweud hynny.** Pan fydd y gweinyddwr yn tynnu'r statws oddi ar dwrnamaint, mae'r e-bost at ei reolwyr bellach yn dweud ei fod wedi'i dynnu, ac yn gofyn i chi ddweud pam rydych yn anghytuno, os ydych. Mae'n rhoi Australian Open fel enghraifft o ddigwyddiad cenedlaethol, a WCF Association Croquet Singles fel un rhyngwladol.

### Chwaraewyr

- **Mae enw nad yw detholion y byd yn ei adnabod yn dilyn enw wedi'i gywiro.** Pan gywirwyd enw, gadawyd **Enw'r chwaraewr ar restr detholion y byd** fel yr oedd, felly roedd chwaraewr a ychwanegwyd fel "aaa" ac a gywirwyd i "Tim Murphy" yn dal i fod yn hysbys i'r detholion fel "aaa". Lle nad yw'r detholion yn adnabod yr enw yr agorwyd y chwaraewr ag ef, mae bellach yn dod yn yr enw wedi'i gywiro wrth i chi ei deipio, nes i chi deipio yn enw'r detholion eich hun. Mae un y mae'r detholion yn ei adnabod, a ddangosir gan y tic wrth ei ochr, yn cael ei gadw.

- **Dangosir anfantais fel y rhif ydyw.** Mae'r rhestr o chwaraewyr yn dangos "4" ar gyfer anfantais a deipioch fel "4.0" a "4" ar gyfer "+4". Dangosir anfantais â ffracsiwn, fel "-1.5", fel y mae. Gallwch ei theipio â arwydd neu â phwynt o hyd.

### Apiau

- **Gall ap ddarllen eich twrnameintiau o API'r safle.** Mae gan y safle API cyhoeddus (gweler **Cymorth i ddatblygwyr apiau**), sydd ond yn darllen am y tro. Gallwch wneud allwedd o dan **Allweddi API** yn eich cyfrif i roi lwfans ei hun i ap: gellir ei gwneud i ddarllen yn unig, neu i ddarllen ac ysgrifennu, gellir ei chyfyngu i un twrnamaint, a gallwch ei dirymu ar unrhyw adeg. Cadwch allwedd mor gyfrinachol â chyfrinair.

### Beth mae'r cyhoedd yn ei weld

- **Mae'r twrnameintiau i ddod ar yr hafan yn cynnwys twrnamaint a ddechreuodd yn y ddau ddiwrnod diwethaf.** Mae twrnamaint yn cael ei restru o chwe deg diwrnod cyn iddo ddechrau tan y diwrnod y mae'n gorffen, ond mae un a ddechreuodd fwy na dau ddiwrnod yn ôl yn cael ei adael allan. Felly ar y dyddiau y caiff ei chwarae, gellir ei ganfod cyn i neb gofnodi gêm ynddo, ac ar ôl y ddau ddiwrnod cyntaf mae yn y canlyniadau diweddar unwaith y bydd gêm wedi'i hychwanegu.

- **Mae twrnamaint ag ymadael yn dweud yr orau o faint yw gemau pob rownd.** Uwchben pob rownd yn nhabl twrnamaint ag ymadael, ac o dan enw pob rownd yn ei grynodeb, mae bellach yn dweud "Yr orau o 3", neu'r hyn a ddewisoch ar gyfer y rownd honno, fel nad oes rhaid i neb gyfrif y celloedd sgôr i'w ddysgu. Gweler [Beth mae'r cyhoedd yn ei weld](../tournament-managers/standard-tournament/what-the-public-sees.md).

## Rhyddhawyd 2026-11-15

### Y twrnamaint

- **Mae'r ddau dic ar gyfer digwyddiad cenedlaethol a rhyngwladol mewn blwch dan "Dewisol".** Ar y dudalen sy'n creu neu'n newid twrnamaint, **Digwyddiad lefel genedlaethol** a **Digwyddiad lefel ryngwladol** oedd yr unig bethau y gofynnwyd amdanynt dan yr is-deitl, a chymerodd rhai nhw am ddewis yr oedd yn rhaid ei wneud. Nid oes angen i dwrnamaint fod yn un o'r ddau, ac mae'r blwch yn dweud hynny nawr. Ychwanegwyd y gair at bob iaith ar y wefan, ac mae'r cyfieithiadau heblaw'r Saesneg angen llygad siaradwr brodorol.

- **Gall y gweinyddwr archifo twrnamaint a wnaed yn unig fel prawf, ac mae'n dweud wrthych.** Weithiau bydd rhywun sy'n dysgu'r wefan yn gwneud twrnamaint ar y wefan go iawn a oedd bob amser yn brawf yn unig. Gall y gweinyddwr nawr ei archifo ac anfon e-bost at ei reolwyr, gan enwi gwefan arbrofi i ymarfer arni. Ni chaiff dim ei ddileu, felly gellir adfer twrnamaint wedi'i archifo. Ni anfonir e-bost at reolwyr sydd wedi anghofio eu cyfrifon, na sgorwyr.

### Chwaraewyr

- **Gellir ysgrifennu pâr dyblau â blaenslaes, â phlws neu â'r gair Saesneg "and", yn ogystal ag ampersand.** Mae "Sam Someone / Alex Another" yr un pâr â "Sam Someone & Alex Another". Dim ond pan fydd ar ei ben ei hun y mae'r gair "and" yn cyfrif, felly ni chymerir enw fel "Sam Anderson" am bâr. Lle mae pâr yn chwarae mewn Swisaidd neu mewn bloc, dywedir "T. Murphy & A. Sharpe" mewn canlyniad Swisaidd a "TM&AS" ar frig grid bloc.

## Rhyddhawyd 2026-11-11

### Y twrnamaint

- **Mae enw twrnamaint yn awgrymu'r enwau sydd gan y wefan eisoes.** Mae twrnamaint yn aml yn rhan o gyfres a chwaraeir bob blwyddyn dan enw bron yr un fath. Felly wrth i chi deipio yn **Enw** ar y dudalen sy'n creu neu'n newid twrnamaint, awgrymir enwau twrnameintiau'r wefan. Awgrymir enw lle mae ganddo bob gair a deipiwyd gennych, mewn unrhyw drefn ac mewn unrhyw lythrennau mawr neu fach, felly mae "CNSW Bronze" yn dod o hyd i "CNSW AC Bronze Medal". Dewiswch un gyda chlic, neu gyda'r bysellau saeth a Enter, a'i newid fel y mynnwch. Mae Escape yn cau'r awgrymiadau. Awgrymir enw unwaith faint bynnag o dwrnameintiau sydd ganddo, ac ni chynigir ei enw ei hun i dwrnamaint rydych chi'n ei newid.

### Cystadlaethau

- **Mae cystadleuaeth yn agor ar ei thab Sgorau unwaith y bydd gêm wedi'i rhoi i mewn.** Wrth ddychwelyd at gystadleuaeth i roi mwy o sgorau i mewn, nid oes angen pwyso **Sgorau** bob tro mwyach. Mae cystadleuaeth heb gêm ar waith, gan gynnwys un y mae ei hunig gêm wedi'i harchifo, yn dal i agor ar **Chwaraewyr**. Dangosir **Sgorau** yn unig i sgoriwr, fel o'r blaen.

- **Mae archifo cystadleuaeth neu brawf yn rhoi rhif ar ôl ei enw, fel y gellir defnyddio'r enw eto.** Rhaid archifo cystadleuaeth a wnaed yn y math anghywir a'i hychwanegu eto, a gellir nawr roi iddi'r enw a oedd gan yr hen un. Mae archifo "Block A" yn ei ailenwi'n "Block A (1)", gan ddefnyddio'r rhif cyntaf nad yw enw unrhyw gystadleuaeth arall yn gorffen ag ef. Erys ei chyfeiriad fel yr oedd, ac mae cystadleuaeth a adferir yn cadw'r enw newydd. Rhifir prawf a archifir yn yr un modd, a gadewir ef fel yr oedd pan newidir enw byr tîm. Gweler [Cystadlaethau](../tournament-managers/standard-tournament/competitions.md).

## Rhyddhawyd 2026-11-10

Dyma'r prif newidiadau i bobl sy'n cynnal twrnameintiau. Mae'r [cymorth i reolwyr twrnameintiau](../tournament-managers/index.md) yn rhoi'r holl fanylion.

### Chwaraewyr

- **Rhoddir chwaraewyr i mewn unwaith, i'r twrnamaint.** Cyn hyn, ychwanegid chwaraewyr y tu mewn i bob cystadleuaeth. Nawr tab **Chwaraewyr** y twrnamaint yw'r lle i'w hychwanegu, eu cywiro, eu trefnu a'u harchifo, a chywirir chwaraewr a gywirwyd yno ym mhob cystadleuaeth y mae ynddi ac ar bob tudalen gyhoeddus. Gweler [Chwaraewyr](../tournament-managers/standard-tournament/players.md).

- **Gellir ychwanegu llawer o chwaraewyr ar unwaith.** Ar y tab **Chwaraewyr**, pwyswch **Ychwanegu chwaraewyr**, wrth ymyl **Ychwanegu chwaraewr**, a gludwch restr gyda llinell ar gyfer pob chwaraewr. Ychwanegir pob chwaraewr ar y rhestr. Mae rhes gyntaf y rhestr yn enwi'r meysydd.

- **Gellir gwneud pâr dyblau o ddau chwaraewr sydd eisoes wedi'u rhoi i mewn.** Ar y tab **Chwaraewyr**, pwyswch **Ychwanegu pâr**, dewiswch y chwaraewr cyntaf a'r ail, a gwasgwch **Ychwanegu pâr** eto. Enwir y pâr yn "Sam Someone & Alex Another", neu "Peter & Rosie Landrebe" lle mae gan y ddau'r un cyfenw. Erys y deialog ar agor fel y gellir gwneud y pâr nesaf. Gweler [Chwaraewyr](../tournament-managers/standard-tournament/players.md#adding-a-pair).

- **Gall chwaraewr gael anfantais**, fel 4, +4 neu -1.5. Fe'i dangosir ar ôl enw'r chwaraewr, gyda'r hyn y mae'n ei gynrychioli os oes rhywbeth, fel yn Tim Murphy (4, Australia).

- **Awgrymir yr hyn y mae chwaraewr yn ei gynrychioli.** Wrth i chi ei deipio, awgrymir y clybiau a'r gwledydd y mae chwaraewyr wedi'u hychwanegu'n eu cynrychioli, mewn unrhyw dwrnamaint ac mewn unrhyw gamp. Teipiwch ddwy lythyren i ddechrau.

### Cystadlaethau

- **Mae un botwm yn ychwanegu cystadleuaeth.** Yn lle'r botymau bloc newydd, Swisaidd newydd a chnoc-owt newydd ar wahân, pwyswch **Ychwanegu cystadleuaeth**. Mae'r deialog yn gofyn am yr enw a'r math (bloc, cnoc-owt neu Swisaidd), ac yna am yr hyn sydd ei angen ar y math hwnnw: yr orau o faint yw pob gêm, ac ar gyfer cnoc-owt nifer y lleoedd yn ei dynnu. Erys ar agor fel y gallwch ychwanegu sawl un ar unwaith. Ni ellir newid math cystadleuaeth wedi hynny: archifwch hi ac ychwanegwch hi eto. Gweler [Cystadlaethau](../tournament-managers/standard-tournament/competitions.md).

- **Gall cnoc-owt gymryd collwyr rownd cnoc-owt arall.** Yn neialog cnoc-owt, pwyswch **Ychwanegu Cnoc-owt Collwyr**, rhowch enw iddo, a dewiswch y rownd y bydd ei chollwyr yn chwarae ymlaen ynddo. Rhoddir ei chwaraewyr yno wrth i bob gêm gael ei phenderfynu, felly nid oes angen i chi eu rhoi i mewn â llaw.

- **Gellir dweud wrth floc sut i wahanu chwaraewyr sy'n gyfartal ar gemau a enillwyd.** Yn neialog bloc, dewiswch ei **Torri clymau**: gemau net, yna cylchau net, yna pwy a gurodd pwy; pwy a gurodd pwy yn unig; neu arall, sef dim dull hysbys, fel bod chwaraewyr yn aros yn gyfartal ac yn rhannu lle. Mae bloc newydd yn dechrau ar gemau net, yna cylchau net, yna pwy a gurodd pwy.

- **Gall cystadleuaeth ddweud y nifer mwyaf o gylchau y chwaraeir ei gemau iddynt.** Yn neialog cystadleuaeth, mae **Uchafswm cylchau** yn cymryd rhif cyflawn o 1 o leiaf. Gadewch ef yn wag am ddim uchafswm, a bydd gan y gystadleuaeth y nifer arferol ar gyfer ei champ: 26, neu 13 mewn Golf Croquet.

### Chwaraewyr mewn cystadleuaeth

- **Rhoddir chwaraewyr i mewn i gystadleuaeth o restr.** Ar dudalen cystadleuaeth, dewiswch chwaraewr o'r twrnamaint o'r gwymplen a gwasgwch **Ychwanegu chwaraewr**. Dim ond chwaraewyr nad ydynt eisoes yn y gystadleuaeth y mae'r gwymplen yn eu cynnig. Mewn cnoc-owt mae hefyd yn cynnig **Bye** ar gyfer y lleoedd sy'n weddill. Gweler [Rhoi chwaraewyr i mewn i gystadleuaeth](../tournament-managers/standard-tournament/entering-players-in-a-competition.md).

- **Gellir ychwanegu sawl chwaraewr at gystadleuaeth ar unwaith.** Ar dab **Chwaraewyr** cystadleuaeth, pwyswch **Ychwanegu sawl un**, wrth ymyl **Ychwanegu chwaraewr**, ticiwch y chwaraewyr rydych eu heisiau, neu'r blwch uwchben y rhestr i gael pob un ohonynt, a gwasgwch **Ychwanegu'r rhai a ddewiswyd**. Fe'u rhoddir yn nhrefn y twrnamaint. Os na ellir ychwanegu rhai, mae ail ddeialog yn dweud pa rai a pham, ac yn gofyn a ddylid ychwanegu'r gweddill. Gweler [Rhoi chwaraewyr i mewn i gystadleuaeth](../tournament-managers/standard-tournament/entering-players-in-a-competition.md#adding-several).

### Y twrnamaint

- **Mae twrnamaint newydd yn dechrau yn y mis y mae ynddo nawr.** Ei ddechrau yw'r cyntaf o'r mis hwn a'i ddiwedd yw'r un diwrnod, ac mae'r diwedd yn dilyn y dechrau nes i chi ddewis un eich hun.

- **Dewiswch y wlad, y dalaith neu'r rhanbarth, a'r gamp o restrau.** Mae twrnamaint angen gwlad a champ. Mae dewis gwlad arall yn clirio'r dalaith neu'r rhanbarth. Dewisir baner chwaraewr neu dîm o restr, gyda'r gwledydd prysuraf yn gyntaf.

- **Mae'r bar adrannau'n dal i fyny â'r cystadlaethau.** Ar ôl i chi ychwanegu, newid, symud, archifo neu adfer cystadleuaeth neu brawf, mae'r bar ar dudalen y twrnamaint yn cynnig yr hyn sydd gan y twrnamaint nawr, heb agor y dudalen eto.

- **Eicon cymorth ar fwy o'r gweinyddu.** Mae'r marc cwestiwn crwn ar y tudalennau sy'n creu ac yn newid twrnamaint, ar res tabiau twrnamaint ac ar res tabiau cystadleuaeth, ac wrth ymyl y rhestr o dwrnameintiau. Mae pob un yn arwain at y cymorth ar gyfer yr hyn rydych yn edrych arno, mewn tab arall fel bod y dudalen yn cael ei chadw.

### Nodiadau

- **Nodiadau rheolwr: defnyddiwch nhw yn lle sylwebaeth i ddweud wrth chwaraewyr yr hyn y mae angen iddynt ei wybod.** Y fformat, newid i drefn y chwarae, amser cinio. Ysgrifennir nodyn ar dab **Nodiadau** y twrnamaint, gyda theitl a disgrifiad mewn Markdown, a gallwch ei ragolygu cyn ei ychwanegu. Mae chwaraewyr yn dod o hyd i nodiadau ar dudalen Nodiadau gyhoeddus y twrnamaint. Marciir nodyn nad ydynt wedi'i ddarllen ag asterisg, a'r un modd yr adran Nodiadau ar bob tudalen o'r twrnamaint, nes iddynt ei agor. Marciir nodyn rydych yn ei olygu eto i bawb a'i darllenodd. Gweler [Nodiadau](../tournament-managers/standard-tournament/notes.md).

- **Yr hyn a fu gynt yn Nodiadau twrnamaint yw ei Is-deitl nawr.** Cedwir yr hyn a ysgrifennoch yno fel is-deitl y twrnamaint, ac fe'i dangosir o hyd o dan enw'r twrnamaint ar bob tudalen gyhoeddus. Fe'i hysgrifennir mewn Markdown a gall fod hyd at 2000 o nodau. Mae ar gyfer yr hyn y dylai darllenwyr ei wybod ar ba dudalen bynnag y maent. Defnyddiwch nodyn ar gyfer newyddion sy'n newid wrth i'r twrnamaint fynd rhagddo.

### Yr hyn y mae'r cyhoedd yn ei weld

- **Mae bloc yn dangos ym mha safle y mae pob chwaraewr**, mewn colofn olaf â'r pennawd #, gyda llinell oddi tani yn dweud sut y gwahanwyd chwaraewyr cyfartal ar gemau a enillwyd.

- **Rhennir Tarian y Taleithiau yn ôl gemau net.** Rhennir timau yn ôl profion, sef y gemau a enillwyd heb y gemau a gollwyd.
