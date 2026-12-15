@postgres
Feature: Making one of a tournament's competitions another kind

  A block, a knockout or a Swiss added as the wrong kind can be made either of
  the other two by a manager of the tournament, and the account the reader is
  signed in to is who changed it. Only the tournament's managers can: anybody
  else, a scorer among them, is refused with `Tournament.NotAManager`. What
  the tournament asks of a change of kind is the tournament's to refuse
  (`domain/tournaments/tournament/change_competition_kind/change_competition_kind.feature`).

  A change of kind says the competition's name, its new shape and how it is
  played and counted, as adding one of that kind says them, each asked its own
  rules on the way in, and a request that breaks one is refused with
  `Request.Invalid` and the first rule it breaks.

  A competition with any game kept, archived and withdrawn ones included,
  keeps its kind, which the application asks its games, as it does for
  switching to or from Advantage.

  A bye is nobody, and a block or a Swiss has no draw to put one in, so a
  knockout made a block or a Swiss has its byes taken out in the same request,
  and keeps its players in their order. Its players carry forward what they
  carried before, which a block or a Swiss counts again.

  The tournament and the competition are named by their ids. A tournament
  there is not is refused as `ChangeCompetitionKind.NoSuchTournament`. A
  forgotten account changes nothing, and is refused with `Account.Forgotten`.

  Adding players, entering them and their games are made as the tournament's
  manager would. The scenarios run against Postgres, with the application's
  event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A competition with no game kept is made another kind

    Scenario: A block made a knockout is a knockout
      Given "organiser@example.com" has added the block "Block A"
      And the update makes the competition a knockout
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then the tournament's competition "Block A" is a knockout

    Scenario: A block made a knockout has the draw it was given
      Given "organiser@example.com" has added the block "Block A"
      And the update makes the competition a knockout
      And the update gives the knockout a draw of 8 places
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then the tournament's competition "Block A" has a draw of 8 places

    Scenario: A knockout made a Swiss is a Swiss
      Given "organiser@example.com" has added the knockout "Final Stage"
      And the update makes the competition a Swiss
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Final Stage"
      Then the tournament's competition "Final Stage" is a Swiss

    Scenario: A competition made another kind keeps its slug
      Given "organiser@example.com" has added the block "Block A"
      And the update makes the competition a Swiss
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then the tournament's competition "Block A" has the slug "block-a"

    Scenario: A change of kind is recorded as done by whoever asked
      Given "organiser@example.com" has added the block "Block A"
      And the update makes the competition a Swiss
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: A change of kind is the one thing recorded of the tournament
      Given "organiser@example.com" has added the block "Block A"
      And the update makes the competition a Swiss
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then one thing more is recorded of the tournament

  Rule: A knockout made a block or a Swiss loses its byes

    Scenario: A knockout's byes are taken out when it is made a block
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And the update makes the competition a block
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Final Stage"
      Then the competition "Final Stage" has 0 byes

    Scenario: A knockout's players stay when it is made a block
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And the update makes the competition a block
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Final Stage"
      Then the competition "Final Stage" has the player "Sam Someone"

    Scenario: A knockout's byes are taken out when it is made a Swiss
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And the update makes the competition a Swiss
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Final Stage"
      Then the competition "Final Stage" has 0 byes

    Scenario: A knockout's byes stay when its change of kind is refused
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And the update calls the competition "Block A"
      And the update makes the competition a block
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Final Stage"
      Then the competition "Final Stage" has 1 bye

  Rule: A competition with any score kept keeps its kind

    Background:
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      And "Sam Someone" has beaten "Alex Another" in the competition

    Scenario: A block with a score is not made a knockout
      Given the update makes the competition a knockout
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then it is refused with "Tournament.CompetitionHasGames"

    Scenario: A block whose only score is archived is not made a knockout
      Given the score of "Sam Someone" beating "Alex Another" has been archived
      And the update makes the competition a knockout
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then it is refused with "Tournament.CompetitionHasGames"

    Scenario: A block refused for having a score is still a block
      Given the update makes the competition a knockout
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then the tournament's competition "Block A" is a block

  Rule: Each value must break none of its own rules

    Scenario: A best-of that could not be one is refused for it
      Given "organiser@example.com" has added the block "Block A"
      And the update makes the competition a Swiss
      And the update makes the competition the best of 0
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "BestOf.TooSmall"

    Scenario: A change of kind that breaks a rule changes nothing
      Given "organiser@example.com" has added the block "Block A"
      And the update makes the competition a Swiss
      And the update makes the competition the best of 0
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then nothing more is recorded of the tournament

  Rule: Only a tournament there is can be asked about

    Scenario: A change of kind in a tournament there is not is refused
      Given "organiser@example.com" has added the block "Block A"
      And the tournament asked about is one there is not
      And the update makes the competition a Swiss
      When the reader signed in to the account for "organiser@example.com" changes the kind of "Block A"
      Then it is refused with "ChangeCompetitionKind.NoSuchTournament"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A scorer of the tournament is refused
      Given "organiser@example.com" has added the block "Block A"
      And "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      And the update makes the competition a Swiss
      When the reader signed in to the account for "scorer@example.com" changes the kind of "Block A"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account changes nothing

    Scenario: A forgotten account is refused
      Given "organiser@example.com" has added the block "Block A"
      And the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      And the update makes the competition a Swiss
      When the reader signed in to that account changes the kind of "Block A"
      Then it is refused with "Account.Forgotten"
