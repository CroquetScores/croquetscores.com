@postgres
Feature: Adding a knockout that takes the losers of another knockout's round

  A manager of the tournament adds a knockout that takes the losers of a round
  of another of its knockouts, naming the tournament, the knockout and the
  round. It is added as a block is (`add_block.feature`), and the account the
  reader is signed in to is who added it. It is given a new id, and the answer
  is that id. Only the tournament's managers can: anybody else, a scorer among
  them, is refused with `Tournament.NotAManager`.

  Its name and the knockout's id are asked on the way in, and a request that
  breaks a rule is refused with `Request.Invalid` and the first rule it
  breaks. Which rounds the knockout has, whether it is a knockout at all, and
  what the tournament asks of a competition, are the tournament's
  (`domain/tournaments/tournament/add_losers_knockout/add_losers_knockout.feature`):
  the new knockout has a place for each match of the round, and is played and
  counted as the knockout is.

  Matches of that round may be decided already. Their losers are put into the
  new knockout as it is added, each in the place of the match they lost,
  rather than only when the next game is, so that adding it late loses
  nobody. A match with nobody to lose it, as one against a bye, puts a bye in
  its place. A match not yet decided leaves its place empty. Every knockout
  already taking the losers of the same knockout is brought into step with it
  at the same time, as it is whenever one of the knockout's games changes.
  Carrying what changes in a losers knockout on to those that take its own
  losers turns on games played in it, so it is specified with adding a game.

  The tournament is named by its id: one there is not is refused as
  `AddLosersKnockout.NoSuchTournament`, and one written as no id could be with
  the id's own code. A forgotten account adds nothing, and is refused with
  `Account.Forgotten`.

  The losers knockout takes the losers of the first round unless the scenario
  says otherwise. Adding players, entering them and their games are not yet
  operations of their own, so the scenarios make them as the tournament's
  manager would. They run against Postgres, with the application's event store
  and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And the tournament has the player "Sam Someone"
    And the tournament has the player "Alex Another"
    And the tournament has the player "Chris Third"
    And the tournament has the player "Pat Fourth"
    And "organiser@example.com" has added the knockout "Main Event"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition
    And the losers knockout is to take the losers of "Main Event"

  Rule: A losers knockout is added and kept

    Background:
      Given "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition

    Scenario: The knockout is one of the tournament's competitions
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the tournament's competition "Plate" is a knockout

    Scenario: The knockout takes the losers of the round it was added for
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the tournament's competition "Plate" takes the losers of the first round of "Main Event"

    Scenario: The knockout has a place for each match of the round
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the tournament's competition "Plate" has a draw of 2 places

    Scenario: The answer is the knockout's id
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then it is answered with the id of the tournament's competition "Plate"

    Scenario: The knockout is given its slug by the tournament
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the tournament's competition "Plate" has the slug "plate"

    Scenario: Adding the knockout is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Adding the knockout is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Adding the knockout is the one thing recorded of the tournament
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then one thing more is recorded of the tournament

  Rule: Losers already out of the round are put in as the knockout is added

    Scenario: The loser of a decided match is in the new knockout
      Given "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the competition "Plate" has "Alex Another" in its first place

    Scenario: The winner of a decided match is not
      Given "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the competition "Plate" has "Alex Another" in its first place
      And the competition "Plate" does not have "Sam Someone"

    Scenario: The loser of a match is put in the place of the match they lost
      Given "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And "Chris Third" has beaten "Pat Fourth" in the competition
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the competition "Plate" has "Pat Fourth" in its second place

    Scenario: The loser of every decided match is put in
      Given "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      And "Chris Third" has beaten "Pat Fourth" in the competition
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the competition "Plate" has "Alex Another" in its first place
      And the competition "Plate" has "Pat Fourth" in its second place

    Scenario: The place of a match not yet decided is left empty
      Given "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And "Chris Third" has beaten "Pat Fourth" in the competition
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the competition "Plate" has "Pat Fourth" in its second place
      And the competition "Plate" has nobody in its first place

    Scenario: The losers of a later round are put in
      Given the knockout is to have a draw of 8 places
      And "organiser@example.com" has added the knockout "Cup"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And a bye is entered in the competition
      And a bye is entered in the competition
      And a bye is entered in the competition
      And a bye is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      And "Chris Third" has beaten "Pat Fourth" in the competition
      And "Sam Someone" has beaten "Chris Third" in the competition
      And the losers knockout is to take the losers of "Cup"
      And the losers knockout is to take the losers of the second round
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the competition "Plate" has "Chris Third" in its first place

    Scenario: A losers knockout already taking the round's losers is brought into step
      Given "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      And "organiser@example.com" has added the losers knockout "Plate"
      And the last game is archived
      And the losers knockout is to take the losers of "Main Event"
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Bowl"
      Then the competition "Plate" has nobody in its first place

    Scenario: A match against a bye puts a bye in its place
      Given "Chris Third" is entered in the competition
      And a bye is entered in the competition
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the competition "Plate" has a bye in its second place

  Rule: The name and the knockout must break none of their own rules

    Scenario: A name that breaks a rule is refused for it
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "???"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CompetitionName.NoLetterOrDigit"

    Scenario: The rule a name breaks is about the competition's name
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "???"
      Then the first rule broken is "CompetitionName.NoLetterOrDigit"
      And that rule is about the competition's name

    Scenario: A knockout written as no competition's id is refused for it
      Given the losers knockout is to take the losers of the competition written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "Id.Malformed"

    Scenario: The rule a knockout's id breaks is about the knockout it takes losers from
      Given the losers knockout is to take the losers of the competition written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then the first rule broken is "Id.Malformed"
      And that rule is about the knockout losers are taken from

    Scenario: A losers knockout that breaks a rule is not added
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "???"
      Then nothing more is recorded of the tournament

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: The final has no losers to send on
      Given the losers knockout is to take the losers of the second round
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then it is refused with "Tournament.NoSuchRound"

    Scenario: A name another competition has is refused
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "main event"
      Then it is refused with "Tournament.CompetitionNameTaken"

    Scenario: Taking the losers of a block is refused
      Given "organiser@example.com" has added the block "Block A"
      And the losers knockout is to take the losers of "Block A"
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then it is refused with "Tournament.NotAKnockout"

    Scenario: Taking the losers of a competition the tournament does not have is refused
      Given the losers knockout is to take the losers of a competition the tournament does not have
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: Taking the losers of an archived knockout is refused
      Given the competition is archived
      And the losers knockout is to take the losers of the competition looked at
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: Adding a losers knockout to an archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then it is refused with "Tournament.Archived"

    Scenario: A losers knockout refused is not added
      Given the losers knockout is to take the losers of the second round
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then nothing more is recorded of the tournament

  Rule: Only a tournament there is, named by its id, can have a losers knockout added

    Scenario: Adding a losers knockout to a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then it is refused with "AddLosersKnockout.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the losers knockout "Plate"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" adds the losers knockout "Plate"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" adds the losers knockout "Plate"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" adds the losers knockout "Plate"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account adds nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account adds the losers knockout "Plate"
      Then it is refused with "Account.Forgotten"
