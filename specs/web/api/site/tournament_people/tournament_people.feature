@postgres
Feature: Who manages and who scores a tournament, through the website's own interface

  A manager lists a tournament's scorers and its managers. A tournament is
  named in the address by the part of its id after the slash, and a person by
  the part of their account's id.

  Each is asked of the website's own interface, which knows the reader by the
  session their browser holds and by nothing else: a key does not stand in for
  the session. A reader who is not signed in is told so. A tournament there is
  not is refused as the list's own `NoSuchTournament`.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "second@example.com" has an account, confirmed, called "Max Second"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "admin@example.com" has an account, confirmed, called "Ada Administrator"
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
    And "organiser@example.com" has made "second@example.com" a manager of "Spring Open"

  Rule: A manager lists a tournament's scorers

    In the order they were made, each by their name.

    Scenario: A scorer is listed by their name
      Given the caller is signed in as "organiser@example.com"
      When the scorers of "Spring Open" are asked for
      Then the scorers listed hold "Sue Scorer"

    Scenario: A manager is not listed as a scorer
      Given the caller is signed in as "organiser@example.com"
      When the scorers of "Spring Open" are asked for
      Then the scorers listed do not hold "Ollie Organiser"

    Scenario: The scorers are in the order they were made
      Given "organiser@example.com" has made "reader@example.com" a scorer of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the scorers of "Spring Open" are asked for
      Then the scorers listed hold "Sue Scorer" before "Rae Reader"

    Scenario: A co-manager lists them
      Given the caller is signed in as "second@example.com"
      When the scorers of "Spring Open" are asked for
      Then the scorers listed hold "Sue Scorer"

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the scorers of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the scorers of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the scorers of a tournament that is not there are asked for
      Then the website refuses it with "ScorersOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the scorers of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the scorers of "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the scorers of "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager, an administrator or a world ranking officer lists a tournament's managers

    In the order they were made, whoever created it first. Whether the reader
    may make somebody a manager and take one off is said with them: a manager
    and an administrator may, and a world ranking officer with no part in the
    tournament, who only reads them, may not. Only an administrator and a
    world ranking officer, who write to the managers, are told their email
    addresses.

    Scenario: A manager is listed by their name
      Given the caller is signed in as "organiser@example.com"
      When the managers of "Spring Open" are asked for
      Then the managers listed hold "Ollie Organiser"

    Scenario: The managers are in the order they were made
      Given the caller is signed in as "organiser@example.com"
      When the managers of "Spring Open" are asked for
      Then the managers listed hold "Ollie Organiser" before "Max Second"

    Scenario: A scorer is not listed as a manager
      Given the caller is signed in as "organiser@example.com"
      When the managers of "Spring Open" are asked for
      Then the managers listed do not hold "Sue Scorer"

    Scenario: The manager asking is said to be the reader
      Given the caller is signed in as "organiser@example.com"
      When the managers of "Spring Open" are asked for
      Then the manager "Ollie Organiser" listed is the reader
      And the manager "Max Second" listed is not the reader

    Scenario: A manager may change them
      Given the caller is signed in as "organiser@example.com"
      When the managers of "Spring Open" are asked for
      Then the website says the reader may change the managers

    Scenario: A manager is told no other manager's email address
      Given the caller is signed in as "organiser@example.com"
      When the managers of "Spring Open" are asked for
      Then the manager "Max Second" listed has no email address said

    Scenario: An administrator is told the managers' email addresses
      Given the caller is signed in as "admin@example.com"
      When the managers of "Spring Open" are asked for
      Then the manager "Max Second" listed has the email address "second@example.com"

    Scenario: An administrator may change them
      Given the caller is signed in as "admin@example.com"
      When the managers of "Spring Open" are asked for
      Then the website says the reader may change the managers

    Scenario: A world ranking officer is told the managers' email addresses
      Given "reader@example.com" has been given the role "AC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      When the managers of "Spring Open" are asked for
      Then the manager "Max Second" listed has the email address "second@example.com"

    Scenario: A world ranking officer with no part in the tournament may not change them
      Given "reader@example.com" has been given the role "AC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      When the managers of "Spring Open" are asked for
      Then the website says the reader may not change the managers

    Scenario: A world ranking officer of the other sport is refused
      Given "reader@example.com" has been given the role "GC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      When the managers of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the managers of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the managers of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the managers of a tournament that is not there are asked for
      Then the website refuses it with "ManagersOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the managers of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the managers of "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the managers of "Spring Open" are asked for
      Then the website says the reader is not signed in
