@postgres
Feature: Tournaments by the addresses they have been found at

  Creating a tournament, and updating one into another year or sport, ask
  here which addresses are taken (`create_tournament.feature` says what is
  done with them). Every address a tournament has ever been found at is kept,
  since an old address still leads to its tournament and must not be given to
  another: one is never let go of, and one another tournament holds cannot be
  held, which refuses the whole append that would.

  Beside them it keeps the year each tournament is in, the year it was in
  before that, and when it came into the one it is in, so that an app can be
  told which tournaments have changed year. The addresses cannot say that,
  since they keep the moment each was first held and so say nothing of the
  order a tournament moved between them when it moved back to one.

  A row's moment is when its event says it happened, and no later than when
  it is written, since an event can say anything.

  It is made again from the events, emptied and then handed each tournament's
  events in turn, and projecting the same events twice changes nothing.

  In these scenarios a tournament starts in the year its address is in, as a
  tournament always does.

  Background:
    Given the moment "2026-09-26T10:00:00.000Z"

  Rule: Every address a tournament is found at is taken

    Scenario: The address a tournament is created at is taken
      Given a tournament is created at "2026/ac/spring-open"
      When the addresses taken in "2026/ac" are looked for
      Then "2026/ac/spring-open" is among them

    Scenario: The address a tournament moves to is taken
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2026/gc/spring-open"
      When the addresses taken in "2026/gc" are looked for
      Then "2026/gc/spring-open" is among them

    Scenario: An address a tournament has moved from is still taken
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2026/gc/spring-open"
      When the addresses taken in "2026/ac" are looked for
      Then "2026/ac/spring-open" is among them

    Scenario: Every tournament's addresses are taken
      Given a tournament is created at "2026/ac/spring-open"
      And another tournament is created at "2026/ac/autumn-open"
      When the addresses taken in "2026/ac" are looked for
      Then "2026/ac/spring-open" is among them
      And "2026/ac/autumn-open" is among them

    Scenario: An address in another year is not among them
      Given a tournament is created at "2025/ac/spring-open"
      When the addresses taken in "2026/ac" are looked for
      Then "2025/ac/spring-open" is not among them

    Scenario: An address in another sport is not among them
      Given a tournament is created at "2026/gc/spring-open"
      When the addresses taken in "2026/ac" are looked for
      Then "2026/gc/spring-open" is not among them

    Scenario: An address whose sport only begins the same is not among them
      Given a tournament is created at "2026/gcx/spring-open"
      When the addresses taken in "2026/gc" are looked for
      Then "2026/gcx/spring-open" is not among them

    Scenario: A tournament's own addresses are not taken from it
      Given a tournament is created at "2026/ac/spring-open"
      When the addresses taken in "2026/ac" are looked for by it
      Then "2026/ac/spring-open" is not among them

    Scenario: Another tournament's addresses are taken from it
      Given a tournament is created at "2026/ac/spring-open"
      And another tournament is created at "2026/ac/autumn-open"
      When the addresses taken in "2026/ac" are looked for by it
      Then "2026/ac/spring-open" is among them

  Rule: An address another tournament holds is not held

    Scenario: Another tournament found at a held address is refused
      Given a tournament is created at "2026/ac/spring-open"
      When another tournament is created at "2026/ac/spring-open"
      Then projecting it fails

    Scenario: The address stays with the tournament that held it
      Given a tournament is created at "2026/ac/spring-open"
      When another tournament is created at "2026/ac/spring-open"
      And the addresses taken in "2026/ac" are looked for by the first tournament
      Then "2026/ac/spring-open" is not among them

    Scenario: A tournament found where it was found before holds it still
      Given a tournament is created at "2026/ac/spring-open"
      When it is moved to "2026/ac/spring-open"
      Then projecting it does not fail

    Scenario: A tournament moved back to an address it had holds it still
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2026/gc/spring-open"
      When it is moved to "2026/ac/spring-open"
      Then projecting it does not fail

  Rule: An address keeps the moment it was first held

    Scenario: An address is held from when the tournament came to it
      Given a tournament is created at "2026/ac/spring-open"
      Then "2026/ac/spring-open" has been held since "2026-09-26T10:00:00.000Z"

    Scenario: An address moved back to keeps the moment it was first held
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2026/gc/spring-open"
      And the moment "2026-09-27T10:00:00.000Z"
      And it is moved to "2026/ac/spring-open"
      Then "2026/ac/spring-open" has been held since "2026-09-26T10:00:00.000Z"

    Scenario: An address held at a moment still to come is held from when it was written
      Given the moment "2999-01-01T00:00:00.000Z"
      And a tournament is created at "2026/ac/spring-open"
      Then "2026/ac/spring-open" has been held since no later than now

  Rule: The year a tournament is in is kept, and the one it was in before

    Scenario: A tournament created is in the year it starts in
      Given a tournament is created at "2026/ac/spring-open"
      Then it is in the year 2026

    Scenario: A tournament created was in no year before
      Given a tournament is created at "2026/ac/spring-open"
      Then it was in no year before

    Scenario: A tournament created came into its year when it was created
      Given a tournament is created at "2026/ac/spring-open"
      Then it came into its year at "2026-09-26T10:00:00.000Z"

    Scenario: A tournament moved to another year is in that year
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2027/ac/spring-open"
      Then it is in the year 2027

    Scenario: A tournament moved to another year was in the one it left
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2027/ac/spring-open"
      Then it was in the year 2026 before

    Scenario: A tournament moved to another year came into it when it moved
      Given a tournament is created at "2026/ac/spring-open"
      And the moment "2026-09-27T10:00:00.000Z"
      And it is moved to "2027/ac/spring-open"
      Then it came into its year at "2026-09-27T10:00:00.000Z"

    Scenario: A tournament moved within its year is still in it
      Given a tournament is created at "2026/ac/spring-open"
      And the moment "2026-09-27T10:00:00.000Z"
      And it is moved to "2026/gc/spring-open"
      Then it came into its year at "2026-09-26T10:00:00.000Z"

    Scenario: A tournament moved within its year keeps the year it was in before
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2027/ac/spring-open"
      And it is moved to "2027/gc/spring-open"
      Then it was in the year 2026 before

    Scenario: A tournament moved back was in the year it moved back from
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2027/ac/spring-open"
      And it is moved to "2026/ac/spring-open"
      Then it was in the year 2027 before

    Scenario: A tournament moved twice in one append was in the year it moved from last
      Given a tournament is created at "2026/ac/spring-open"
      And the events that follow are projected together
      And it is moved to "2027/ac/spring-open"
      And it is moved to "2028/ac/spring-open"
      When the events held are projected
      Then it was in the year 2027 before

    Scenario: A tournament that came into its year at a moment still to come came into it when that was written
      Given the moment "2999-01-01T00:00:00.000Z"
      And a tournament is created at "2026/ac/spring-open"
      Then it came into its year no later than now

    Scenario: What else a tournament records leaves its year as it was
      Given a tournament is created at "2026/ac/spring-open"
      And the moment "2026-09-27T10:00:00.000Z"
      And it is archived
      Then it came into its year at "2026-09-26T10:00:00.000Z"

  Rule: It is made again from the events

    Scenario: An address is taken once it is made again
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2026/gc/spring-open"
      When the read model is made again from the events
      And the addresses taken in "2026/ac" are looked for
      Then "2026/ac/spring-open" is among them

    Scenario: The year a tournament is in is the same once it is made again
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2027/ac/spring-open"
      When the read model is made again from the events
      Then it is in the year 2027

    Scenario: The year a tournament was in before is the same once it is made again
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2027/ac/spring-open"
      When the read model is made again from the events
      Then it was in the year 2026 before

    Scenario: When a tournament came into its year is the same once it is made again
      Given a tournament is created at "2026/ac/spring-open"
      And the moment "2026-09-27T10:00:00.000Z"
      And it is moved to "2027/ac/spring-open"
      When the read model is made again from the events
      Then it came into its year at "2026-09-27T10:00:00.000Z"

    Scenario: A tournament never moved was in no year before once it is made again
      Given a tournament is created at "2026/ac/spring-open"
      When the read model is made again from the events
      Then it was in no year before

    Scenario: Made again, it holds no address the events do not say
      Given a tournament is created at "2026/ac/spring-open"
      And "2026/ac/autumn-open" is held by a tournament with no events
      When the read model is made again from the events
      And the addresses taken in "2026/ac" are looked for
      Then "2026/ac/autumn-open" is not among them

    Scenario: Made again, an address is held by the tournament that held it first
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2026/gc/spring-open"
      When the read model is made again from the events
      And the addresses taken in "2026/ac" are looked for by it
      Then "2026/ac/spring-open" is not among them

  Rule: Projecting the same events twice changes nothing

    Scenario: A tournament's events projected again leave its year as it was
      Given a tournament is created at "2026/ac/spring-open"
      And it is moved to "2027/ac/spring-open"
      When its events are projected again
      Then it was in the year 2026 before

    Scenario: A tournament's events projected again do not fail
      Given a tournament is created at "2026/ac/spring-open"
      When its events are projected again
      Then projecting it does not fail
