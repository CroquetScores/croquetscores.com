@postgres
Feature: Correcting a game's score entered wrongly

  A manager or a scorer of the tournament corrects the score of a game entered
  wrongly, whoever entered it, since a score is the tournament's and not the
  scorer's, and the account they are signed in to is who corrected it. The
  tournament, the competition and the game are each named by their ids, and
  the winner's score and the loser's are given as they were typed, as a
  game's are when it is added (`add_game.feature`). The game keeps its place
  among the games, and its players unless others are given, so a game is
  corrected whatever has been played since, even in a knockout whose next
  round it sent its winner to. Its winner and its loser can be given as well,
  each by their id in the competition, as a game added names them, or either
  alone, the other being the game's own, where the game could be archived: one of a knockout's match whose winner has played on
  keeps its players, and giving it others is refused with
  `Competition.WinnerHasPlayedOn`. Correcting a game to the scores and the
  players it has records nothing.

  What corrected scores must be that needs nothing of the tournament is asked
  on the way in, as it is for a game added, each rule saying the field it is
  about: both scores must be given, and each must begin with a digit. Scores
  that break either are refused with `Request.Invalid`. The players are not
  asked for, since a player not given is the game's own.

  The rest is asked of the game once the tournament has said what it needs to,
  and is refused as the game refuses it: a loser's score marked as the
  winner's (`Game.LoserMarked`); a winner's score that is fewer than the
  loser's, or equal to it with no mark where drawn games are not allowed
  (`Game.WinnerNotAhead`); scores that would make a game won into a drawn one
  or a drawn one into a game won (`Game.ResultChanged`); and a game that is
  archived, which is restored first and corrected then (`Game.Archived`). A
  game the competition does not have is refused with
  `Competition.NoSuchGame`.

  It is asked of the tournament first, as adding a game is: only a manager or
  a scorer can, since putting right a score entered wrongly is part of
  entering scores, anybody else being refused with
  `Tournament.NotAManagerOrScorer`; an archived tournament is refused with
  `Tournament.Archived`, a competition the tournament does not have with
  `Tournament.NoSuchCompetition` and an archived one with
  `Tournament.CompetitionArchived`; a tournament there is not as
  `CorrectGame.NoSuchTournament`; an id written as no id could be with
  `Id.Malformed`; and a forgotten account with `Account.Forgotten`. The scores
  are asked of before the game and its players are read.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A"
    And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"

  Rule: A score corrected is kept corrected

    Scenario: The game has its corrected score
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" 26 to 10

    Scenario: The game no longer has the score it was entered with
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then the competition "Block A" does not have the game of "Sam Someone" beating "Alex Another" 26 to 17

    Scenario: A score is corrected to one won on equal points
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 17w to 17
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" 17w to 17

    Scenario: A scorer of the tournament corrects a score
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" 26 to 10

    Scenario: Correcting a score another entered is recorded as done by whoever asked
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then the last thing the competition "Block A" recorded was caused by the account for "scorer@example.com"

    Scenario: A correction is recorded at the moment it was asked for
      Given the moment "2026-09-27T09:30:00Z"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then the last thing the competition "Block A" recorded happened at "2026-09-27T09:30:00.000Z"

    Scenario: Correcting a score to the score it has records nothing
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 17
      Then nothing more is recorded of the competition "Block A"

    Scenario: A score of a knockout's match whose winner has played on is corrected
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Final Stage"
      And "organiser@example.com" has added the game of "Chris Third" beating "Pat Fourth" 26 to 20 in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Chris Third" 26 to 3 in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Final Stage" to 26 to 10
      Then the competition "Final Stage" has the game of "Sam Someone" beating "Alex Another" 26 to 10

  Rule: A score that could be archived can be corrected to other players

    Scenario: A score corrected to another winner has them
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to the game of "Chris Third" beating "Alex Another" 26 to 17
      Then the competition "Block A" has the game of "Chris Third" beating "Alex Another" 26 to 17

    Scenario: A score corrected to its players the other way round has them so
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to the game of "Alex Another" beating "Sam Someone" 26 to 17
      Then the competition "Block A" has the game of "Alex Another" beating "Sam Someone" 26 to 17

    Scenario: A score corrected to the players it has and other scores is kept with them
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to the game of "Sam Someone" beating "Alex Another" 26 to 10
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" 26 to 10

    Scenario: A score corrected to another winner alone keeps its loser
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A"
      And the game is to leave out its loser
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to the game of "Chris Third" beating "Alex Another" 26 to 17
      Then the competition "Block A" has the game of "Chris Third" beating "Alex Another" 26 to 17

    Scenario: A score corrected to another loser alone keeps its winner
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A"
      And the game is to leave out its winner
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to the game of "Sam Someone" beating "Chris Third" 26 to 17
      Then the competition "Block A" has the game of "Sam Someone" beating "Chris Third" 26 to 17

    Scenario: A player written as no id could be is refused
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to one won by the player written as "competition-player/nothing" 26 to 17
      Then it is refused with "Id.Malformed"

    Scenario: A score of a knockout's match whose winner has played on is not corrected to other players
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Final Stage"
      And "organiser@example.com" has added the game of "Chris Third" beating "Pat Fourth" 26 to 20 in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Chris Third" 26 to 3 in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Final Stage" to the game of "Alex Another" beating "Sam Someone" 26 to 17
      Then it is refused with "Competition.WinnerHasPlayedOn"

  Rule: A match corrected to another winner has another loser in the losers knockout

    Background:
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage"
      And the losers knockout is to take the losers of "Final Stage"
      And "organiser@example.com" has added the losers knockout "Plate"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Final Stage"

    Scenario: The loser put there is taken out
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Final Stage" to the game of "Alex Another" beating "Sam Someone" 26 to 17
      Then the competition "Plate" does not have the player "Alex Another"

    Scenario: The new loser is put there
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Final Stage" to the game of "Alex Another" beating "Sam Someone" 26 to 17
      Then the competition "Plate" has the player "Sam Someone"

    Scenario: A score corrected and no more is not a change
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Final Stage" to the game of "Sam Someone" beating "Alex Another" 26 to 12
      Then the competition "Plate" has the player "Alex Another"

  Rule: What corrected scores must be that needs nothing of the tournament is asked on the way in

    Scenario Outline: Corrected scores without one of them are refused for it
      Given the game is to leave out its <part>
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"
      And that rule is about the <part>

      Examples:
        | part           | code                    |
        | winner's score | Game.WinnerScoreMissing |
        | loser's score  | Game.LoserScoreMissing  |

    Scenario Outline: A corrected score that does not begin with a digit is refused
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to <winner score> to <loser score>
      Then it is refused with "Request.Invalid"
      And the first rule broken is "Score.NoPoints"

      Examples:
        | winner score | loser score |
        | w            | 10          |
        | 26           | tp          |

    Scenario: Corrected scores refused on the way in are not kept
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to w to 10
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" 26 to 17

  Rule: What the game and the competition refuse is theirs to refuse

    Scenario Outline: Corrected scores the game refuses are refused as the game refuses them
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to <winner score> to <loser score>
      Then it is refused with "<code>"

      Examples:
        | winner score | loser score | code                |
        | 10           | 26          | Game.WinnerNotAhead |
        | 17           | 17          | Game.WinnerNotAhead |
        | 26           | 17w         | Game.LoserMarked    |

    Scenario: Corrected scores the game refuses are not kept
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 10 to 26
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" 26 to 17

    Scenario: Corrected scores that would draw a game won are refused where drawn results are allowed
      Given the competition is to allow drawn results
      And "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block B"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block B" to 17 to 17
      Then it is refused with "Game.ResultChanged"

    Scenario: An archived score is refused
      Given "organiser@example.com" has archived the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Game.Archived"

    Scenario: A score the competition does not have is refused as the competition refuses it
      When the reader signed in to the account for "organiser@example.com" corrects a game "Block A" does not have to 26 to 10
      Then it is refused with "Competition.NoSuchGame"

    Scenario: A game written as no id could be is refused
      When the reader signed in to the account for "organiser@example.com" corrects the game written as "game/nothing" in "Block A" to 26 to 10
      Then it is refused with "Id.Malformed"

  Rule: Only a competition there is, and one not archived, in a tournament there is and not archived, has a score corrected

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: A competition written as no id could be is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Id.Malformed"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A (1)" to 26 to 10
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Tournament.Archived"

    Scenario: An archived tournament is refused before the competition is looked for
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "CorrectGame.NoSuchTournament"

    Scenario: A tournament written as no id could be is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Id.Malformed"

  Rule: Only a manager or a scorer of the tournament can ask for this

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: A reader with no part in the tournament is refused before the tournament is asked whether it is archived
      Given "someone@example.com" has an account, confirmed
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "someone@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: An account written as no id could be is refused
      When the reader signed in to the account written as "account/nothing" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account corrects nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Account.Forgotten"

  Rule: A game in an Advantage competition is corrected from hoops and targets

    A game entered wrongly is corrected as it was entered: from the hoops and
    targets, which are kept as the scoring fractions they make
    (`add_game.feature`), keeping its result. Whether the competition is
    Advantage says which a request must be, as it does when a game is added.

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      And "organiser@example.com" has added the Advantage game of "Sam Someone" beating "Alex Another" 5 of 6 to 5 of 8 in "Block A"

    Scenario: The game has its corrected fractions
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to 6 of 6 to 5 of 8
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" kept as "100% (6/6)" to "63% (5/8)"

    Scenario: The game no longer has the fractions it was entered with
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to 6 of 6 to 5 of 8
      Then the competition "Block A" does not have the game of "Sam Someone" beating "Alex Another" kept as "83% (5/6)" to "63% (5/8)"

    Scenario Outline: Corrected hoops and targets that cannot make a fraction are refused as a scoring fraction refuses them
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to <winner hoops> of <winner target> to 5 of 8
      Then it is refused with "<code>"

      Examples:
        | winner hoops | winner target | code                             |
        | 7            | 6             | ScoringFraction.HoopsAboveTarget |
        | 3            | 0             | ScoringFraction.TargetTooSmall   |

    Scenario Outline: Corrected hoops and targets without one of them are refused for it
      Given the game is to leave out its <part>
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to 6 of 6 to 5 of 8
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"
      And that rule is about the <part>

      Examples:
        | part            | code                     |
        | winner's hoops  | Game.WinnerHoopsMissing  |
        | winner's target | Game.WinnerTargetMissing |
        | loser's hoops   | Game.LoserHoopsMissing   |
        | loser's target  | Game.LoserTargetMissing  |

    Scenario: A winner who is no longer ahead is refused as the game refuses it
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to 3 of 6 to 4 of 8
      Then it is refused with "Game.WinnerNotAhead"

    Scenario: A score typed as points is refused
      When the reader signed in to the account for "organiser@example.com" corrects the game of "Sam Someone" beating "Alex Another" in "Block A" to 26 to 10
      Then it is refused with "Game.AdvantageScoreTyped"

    Scenario: A refused correction is not kept
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to 7 of 6 to 5 of 8
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" kept as "83% (5/6)" to "63% (5/8)"

    Scenario: Scores typed as points are refused before the game is read
      When the reader signed in to the account for "organiser@example.com" corrects the game written as "game/nothing" in "Block A" to 26 to 10
      Then it is refused with "Game.AdvantageScoreTyped"

  Rule: A game in a competition that is not Advantage is corrected from points as it always was

    Scenario: Hoops and targets are refused
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to 6 of 6 to 5 of 8
      Then it is refused with "Game.HoopsAndTargetsNotAdvantage"

  Rule: A game in an Advantage competition is corrected to a winner declared by a w

    As when a game is added (`add_game.feature`): a "w" after the winner's
    hoops or its target is the winner's mark, and can only be used on equal
    fractions. A correction that would make a won game a drawn one, or the
    reverse, is refused as ever (`Game.ResultChanged`).

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      And "organiser@example.com" has added the Advantage game of "Sam Someone" beating "Alex Another" 5 of 6 to 5 of 8 in "Block A"

    Scenario Outline: A game is corrected to equal fractions with the winner declared
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to <winner> to 4 of 8
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" kept as "50% (3/6) w" to "50% (4/8)"

      Examples:
        | winner  |
        | 3w of 6 |
        | 3 of 6w |

    Scenario: A game corrected to equal fractions with no w is refused
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to 3 of 6 to 4 of 8
      Then it is refused with "Game.WinnerNotAhead"

    Scenario: A winner who is ahead is refused for a w
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to 5w of 6 to 5 of 8
      Then it is refused with "Game.WinnerMarkedNotLevel"

    Scenario: A loser marked is refused
      When the reader signed in to the account for "organiser@example.com" corrects the Advantage game of "Sam Someone" beating "Alex Another" in "Block A" to 5 of 6 to 4w of 8
      Then it is refused with "Game.LoserMarked"
