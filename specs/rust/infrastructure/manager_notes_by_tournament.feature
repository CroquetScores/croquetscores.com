@postgres
Feature: Finding a tournament's notes without reading what they say

  Every page of a tournament marks its Notes section while the reader has a
  note there to read, the Notes page lists the notes by their titles, and so
  does the admin's Notes tab. None of them needs what a note says beneath its
  title, which may be 750,000 characters long, and each note is kept in a
  stream of its own, so none of them can replay the notes' streams without
  reading every description. A read model keeps what they need instead: a
  table of notes by tournament, kept in step with every append as notes are
  added, edited and deleted, holding each note's id, its tournament, its title,
  its slug, when it was written and when it last changed.

  It holds what a note says too, written by the same projection, so that a
  note's own page can be read of it and not of the note's stream. A list does
  not ask for it, and nothing of the Rust port reads it back yet: reading one
  note with its description belongs to the public pages. It is kept here all
  the same, since a row without one is refused by those pages as not kept yet.

  When a note last changed is when it was last edited, or when it was written
  if it never has been. An edit changes its title, what it says and when it
  last changed, and not when it was written or its slug. A note deleted is not
  found among the tournament's notes; but its slug stays taken, so that a note
  added after it is never found where it was
  (`application/operations/tournaments/add_manager_note.feature`), and
  so it is kept for that.

  The read model is asked for a tournament's notes, and answers them the most
  recently written first, as every page lists them. Two written at the same
  moment are answered in the order of their ids, the greater first, which a
  rebuild cannot change: the order rows were made in can, since a rebuild takes
  the streams in no order but each stream's own. A tournament with no notes is
  answered with none, and another tournament's notes are not among them. It is
  also asked which slugs a tournament's notes have taken.

  A moment is never later than now, as no read model's is, since an event can
  say anything. The projection is safe to run twice, as rebuilding the read
  model is.

  Background:
    Given the moment "2026-09-26T10:00:00.000Z"

  Rule: A tournament's notes are found, the most recently written first

    Scenario: A note added is found
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found is "Lunch is at noon"

    Scenario: The most recently written note is found first
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the moment "2026-09-26T11:00:00.000Z"
      And the manager note "Play starts at 9:30" is added to the tournament "Spring Open"
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found is "Play starts at 9:30"
      And the second manager note found is "Lunch is at noon"

    Scenario: A tournament with no notes has none found
      When the manager notes of "Spring Open" are looked for
      Then no manager notes are found

    Scenario: Another tournament's notes are not found
      Given the manager note "Lunch is at noon" is added to the tournament "Autumn Open"
      When the manager notes of "Spring Open" are looked for
      Then no manager notes are found

  Rule: A note is found with its id, its title and when it was written and last changed

    Scenario: A note is found with its id
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open" as "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found is known by "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: A note is found with when it was written
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found was written at "2026-09-26T10:00:00.000Z"

    Scenario: A note never edited last changed when it was written
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found last changed at "2026-09-26T10:00:00.000Z"

    Scenario: A note written at a moment still to come is found written no later than now
      Given the moment "2999-01-01T00:00:00.000Z"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found was written no later than now

    Scenario: A note edited at a moment still to come is found last changed no later than now
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the moment "2999-01-01T00:00:00.000Z"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found last changed no later than now

  Rule: A note is found at its slug, and a deleted note's slug stays taken

    Scenario: A note is found with its slug
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found is found at "lunch-is-at-noon"

    Scenario: A note's slug is taken
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      When the slugs taken by the notes of "Spring Open" are looked for
      Then "lunch-is-at-noon" is among the slugs taken

    Scenario: A deleted note's slug is still taken
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is deleted
      When the slugs taken by the notes of "Spring Open" are looked for
      Then "lunch-is-at-noon" is among the slugs taken

    Scenario: Another tournament's notes' slugs are not taken
      Given the manager note "Lunch is at noon" is added to the tournament "Autumn Open"
      When the slugs taken by the notes of "Spring Open" are looked for
      Then no slugs are taken

  Rule: An edit changes a note's title and when it last changed

    Background:
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the moment "2026-09-26T11:00:00.000Z"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"

    Scenario: An edited note is found with the title it was edited to
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found is "Lunch is at one"

    Scenario: An edited note last changed when it was edited
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found last changed at "2026-09-26T11:00:00.000Z"

    Scenario: An edited note keeps when it was written
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found was written at "2026-09-26T10:00:00.000Z"

    Scenario: An edited note keeps its slug
      When the manager notes of "Spring Open" are looked for
      Then the first manager note found is found at "lunch-is-at-noon"

  Rule: What a note says is kept with it, though nothing of the Rust port reads it back

    Scenario: A note is kept with what it was added saying
      Given the manager note "Lunch is at noon" is to say "In the marquee"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      Then the description kept for the manager note "Lunch is at noon" is "In the marquee"

    Scenario: A note added saying nothing is kept with a description that is empty
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      Then the description kept for the manager note "Lunch is at noon" is ""

    Scenario: A note edited is kept with what it was edited saying
      Given the manager note "Lunch is at noon" is to say "In the marquee"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is to say "By the pool"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      Then the description kept for the manager note "Lunch is at noon" is "By the pool"

    Scenario: A note edited twice is kept with what it was last edited saying
      Given the manager note "Lunch is at noon" is to say "In the marquee"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is to say "By the pool"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      And the manager note "Lunch is at noon" is to say "In the shed"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      Then the description kept for the manager note "Lunch is at noon" is "In the shed"

  Rule: A note deleted is not found

    Scenario: A deleted note is not found
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is deleted
      When the manager notes of "Spring Open" are looked for
      Then no manager notes are found

  Rule: Projecting the same events again changes nothing

    Scenario: A note's adding projected twice is one note
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      When the note's events are projected again
      And the manager notes of "Spring Open" are looked for
      Then 1 manager note is found

    Scenario: A note's editing projected twice leaves it kept as edited once
      Given the manager note "Lunch is at noon" is to say "In the marquee"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is to say "By the pool"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the note's events are projected again
      Then the description kept for the manager note "Lunch is at noon" is "By the pool"

    Scenario: A note's deleting projected twice leaves it not found
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is deleted
      When the note's events are projected again
      And the manager notes of "Spring Open" are looked for
      Then no manager notes are found

  Rule: A rebuild finds every note as it is now

    Scenario: A note edited is kept as it was edited once the read model is rebuilt
      Given the manager note "Lunch is at noon" is to say "In the marquee"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the moment "2026-09-26T11:00:00.000Z"
      And the manager note "Lunch is at noon" is to say "By the pool"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the read model is rebuilt from the events
      And the manager notes of "Spring Open" are looked for
      Then the first manager note found last changed at "2026-09-26T11:00:00.000Z"
      And the description kept for the manager note "Lunch is at noon" is "By the pool"

    Scenario: Two notes written at the same moment are found in the same order once the read model is rebuilt
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open" as "manager-note/123e4567-e89b-42d3-a456-426614174000"
      And the manager note "Play starts at 9:30" is added to the tournament "Spring Open" as "manager-note/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"
      And the notes' streams are to be rebuilt the latest added first
      When the read model is rebuilt from the events
      And the manager notes of "Spring Open" are looked for
      Then the first manager note found is "Play starts at 9:30"

    Scenario: A note edited is found as it was edited once the read model is rebuilt
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the read model is rebuilt from the events
      And the manager notes of "Spring Open" are looked for
      Then the first manager note found is "Lunch is at one"

    Scenario: A deleted note's slug is still taken once the read model is rebuilt
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is deleted
      When the read model is rebuilt from the events
      And the slugs taken by the notes of "Spring Open" are looked for
      Then "lunch-is-at-noon" is among the slugs taken
