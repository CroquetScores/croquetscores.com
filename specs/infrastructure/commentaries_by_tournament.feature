@postgres
Feature: Finding a tournament's commentaries without reading them

  A commentary is kept in a stream of its own, its start and its comments
  alike, so nothing that lists a tournament's commentaries can do it without
  replaying every commentary's stream. A read model keeps what is needed
  instead, kept in step with every append: each commentary's id, its
  tournament, its title, its slug, its writer, when it was started and when
  it last changed, and beside it a table of its comments, each with what it
  says, when it was written and when it was last edited. Listing
  commentaries asks none of the comments; a commentary's own page asks for
  them, so that it is read of the read model and not of the commentary's
  stream (`public_commentary_of_tournament.feature`). It is asked for:

  - a tournament's commentaries, the most recently started first, each with
    its title, slug and writer;
  - when each last changed, for every page of the tournament to mark its
    commentaries by;
  - the commentary found at a slug, read with its comments in the order they
    were written, for that commentary's page;
  - which titles and slugs the tournament's commentaries have taken, for
    starting one (`start_commentary.feature`).

  A commentary last changed when it was started, or when a comment was last
  added to it or edited in it, since what was there before is no longer all
  there is to read. A comment taken away changes nothing a reader has not
  already read, and is not counted, and nor is a title changed.

  A comment is read with what it was last edited to, in the place it was
  first written in, and one deleted is not read. A comment edited is read
  with when it last was, and one never edited with no such moment.

  A tournament with no commentaries is answered with none, and another
  tournament's are not among them. The projection is safe to run twice, as
  making the read model again is.

  A title changed is found as it is now, and the commentary keeps its slug, so
  that every link to it still finds it. It is taken as it is now, and the
  commentary whose title is being changed can ask for the others' alone.

  A rebuild may take the streams in any order, each stream's own events in
  the order they were kept, since the store keeps no order between streams. A title can pass from one commentary to
  another, given up by the first and taken by the second, and no two hold it
  at once; so a rebuild sets each commentary as its whole stream leaves it,
  rather than as each event comes, which could give the title to the second
  while the first still held it. Rebuilt, every commentary and comment is as
  projecting left it, and nothing is left of what was there before.

  The rules of rebuilding are the TypeScript site's, with more scenarios than
  it has, so that every part of what a rebuild writes is looked at.

  A commentary whose writer's account has been forgotten is not listed
  anywhere a reader looks, so it is not found among a tournament's
  commentaries and is never news. Its title and slug stay taken, so that a
  link kept to it never leads to somebody else's words
  (`start_commentary.feature`). Whether the writer was forgotten is asked of
  the accounts' read model (`accounts_by_email_address.feature`) when the
  commentaries are looked for, and not kept here, so that no order a rebuild
  takes the streams in can lose it.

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

    Scenario: A commentary whose title was changed is found with the title it was changed to
      Given the title of "Day one" is changed to "Day one, morning"
      When the commentaries of "Spring Open" are looked for
      Then the first commentary found is "Day one, morning"

    Scenario: A commentary whose title was changed keeps its slug
      Given the title of "Day one" is changed to "Day one, morning"
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one, morning" found is at "day-one"

    Scenario: A title changed does not change when the commentary last changed
      Given the moment "2026-09-26T12:00:00.000Z"
      And the title of "Day one" is changed to "Day one, morning"
      When the commentaries of "Spring Open" are looked for
      Then the first commentary found last changed at "2026-09-26T10:00:00.000Z"

    Scenario: A commentary never written in last changed when it was started
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T10:00:00.000Z"

    Scenario: A comment added changes when the commentary last changed
      Given the moment "2026-09-26T11:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T11:00:00.000Z"

    Scenario: A comment edited changes when the commentary last changed
      Given the moment "2026-09-26T11:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T12:00:00.000Z"

    Scenario: A comment taken away does not change when the commentary last changed
      Given the moment "2026-09-26T11:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is deleted
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T11:00:00.000Z"

    Scenario: A comment edited at an earlier moment does not take the commentary's last change back
      Given the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T11:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T12:00:00.000Z"

    Scenario: A commentary started at a moment yet to come last changed no later than now
      Given the moment "2999-01-01T00:00:00.000Z"
      And the commentary "Day two" is started on the tournament "Spring Open"
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day two" found last changed no later than now

    Scenario: A comment added at a moment yet to come last changed the commentary no later than now
      Given the moment "2999-01-01T00:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed no later than now

  Rule: The titles and slugs a tournament's commentaries have taken are found

    Scenario: A commentary's title is taken
      Given the commentary "Day one" is started on the tournament "Spring Open"
      When the titles and slugs taken by the commentaries of "Spring Open" are looked for
      Then the title "Day one" is among those taken

    Scenario: A commentary's slug is taken
      Given the commentary "Day one" is started on the tournament "Spring Open"
      When the titles and slugs taken by the commentaries of "Spring Open" are looked for
      Then the slug "day-one" is among those taken

    Scenario: A title changed is taken as it is now
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the title of "Day one" is changed to "Day one, morning"
      When the titles and slugs taken by the commentaries of "Spring Open" are looked for
      Then the title "Day one, morning" is among those taken
      And the title "Day one" is not among those taken

    Scenario: A commentary's own title and slug are left out when it is the one asking
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the commentary "Day two" is started on the tournament "Spring Open"
      When the titles and slugs taken by the commentaries of "Spring Open" other than "Day one" are looked for
      Then the title "Day two" is among those taken
      And the title "Day one" is not among those taken
      And the slug "day-one" is not among those taken

    Scenario: A forgotten writer's commentary's title stays taken
      Given the commentary "Day one" is started on the tournament "Spring Open" by "account/123e4567-e89b-42d3-a456-426614174000"
      And the account "account/123e4567-e89b-42d3-a456-426614174000" is forgotten
      When the titles and slugs taken by the commentaries of "Spring Open" are looked for
      Then the title "Day one" is among those taken

    Scenario: A forgotten writer's commentary's slug stays taken
      Given the commentary "Day one" is started on the tournament "Spring Open" by "account/123e4567-e89b-42d3-a456-426614174000"
      And the account "account/123e4567-e89b-42d3-a456-426614174000" is forgotten
      When the titles and slugs taken by the commentaries of "Spring Open" are looked for
      Then the slug "day-one" is among those taken

    Scenario: Another tournament's commentaries' titles are not taken
      Given the commentary "Day one" is started on the tournament "Autumn Open"
      When the titles and slugs taken by the commentaries of "Spring Open" are looked for
      Then nothing is taken

  Rule: A commentary whose writer has been forgotten is not found among the tournament's

    Scenario: A forgotten writer's commentary is not found
      Given the commentary "Day one" is started on the tournament "Spring Open" by "account/123e4567-e89b-42d3-a456-426614174000"
      And the account "account/123e4567-e89b-42d3-a456-426614174000" is forgotten
      When the commentaries of "Spring Open" are looked for
      Then no commentaries are found

    Scenario: Another writer's commentary is found beside a forgotten writer's
      Given the commentary "Day one" is started on the tournament "Spring Open" by "account/123e4567-e89b-42d3-a456-426614174000"
      And the commentary "Day two" is started on the tournament "Spring Open" by "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"
      And the account "account/123e4567-e89b-42d3-a456-426614174000" is forgotten
      When the commentaries of "Spring Open" are looked for
      Then the commentary "Day two" is found

    Scenario: A forgetting is still counted after the commentaries are made again
      Given the commentary "Day one" is started on the tournament "Spring Open" by "account/123e4567-e89b-42d3-a456-426614174000"
      And the account "account/123e4567-e89b-42d3-a456-426614174000" is forgotten
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then no commentaries are found

  Rule: A commentary is read with its comments, in the order they were written

    Background:
      Given the commentary "Day one" is started on the tournament "Spring Open"

    Scenario: A commentary is read with its title
      When the commentary of "Spring Open" at "day-one" is read
      Then the commentary read is "Day one"

    Scenario: A commentary whose title was changed is read with the title it was changed to
      Given the title of "Day one" is changed to "Day one, morning"
      When the commentary of "Spring Open" at "day-one" is read
      Then the commentary read is "Day one, morning"

    Scenario: A commentary is read with its slug
      When the commentary of "Spring Open" at "day-one" is read
      Then the commentary read is at "day-one"

    Scenario: A commentary is read with its writer
      When the commentary of "Spring Open" at "day-one" is read
      Then the commentary read is written by "account/123e4567-e89b-42d3-a456-426614174000"

    Scenario: A commentary is read with the id it was started with
      When the commentary of "Spring Open" at "day-one" is read
      Then the commentary read is the one started as "Day one"

    Scenario: A commentary with no comments is read with none
      When the commentary of "Spring Open" at "day-one" is read
      Then no comments are read

    Scenario: A comment is read with what it says
      Given the comment "Sam is two hoops up" is added to "Day one"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read says "Sam is two hoops up"

    Scenario: A comment is read with the id it was added with
      Given the comment "Sam is two hoops up" is added to "Day one"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read is the one added saying "Sam is two hoops up"

    Scenario: A comment is read with when it was written
      Given the moment "2026-09-26T11:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read was written at "2026-09-26T11:00:00.000Z"

    Scenario: A comment never edited is read as never edited
      Given the comment "Sam is two hoops up" is added to "Day one"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read was never edited

    Scenario: The comments are read in the order they were written
      Given the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T11:00:00.000Z"
      And the comment "Alex has levelled it" is added to "Day one"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read says "Sam is two hoops up"
      And the second comment read says "Alex has levelled it"

    Scenario: A comment edited is read with what it was edited to
      Given the comment "Sam is two hoops up" is added to "Day one"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read says "Sam is three hoops up"

    Scenario: A comment edited is read with when it was edited
      Given the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read was last edited at "2026-09-26T12:00:00.000Z"

    Scenario: A comment edited keeps when it was written
      Given the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read was written at "2026-09-26T10:00:00.000Z"

    Scenario: A comment edited keeps its place
      Given the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T11:00:00.000Z"
      And the comment "Alex has levelled it" is added to "Day one"
      And the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read says "Sam is three hoops up"
      And the second comment read says "Alex has levelled it"

    Scenario: A comment edited at a moment yet to come was last edited no later than now
      Given the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2999-01-01T00:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read was last edited no later than now

    Scenario: A comment added at a moment yet to come was written no later than now
      Given the moment "2999-01-01T00:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read was written no later than now

    Scenario: A comment deleted is not read
      Given the comment "Sam is two hoops up" is added to "Day one"
      And the comment "Alex has levelled it" is added to "Day one"
      And the comment "Sam is two hoops up" in "Day one" is deleted
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read says "Alex has levelled it"
      And 1 comment is read

    Scenario: Deleting a comment leaves another commentary's comment with the same id
      Given the commentary "Day two" is started on the tournament "Spring Open"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the comment "Sam is two hoops up" is added to "Day two" with the same id
      And the comment "Sam is two hoops up" in "Day two" is deleted
      When the commentary of "Spring Open" at "day-one" is read
      Then 1 comment is read

    Scenario: Editing a comment leaves another commentary's comment with the same id
      Given the commentary "Day two" is started on the tournament "Spring Open"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the comment "Sam is two hoops up" is added to "Day two" with the same id
      And the comment "Sam is two hoops up" in "Day two" is edited to "Sam is three hoops up"
      When the commentary of "Spring Open" at "day-one" is read
      Then the first comment read says "Sam is two hoops up"

    Scenario: A comment is not read as another commentary's
      Given the commentary "Day two" is started on the tournament "Spring Open"
      And the comment "Sam is two hoops up" is added to "Day two"
      When the commentary of "Spring Open" at "day-one" is read
      Then no comments are read

    Scenario: No commentary is read at a slug no commentary has
      When the commentary of "Spring Open" at "day-three" is read
      Then no commentary is read

    Scenario: Another tournament's commentary is not read at its slug
      When the commentary of "Autumn Open" at "day-one" is read
      Then no commentary is read

  Rule: Projecting the same events again changes nothing

    Scenario: A comment's adding projected twice is one comment
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When every commentary's events are projected again
      And the commentary of "Spring Open" at "day-one" is read
      Then 1 comment is read
      And the first comment read says "Sam is three hoops up"

    Scenario: A comment's deleting projected twice leaves it not read
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the comment "Sam is two hoops up" in "Day one" is deleted
      When every commentary's events are projected again
      And the commentary of "Spring Open" at "day-one" is read
      Then no comments are read

    Scenario: A commentary's start projected twice is one commentary
      Given the commentary "Day one" is started on the tournament "Spring Open"
      When every commentary's events are projected again
      And the commentaries of "Spring Open" are looked for
      Then 1 commentary is found

    Scenario: A comment projected twice is the moment it changed the commentary at
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the moment "2026-09-26T11:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      When every commentary's events are projected again
      And the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T11:00:00.000Z"

    Scenario: A title change projected twice is the title it changed to
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the title of "Day one" is changed to "Day one, morning"
      When every commentary's events are projected again
      And the commentaries of "Spring Open" are looked for
      Then the first commentary found is "Day one, morning"

  Rule: A rebuild takes the streams in any order

    Scenario: A title given up by one commentary and taken by another is rebuilt whichever comes first
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the title of "Day one" is changed to "Day 1"
      And the commentary "Day one" is started again on the tournament "Spring Open", found at "day-one-01"
      And the commentaries' streams are to be rebuilt the latest started first
      When the read model is rebuilt from the events
      Then it is rebuilt without failing

    Scenario: A title given up by one commentary and taken by another is found where it went
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the title of "Day one" is changed to "Day 1"
      And the commentary "Day one" is started again on the tournament "Spring Open", found at "day-one-01"
      And the commentaries' streams are to be rebuilt the latest started first
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found is at "day-one-01"

    Scenario: A title given up is found as it was changed to once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the title of "Day one" is changed to "Day 1"
      And the commentary "Day one" is started again on the tournament "Spring Open", found at "day-one-01"
      And the commentaries' streams are to be rebuilt the latest started first
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the commentary "Day 1" found is at "day-one"

  Rule: A rebuild reads every commentary as it is now

    Scenario: The comments are read as they were written once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the comment "Alex has levelled it" is added to "Day one"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      And the comment "Alex has levelled it" in "Day one" is deleted
      When the read model is rebuilt from the events
      And the commentary of "Spring Open" at "day-one" is read
      Then 1 comment is read
      And the first comment read says "Sam is three hoops up"

    Scenario: A comment edited is read with when it was edited once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When the read model is rebuilt from the events
      And the commentary of "Spring Open" at "day-one" is read
      Then the first comment read was last edited at "2026-09-26T12:00:00.000Z"

    Scenario: A commentary is found with when it last changed once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the moment "2026-09-26T11:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is deleted
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T11:00:00.000Z"

    Scenario: A commentary is found with the title it was changed to once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the title of "Day one" is changed to "Day one, morning"
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the first commentary found is "Day one, morning"

    Scenario: A commentary is found with when it was started once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the moment "2026-09-27T10:00:00.000Z"
      And the commentary "Day two" is started on the tournament "Spring Open"
      And the moment "2026-09-28T10:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the first commentary found is "Day two"
      And the second commentary found is "Day one"

    Scenario: A commentary already there is rebuilt without failing
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the comment "Sam is two hoops up" is added to "Day one"
      When the read model is rebuilt from the events
      Then it is rebuilt without failing

    Scenario: A comment edited at an earlier moment does not take the commentary's last change back once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T11:00:00.000Z"
      And the comment "Sam is two hoops up" in "Day one" is edited to "Sam is three hoops up"
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T12:00:00.000Z"

    Scenario: A comment added at an earlier moment does not take the commentary's last change back once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the moment "2026-09-26T12:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      And the moment "2026-09-26T11:00:00.000Z"
      And the comment "Alex has levelled it" is added to "Day one"
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed at "2026-09-26T12:00:00.000Z"

    Scenario: A commentary started at a moment yet to come last changed no later than now once the read model is rebuilt
      Given the moment "2999-01-01T00:00:00.000Z"
      And the commentary "Day one" is started on the tournament "Spring Open"
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed no later than now

    Scenario: A comment added at a moment yet to come last changed the commentary no later than now once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the moment "2999-01-01T00:00:00.000Z"
      And the comment "Sam is two hoops up" is added to "Day one"
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found last changed no later than now

    Scenario: A commentary is found with its writer once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then the commentary "Day one" found is written by "account/123e4567-e89b-42d3-a456-426614174000"

    Scenario: A commentary no stream has is not kept once the read model is rebuilt
      Given the read model holds the commentary "Day zero" on the tournament "Spring Open" that no stream has
      When the read model is rebuilt from the events
      And the commentaries of "Spring Open" are looked for
      Then no commentaries are found

    Scenario: A comment no stream has is not kept once the read model is rebuilt
      Given the commentary "Day one" is started on the tournament "Spring Open"
      And the read model holds the comment "Sam is two hoops up" in "Day one" that its stream does not
      When the read model is rebuilt from the events
      And the commentary of "Spring Open" at "day-one" is read
      Then no comments are read
