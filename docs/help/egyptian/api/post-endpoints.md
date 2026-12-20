# نقاط وصول POST في الـ API

العناوين دي بتغيّر حاجة. اللي بتقرا بس موجودة في [نقاط وصول GET](get-endpoints.md). كل عنوان هنا تحت `/api/v1` على الموقع، واللي صفحات الموقع نفسها بتغيّره بتغيّره نفس العناوين دي، فالتطبيق مش معاه مجموعة أصغر من اللي معاها الموقع. اللي بيسري على الكل، زي المفاتيح والحصص والأخطاء، موجود في [المساعدة لمطوّري التطبيقات](index.md)؛ ومين يقدر يكتب موجود [تحت](#who-may-write).

البطولة والمسابقة وباقي الحاجات بتتسمّى في العنوان بالجزء من الـ id بتاعها اللي بعد الشرطة المايلة: لـ `tournament/4f2a…` العنوان بيقول `4f2a…`. محتوى الطلب بيسمّي الحاجات التانية بنفس الطريقة، زي ما `player` بيعمل تحت، إلا لو قال إنه الـ id كله.

ابعت محتوى الطلب كـ JSON، مع `Content-Type: application/json`. الحقل اللي اتساب بيبقى زي الحقل الفاضي، وبيتترفض على الأساس ده. اللي بيتبعت وماتذكرش في الصفحة دي بيتتجاهل. الرد بيشيل `Cache-Control: no-store`.

## مين يقدر يكتب {#who-may-write}

الطلب اللي بيغيّر حاجة بيتعمل من مفتاح اتعمل عشان يكتب (شوف [المفاتيح](index.md#keys))، أو من شخص داخل على الموقع. المفتاح يقدر يعمل اللي الحساب اللي اتعمل له يقدر يعمله، ومش أكتر:

- المفتاح اللي اتعمل عشان يقرا بس بيتترفض بـ `ApiKey.ReadOnly`.
- المفتاح اللي اتعمل لبطولة واحدة يقدر يغيّر البطولة دي بس. وبيتترفض لأي بطولة تانية بـ `ApiKey.LimitedToAnotherTournament`، ومايقدرش يعمل بطولة، لأنها مش تابعة لأي واحدة.
- مديرين البطولة يقدروا يغيّروا فيها أي حاجة.
- مسجّلين النتايج في البطولة يقدروا يعملوا اللي بيتعمل في النتايج، ومش أي حاجة تانية: يضيفوا لعبة، يصحّحوها، ينقلوها، يأرشفوها، يرجّعوها، يسحبوها ويلغوا سحبها. أي حاجة تانية في البطولة بتتترفض لهم بـ `Tournament.NotAManager`.
- أي حد تاني بيتترفض بـ `Tournament.NotAManager`، أو بـ `Tournament.NotAManagerOrScorer` في المكان اللي كان مسجّل النتايج هيتقبل فيه.

`GET /api/v1/tournaments/{id}/permissions` بيقول المفتاح له إيه دوره في البطولة (شوف [المفتاح يقدر يعمل إيه](get-endpoints.md#permissions))، عشان التطبيق يقدر يقول ليه الكتابة هتتترفض قبل ما يبعتها.

## الرد بيبقى إيه {#answers}

الطلب اللي بيعمل حاجة بيتردّ عليه بـ `201` ومعاه `id` الحاجة الجديدة، وهو الـ id بتاعها كله، زي ما نقاط وصول GET بتقوله. الطلب اللي بيغيّر حاجة موجودة بيتردّ عليه بـ `204`، من غير حاجة في المحتوى. الطلب المترفوض بيتردّ عليه زي أي خطأ (شوف [الأخطاء](index.md#errors)): بالـ `code` بتاعه، اللي التطبيق بيعتمد عليه، وبالـ `field` اللي كان بيخصّه، لو كان فيه واحد.

إنك تبعت طلب مرتين مش زي ما تبعته مرة: لعبة اتضافت مرتين يعني لعبتين. التطبيق اللي ماتقالوش لو الطلب عدّى لازم يقرا اللي اتغيّر قبل ما يبعته تاني.

## البطولات {#tournaments}

### إنشاء بطولة {#create-tournament}

`POST /api/v1/tournaments`

بياخد `name` و`starts` و`finishes` (مكتوبين زي `2026-10-03T00:00:00Z`) و`format` (كود، شوف [الأشكال](get-endpoints.md#formats)) و`sport` (كود، شوف [الرياضات](get-endpoints.md#sports)) و`country` (كود زي `au`، شوف [البلاد](get-endpoints.md#countries))، ولو عايز `region` (كود من كودات البلد، من نفس القايمة) و`subtitle` و`levelTestsDrawn` و`national` و`international`، وكل واحد من التلاتة الأخيرين `true` أو `false`. بيرد بـ `201` ومعاه `id` و`address`، وهو المكان اللي الموقع بيعرضها فيه.

### تغيير بطولة {#change-tournament}

`PATCH /api/v1/tournaments/{id}`

بياخد نفس الحقول اللي إنشاء البطولة بياخدها، بس اللي هيتغير منها: على عكس باقي الطلبات في الصفحة دي، الحقل اللي اتساب بيفضل زي ما هو، عشان التطبيق مايحتاجش يعرف كل حاجة عن البطولة علشان يغير اسمها. البطولة بتحتفظ بعنوانها لما اسمها يتغير، فممكن تتعمل باسم بيدي العنوان المطلوب وبعدين يتغير اسمها؛ وتغيير السنة اللي بتبدأ فيها أو الرياضة بتاعتها بينقلها. بيرد بـ `200` ومعاه `id` و`address`، وهو المكان اللي الموقع بيعرضها فيه دلوقتي.

لو اتبعت `country` من غير `region` البطولة بتبقى في ولا منطقة من مناطق البلد ده. والتغيير اللي مابيبعتش ولا حقل من الحقول دي بيترفض بـ `UpdateTournament.NothingSent`، عشان التغيير اللي كل حقوله مكتوبة غلط مايترودش عليه كأنه اتعمل.

### أرشفة بطولة أو استرجاعها {#tournament-actions}

`POST /api/v1/tournaments/{id}/archive`

`POST /api/v1/tournaments/{id}/restore`

مابياخدوش محتوى وبيردّوا بـ `204`.

### إضافة ملحوظة مدير {#notes}

`POST /api/v1/tournaments/{id}/notes`

بياخد `title` و`description`. بيرد بـ `201` ومعاه `id` الملحوظة. الوصف ممكن يوصل لـ 750,000 حرف، والطلب ممكن يبقى كبير زي ما ده محتاج.

### تعديل أو مسح ملحوظة مدير {#edit-note}

`POST /api/v1/tournaments/{id}/notes/{note}/edit`

بياخد `title` و`description`، زي إضافة ملحوظة، وبيحطهم مكان اللي كان في الملحوظة. بيرد بـ `204`.

`POST /api/v1/tournaments/{id}/notes/{note}/delete`

مابياخدش محتوى وبيرد بـ `204`.

الـ `note` هو الجزء من الـ id بتاع الملحوظة اللي بعد `manager-note/`، زي ما [الملحوظات المعروضة](get-endpoints.md#notes) بتديه. الملحوظة اللي مش في البطولة بتتترفض بـ `EditManagerNote.NoSuchManagerNote` أو `DeleteManagerNote.NoSuchManagerNote`، واللي اتمسحت قبل كده بـ `ManagerNote.Deleted`.

## الناس اللي ليهم دور في بطولة {#people}

`POST /api/v1/tournaments/{id}/scorers`

`POST /api/v1/tournaments/{id}/managers`

بيخلّوا حد مسجّل نتايج أو مدير. بياخدوا `emailAddress`، عنوان الإيميل بتاع حسابه، وبيردّوا بـ `204`.

`POST /api/v1/tournaments/{id}/scorers/{account}/remove`

`POST /api/v1/tournaments/{id}/managers/{account}/remove`

بيشيلوا مسجّل نتايج أو مدير. مابياخدوش محتوى وبيردّوا بـ `204`. الـ `account` هو الجزء من id الحساب اللي بعد `account/`.

## المسابقات {#competitions}

### إضافة مسابقة {#add-competition}

`POST /api/v1/tournaments/{id}/competitions`

بياخد `kind`، واحد من `block` أو `swiss` أو `knockout` أو `losers-knockout`، و`name`، وبعدين اللي نوعها ليه:

- المجموعة (block) بتاخد `bestOf` و`rounds` (كل واحد بيلعب ضد كل واحد كام مرة)، وممكن تاخد `tieBreak`.
- السويسري بيأخد `bestOf`.
- خروج المغلوب بياخد `places` و`rounds`، قايمة بأحسن كام في كل دور، وممكن ياخد `losers`، قايمة بخروج المغلوب بتاع الخاسرين اللي بتتعمل معاه، كل واحد له `name` و`round`.
- خروج المغلوب بتاع الخاسرين بياخد `from`، المسابقة اللي بياخد الخاسرين بتوعها، و`round` الدور اللي بياخدهم منه.

المجموعة والسويسري وخروج المغلوب ممكن ياخدوا كمان بيتلعبوا وبيتحسبوا إزاي: `handicap` و`drawsAllowed` و`worldRankings` و`advantage`، وكل واحد `true` أو `false`، و`maximumHoops`، رقم، أو `null` لو مفيش حد أقصى. المسابقة اللي بتقول `advantage` بتتترفض بـ `Advantage.NotOffered` طول ما الموقع مش بيقدّم Advantage Golf Croquet. بيرد بـ `201` ومعاه `id` المسابقة.

### إضافة لقاء {#add-test}

`POST /api/v1/tournaments/{id}/tests`

اللقاء هو المباراة بين فريقين في بطولة فرق. بياخد `firstTeam` و`secondTeam`، كل واحد id فريق بعد `team/`، و`starts` و`finishes` و`expectedMatches` و`bestOf` و`group` ونفس القواعد اللي المسابقة ممكن تاخدها. بيرد بـ `201` ومعاه `id` بتاعه، وهو id مسابقة.

### تصحيح لقاء {#correct-test}

`POST /api/v1/tournaments/{id}/tests/{test}/correct`

بياخد كل اللي إضافة اللقاء بتاخده، متقال تاني، مكان اللي كان في اللقاء. الـ `test` هو الجزء من id بتاعه اللي بعد `competition/`. فرق اللقاء ماتتغيّرش أول ما يبقى فيه ألعاب. بيرد بـ `204`.

### تغيير مسابقة {#change-competition}

`POST /api/v1/tournaments/{id}/competitions/{competition}/change`

بياخد اللي إضافة مسابقة من نوعها بتاخده، ومعاه `kind` بتاعها، متقال تاني، مكان اللي كان فيها. ده مابيحوّلش المسابقة لنوع تاني. بيرد بـ `204`.

### تحويل مسابقة لنوع تاني {#change-competition-kind}

`POST /api/v1/tournaments/{id}/competitions/{competition}/kind`

بياخد اللي إضافة مسابقة من النوع الجديد بتاخده، ويحوّلها للنوع ده، وده مايحصلش غير لمسابقة مفيهاش ألعاب. المسابقة اللي بتتبعت بنوعها هي بتترفض بـ `Tournament.CompetitionAlreadyThatKind`، واللي فيها ألعاب بـ `Tournament.CompetitionHasGames`. بيرد بـ `204`.

### نقل مسابقة أو أرشفتها أو استرجاعها {#competition-actions}

`POST /api/v1/tournaments/{id}/competitions/{competition}/up`

`POST /api/v1/tournaments/{id}/competitions/{competition}/down`

`POST /api/v1/tournaments/{id}/competitions/{competition}/move?place=2`

`POST /api/v1/tournaments/{id}/competitions/{competition}/archive`

`POST /api/v1/tournaments/{id}/competitions/{competition}/restore`

بيطلّعوها أو بينزّلوها مكان واحد في قايمة البطولة، أو بيأرشفوها، أو بيرجّعوها. مابياخدوش محتوى وبيردّوا بـ `204`. اللقاء كمان بيتنقل وبيتأرشف وبيترجّع بيهم.

`move` بتحطها في المكان اللي `place` بيقوله، رقم صحيح من 1، والعدّ بيشمل المنافسات الشغالة بترتيب البطولة، من غير المؤرشفة. المكان اللي مش رقم صحيح من 1، أو أرقامه كتير قوي ومينفعش يتقري، بيترفض بـ `Request.Invalid`، والمكان اللي بعد الآخر بـ `Tournament.NoSuchPlace`.

## لاعبين المسابقة {#competition-players}

### تسجيل لاعب {#enter-player}

`POST /api/v1/tournaments/{id}/competitions/{competition}/players`

بيسجّل واحد من لاعبين البطولة في المسابقة. بياخد `player`، الجزء من id لاعب البطولة اللي بعد `tournament-player/`. بيرد بـ `201` ومعاه `id`، وهو id اللاعب في المسابقة مش في البطولة.

الـ bye في خروج المغلوب بيتسجّل لما تبعت `player` على إنه `00000000-0000-0000-0000-000000000000`.

ممكن كمان ياخد `place`، رقم صحيح من 1: اللاعب أو الـ bye بيتحط في المكان ده في ترتيب المسابقة، واللي كان فيه وكل اللي بعده بيتأخروا مكان. من غيره، اللاعب بيروح المكان اللي ترتيبه في البطولة بيحطه فيه، والـ bye بيروح الآخر. المكان اللي مش رقم صحيح من 1 بيترفض بـ `Request.Invalid`، والمكان اللي بعد المكان اللي بعد آخر واحد متسجّل بيترفض بـ `Competition.NoSuchPlace`. عشان تعمل القرعة بالظبط زي ما هي مقصودة، سجّل كل لاعب وكل bye بالترتيب، كل واحد بمكانه.

### نقل لاعب أو سحبه أو رجوعه أو شيله {#competition-player-actions}

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/up`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/down`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/move?place=3`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/withdraw`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/unwithdraw`

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/remove`

بيطلّعوا لاعب أو بينزّلوه مكان واحد، أو بيحطّوه في مكان تاني، أو بيسحبوه، أو بيلغوا سحبه، أو بيشيلوه من المسابقة. الـ `player` هو الجزء من id بتاعه في المسابقة اللي بعد `competition-player/`. مابياخدوش محتوى وبيردّوا بـ `204`.

`move` بتحط اللاعب أو الـ bye في المكان اللي `place` بيقوله، رقم صحيح من 1، والعدّ بيشمل كل لاعب وكل bye بترتيب المسابقة، ومنهم اللاعبين المنسحبين، زي ما [لاعبين المسابقة](get-endpoints.md#competition-players) بتعرضهم. المكان اللي مش رقم صحيح من 1 بيترفض بـ `Request.Invalid`، والمكان اللي بعد الآخر بـ `Competition.NoSuchPlace`.

كل bye في مسابقة له نفس الـ id، فالـ bye بيتميّز بـ `order`، رقم صحيح بيتضاف للعنوان زي `?order=2`. أي حاجة تانية بتتترفض بـ `Request.Invalid`.

### اللي اللاعب بيرحّله {#carry-forward}

`POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/carry-forward`

بياخد السبع أرقام اللي اللاعب ممكن يرحّلها للمسابقة: `matchWins` و`matchLosses` و`gameWins` و`gameLosses` و`hoopsFor` و`hoopsAgainst` و`netSf`، كل واحد زي ما اتكتب، كنص. السبعة بيتقالوا كل مرة، والرقم اللي بيتساب فاضي مابيرحّلش حاجة. كل واحد رقم صحيح من 0، إلا `netSf`، اللي ممكن يبقى تحت 0. الرقم اللي بيكسر قاعدة بيترفض بـ `code` بيبدأ بـ `CarryForward.`، زي `CarryForward.MatchWinsBelowZero` أو `CarryForward.GameWinsNotWhole`. بيرد بـ `204`.

## ألعاب المسابقة {#games}

### إضافة لعبة {#add-game}

`POST /api/v1/tournaments/{id}/competitions/{competition}/games`

بياخد `winner` و`loser`، كل واحد الجزء من id لاعب المسابقة اللي بعد `competition-player/`، والنتايج. لاعبين اللقاء مش بتوعه، فلو لقاء كل واحد هو الـ id كله للاعب في فريق من فرقه، زي `team-player/…`.

النتايج زي ما المسابقة بتحتفظ بيها:

- `winnerScore` و`loserScore`، زي ما اتكتبوا، زي `26` أو `26tp`.
- لمسابقة بتتلعب كـ Advantage Golf Croquet، بداله، `winnerHoops` و`winnerTarget` و`loserHoops` و`loserTarget`: الأطواق اللي عملها كل طرف والأطواق اللي كان بيلعب لحدها. حرف `w` بعد واحد منهم، زي `"3w"`، بيقول إن الطرف ده كسب لما الكسور بتبقى متساوية.

الطلب اللي فيه نوع النتيجة اللي المسابقة مابتحتفظش بيه بيتترفض، بـ `Game.AdvantageScoreTyped` أو `Game.HoopsAndTargetsNotAdvantage`. بيرد بـ `201` ومعاه `id` اللعبة.

### تصحيح لعبة {#correct-game}

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/correct`

بياخد النتايج زي إضافة لعبة، ولو اتغيّروا، `winner` و`loser`. اللاعب اللي مابيتبعتش هو اللي اللعبة معاها أصلًا. الـ `game` هو الجزء من id بتاعها اللي بعد `game/`. بيرد بـ `204`.

### نقل لعبة أو أرشفتها أو استرجاعها أو سحبها {#game-actions}

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/up`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/down`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/archive`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/restore`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/withdraw`

`POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/unwithdraw`

بيطلّعوا نتيجة لقاء أو بينزّلوها مكان واحد، أو بيأرشفوا لعبة أو بيرجّعوها، أو بيسحبوها (اتلعبت ومابتتحسبش) أو بيلغوا سحبها. مابياخدوش محتوى وبيردّوا بـ `204`. دول، واللي فوقهم، هم اللي مسجّل النتايج يقدر يعملهم.

## لاعبين البطولة {#tournament-players}

### إضافة لاعب {#add-tournament-player}

`POST /api/v1/tournaments/{id}/players`

بيضيف لاعب للبطولة. بياخد `name`، وممكن ياخد `representing` و`handicap` و`flag` و`worldRankingName`؛ واللي ما اتبعتش أو فاضي بيفضل من غير ما يتقال. بيرد بـ `201` ومعاه `id` اللاعب، وهو الـ id بتاعه كله زي ما نقاط وصول GET بتقوله. اللاعب من غير اسم، أو باسم لاعب موجود أصلاً، بيترفض. اللاعب بيتسجّل في مسابقة [بالتسجيل](#enter-player) بالجزء من الـ `id` ده اللي بعد `tournament-player/`.

### تصحيح لاعب {#correct-tournament-player}

`POST /api/v1/tournaments/{id}/players/{player}/correct`

بياخد اللي إضافة اللاعب بتاخده، متقال تاني، مكان اللي كان عند اللاعب، وممكن ياخد `worldRankingPlayerId`، id لاعب التصنيف العالمي اللي هو هو. الـ `player` هو الجزء من id بتاعه اللي بعد `tournament-player/`. بيرد بـ `204`.

### نقل لاعب أو أرشفته أو استرجاعه {#tournament-player-actions}

`POST /api/v1/tournaments/{id}/players/{player}/up`

`POST /api/v1/tournaments/{id}/players/{player}/down`

`POST /api/v1/tournaments/{id}/players/{player}/move?place=2`

`POST /api/v1/tournaments/{id}/players/{player}/archive`

`POST /api/v1/tournaments/{id}/players/{player}/restore`

بيطلّعوا واحد من لاعبين البطولة أو بينزّلوه مكان واحد، أو بيأرشفوه أو بيرجّعوه. الـ `player` هو الجزء من id بتاعه اللي بعد `tournament-player/`. مابياخدوش محتوى وبيردّوا بـ `204`.

`move` بتحط اللاعب في المكان اللي `place` بيقوله، رقم صحيح من 1، والعدّ بيشمل اللاعبين الشغالين بترتيب البطولة، من غير المؤرشفين. المكان اللي مش رقم صحيح من 1، أو أرقامه كتير قوي ومينفعش يتقري، بيترفض بـ `Request.Invalid`، والمكان اللي بعد الآخر بـ `Tournament.NoSuchPlace`.

## فرق البطولة {#teams}

### إضافة فريق {#add-team}

`POST /api/v1/tournaments/{id}/teams`

بياخد `name` و`shortName`، وممكن ياخد `flag`. بيرد بـ `201` ومعاه `id` الفريق.

### إضافة لاعب لفريق {#add-team-player}

`POST /api/v1/tournaments/{id}/teams/{team}/players`

بياخد `name`، وممكن ياخد `worldRankingName`. بيرد بـ `201` ومعاه `id` اللاعب.

### تصحيح فريق {#correct-team}

`POST /api/v1/tournaments/{id}/teams/{team}/correct`

بياخد `name` و`shortName`، وممكن ياخد `flag`، مكان اللي كان عند الفريق. الـ `team` هو الجزء من id بتاعه اللي بعد `team/`. بيرد بـ `204`.

### تصحيح لاعب فريق {#correct-team-player}

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/correct`

بياخد `name`، وممكن ياخد `worldRankingName` و`worldRankingPlayerId`، مكان اللي كان عند اللاعب. الـ `player` هو الجزء من id بتاعه اللي بعد `team-player/`. بيرد بـ `204`.

### نقل فريق أو أرشفته أو استرجاعه {#team-actions}

`POST /api/v1/tournaments/{id}/teams/{team}/up`

`POST /api/v1/tournaments/{id}/teams/{team}/down`

`POST /api/v1/tournaments/{id}/teams/{team}/archive`

`POST /api/v1/tournaments/{id}/teams/{team}/restore`

مابياخدوش محتوى وبيردّوا بـ `204`.

### نقل لاعب فريق أو أرشفته أو استرجاعه {#team-player-actions}

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/up`

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/down`

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/archive`

`POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/restore`

الـ `player` هو الجزء من id بتاعه اللي بعد `team-player/`. مابياخدوش محتوى وبيردّوا بـ `204`.
