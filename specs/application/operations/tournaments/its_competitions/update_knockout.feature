@postgres
Feature: Changing what a tournament's knockout is

  A knockout is corrected as a block is (`update_block.feature`): by a manager
  of the tournament, and the account the reader is signed in to is who
  corrected it. Only the tournament's managers can: anybody else, a scorer
  among them, is refused with `Tournament.NotAManager`.

  An update says the knockout's name and the shape of its draw again, each
  asked its own rules on the way in
  (`domain/tournaments/value_objects/knockout_draw.feature`), and a request
  that breaks one is refused with `Request.Invalid` and the first rule it
  breaks. The knockout keeps its slug and its order, and an update that
  changes nothing records nothing. An update may say how it is played and
  counted, as a block's may.

  What has been played in the knockout bounds what its draw can be changed to
  (`domain/tournaments/tournament/update_knockout/update_knockout.feature`),
  and the tournament does not know what has been played, so the application
  asks its games (`games.feature`). A knockout's places are fixed once it has
  a game in use, since changing them moves a player who has played. What a
  round is the best of moves nobody, but a round with a decided match is not
  made a shorter best-of, and no round is changed once a game has been played
  in a later one: the players of a later round are whoever won the matches
  before it. An archived game counts for nothing, so a knockout whose only
  game is archived can have its draw changed.

  The tournament and the knockout are named by their ids. A tournament there
  is not is refused as `UpdateKnockout.NoSuchTournament`, a competition it does
  not have with `Tournament.NoSuchCompetition`, one that is not a knockout with
  `Tournament.NotAKnockout`, and an id written as no id could be with the id's
  own code. A forgotten account changes nothing, and is refused with
  `Account.Forgotten`.

  This says again only enough of what updating a block says to show that it
  holds for a knockout. The knockout has a draw of 4 places, each round the
  best of 1. An update says it again as it is, but for what the scenario says
  it changes: a draw given other places has each round the best of 1 unless
  the scenario says otherwise. Adding players, entering them and their games
  are not yet operations of their own, so the scenarios make them as the
  tournament's manager would. They run against Postgres, with the
  application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the knockout "Main Event"

  Rule: A sound update is kept

    Scenario: The knockout is called what it was updated to
      Given the update calls the competition "Main Draw"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Draw" is a knockout

    Scenario: The knockout keeps its slug
      Given the update calls the competition "Main Draw"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Draw" has the slug "main-event"

    Scenario: The knockout keeps its place among the tournament's competitions
      Given "organiser@example.com" has added the block "Block B"
      And the update calls the competition "Main Draw"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's last competition is "Block B"

    Scenario: The knockout has the places it was updated to
      Given the update gives the knockout a draw of 8 places
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" has a draw of 8 places

    Scenario: A round is the best of what it was updated to
      Given the update gives the knockout a draw of 8 places
      And the update makes its third round the best of 3
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" has its third round the best of 3

    Scenario: Updating the knockout is recorded as done by whoever asked
      Given the update calls the competition "Main Draw"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Updating the knockout is recorded as happening when it was asked for
      Given the update calls the competition "Main Draw"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Updating the knockout is the one thing recorded
      Given the update calls the competition "Main Draw"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then one thing more is recorded of the tournament

    Scenario: An update that changes nothing records nothing
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then nothing more is recorded of the tournament

    Scenario: A knockout updated to be played under handicap is
      Given the update says the competition is played under handicap
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" is played under handicap

    Scenario: An update that says no rules leaves the knockout played as it was
      Given the update says the competition is played under handicap
      And "organiser@example.com" has updated the knockout "Main Event"
      And the update calls the competition "Main Draw"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Draw" is played under handicap

  Rule: The name and the draw must break none of their own rules

    Scenario: A draw that breaks a rule is refused for it
      Given the update makes its second round the best of 2
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "KnockoutDraw.EvenBestOf"

    Scenario: The rule a draw breaks is about the draw
      Given the update makes its second round the best of 2
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the first rule broken is "KnockoutDraw.EvenBestOf"
      And that rule is about the draw

    Scenario: A name that breaks a rule is refused for it
      Given the update calls the competition "???"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CompetitionName.NoLetterOrDigit"

    Scenario: An update that breaks a rule changes nothing
      Given the update makes its second round the best of 2
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then nothing more is recorded of the tournament

  Rule: The places of a knockout with a game in use are not changed

    Background:
      Given the tournament has the player "Sam Someone"
      And the tournament has the player "Alex Another"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And a bye is entered in the competition
      And a bye is entered in the competition

    Scenario: A change to the places of a knockout with a game is refused as the tournament refuses it
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the update gives the knockout a draw of 8 places
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.KnockoutPlayerHasGames"

    Scenario: A change to the places of a knockout whose only game is archived is kept
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      And the update gives the knockout a draw of 8 places
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" has a draw of 8 places

    Scenario: A change to the places of a knockout with no games is kept
      Given the update gives the knockout a draw of 8 places
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" has a draw of 8 places

    Scenario: The final of a knockout with a game is made the best of 3
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the update makes its second round the best of 3
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" has its second round the best of 3

  Rule: A round with a decided match is not made a shorter best-of

    Background:
      Given the tournament has the player "Sam Someone"
      And the tournament has the player "Alex Another"
      And the tournament has the player "Robin Rival"
      And the tournament has the player "Taylor Third"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Robin Rival" is entered in the competition
      And "Taylor Third" is entered in the competition

    Scenario: A round with a decided match is made a longer best-of
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the update makes its first round the best of 3
      And the update makes its second round the best of 3
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" has its first round the best of 3

    Scenario: A round with a decided match is refused a shorter best-of
      Given the update makes its first round the best of 3
      And the update makes its second round the best of 3
      And "organiser@example.com" has updated the knockout "Main Event"
      And "Sam Someone" has beaten "Alex Another" in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      And the update makes its first round the best of 1
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.KnockoutRoundHasDecidedMatch"

    Scenario: A round with a decided match is refused a shorter best-of, though the final has been played
      Given the update makes its first round the best of 3
      And the update makes its second round the best of 3
      And "organiser@example.com" has updated the knockout "Main Event"
      And "Sam Someone" has beaten "Alex Another" in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      And "Robin Rival" has beaten "Taylor Third" in the competition
      And "Robin Rival" has beaten "Taylor Third" in the competition
      And "Sam Someone" has beaten "Robin Rival" in the competition
      And the update makes its first round the best of 1
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.KnockoutRoundHasDecidedMatch"

    Scenario: A round whose match is not yet decided is made a shorter best-of
      Given the update makes its first round the best of 3
      And "organiser@example.com" has updated the knockout "Main Event"
      And "Sam Someone" has beaten "Alex Another" in the competition
      And the update makes its first round the best of 1
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" has its first round the best of 1

  Rule: A round's best-of is not changed once a game has been played in a later round

    The players in a later round are whoever won the matches before it.
    Changing what an earlier round is the best of could undo one of those wins,
    and leave the games played after it between players who no longer got there.

    Background:
      Given the tournament has the player "Sam Someone"
      And the tournament has the player "Alex Another"
      And the tournament has the player "Robin Rival"
      And the tournament has the player "Taylor Third"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Robin Rival" is entered in the competition
      And "Taylor Third" is entered in the competition
      And the update makes its second round the best of 3
      And "organiser@example.com" has updated the knockout "Main Event"
      And "Sam Someone" has beaten "Alex Another" in the competition
      And "Robin Rival" has beaten "Taylor Third" in the competition

    Scenario: A round is refused a different best-of when a game has been played in the final
      Given "Sam Someone" has beaten "Robin Rival" in the competition
      And the update makes its first round the best of 3
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.KnockoutLaterRoundHasGames"

    Scenario: A round is made a different best-of while no game has been played in the final
      Given the update makes its first round the best of 3
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" has its first round the best of 3

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: Updating a block as a knockout is refused as the tournament refuses it
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Block A"
      Then it is refused with "Tournament.NotAKnockout"

    Scenario: A name another competition has is refused as the tournament refuses it
      Given "organiser@example.com" has added the block "Block A"
      And the update calls the competition "block a"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.CompetitionNameTaken"

    Scenario: A change to the places of a knockout whose losers are played on is refused as the tournament refuses it
      Given the knockout is to have its first round's losers played on in "Plate"
      And "organiser@example.com" has added the knockout "Cup"
      And the update gives the knockout a draw of 8 places
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Cup"
      Then it is refused with "Tournament.KnockoutHasLosersKnockouts"

    Scenario: A change to the places of a losers knockout is refused as the tournament refuses it
      Given the knockout is to have its first round's losers played on in "Plate"
      And "organiser@example.com" has added the knockout "Cup"
      And the update gives the knockout a draw of 4 places
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Plate"
      Then it is refused with "Tournament.LosersKnockoutPlacesFixed"

    Scenario: Updating an archived knockout is refused as the tournament refuses it
      Given the competition is archived
      And the competition asked about is the one looked at
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: Updating a knockout of an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.Archived"

    Scenario: Updating a competition the tournament does not have is refused as the tournament refuses it
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An update refused changes nothing
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the update gives the knockout a draw of 8 places
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" has a draw of 4 places

  Rule: Only a tournament there is, and a competition written as one, can be asked about

    Scenario: Updating a knockout in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "UpdateKnockout.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Id.Malformed"

    Scenario: A competition written as no competition's id is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" updates the knockout "Main Event"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account changes nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account updates the knockout "Main Event"
      Then it is refused with "Account.Forgotten"

  Rule: A knockout with any game kept is not switched to or from Advantage

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And "organiser@example.com" has added the knockout "Main Event"
      And the tournament has the player "Sam Someone"
      And the tournament has the player "Alex Another"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And a bye is entered in the competition
      And a bye is entered in the competition

    Scenario: A knockout with a game is not switched to Advantage
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then it is refused with "Tournament.AdvantageHasGames"

    Scenario: A knockout with no game is switched to Advantage
      Given the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Event" is Advantage

    Scenario: A knockout with a game is updated where the update says no rules
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the update calls the competition "Main Draw"
      When the reader signed in to the account for "organiser@example.com" updates the knockout "Main Event"
      Then the tournament's competition "Main Draw" is a knockout
