@postgres
Feature: The scorers of a tournament, as a manager lists them

  A manager lists a tournament's scorers to see who enters its scores and to
  take one off, so the application answers with every account that scores
  it, in the order they were made scorers. Each is answered with its
  account's id, which is what taking one off names it by
  (`remove_scorer.feature`), and its name, which is what a reader knows
  somebody by.

  A forgotten account is not answered, though the tournament still counts it
  among its scorers until somebody takes it off: no query answers a forgotten
  account unless it is expressly asked to, and this one is not. Its name
  could not be read in any case. Nor is an account never confirmed, which has
  no name to answer it by; only a confirmed account can be made a scorer, so
  only one brought over from the old site could be among the scorers.

  It answers the account the reader is signed in to, and never one the reader
  chose. Only the tournament's managers can ask, since the list is for
  managing its scorers, and an administrator, who is let through as one of
  them: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`. An archived tournament's scorers are listed all
  the same, since reading them changes nothing. A tournament there is not is
  refused as `ScorersOfTournament.NoSuchTournament`.

  A forgotten account lists nothing, and is refused with `Account.Forgotten`,
  as it is when it asks to change the tournament.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "someone@example.com" has an account, confirmed
    And "another@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Every scorer is answered, in the order they were made

    Scenario: A tournament with no scorers is answered with none
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then 0 scorers are answered

    Scenario: A scorer made is listed
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the account for "someone@example.com" is answered as a scorer

    Scenario: Each scorer is answered with its name
      Given the account for "someone@example.com" is called "Sam Someone"
      And "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the scorer answered for "someone@example.com" is named "Sam Someone"

    Scenario: The first scorer made is listed first
      Given "someone@example.com" has been made a scorer of the tournament
      And "another@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the account for "someone@example.com" is the first scorer answered

    Scenario: A scorer made after another is listed too
      Given "someone@example.com" has been made a scorer of the tournament
      And "another@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the account for "another@example.com" is answered as a scorer

    Scenario: A scorer taken off is not listed
      Given "someone@example.com" has been made a scorer of the tournament
      And "someone@example.com" has been taken off the scorers of the tournament
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the account for "someone@example.com" is not answered as a scorer

    Scenario: A scorer made a manager is not listed
      Given "someone@example.com" has been made a scorer of the tournament
      And "someone@example.com" has been made a manager of the tournament
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the account for "someone@example.com" is not answered as a scorer

    Scenario: A manager is not listed
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the account for "organiser@example.com" is not answered as a scorer

  Rule: A forgotten account is not answered

    Scenario: A forgotten scorer is not answered
      Given "someone@example.com" has been made a scorer of the tournament
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the account for "someone@example.com" is not answered as a scorer

    Scenario: The other scorers are answered beside a forgotten one
      Given "someone@example.com" has been made a scorer of the tournament
      And "another@example.com" has been made a scorer of the tournament
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the account for "another@example.com" is answered as a scorer

  Rule: Only a manager, or an administrator, can list them

    Scenario: An administrator is let through as a manager
      Given "someone@example.com" has been made a scorer of the tournament
      And "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "admin@example.com" lists the scorers of the tournament
      Then the account for "someone@example.com" is answered as a scorer

    Scenario: A reader who does not manage the tournament is refused
      When the reader signed in to the account for "someone@example.com" lists the scorers of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "someone@example.com" lists the scorers of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A world ranking officer of the tournament's sport is refused
      Given "ranker@example.com" has an account, confirmed
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" lists the scorers of the tournament
      Then it is refused with "Tournament.NotAManager"

  Rule: An archived tournament's scorers are listed all the same

    Scenario: A manager of an archived tournament lists its scorers
      Given "someone@example.com" has been made a scorer of the tournament
      And the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then the account for "someone@example.com" is answered as a scorer

  Rule: Only a tournament there is has scorers to list

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then it is refused with "ScorersOfTournament.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" lists the scorers of the tournament
      Then it is refused with "Id.Malformed"

  Rule: Only an account there is can ask for this

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" lists the scorers of the tournament
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account lists nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account lists the scorers of the tournament
      Then it is refused with "Account.Forgotten"
