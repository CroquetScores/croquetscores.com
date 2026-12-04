@postgres
Feature: Removing a tournament's national or international status

  A national or an international tournament is told to the administrator
  when it is added or edited (`create_tournament.feature`,
  `update_tournament.feature`). Where the administrator judges it is neither,
  they take the status away: the tournament is no longer national or
  international, and its managers are told so, by email, with the reason.

  Only an administrator can: anybody else, a manager of the tournament among
  them, is refused with `Account.NotAnAdministrator`, before the tournament is
  looked for, so that they are told nothing of which tournaments there are.
  The tournament is named by its id, which is the web layer's to say; one
  there is not is refused as `RemoveNotableStatus.NoSuchTournament`. An
  archived tournament with a status to take away is refused as the tournament
  refuses it. The tournament is changed as an update changes it, so whatever
  else an update refuses is refused here too.

  Every manager is emailed, in English only, as the administrator's own voice,
  `Email.NationalStatusRemoved` or `Email.InternationalStatusRemoved` as the
  tournament was. A manager whose account is forgotten is not emailed, since
  there is nobody to read it. A tournament that is neither has nothing taken
  away and nobody is emailed, and nor is anybody on a try website, where the
  administrator was not told of it either.

  What an email says in words (that the tournament was classified, what such
  events are for, an example of one, that the classification has been
  removed, and a request to hear the manager's reasoning) is the email
  writer's, which the Rust port does not have yet. What is checked here is
  what each email is filled with, which is everything the writer has to go on.

  The emails are queued in the transaction that keeps the change, so that they
  are queued if and only if it is kept.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-10-09T10:00:00Z"
    And "admin@example.com" has an account, confirmed
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And the tournament is to finish at "2026-10-05T00:00:00Z"
    And the tournament is to be played in the country "nz"
    And the tournament is to be played in the region "can"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: The tournament is no longer national or international

    Scenario: A national tournament is no longer national
      Given the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament is not national

    Scenario: An international tournament is no longer international
      Given the tournament has been made international
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament is not international

    Scenario: An international tournament is not made national
      Given the tournament has been made international
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament is not national

    Scenario: What else the tournament is stays as it was
      Given the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament is called "Spring Open"

    Scenario: The tournament's finish stays as it was
      Given the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament finishes at "2026-10-05T00:00:00.000Z"

    Scenario: The tournament's region stays as it was
      Given the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament is played in the region "can"

    Scenario: The tournament's subtitle stays as it was
      Given the tournament has been given the subtitle "The club's own"
      And the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament's subtitle is "The club's own"

    Scenario: The tournament is still played as it was
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Team Open"
      And the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament is played as "Teams"

    Scenario: The tournament still draws level tests
      Given the tournament is to be played as "Teams"
      And the tournament is to draw level tests
      And "organiser@example.com" has created the tournament "Team Open"
      And the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament draws level tests

    Scenario: The tournament stays where it is found
      Given the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament is found at "2026/ac/spring-open"

    Scenario: The change is recorded as made by the administrator
      Given the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the last thing the tournament recorded was caused by the account for "admin@example.com"

  Rule: Its managers are emailed

    Scenario: The manager of a national tournament is emailed
      Given the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.NationalStatusRemoved" is queued for "organiser@example.com"

    Scenario: The manager of an international tournament is emailed
      Given the tournament has been made international
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.InternationalStatusRemoved" is queued for "organiser@example.com"

    Scenario: Every manager is emailed
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      And the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.NationalStatusRemoved" is queued for "someone@example.com"

    Scenario: The first manager is emailed when there are others
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      And the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.NationalStatusRemoved" is queued for "organiser@example.com"

    Scenario: A scorer is not emailed
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      And the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.NationalStatusRemoved" is not queued for "scorer@example.com"

    Scenario: A manager whose account is forgotten is not emailed
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      And the tournament has been made national
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.NationalStatusRemoved" is not queued for "someone@example.com"

    Scenario: The others are emailed where a manager's account is forgotten
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      And the tournament has been made national
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.NationalStatusRemoved" is queued for "organiser@example.com"

  Rule: Managers of a tournament on a try website are not emailed

    A try website is where a reader learns the system, and the administrator is
    not told of a notable tournament made there (`create_tournament.feature`).
    What is entered there may be removed at any time, so a manager is not
    written to as though a real event had been judged. The status is still
    taken away, so that the tournament is the same on every website.

    Background:
      Given the request came to "try.croquetscores.com"
      And "organiser@example.com" has created the tournament "Try Open"

    Scenario: The status is still taken away on a try website
      Given the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the tournament is not national

    Scenario: The manager of a national tournament on a try website is not emailed
      Given the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.NationalStatusRemoved" is not queued for "organiser@example.com"

    Scenario: The manager of an international tournament on a try website is not emailed
      Given the tournament has been made international
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.InternationalStatusRemoved" is not queued for "organiser@example.com"

  Rule: The email is filled with what the writer needs

    Background:
      Given the tournament has been made national

    Scenario: The email is written in English
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email queued for "organiser@example.com" is written in English

    Scenario: The email names the tournament
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email queued for "organiser@example.com" names the tournament "Spring Open"

    Scenario: The email is about the tournament at its address
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email queued for "organiser@example.com" is about the tournament at "2026/ac/spring-open"

    Scenario: The email is sent for the tournament's website
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email queued for "organiser@example.com" is sent for the website "croquetscores.com"

  Rule: The email is sent for the tournament's own website

    Scenario: The email for a tournament on another website is sent for that website
      Given the request came to "gateballscores.com"
      And the sport "gb"
      And "organiser@example.com" has created the tournament "Gateball Open"
      And the tournament has been made national
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email queued for "organiser@example.com" is sent for the website "gateballscores.com"

  Rule: A tournament that is neither has nothing taken away

    Scenario: Nobody is emailed
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then nothing is queued to be sent

    Scenario: Nothing more is recorded of the tournament
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then nothing more is recorded of the tournament

  Rule: Only an administrator can ask for this

    Scenario: A manager of the tournament is refused
      Given the tournament has been made national
      When the reader signed in to the account for "organiser@example.com" removes the notable status of the tournament
      Then it is refused with "Account.NotAnAdministrator"

    Scenario: The tournament stays national for a reader who is refused
      Given the tournament has been made national
      When the reader signed in to the account for "organiser@example.com" removes the notable status of the tournament
      Then the tournament is national

    Scenario: Nobody is emailed for a reader who is refused
      Given the tournament has been made national
      When the reader signed in to the account for "organiser@example.com" removes the notable status of the tournament
      Then the email "Email.NationalStatusRemoved" is not queued for "organiser@example.com"

    Scenario: A reader who is refused is told nothing of which tournaments there are
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" removes the notable status of the tournament
      Then it is refused with "Account.NotAnAdministrator"

  Rule: An archived tournament with a status to take away is refused as the tournament refuses it

    The status is asked about first, as the old site asked it, so an archived
    tournament that is neither has nothing done to it and is not refused.

    Scenario: An archived tournament is refused
      Given the tournament has been made national
      And the tournament has been archived
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then it is refused with "Tournament.Archived"

    Scenario: Nobody is emailed about an archived tournament
      Given the tournament has been made national
      And the tournament has been archived
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then the email "Email.NationalStatusRemoved" is not queued for "organiser@example.com"

    Scenario: An archived tournament that is neither is not refused
      Given the tournament has been archived
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then nothing more is recorded of the tournament

  Rule: Only a tournament there is can have its status removed

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "admin@example.com" removes the notable status of the tournament
      Then it is refused with "RemoveNotableStatus.NoSuchTournament"
