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
  note's own page can be read of it and not of the note's stream
  (`public_manager_note_of_tournament.feature`). A list does not ask for it:
  only reading one note, found at its slug, does, and it answers the note's
  id, title, slug, description, when it was written, when it was last edited
  where it has been, and when it last changed. A deleted note is not read. A
  row kept before descriptions were has none, and is refused as not kept yet
  rather than read as a note that says nothing, until the read model is made
  again.

  When a note last changed is when it was last edited, or when it was written
  if it never has been. An edit changes its title, what it says and when it
  last changed, and not when it was written or its slug. A note deleted is not
  found among the tournament's notes; but its slug stays taken, so that a note
  added after it is never found where it was
  (`application/operations/tournaments/its_notes/add_manager_note.feature`), and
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

  Rule: What a note says is kept with it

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

  Rule: A note is read with what it says

    Background:
      Given the manager note "Lunch is at noon" is to say "In the marquee"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"

    Scenario: A note is read with its title
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read is "Lunch is at noon"

    Scenario: A note is read with the id it was added with
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read is the one added as "Lunch is at noon"

    Scenario: A note is read with its slug
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read is at "lunch-is-at-noon"

    Scenario: A note is read with its description
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read says "In the marquee"

    Scenario: A note is read with when it was written
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read was written at "2026-09-26T10:00:00.000Z"

    Scenario: A note never edited is read as never edited
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read was never edited

    Scenario: A note never edited is read as last changed when it was written
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read last changed at "2026-09-26T10:00:00.000Z"

    Scenario: A note edited is read with the title it was edited to
      Given the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read is "Lunch is at one"

    Scenario: A note edited is read with the description it was edited to
      Given the moment "2026-09-26T11:00:00.000Z"
      And the manager note "Lunch is at noon" is to say "By the pool"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read says "By the pool"

    Scenario: A note edited is read with when it was edited
      Given the moment "2026-09-26T11:00:00.000Z"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read was last edited at "2026-09-26T11:00:00.000Z"

    Scenario: A note edited keeps when it was written
      Given the moment "2026-09-26T11:00:00.000Z"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read was written at "2026-09-26T10:00:00.000Z"

    Scenario: A note edited is read as last changed when it was edited
      Given the moment "2026-09-26T11:00:00.000Z"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read last changed at "2026-09-26T11:00:00.000Z"

    Scenario: A note with no description is read with none
      Given the manager note "Tea is at four" is added to the tournament "Spring Open"
      When the manager note of "Spring Open" at "tea-is-at-four" is read
      Then the note read says ""

    Scenario: The note at the slug asked for is read, and not another
      Given the moment "2026-09-26T11:00:00.000Z"
      And the manager note "Tea is at four" is added to the tournament "Spring Open"
      When the manager note of "Spring Open" at "tea-is-at-four" is read
      Then the note read is "Tea is at four"

    Scenario: No note is read at a slug no note has
      When the manager note of "Spring Open" at "tea" is read
      Then no note is read

    Scenario: Another tournament's note is not read at its slug
      When the manager note of "Autumn Open" at "lunch-is-at-noon" is read
      Then no note is read

    Scenario: A deleted note is not read
      Given the manager note "Lunch is at noon" is deleted
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then no note is read

    Scenario: A note edited twice is read as it was last edited
      Given the manager note "Lunch is at noon" is to say "By the pool"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      And the manager note "Lunch is at noon" is to say "In the shed"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read says "In the shed"

  Rule: A note kept before descriptions were is not read

    Scenario: A note kept before descriptions were is refused until the read model is made again
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the note was kept before descriptions were
      When the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note is refused as not kept yet

    Scenario: A note kept before descriptions were is read once the read model is made again
      Given the manager note "Lunch is at noon" is to say "In the marquee"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the note was kept before descriptions were
      When the read model is rebuilt from the events
      And the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read says "In the marquee"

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

    Scenario: A note's editing projected twice leaves it read as edited once
      Given the manager note "Lunch is at noon" is to say "In the marquee"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is to say "By the pool"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the note's events are projected again
      And the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read says "By the pool"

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

    Scenario: A note edited is read with what it was edited saying once the read model is rebuilt
      Given the manager note "Lunch is at noon" is to say "In the marquee"
      And the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the manager note "Lunch is at noon" is to say "By the pool"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the read model is rebuilt from the events
      And the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read says "By the pool"

    Scenario: A note edited is read with when it was edited once the read model is rebuilt
      Given the manager note "Lunch is at noon" is added to the tournament "Spring Open"
      And the moment "2026-09-26T11:00:00.000Z"
      And the manager note "Lunch is at noon" is edited to "Lunch is at one"
      When the read model is rebuilt from the events
      And the manager note of "Spring Open" at "lunch-is-at-noon" is read
      Then the note read was last edited at "2026-09-26T11:00:00.000Z"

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
