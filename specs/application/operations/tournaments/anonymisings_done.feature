@postgres
Feature: The anonymisings done before, as an administrator reads them

  Each time an administrator anonymises players, the site keeps a record of
  it apart from every tournament: the administrator's comment, which holds a
  copy of the email that asked for it, who did it, when, and which players and
  writing (`anonymise_players.feature`, `domain/anonymisings/anonymising/record`).
  This reads those records back, so that the site can say who asked for a name
  to be taken off, when, and how it was checked.

  Each anonymising is answered with the moment it was recorded, the name of
  the administrator's account, how many players it chose, how many
  commentaries and notes it took the name out of, and its comment, exactly as
  it was written. The players and the writing are counted rather than named:
  what they were called is what was taken away, and the comment says already
  who the person is. An administrator's account that has since been forgotten
  is answered with no name, as a forgotten account has none.

  They are answered newest first, since the one an administrator looks for is
  most often the one just done, and those recorded at the same moment in the
  order of their ids, so that the order is the same however often it is asked.
  Every one is answered, with no pages: an anonymising is done when somebody
  writes to ask, which is a handful of times a year. If there were ever
  hundreds, they would be paged, as the logs are.

  The comment names the person who asked, so only an administrator can ask:
  anybody else is refused with `Account.NotAnAdministrator`. The records are
  read from the events kept of them, and not from a read model, since nothing
  else needs to find them and nothing about them changes once they are kept.

  How long a record is kept is the owner's decision, and not this feature's:
  every one kept is answered.

  These scenarios run against Postgres, with the application's event store and
  read models. Every account confirmed here is called Sam Someone, as the
  player is, so an administrator is named by that.

  Background:
    Given the application's tournaments
    And the moment "2026-12-14T10:00:00Z"
    And the comment given is "Please take my name off the site. Sam Someone"
    And "admin@example.com" has an account, confirmed
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And the tournament is to finish at "2026-10-05T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"

  Rule: Only an administrator may read the anonymisings done before

    Scenario: An administrator reads the anonymisings
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then it is not refused

    Scenario: A manager of a tournament is refused
      When the reader signed in to the account for "organiser@example.com" reads the anonymisings done before
      Then it is refused with "Account.NotAnAdministrator"

  Rule: Every anonymising is answered, newest first

    Scenario: Nothing is answered before anybody is anonymised
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then no anonymising is answered

    Scenario: An anonymising done is answered
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then 1 anonymising is answered

    Scenario: The newest anonymising is answered first
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      And the moment "2026-12-15T10:00:00Z"
      And the comment given is "Writing again: please take my name off. Sam Someone"
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered has the comment "Writing again: please take my name off. Sam Someone"

    Scenario: The oldest anonymising is answered last
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      And the moment "2026-12-15T10:00:00Z"
      And the comment given is "Writing again: please take my name off. Sam Someone"
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the second anonymising answered has the comment "Please take my name off the site. Sam Someone"

    Scenario: Anonymisings done at the same moment are answered in the order of their ids
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered has an id before the second's

  Rule: Each anonymising says when, by whom, how much, and why

    Scenario: An anonymising answered says when it was done
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered was done at "2026-12-14T10:00:00Z"

    Scenario: An anonymising answered names the administrator
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered was done by "Sam Someone"

    Scenario: An anonymising by an account since forgotten names nobody
      Given "other-admin@example.com" has an account, confirmed
      And "other-admin@example.com" has been given the role "Administrator"
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "other-admin@example.com" has anonymised the players chosen
      And the account for "other-admin@example.com" has been forgotten
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered was done by nobody named

    Scenario: An anonymising answered says how many players it chose
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And "Alex Another" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered chose 2 players

    Scenario: An anonymising answered says how many commentaries and notes it took the name out of
      Given "organiser@example.com" has started the commentary "Sam Someone v Alex Another" on "Spring Open"
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the commentary "Sam Someone v Alex Another" of "Spring Open" is chosen to have the name taken out
      And the name to take out is "Sam Someone"
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered took the name out of 1 commentary or note

    Scenario: An anonymising that chose no writing took the name out of none
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered took the name out of 0 commentaries or notes

    Scenario: An anonymising answered has its comment
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered has the comment "Please take my name off the site. Sam Someone"

    Scenario: An anonymising answered keeps its comment's lines as they were written
      Given the comment given is "From: Sam Someone\n\n  Please take my name off."
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the anonymisings done before
      Then the first anonymising answered has the comment "From: Sam Someone\n\n  Please take my name off."
