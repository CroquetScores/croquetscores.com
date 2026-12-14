Feature: Adding a manager's note

  A tournament's managers write notes to tell its players what they need to
  know as it is played: the format, a change to the order of play, the time
  of lunch. Each note has a title, and a description in Markdown if the title
  does not say it all (`ManagerNoteTitle.feature`,
  `ManagerNoteDescription.feature`), as an issue on GitHub has.

  A note is kept by itself, under its own id, rather than as a part of its
  tournament, as a commentary is (`start.feature`). A tournament is read on
  every one of its pages, and a note's description may be 750,000 characters
  long: kept in the tournament, every description would be read every time
  any page of the tournament was, where it need only be read by a reader
  reading that note. What every page says of the notes, their titles and
  when each last changed, is kept for it by a read model
  (`ManagerNotesByTournament.feature`).

  Who may write a note is the tournament's to say, since it knows its
  managers and whether it is archived (`writeManagerNotes.feature`), and
  whatever adds a note has asked it first. The note knows only which
  tournament it is of, what it says, and when it was written.

  A note is found within its tournament by a slug made from its title, as
  "2026/ac/spring-open/notes/lunch-is-at-noon". Two titles that are not the
  same can make the same slug, and two notes may even have the same title,
  so a slug another note of the tournament has, deleted or not, is followed
  by "-01", then "-02", up to "-99", as a commentary's is
  (`start.feature`), and should all of them be taken, by the note
  id's own characters. A deleted note's slug stays taken, so that a link
  kept to it never leads to another note. The note is told which slugs its
  tournament's other notes have by whatever adds it, which has them from the
  read model of the tournament's notes (`ManagerNotesByTournament.feature`).

  The note's id is given it by whatever adds it, and names its stream.
  Adding it is its first event.

  This is the old site's behaviour, held to the same scenarios in the same words,
  and the port has to record the same events and refuse the same, since a note's
  stream is kept by one and read by the other after a rollback. A moment is given as
  a count of milliseconds since the start of 1970, so that nothing here is about
  reading text, and is said as it is written, to the millisecond.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: Adding a note is recorded, and the note is as it was added

    Scenario: Adding a note records it
      When the manager note "Lunch is at noon" is added
      Then it has recorded 1 event
      And the first thing it recorded is a manager's note being added

    Scenario: A note is known by the id it was added with
      Given the manager note id "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the manager note "Lunch is at noon" is added
      Then the manager note is known by "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: A note is of the tournament it was added to
      Given the manager note is to be added to the tournament "tournament/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"
      When the manager note "Lunch is at noon" is added
      Then the manager note is of the tournament "tournament/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"

    Scenario: A note has the title it was added with
      When the manager note "Lunch is at noon" is added
      Then the manager note is called "Lunch is at noon"

    Scenario: A note has the description it was added with
      And the manager note is to say "In the **clubhouse**"
      When the manager note "Lunch" is added
      Then the manager note says "In the **clubhouse**"

    Scenario: A note added with no description has none
      When the manager note "Lunch is at noon" is added
      Then the manager note says nothing more

    Scenario: A note was written at the moment it was added
      When the manager note "Lunch is at noon" is added
      Then the manager note was written at "2026-09-26T10:00:00.000Z"

    Scenario: A note just added has never been edited
      When the manager note "Lunch is at noon" is added
      Then the manager note has never been edited

    Scenario: A note just added is not deleted
      When the manager note "Lunch is at noon" is added
      Then the manager note has not been deleted

    Scenario: A note rebuilt from its stream is as it was added
      Given the manager note is to say "In the **clubhouse**"
      And a stream where the manager note "Lunch" was added
      When the manager note is rebuilt from its stream
      Then the manager note says "In the **clubhouse**"

  Rule: A note is found at a slug of its title that no other note of the tournament has

    Scenario: A note's slug is made from its title
      When the manager note "Lunch is at noon" is added
      Then the manager note is found at "lunch-is-at-noon"

    Scenario: A slug another note has is followed by "-01"
      Given the tournament's other notes are found at "lunch"
      When the manager note "Lunch" is added
      Then the manager note is found at "lunch-01"

    Scenario: The next slug nobody has is the new note's
      Given the tournament's other notes are found at "lunch"
      And the tournament's other notes are found at "lunch-01"
      When the manager note "Lunch" is added
      Then the manager note is found at "lunch-02"

    Scenario: A note rebuilt from its stream is found where it was added
      Given a stream where the manager note "Lunch is at noon" was added
      When the manager note is rebuilt from its stream
      Then the manager note is found at "lunch-is-at-noon"

  Rule: A stream that did not begin by adding a note is not a note's

    Every note's stream begins by adding it, so one that does not was never a note's,
    and the old site finds out when something asks the note which tournament it is
    of. Here it is found out when the note is rebuilt, and refused, and not made into
    half of a note.

    Scenario: A stream that begins with something other than adding is refused
      Given a stream that begins with the manager note being deleted
      When the manager note is rebuilt from its stream
      Then it is refused for breaking "ManagerNote.NotAdded"

  Rule: A stream with something in it that cannot be read is refused

    The old site refuses to read what was kept when a title, a slug, a tournament or
    a moment in it is not what it would have made, and so does this, whole, rather than
    making half of a note from what could be read.

    Scenario: A moment that cannot be read is refused
      Given a stream where the manager note "Lunch" was added
      And the last thing kept has the moment "yesterday"
      When the manager note is rebuilt from its stream
      Then it is refused for breaking "ManagerNote.Unreadable"

    Scenario: A slug that cannot be read is refused
      Given a stream where the manager note "Lunch" was added
      And the last thing kept has the slug "Not A Slug"
      When the manager note is rebuilt from its stream
      Then it is refused for breaking "ManagerNote.Unreadable"

    Scenario: A title that cannot be read is refused
      Given a stream where the manager note "Lunch" was added
      And the last thing kept has the title ""
      When the manager note is rebuilt from its stream
      Then it is refused for breaking "ManagerNote.Unreadable"

    Scenario: A tournament that cannot be read is refused
      Given a stream where the manager note "Lunch" was added
      And the last thing kept has the tournament "nonsense"
      When the manager note is rebuilt from its stream
      Then it is refused for breaking "ManagerNote.Unreadable"

  Rule: A note's title and description are asked what any are asked

    Scenario: A title that could not be a note's is refused as a note's title is
      When the manager note "" is added
      Then it is refused for breaking "ManagerNoteTitle.Missing"
