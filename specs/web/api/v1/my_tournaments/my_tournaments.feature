@postgres
Feature: The tournaments a reader looks after, through the API

  The admin's first page lists the tournaments a reader looks after in a year,
  with `GET /api/v1/my/tournaments?year=2026`, offers the years they have any
  in, with `GET /api/v1/my/tournament-years`, and its form for a new
  tournament suggests a name from those the website already has, with
  `GET /api/v1/tournaments/names`.

  Each is answered for the key sent, which may be one made only to read, or,
  where none is sent, for the reader signed in, and to nobody else, so it is
  not to be kept. A caller with neither is refused. What a key is told is what
  its account would be told, the roles it holds among it: an administrator's
  key is told of every tournament of the website, as the administrator is,
  since this only reads, and tells of nothing a key of theirs could not ask of
  each tournament. A key made for one tournament is told of that one alone, as
  it may read no other.

  Whose a tournament is, and which website it is on, are the caller's own and
  the request's: nothing a caller sends can name another reader.

  Each was at `/api/site`, under `my/tournaments`, `my/tournament-years` and
  `tournaments/names`, which the website's pages called, and where a key did
  not stand in for the session. It is no longer there, so that there is one
  address for it to be at.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "admin@example.com" has an account, confirmed, called "Ada Administrator"
    And "admin@example.com" has been given the role "Administrator"

  Rule: A reader is told the tournaments they manage or score that start in a year

    The list is of the year asked for, the newest first, those starting on the
    same day by name, and what is archived after all the rest. A year that
    cannot be read is refused with the field it is about.

    Scenario: A tournament a reader manages is listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Spring Open"

    Scenario: A tournament a reader scores is listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
      And the caller is signed in as "scorer@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Spring Open"

    Scenario: A manager's part in a tournament is that of a manager
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then the reader's part in the tournament "Spring Open" is "manager"

    Scenario: A scorer's part in a tournament is that of a scorer
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
      And the caller is signed in as "scorer@example.com"
      When my tournaments in 2026 are asked for
      Then the reader's part in the tournament "Spring Open" is "scorer"

    Scenario: A tournament says where it is found
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then the address of the tournament "Spring Open" is "2026/ac/spring-open"

    Scenario: A tournament says the days it starts and finishes
      Given the tournament is to start at "2026-10-03T00:00:00Z"
      And the tournament is to finish at "2026-10-05T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments say the tournament "Spring Open" starts on "2026-10-03"
      And my tournaments say the tournament "Spring Open" finishes on "2026-10-05"

    Scenario: A tournament a reader has no part in is not listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "reader@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments do not hold the tournament "Spring Open"

    Scenario: A tournament starting in another year is not listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2025 are asked for
      Then my tournaments do not hold the tournament "Spring Open"

    Scenario: A tournament on another website is not listed
      Given "organiser@example.com" has created the tournament "Autumn Open" on the website "gateballscores.com"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments do not hold the tournament "Autumn Open"

    Scenario: The tournament that starts latest is first
      Given the tournament is to start at "2026-03-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament is to start at "2026-09-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Autumn Open" before the tournament "Spring Open"

    Scenario: Tournaments starting on the same day are in the order of their names
      Given "organiser@example.com" has created the tournament "Zebra Open"
      And "organiser@example.com" has created the tournament "Aardvark Open"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Aardvark Open" before the tournament "Zebra Open"

    Scenario: An archived tournament is listed, and says so
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments say the tournament "Spring Open" is archived

    Scenario: An archived tournament comes after the rest
      Given the tournament is to start at "2026-09-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      And the tournament is to start at "2026-03-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Spring Open" before the tournament "Autumn Open"

    Scenario: A reader with no tournaments is told of none
      Given the caller is signed in as "reader@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments are none

    Scenario: A reader who is no administrator is not told they are one
      Given the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then the API says the reader is no administrator

    Scenario: An administrator is told they are one
      Given the caller is signed in as "admin@example.com"
      When my tournaments in 2026 are asked for
      Then the API says the reader is an administrator

    Scenario: An administrator is told of every tournament of the website
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "admin@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Spring Open"

    Scenario: An administrator is not told of a tournament on another website
      Given "organiser@example.com" has created the tournament "Autumn Open" on the website "gateballscores.com"
      And the caller is signed in as "admin@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments do not hold the tournament "Autumn Open"

    Scenario: A world ranking officer is told of the tournaments of a sport they look after
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "reader@example.com" has been given the role "AC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      When my tournaments in 2026 are asked for
      Then the reader's part in the tournament "Spring Open" is "rankingOfficer"

    Scenario: A world ranking officer is not told of the tournaments of the other sport
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "reader@example.com" has been given the role "GC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      When my tournaments in 2026 are asked for
      Then my tournaments do not hold the tournament "Spring Open"

    Scenario: No year is refused
      Given the caller is signed in as "organiser@example.com"
      When my tournaments are asked for with no year
      Then the API answers 400
      And the API's code is "MyTournaments.YearUnreadable"
      And the API says the field at fault is "year"

    Scenario: A year that is not four digits is refused
      Given the caller is signed in as "organiser@example.com"
      When my tournaments in "20x6" are asked for
      Then the API answers 400
      And the API's code is "MyTournaments.YearUnreadable"

    Scenario: A year that begins with a nought is refused
      Given the caller is signed in as "organiser@example.com"
      When my tournaments in "0999" are asked for
      Then the API answers 400
      And the API's code is "MyTournaments.YearUnreadable"

    Scenario: The list is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is refused
      When my tournaments in 2026 are asked for
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key is told of its account's tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Spring Open"

    Scenario: A key made only to read is told of them
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made a key that may only read
      And the caller sends that key
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Spring Open"

    Scenario: A key made for one tournament is told of that one
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made a key limited to the tournament "Spring Open" that may write
      And the caller sends that key
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Spring Open"

    Scenario: A key made for one tournament is not told of another
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has made a key limited to the tournament "Spring Open" that may write
      And the caller sends that key
      When my tournaments in 2026 are asked for
      Then my tournaments do not hold the tournament "Autumn Open"

    Scenario: An administrator's key is told of every tournament of the website
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "admin@example.com" has made a key that may only read
      And the caller sends that key
      When my tournaments in 2026 are asked for
      Then my tournaments hold the tournament "Spring Open"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When my tournaments in 2026 are asked for at the address they were at
      Then the API answers 404

  Rule: A reader is told the years they have tournaments in

    The newest first, each once.

    Scenario: A year a reader has a tournament starting in is listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When my years are asked for
      Then my years are 2026

    Scenario: The newest year is first, and each year is listed once
      Given the tournament is to start at "2024-06-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Open 2024"
      And the tournament is to start at "2026-06-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Open 2026"
      And "organiser@example.com" has created the tournament "Second Open 2026"
      And the caller is signed in as "organiser@example.com"
      When my years are asked for
      Then my years are 2026 then 2024

    Scenario: A year a reader scores in is listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
      And the caller is signed in as "scorer@example.com"
      When my years are asked for
      Then my years are 2026

    Scenario: A reader with no tournaments has no years
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "reader@example.com"
      When my years are asked for
      Then my years are none

    Scenario: A year of a tournament on another website is not listed
      Given "organiser@example.com" has created the tournament "Autumn Open" on the website "gateballscores.com"
      And the caller is signed in as "organiser@example.com"
      When my years are asked for
      Then my years are none

    Scenario: An administrator is told every year the website has a tournament in
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "admin@example.com"
      When my years are asked for
      Then my years are 2026

    Scenario: The list is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When my years are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is refused
      When my years are asked for
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key is told of its account's years
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made a key that may only read
      And the caller sends that key
      When my years are asked for
      Then my years are 2026

    Scenario: A key made for one tournament is told of that one's year alone
      Given the tournament is to start at "2024-06-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Open 2024"
      And the tournament is to start at "2026-06-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Open 2026"
      And "organiser@example.com" has made a key limited to the tournament "Open 2026" that may write
      And the caller sends that key
      When my years are asked for
      Then my years are 2026

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When my years are asked for at the address they were at
      Then the API answers 404

  Rule: A reader is told the names of the website's tournaments, for the form to suggest from

    Any reader signed in is, whether they look after a tournament or not.
    Matching what is typed to the names is the form's, which has them as it is
    typed, so every name is answered.

    Scenario: A tournament's name is listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "reader@example.com"
      When the tournament names are asked for
      Then the tournament names hold "Spring Open"

    Scenario: A name is listed whoever looks after the tournament
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "scorer@example.com" has created the tournament "Autumn Open"
      And the caller is signed in as "reader@example.com"
      When the tournament names are asked for
      Then the tournament names hold "Autumn Open"

    Scenario: A name of a tournament on another website is not listed
      Given "organiser@example.com" has created the tournament "Spring Open" on the website "gateballscores.com"
      And the caller is signed in as "reader@example.com"
      When the tournament names are asked for
      Then the tournament names do not hold "Spring Open"

    Scenario: A website with no tournaments has no names
      Given the caller is signed in as "reader@example.com"
      When the tournament names are asked for
      Then the tournament names are none

    Scenario: The names are not to be kept
      Given the caller is signed in as "reader@example.com"
      When the tournament names are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is refused
      When the tournament names are asked for
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key is told them
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "reader@example.com" has made a key that may only read
      And the caller sends that key
      When the tournament names are asked for
      Then the tournament names hold "Spring Open"

    Scenario: The address it was at is gone
      Given the caller is signed in as "reader@example.com"
      When the tournament names are asked for at the address they were at
      Then the API answers 404
