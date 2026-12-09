@postgres
Feature: The tournaments of an account

  The admin's first page lists the tournaments of the account the reader is
  signed in to a year at a time. The tournaments are of the account the
  reader is signed in to, and never of one the reader chose, so nobody can
  list another account's tournaments.

  An account's tournaments are those it manages or scores on the website
  being read, starting in the year asked for, each with the part the account
  has in it. In what order they are listed, and what is said of each, is the
  read model's (`tournaments_by_account.feature`); what is asked here is
  whose list is answered.

  An account that administers the site is answered every tournament on the
  website, each as one it manages, since an administrator may do to every
  tournament what its managers may. One that is a world ranking officer is
  answered the tournaments it manages or scores, and every tournament of a
  sport whose rankings it looks after besides, as one whose rankings it looks
  after. A forgotten account holds no role, so it is answered as any other
  account is.

  The account is named by its id, as the session holds it. One written as no
  account's id is refused as the id refuses it, and one there is not is
  answered as an account with no tournaments. A website there is not is
  refused as the website refuses it.

  The TypeScript site refuses an account or a website that is not text as
  `TournamentsOfAccount.NotText`, and a year that is not a whole number as
  `TournamentsOfAccount.YearNotWhole`. Here each is what it is by its type,
  so there is nothing to refuse.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "someone@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"

  Rule: The tournaments are those the account manages or scores

    Scenario: A tournament the account created is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "organiser@example.com" in 2026 are asked for
      Then the account's tournament "Spring Open" is answered

    Scenario: The account's part in a tournament it created is that of a manager
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "organiser@example.com" in 2026 are asked for
      Then the account's part in the tournament "Spring Open" is "manager"

    Scenario: The account's part in a tournament it scores is that of a scorer
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "someone@example.com" has been made a scorer of the tournament
      When the tournaments of the account for "someone@example.com" in 2026 are asked for
      Then the account's part in the tournament "Spring Open" is "scorer"

    Scenario: A tournament the account has no part in is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "someone@example.com" in 2026 are asked for
      Then no tournament of the account is answered

    Scenario: A tournament starting in another year is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "organiser@example.com" in 2025 are asked for
      Then no tournament of the account is answered

    Scenario: An archived tournament is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the tournaments of the account for "organiser@example.com" in 2026 are asked for
      Then the account's tournament "Spring Open" is answered

  Rule: The tournaments are of the website being read

    Scenario: The account's tournament on another website is not answered
      Given the request came to "gateballscores.com"
      And the sport "gb"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "organiser@example.com" in 2026 are asked for
      Then no tournament of the account is answered

    Scenario: The account's tournament on the website being read is answered
      Given the request came to "gateballscores.com"
      And the sport "gb"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "organiser@example.com" on "gateballscores.com" in 2026 are asked for
      Then the account's tournament "Spring Open" is answered

    Scenario: A website there is not is refused
      When the tournaments of the account for "organiser@example.com" on "example.com" in 2026 are asked for
      Then it is refused with "Website.Unknown"

  Rule: An administrator is answered every tournament, as one it manages

    Scenario: An administrator is answered a tournament it has no part in
      Given "someone@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "someone@example.com" in 2026 are asked for
      Then the account's tournament "Spring Open" is answered

    Scenario: An administrator's part in a tournament it has no part in is that of a manager
      Given "someone@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "someone@example.com" in 2026 are asked for
      Then the account's part in the tournament "Spring Open" is "manager"

    Scenario: An administrator is not answered a tournament on another website
      Given "someone@example.com" has been given the role "Administrator"
      And the request came to "gateballscores.com"
      And the sport "gb"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "someone@example.com" in 2026 are asked for
      Then no tournament of the account is answered

    Scenario: An account whose role was taken away is answered only its own tournaments
      Given "someone@example.com" has been given the role "Administrator"
      And "someone@example.com" has had the role "Administrator" taken away
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "someone@example.com" in 2026 are asked for
      Then no tournament of the account is answered

    Scenario: A forgotten administrator is answered only its own tournaments
      Given "someone@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When the tournaments of the account taken hold of in 2026 are asked for
      Then no tournament of the account is answered

  Rule: A world ranking officer is answered the tournaments of the sports it looks after

    Scenario: A world ranking officer is answered a tournament of its sport
      Given "someone@example.com" has been given the role "AC World Ranking Officer"
      And the sport "ac"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "someone@example.com" in 2026 are asked for
      Then the account's part in the tournament "Spring Open" is "rankingOfficer"

    Scenario: A world ranking officer is not answered a tournament of another sport
      Given "someone@example.com" has been given the role "AC World Ranking Officer"
      And the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of the account for "someone@example.com" in 2026 are asked for
      Then no tournament of the account is answered

    Scenario: A world ranking officer is answered a tournament of another sport it scores
      Given "someone@example.com" has been given the role "AC World Ranking Officer"
      And the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "someone@example.com" has been made a scorer of the tournament
      When the tournaments of the account for "someone@example.com" in 2026 are asked for
      Then the account's part in the tournament "Spring Open" is "scorer"

  Rule: The account is named by its id

    Scenario: An account written as no account's id is refused
      When the tournaments of the account written as "not-an-id" in 2026 are asked for
      Then it is refused with "Id.WrongKind"

    Scenario: An account there is not is answered no tournament
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments of an account there is not in 2026 are asked for
      Then no tournament of the account is answered
