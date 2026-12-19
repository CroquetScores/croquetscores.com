@postgres
Feature: A tournament, as a manager changes it

  A manager changes what a tournament is in a form that begins as the
  tournament is now, so the form is filled in from what the application
  answers: the tournament's id, the address it is found at now, its name,
  the days it starts and finishes, its format and whether a test in that
  format may be put in a group, its sport, its country and its region, its
  subtitle, whether a level test is drawn, and whether it is national or
  international.

  The tournament is named by the address it was asked at, which is how the
  form's own address names it, and an address it was found at before still
  leads to it, as an old link does. An address no tournament has ever been
  found at is refused as updating one there is not is, with
  `UpdateTournament.NoSuchTournament`.

  It answers the account the reader is signed in to, and never one the
  reader chose. Only those who can change the tournament are answered: its
  managers, and an administrator, who may do whatever a manager may
  (`administrators.feature`). Anybody else, a scorer among them, is refused
  with `Tournament.NotAManager` rather than shown a form they cannot use. An
  archived tournament can only be restored, so it is refused with
  `Tournament.Archived`, and that is asked after who is asking, so that
  somebody with no part in a tournament is not told whether it is archived.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: The tournament is answered as it is now

    Scenario: The tournament's id is answered
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is "Spring Open"

    Scenario: The address it is found at is answered
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is found at "2026/ac/spring-open"

    Scenario: Its name is answered
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is called "Spring Open"

    Scenario: The day it starts is answered
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change starts on "2026-10-03"

    Scenario: The day it finishes is answered
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change finishes on "2026-10-05"

    Scenario: Its format is answered by its name
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is played in the format "Standard"

    Scenario: A format whose tests may be put in a group is answered as one
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then a test of the tournament to change may be put in a group

    Scenario: A format whose tests may not be put in a group is answered as one
      Given the tournament is to be played as "Eire Cup"
      And "organiser@example.com" has created the tournament "Eire Open"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/eire-open"
      Then a test of the tournament to change may not be put in a group

    Scenario: Its sport is answered by its code
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is played in the sport "ac"

    Scenario: Its country is answered by its code
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is played in the country "au"

    Scenario: Its region is answered by its code
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is played in the region "vic"

    Scenario: A tournament in none of its country's regions is answered in none
      Given the tournament is to be played in the country "nz"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/autumn-open"
      Then the tournament to change is played in no region

    Scenario: A tournament with no subtitle is answered with none
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change has no subtitle

    Scenario: Its subtitle is answered as it is written
      Given the tournament has been given the subtitle "At the **Kew** club"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change has the subtitle "At the **Kew** club"

    Scenario: A tournament that draws no level test is answered as one
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change draws no level test

    Scenario: A tournament that draws a level test is answered as one
      Given the tournament is to be played as "Teams"
      And the tournament is to draw level tests
      And "organiser@example.com" has created the tournament "Teams Open"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/teams-open"
      Then the tournament to change draws a level test

    Scenario: A tournament that is neither national nor international is answered as neither
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is not national
      And the tournament to change is not international

    Scenario: A national tournament is answered as national
      Given the tournament has been made national
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is national

    Scenario: An international tournament is answered as international
      Given the tournament has been made international
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is international

    Scenario: A renamed tournament is answered as it is called now
      Given the tournament has been renamed "Spring Championship"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is called "Spring Championship"

  Rule: An address the tournament was found at before still leads to it

    Scenario: A tournament asked at its old address is answered
      Given the tournament has been moved to the sport "gc"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is "Spring Open"

    Scenario: A tournament asked at its old address is answered with the address it is found at now
      Given the tournament has been moved to the sport "gc"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is found at "2026/gc/spring-open"

    Scenario: An address no tournament has been found at is refused
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/autumn-open"
      Then it is refused with "UpdateTournament.NoSuchTournament"

  Rule: The tournament may be named by its id instead

    An app names a tournament by its id rather than by an address, and
    changes only what it sends, so it asks for the tournament as it is now
    by that id, and what it leaves out is filled in from the answer. The
    form writes only the day a tournament starts and finishes, so the moments
    themselves are answered as well, as they are kept, for a change that does
    not say when it starts to keep them whole. Asked
    that way, it is answered as asking by its address answers it, and
    refused for the same reasons, with the same codes. An id no tournament
    has is refused as updating a tournament there is not is, and what is no
    tournament's id at all with `Id.Malformed`.

    Scenario: A tournament asked by its id is answered
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament "Spring Open" by its id
      Then the tournament to change is "Spring Open"

    Scenario: A tournament asked by its id is answered with the address it is found at
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament "Spring Open" by its id
      Then the tournament to change is found at "2026/ac/spring-open"

    Scenario: A tournament asked by its id is answered as it is now
      Given the tournament has been given the subtitle "At the **Kew** club"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament "Spring Open" by its id
      Then the tournament to change has the subtitle "At the **Kew** club"

    Scenario: A tournament asked by its id is answered with the moment it starts as it is kept
      Given the tournament is to start at "2026-10-02T23:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament "Autumn Open" by its id
      Then the tournament to change is kept as starting at "2026-10-02T23:00:00.000Z"

    Scenario: A tournament asked by its id is answered with the moment it finishes as it is kept
      Given the tournament is to finish at "2026-10-05T17:30:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament "Autumn Open" by its id
      Then the tournament to change is kept as finishing at "2026-10-05T17:30:00.000Z"

    Scenario: A tournament asked by its id is refused to a reader who does not manage it
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" asks to change the tournament "Spring Open" by its id
      Then it is refused with "Tournament.NotAManager"

    Scenario: An archived tournament asked by its id is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament "Spring Open" by its id
      Then it is refused with "Tournament.Archived"

    Scenario: An id no tournament has is refused
      When the reader signed in to the account for "organiser@example.com" asks to change a tournament there is not by its id
      Then it is refused with "UpdateTournament.NoSuchTournament"

    Scenario: What is no tournament's id is refused
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament with the id "tournament/not-an-id"
      Then it is refused with "Id.Malformed"

  Rule: Only those who can change the tournament are answered

    Scenario: Another manager of the tournament is answered
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      When the reader signed in to the account for "someone@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is "Spring Open"

    Scenario: An administrator who does not manage the tournament is answered
      Given "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "admin@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is "Spring Open"

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then it is refused with "Tournament.NotAManager"

  Rule: An archived tournament can only be restored

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then it is refused with "Tournament.Archived"

    Scenario: An archived tournament is refused to a reader who does not manage it as any tournament is
      Given "someone@example.com" has an account, confirmed
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "someone@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A restored tournament is answered
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And "organiser@example.com" has restored the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is "Spring Open"

  Rule: A forgotten account that managed the tournament is answered all the same

    The reader is looked up only to know whether they ask as an
    administrator, and a forgotten account is not refused, as it is by
    everything that changes a tournament. A forgotten account's session is
    ended as it is forgotten, so only a request that raced the forgetting
    reaches this.

    Scenario: A forgotten account that managed the tournament is answered
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account asks to change the tournament at "2026/ac/spring-open"
      Then the tournament to change is "Spring Open"
