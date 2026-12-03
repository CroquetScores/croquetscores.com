@postgres
Feature: Adding a Swiss to a tournament

  A Swiss is added as a block is (`add_block.feature`): by a manager of the
  tournament, and the account the reader is signed in to is who added it. It
  is given a new id, and the answer is that id. Only the tournament's
  managers can: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`.

  A Swiss is added with a name and what each of its matches is the best of,
  each asked its own rules on the way in, and a request that breaks one is
  refused with `Request.Invalid` and the first rule it breaks. It has no
  rounds and no tie break of its own to say. How it is played and counted may
  be said as a block's is. What the tournament asks of a competition, a name
  no other has, a slug and an order, is the tournament's
  (`domain/tournaments/tournament/add_swiss/add_swiss.feature`).

  The tournament is named by its id: one there is not is refused as
  `AddSwiss.NoSuchTournament`, and one written as no id could be with the
  id's own code. A forgotten account adds nothing, and is refused with
  `Account.Forgotten`.

  This says again only enough of what adding a block says to show that it
  holds for a Swiss. The Swiss is the best of 1, unless the scenario says
  otherwise. The scenarios run against Postgres, with the application's event
  store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A sound Swiss is added and kept

    Scenario: The Swiss is one of the tournament's competitions
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the tournament's competition "Swiss" is a Swiss

    Scenario: The Swiss is the best of what it was added as
      Given the Swiss is to be the best of 3
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the tournament's competition "Swiss" is the best of 3

    Scenario: The answer is the Swiss's id
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then it is answered with the id of the tournament's competition "Swiss"

    Scenario: The Swiss is given its slug by the tournament
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss Open"
      Then the tournament's competition "Swiss Open" has the slug "swiss-open"

    Scenario: A Swiss added comes after the tournament's other competitions
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the tournament's last competition is "Swiss"

    Scenario: Adding the Swiss is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Adding the Swiss is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Adding the Swiss is the one thing recorded
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then one thing more is recorded of the tournament

  Rule: How the Swiss is played and counted is kept

    Scenario: A Swiss asked to be played under handicap is
      Given the competition is to be played under handicap
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the tournament's competition "Swiss" is played under handicap

    Scenario: A Swiss asked nothing counts towards the world rankings
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the tournament's competition "Swiss" counts towards the world rankings

    Scenario: A Swiss played under handicap asked to count towards the world rankings is refused as the tournament refuses it
      Given the competition is to be played under handicap
      And the competition is said to count towards the world rankings
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then it is refused with "Tournament.HandicapInWorldRankings"

  Rule: Each value must break none of its own rules

    Scenario: A name that breaks a rule is refused for it
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "???"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CompetitionName.NoLetterOrDigit"

    Scenario: The rule a name breaks is about the name
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "???"
      Then the first rule broken is "CompetitionName.NoLetterOrDigit"
      And that rule is about the competition's name

    Scenario: A best-of that could not be one is refused for it
      Given the Swiss is to be the best of 0
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "BestOf.TooSmall"

    Scenario: The rule a best-of breaks is about what each match is the best of
      Given the Swiss is to be the best of 0
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the first rule broken is "BestOf.TooSmall"
      And that rule is about what each match is the best of

    Scenario: Every rule broken is named
      Given the Swiss is to be the best of 0
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "???"
      Then the first rule broken is "CompetitionName.NoLetterOrDigit"
      And the next rule broken is "BestOf.TooSmall"

    Scenario: A Swiss that breaks a rule is not added
      Given the Swiss is to be the best of 0
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the tournament has no competitions

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: A name another competition has is refused as the tournament refuses it
      Given "organiser@example.com" has added the block "Swiss"
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then it is refused with "Tournament.CompetitionNameTaken"

    Scenario: A name another Swiss has is refused as the tournament refuses it
      Given "organiser@example.com" has added the Swiss "Swiss"
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "swiss"
      Then it is refused with "Tournament.CompetitionNameTaken"

    Scenario: Adding a Swiss to a tournament played by teams is refused as the tournament refuses it
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then it is refused with "Tournament.PlayedByTeams"

    Scenario: Adding a Swiss to an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then it is refused with "Tournament.Archived"

    Scenario: A Swiss refused is not added
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then the tournament has no competitions

  Rule: Only a tournament there is, named by its id, can have a Swiss added

    Scenario: Adding a Swiss to a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then it is refused with "AddSwiss.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the Swiss "Swiss"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" adds the Swiss "Swiss"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" adds the Swiss "Swiss"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" adds the Swiss "Swiss"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account adds nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account adds the Swiss "Swiss"
      Then it is refused with "Account.Forgotten"
