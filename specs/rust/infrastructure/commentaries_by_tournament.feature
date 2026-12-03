@postgres
Feature: Finding a tournament's commentaries without reading them

  A commentary is kept in a stream of its own, so nothing that lists a
  tournament's commentaries can do it without replaying every commentary's
  stream. A read model keeps what is needed instead, kept in step with every
  append: each commentary's id, its tournament, its title, its slug, its
  writer, when it was started and when it last changed. It is asked for:

  - a tournament's commentaries, the most recently started first, each with
    its title, slug and writer;
  - which titles and slugs the tournament's commentaries have taken, for
    starting one (`start_commentary.feature`).

  A commentary last changed when it was started.

  A tournament with no commentaries is answered with none, and another
  tournament's are not among them. The projection is safe to run twice, as
  making the read model again is.

  The commentaries a writer's forgetting hides are not found here yet, nor are
  comments, a changed title or a rebuild: none of them is asked of the Rust
  port so far.

  Background:
    Given the moment "2026-09-26T10:00:00.000Z"

  Rule: A tournament's commentaries are found, the most recently started first

    Scenario: A commentary started is found
      Given the commentary "Day one" is started on the tournament "Spring Open"
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" is found

    Scenario: The commentaries are found the most recently started first
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the moment "2026-09-27T10:00:00.000Z"
      And the commentary "Day two" is started on the tournament "Spring Open"
      When the commentaries of "Spring Open" are looked for
      Then the first commentary found is "Day two"
      And the second commentary found is "Day one"

    Scenario: A tournament with no commentaries has none found
      When the commentaries of "Spring Open" are looked for
      Then no commentaries are found

    Scenario: Another tournament's commentaries are not found
      Given the commentary "Day one" is started on the tournament "Autumn Open"
      When the commentaries of "Spring Open" are looked for
      Then no commentaries are found

  Rule: A commentary is found with its slug, its writer and when it last changed

    Background:
      Given the commentary "Day one" is started on the tournament "Spring Open"

    Scenario: A commentary is found with its slug
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found is at "day-one"

    Scenario: A commentary is found with its writer
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found is written by "account/123e4567-e89b-42d3-a456-426614174000"

    Scenario: A commentary never written in last changed when it was started
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T10:00:00.000Z"

    Scenario: A commentary started at a moment yet to come last changed no later than now
      Given the moment "2999-01-01T00:00:00.000Z"
      And the commentary "Day two" is started on the tournament "Spring Open"
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day two" found last changed no later than now

  Rule: The titles and slugs a tournament's commentaries have taken are found

    Scenario: A commentary's title is taken
      Given the commentary "Day one" is started on the tournament "Spring Open"
      When the titles and slugs taken by the commentaries of "Spring Open" are looked for
      Then the title "Day one" is among those taken

    Scenario: A commentary's slug is taken
      Given the commentary "Day one" is started on the tournament "Spring Open"
      When the titles and slugs taken by the commentaries of "Spring Open" are looked for
      Then the slug "day-one" is among those taken

    Scenario: Another tournament's commentaries' titles are not taken
      Given the commentary "Day one" is started on the tournament "Autumn Open"
      When the titles and slugs taken by the commentaries of "Spring Open" are looked for
      Then nothing is taken

  Rule: Projecting the same events again changes nothing

    Scenario: A commentary's start projected twice is one commentary
      Given the commentary "Day one" is started on the tournament "Spring Open"
      When every commentary's events are projected again
      And the commentaries of "Spring Open" are looked for
      Then 1 commentary is found
