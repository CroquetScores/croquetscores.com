@postgres
Feature: The part each account has in each tournament

  The API asks what a key may do in a tournament by the tournament's id and
  the account the key acts as (the TypeScript site's
  `WhatAKeyMayDoInTournament.feature`, which the Rust port converts next):
  whether the account manages it, scores it or neither, and whether the
  tournament is archived. Replaying the tournament's events to find out would
  be done on every request an app makes, so a read model keeps the answer
  (#699): a row for each account with a part in each tournament, kept by a
  projection as tournaments are created and changed, beside the tournament
  itself, which the tournaments read model holds once whoever has a part in
  it (`tournaments.feature`).

  An account is a manager, a scorer or neither, never both: one made a
  manager while it was a scorer keeps one row, as a manager, since a
  tournament stops counting an account among its scorers once it manages it,
  and an account taken off the managers or the scorers loses its row only
  where it had that part. A tournament there is not is found as none, which
  is what an id that is no tournament's is too.

  One recorded as made a scorer while it managed the tournament is held as a
  scorer, though the tournament still counts it as a manager, because the
  TypeScript site holds it so and the two sites keep the one table, so they
  must write the same rows. Neither site lets a manager be made a scorer, so
  only something recorded before that was refused, or brought over from the
  old site, could say it; mending it is for both sites at once.

  A row last changed when the account was given the part it has, and no later
  than now, since an event may say it happened after it was written, as those
  imported from the old sites did. An account given the part it already has
  is not changed by it.

  The admin's lists of the tournaments an account has a part in are asked of
  this read model too, in the TypeScript site. Each says whether a tournament
  counts towards the world rankings, which its competitions say, and they are
  not held by the Rust port yet, so the lists come with the operation that
  lists them.

  The projection is safe to run twice, as rebuilding the read models does.

  Background:
    Given the tournaments by account read model
    And the moment "2026-09-26T10:00:00.000Z"
    And "Spring Open" is created by the account for "organiser@example.com"

  Rule: The part an account has in a tournament is found by the tournament's id

    Scenario: The creator is a manager
      When the part of the account for "organiser@example.com" in "Spring Open" is looked for
      Then the part found is "manager"

    Scenario: A manager made is a manager
      Given the account for "helper@example.com" is made a manager of "Spring Open"
      When the part of the account for "helper@example.com" in "Spring Open" is looked for
      Then the part found is "manager"

    Scenario: A scorer made is a scorer
      Given the account for "scorer@example.com" is made a scorer of "Spring Open"
      When the part of the account for "scorer@example.com" in "Spring Open" is looked for
      Then the part found is "scorer"

    Scenario: A scorer made a manager is a manager
      Given the account for "helper@example.com" is made a scorer of "Spring Open"
      And the account for "helper@example.com" is made a manager of "Spring Open"
      When the part of the account for "helper@example.com" in "Spring Open" is looked for
      Then the part found is "manager"

    Scenario: A manager recorded as made a scorer is held as a scorer
      Given the account for "helper@example.com" is made a manager of "Spring Open"
      And the account for "helper@example.com" is made a scorer of "Spring Open"
      When the part of the account for "helper@example.com" in "Spring Open" is looked for
      Then the part found is "scorer"

    Scenario: An account with no part in it is neither
      When the part of the account for "stranger@example.com" in "Spring Open" is looked for
      Then the part found is "neither"

    Scenario: A manager taken off is neither
      Given the account for "helper@example.com" is made a manager of "Spring Open"
      And the account for "helper@example.com" is taken off the managers of "Spring Open"
      When the part of the account for "helper@example.com" in "Spring Open" is looked for
      Then the part found is "neither"

    Scenario: A scorer taken off is neither
      Given the account for "scorer@example.com" is made a scorer of "Spring Open"
      And the account for "scorer@example.com" is taken off the scorers of "Spring Open"
      When the part of the account for "scorer@example.com" in "Spring Open" is looked for
      Then the part found is "neither"

    Scenario: An account taken off the scorers once it manages still manages
      Given the account for "helper@example.com" is made a scorer of "Spring Open"
      And the account for "helper@example.com" is made a manager of "Spring Open"
      And the account for "helper@example.com" is taken off the scorers of "Spring Open"
      When the part of the account for "helper@example.com" in "Spring Open" is looked for
      Then the part found is "manager"

    Scenario: An account taken off the managers while it scores still scores
      Given the account for "scorer@example.com" is made a scorer of "Spring Open"
      And the account for "scorer@example.com" is taken off the managers of "Spring Open"
      When the part of the account for "scorer@example.com" in "Spring Open" is looked for
      Then the part found is "scorer"

    Scenario: The part is the account's in that tournament alone
      Given "Autumn Open" is created by the account for "other@example.com"
      And the account for "scorer@example.com" is made a scorer of "Autumn Open"
      When the part of the account for "scorer@example.com" in "Spring Open" is looked for
      Then the part found is "neither"

  Rule: Whether the tournament is archived is found with the part

    Scenario: A tournament is not archived until it is archived
      When the part of the account for "organiser@example.com" in "Spring Open" is looked for
      Then the tournament of the part found is not archived

    Scenario: A tournament archived is archived
      Given "Spring Open" is archived
      When the part of the account for "organiser@example.com" in "Spring Open" is looked for
      Then the tournament of the part found is archived

    Scenario: A tournament restored is not archived
      Given "Spring Open" is archived
      And "Spring Open" is restored
      When the part of the account for "organiser@example.com" in "Spring Open" is looked for
      Then the tournament of the part found is not archived

    Scenario: An account with no part in an archived tournament finds it archived
      Given "Spring Open" is archived
      When the part of the account for "stranger@example.com" in "Spring Open" is looked for
      Then the tournament of the part found is archived

  Rule: A tournament there is not is found as none

    Scenario: A tournament there is not is found as none
      When the part of the account for "organiser@example.com" in a tournament there is not is looked for
      Then no part is found

    Scenario: Something that is not a tournament's id is found as none
      When the part of the account for "organiser@example.com" in the tournament written as "not-an-id" is looked for
      Then no part is found

  Rule: A row last changed when the account was given the part it has

    Scenario: The creator's row changed when the tournament was created
      Then the row of the account for "organiser@example.com" in "Spring Open" last changed at "2026-09-26T10:00:00.000Z"

    Scenario: A scorer's row changed when it was made a scorer
      Given the moment "2026-09-27T08:30:00.000Z"
      And the account for "scorer@example.com" is made a scorer of "Spring Open"
      Then the row of the account for "scorer@example.com" in "Spring Open" last changed at "2026-09-27T08:30:00.000Z"

    Scenario: A scorer made a manager changed when it was made a manager
      Given the account for "helper@example.com" is made a scorer of "Spring Open"
      And the moment "2026-09-27T08:30:00.000Z"
      And the account for "helper@example.com" is made a manager of "Spring Open"
      Then the row of the account for "helper@example.com" in "Spring Open" last changed at "2026-09-27T08:30:00.000Z"

    Scenario: A manager made a manager again keeps the moment it was first made one
      Given the account for "helper@example.com" is made a manager of "Spring Open"
      And the moment "2026-09-27T08:30:00.000Z"
      And the account for "helper@example.com" is made a manager of "Spring Open"
      Then the row of the account for "helper@example.com" in "Spring Open" last changed at "2026-09-26T10:00:00.000Z"

    Scenario: A part said to be given in the future changed no later than now
      Given the moment "2999-01-01T00:00:00.000Z"
      And the account for "scorer@example.com" is made a scorer of "Spring Open"
      Then the row of the account for "scorer@example.com" in "Spring Open" last changed no later than now

  Rule: Projecting the same events again changes nothing

    Scenario: A tournament's creation projected twice is one row
      When its events are projected again
      Then 1 account has a part in "Spring Open"

    Scenario: A scorer's removal projected twice leaves it neither
      Given the account for "scorer@example.com" is made a scorer of "Spring Open"
      And the account for "scorer@example.com" is taken off the scorers of "Spring Open"
      When its events are projected again
      And the part of the account for "scorer@example.com" in "Spring Open" is looked for
      Then the part found is "neither"

  Rule: The read model is rebuilt from the events alone

    Every scenario here says the rebuild did not fail as well as what the
    table holds afterwards, because a rebuild that fails is rolled back with
    the transaction it ran in, which leaves the table exactly as it was.

    Scenario: The part is the same once the read model is rebuilt
      Given the account for "scorer@example.com" is made a scorer of "Spring Open"
      When the read model is rebuilt from the events
      And the part of the account for "scorer@example.com" in "Spring Open" is looked for
      Then it is rebuilt without failing
      And the part found is "scorer"

    Scenario: A scorer taken off is neither once rebuilt
      Given the account for "scorer@example.com" is made a scorer of "Spring Open"
      And the account for "scorer@example.com" is taken off the scorers of "Spring Open"
      When the read model is rebuilt from the events
      And the part of the account for "scorer@example.com" in "Spring Open" is looked for
      Then it is rebuilt without failing
      And the part found is "neither"

    Scenario: A row the events never said is gone once rebuilt
      Given the account for "stranger@example.com" is held as a manager of "Spring Open" though no event said so
      When the read model is rebuilt from the events
      And the part of the account for "stranger@example.com" in "Spring Open" is looked for
      Then it is rebuilt without failing
      And the part found is "neither"
