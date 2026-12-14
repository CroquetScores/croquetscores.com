@postgres
Feature: Adding a knockout to a tournament

  A knockout is added as a block is (`add_block.feature`): by a manager of the
  tournament, and the account the reader is signed in to is who added it. It
  is given a new id, and the answer is that id. Only the tournament's
  managers can: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`.

  What a knockout is added with besides its name is the shape of its draw: how
  many places it has, and what each round is the best of. The draw's rules
  are asked on the way in
  (`domain/tournaments/value_objects/knockout_draw.feature`), and a request
  that breaks one is refused with `Request.Invalid` and the first rule it
  breaks. How it is played and counted may be said as a block's is. What the
  tournament asks of a competition, a name no other has, a slug and an order,
  is the tournament's
  (`domain/tournaments/tournament/add_knockout/add_knockout.feature`).

  Losers knockouts, which take the losers of one of the knockout's rounds
  (`domain/tournaments/tournament/add_losers_knockout/add_losers_knockout.feature`),
  can be added with it. Each has a place for each match of its round, and is
  played and counted as the knockout is. They are added in the same change to
  the tournament, so that either the knockout and all of them are kept, or
  none is: one the tournament refuses leaves nothing added. Each one's name is
  asked its own rules on the way in, as the knockout's is.

  The tournament is named by its id: one there is not is refused as
  `AddKnockout.NoSuchTournament`, and one written as no id could be with the
  id's own code. A forgotten account adds nothing, and is refused with
  `Account.Forgotten`.

  This says again only enough of what adding a block says to show that it
  holds for a knockout. The knockout has a draw of 4 places, each round the
  best of 1, unless the scenario says otherwise; a draw of other places has
  each round the best of 1 unless it says otherwise. The scenarios run against
  Postgres, with the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A sound knockout is added and kept

    Scenario: The knockout is one of the tournament's competitions
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Main Event" is a knockout

    Scenario: The knockout has the places it was added with
      Given the knockout is to have a draw of 8 places
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Main Event" has a draw of 8 places

    Scenario: Each round is the best of what it was added as
      Given its first round is to be the best of 1
      And its second round is to be the best of 3
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Main Event" has its second round the best of 3

    Scenario: The answer is the knockout's id
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is answered with the id of the tournament's competition "Main Event"

    Scenario: The knockout is given its slug by the tournament
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Main Event" has the slug "main-event"

    Scenario: A knockout added comes after the tournament's other competitions
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's last competition is "Main Event"

    Scenario: Adding the knockout is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Adding the knockout is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Adding the knockout alone is the one thing recorded
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then one thing more is recorded of the tournament

    Scenario: A knockout asked to be played under handicap is
      Given the competition is to be played under handicap
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Main Event" is played under handicap

  Rule: Losers knockouts added with the knockout are kept with it

    Background:
      Given the knockout is to have a draw of 8 places

    Scenario: A losers knockout is one of the tournament's competitions
      Given the knockout is to have its first round's losers played on in "Plate"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Plate" is a knockout

    Scenario: A losers knockout takes the losers of the round it was added for
      Given the knockout is to have its second round's losers played on in "Shield"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Shield" takes the losers of the second round of "Main Event"

    Scenario: A losers knockout has a place for each match of the round
      Given the knockout is to have its first round's losers played on in "Plate"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Plate" has a draw of 4 places

    Scenario Outline: Several losers knockouts are all kept
      Given the knockout is to have its first round's losers played on in "Plate"
      And the knockout is to have its second round's losers played on in "Shield"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "<name>" is a knockout

      Examples:
        | name   |
        | Plate  |
        | Shield |

    Scenario: The answer is still the knockout's id
      Given the knockout is to have its first round's losers played on in "Plate"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is answered with the id of the tournament's competition "Main Event"

    Scenario: The knockout and its losers knockouts are recorded together
      Given the knockout is to have its first round's losers played on in "Plate"
      And the knockout is to have its second round's losers played on in "Shield"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then 3 things more are recorded of the tournament

  Rule: A losers knockout the tournament refuses leaves nothing added

    Background:
      Given the knockout is to have a draw of 8 places

    Scenario: A round with no losers to send on is refused
      Given the knockout is to have its third round's losers played on in "Plate"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "Tournament.NoSuchRound"

    Scenario: The knockout is not added for it
      Given the knockout is to have its third round's losers played on in "Plate"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament has no competitions

    Scenario: A losers knockout named as the knockout is is refused
      Given the knockout is to have its first round's losers played on in "Main Event"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "Tournament.CompetitionNameTaken"

    Scenario: A losers knockout added before is not kept either
      Given the knockout is to have its first round's losers played on in "Plate"
      And the knockout is to have its third round's losers played on in "Shield"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then nothing more is recorded of the tournament

  Rule: A losers knockout is played and counted as the knockout is

    Background:
      Given the knockout is to have a draw of 8 places

    Scenario: A losers knockout added with a knockout played under handicap is too
      Given the competition is to be played under handicap
      And the knockout is to have its first round's losers played on in "Plate"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Plate" is played under handicap

    Scenario: A losers knockout added with a knockout allowing drawn results is too
      Given the competition is to allow drawn results
      And the knockout is to have its first round's losers played on in "Plate"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament's competition "Plate" allows drawn results

  Rule: The name and the draw must break none of their own rules

    Scenario Outline: A draw that breaks a rule is refused for it
      Given the knockout is to have a draw of <places> places
      And its first round is to be the best of <first>
      And its second round is to be the best of <second>
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"

      Examples:
        | places | first | second | code                             |
        | 3      | 1     | 1      | KnockoutDraw.PlacesDoNotHalve    |
        | 4      | 1     | 2      | KnockoutDraw.EvenBestOf          |
        | 8      | 1     | 1      | KnockoutDraw.WrongNumberOfRounds |

    Scenario: The rule a draw breaks is about the draw
      Given the knockout is to have a draw of 3 places
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the first rule broken is "KnockoutDraw.PlacesDoNotHalve"
      And that rule is about the draw

    Scenario: A name that breaks a rule is refused for it
      When the reader signed in to the account for "organiser@example.com" adds the knockout "???"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CompetitionName.NoLetterOrDigit"

    Scenario: A losers knockout with no name is refused on the way in
      Given the knockout is to have a draw of 8 places
      And the knockout is to have its first round's losers played on in ""
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CompetitionName.Missing"

    Scenario: Every losers knockout's name is asked
      Given the knockout is to have a draw of 8 places
      And the knockout is to have its first round's losers played on in "Plate"
      And the knockout is to have its second round's losers played on in ""
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CompetitionName.Missing"

    Scenario: The rule a losers knockout's name breaks is about the losers knockouts
      Given the knockout is to have a draw of 8 places
      And the knockout is to have its first round's losers played on in ""
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the first rule broken is "CompetitionName.Missing"
      And that rule is about the losers knockouts

    Scenario: A knockout that breaks a rule is not added
      Given the knockout is to have a draw of 3 places
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then the tournament has no competitions

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: A name another competition has is refused as the tournament refuses it
      Given "organiser@example.com" has added the block "Main Event"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "Tournament.CompetitionNameTaken"

    Scenario: Adding a knockout to a tournament played by teams is refused as the tournament refuses it
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "Tournament.PlayedByTeams"

    Scenario: Adding a knockout to an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "Tournament.Archived"

  Rule: Only a tournament there is, named by its id, can have a knockout added

    Scenario: Adding a knockout to a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "AddKnockout.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the knockout "Main Event"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" adds the knockout "Main Event"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" adds the knockout "Main Event"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" adds the knockout "Main Event"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account adds nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account adds the knockout "Main Event"
      Then it is refused with "Account.Forgotten"
