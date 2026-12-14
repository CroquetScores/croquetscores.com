@postgres
Feature: Keeping events in Postgres

  The event store's own feature says what any store has to do, and this one is
  held to every scenario in it. That is what being an event store means, and a
  copy of those scenarios here would be a second thing to drift from the first.

  This feature is what keeping events in Postgres adds, which a store holding
  them in memory never had to face. What is appended outlives the store that
  appended it. An event goes in as data and has to come back out as the event
  it was. An append is one part of a command, and stands or falls with the rest
  of it. And two commands can reach the same stream at the same moment.

  The store is told how to read back each kind of event it keeps. How that is
  organised — the registry of kinds, and the rules that keep a five-year-old
  event readable — is specified with the registry. What is here is what the
  store does with what it has been told.

  These scenarios use two kinds of event, the example kind and the other kind,
  which exist only to exercise the store.

  Rule: What is appended is kept

    A store in memory forgets everything when the process ends. This one is
    where events are kept for as long as there is a site, so what one store
    appends, another reads back — as a store in a process started tomorrow
    would.

    Scenario: Events appended through one store are read back through another
      Given an event store in Postgres
      And a stream nobody has written to
      And an event called "opened"
      And the events are appended expecting version 0
      And another event store in Postgres
      When the stream is read back through the other store
      Then the first event is "opened"
      And there are no more events

  Rule: An event is read back as the kind of event it was, saying what it said

    A store in memory hands back the event it was given. This one hands back an
    event made again from what was kept, and so has to make the right kind, with
    everything the event said. A moment in particular is kept in a database with
    a time zone of its own, which has only to be somewhere other than where the
    event was made for a moment kept carelessly to come back as a different one.

    Scenario: Events of two kinds are read back as the kinds they were
      Given an event store in Postgres
      And a stream nobody has written to
      And an event called "opened"
      And an event of the other kind called "moved"
      When the events are appended expecting version 0
      And the stream is read back
      Then the first event is of the example kind
      And the second event is of the other kind

    Scenario: An event says when it happened, whatever time zone the database keeps
      Given an event store in Postgres
      And the database keeps time in "Pacific/Auckland"
      And a stream nobody has written to
      And an event called "opened"
      When the events are appended expecting version 0
      And the stream is read back
      Then the first event is "opened"
      And it happened at the moment the event was created with

  Rule: A stream is read back in the order it happened, however the database holds it

    A table holds its rows in whatever order suits it. Rows written one after
    another usually come back the way they went in, which is how a store that
    forgot to ask for them in order would pass every other scenario here. But
    a restore, maintenance or a table grown large can hold them in any order at
    all, so a stream is read back by its versions — and that is checked against
    rows kept out of order, going around the store, where luck cannot help.

    Scenario: Events kept out of order are read back in the order they happened
      Given an event store in Postgres
      And a stream nobody has written to
      And the event "later" is kept as the stream's second, going around the store
      And the event "earlier" is kept as the stream's first, going around the store
      When the stream is read back
      Then the first event is "earlier"
      And the second event is "later"

  Rule: A null character is left out of what is kept

    Postgres keeps a null character neither in text nor in what an event
    says, and refuses the whole append instead, so the command that made the
    event fails as the server failing and what it recorded is lost. The site
    leaves them out of what it is sent before any route reads it
    (`errors.feature`), and the store leaves them out as well, so that one the
    site let in some other way, from what it reads elsewhere or a way in
    nobody has thought of, never stands between an event and being kept.
    Left out and not refused, for the same reason as there: nobody means one,
    and nobody could find one to take it out.

    It keeps the store's own record clean and no more. The read models are
    given each event as the command made it, and one that writes the same
    text is refused all the same, failing the command; what keeps a command
    from being lost is that the site never lets one in.

    Scenario: An event saying something with a null character in it is appended
      Given an event store in Postgres
      And a stream nobody has written to
      And an event called "opened" with a null character in what it says
      When the events are appended expecting version 0
      Then appending is accepted

    Scenario: An event saying something with a null character in it is read back without it
      Given an event store in Postgres
      And a stream nobody has written to
      And an event called "opened" with a null character in what it says
      And the events are appended expecting version 0
      When the stream is read back
      Then the first event is "opened"

  Rule: An event the store cannot read back is refused, before it is written and when it is read

    An event is kept for good, so one the store would not know how to read back
    is refused before it is written, rather than found years later by whatever
    needs it. An append holding such an event appends none of it — and not by
    leaving the transaction to undo whatever it got as far as. A command can be
    told its append was refused and carry on, and would then commit a stream
    with part of the append in it.

    A stream holding an event of a kind the store no longer knows is refused
    whole when it is read. A stream is read to rebuild the thing it belongs to,
    and a thing rebuilt from part of its history is a thing that never existed.

    Scenario: An event of a kind the store cannot read back is refused
      Given an event store in Postgres that does not know the other kind
      And a stream nobody has written to
      And an event of the other kind called "moved"
      When the events are appended expecting version 0
      Then appending is refused with "EventStore.UnknownEvent"

    Scenario: An append holding one event the store cannot read back appends none of them
      Given an event store in Postgres that does not know the other kind
      And a mediator whose commands run in a transaction
      And a stream nobody has written to
      And an event called "opened"
      And an event of the other kind called "moved"
      And a handler registered for the example command that appends the events expecting version 0
      And the handler carries on when the append is refused
      When the example command is sent
      And the stream is read back
      Then it holds no events

    Scenario: A stream holding an event of a kind the store does not know is refused when read
      Given an event store in Postgres
      And a stream nobody has written to
      And an event called "opened"
      And an event of the other kind called "moved"
      And the events are appended expecting version 0
      And another event store in Postgres that does not know the other kind
      When the stream is read back through the other store
      Then reading it back is refused with "EventStore.UnknownEvent"

  Rule: An append is part of the command that made it

    The store has no connection of its own. It asks for the one the command it
    is serving is running on, as everything a command touches does, so what it
    appends is committed with everything else the command did or rolled back
    with it. Otherwise the events could say something happened that the read
    models, rolled back, say did not.

    Scenario: What a command appended is kept once it has answered
      Given an event store in Postgres
      And a mediator whose commands run in a transaction
      And a stream nobody has written to
      And an event called "opened"
      And a handler registered for the example command that appends the events expecting version 0
      When the example command is sent
      And the stream is read back
      Then the first event is "opened"
      And there are no more events

    Scenario: What a command appended is not kept when it fails
      Given an event store in Postgres
      And a mediator whose commands run in a transaction
      And a stream nobody has written to
      And an event called "opened"
      And a handler registered for the example command that appends the events expecting version 0
      And the handler fails after appending the events
      When the example command is sent
      And the stream is read back
      Then it holds no events

    Scenario: Appending when no command is underway is refused
      Given an event store in Postgres
      And a stream nobody has written to
      And an event called "opened"
      When the events are appended with no command underway
      Then appending is refused with "UnitOfWork.NothingUnderway"

  Rule: Of two commands appending to one stream at once, only one succeeds

    In memory, one append always finishes before the next begins. In Postgres,
    two commands can each read a stream at version 2, each decide what happens
    next, and each append expecting 2, at the same moment. Only one of them can
    be right about the stream it decided from.

    The second to arrive waits for the first to finish, finds version 2 already
    taken, and is refused with the same code as any other append expecting a
    version the stream is not at. Not with a database error: a caller retries on
    a concurrency refusal, and would not know to retry on anything else. Nor
    with its command's transaction spoiled: the command can read the stream
    again in it, and decide again from what it now finds.

    Scenario: The second of two appends expecting the same version is refused
      Given an event store in Postgres
      And a mediator whose commands run in a transaction
      And a stream holding 2 events
      And an event called "raced"
      And a handler registered for the example command that appends the events expecting version 2
      And the handler waits for the other command before appending
      When two example commands are sent at the same time
      Then sending one of them is refused with "EventStore.Concurrency"

    Scenario: A command whose append loses a race can read the stream again
      Given an event store in Postgres
      And a mediator whose commands run in a transaction
      And a stream holding 2 events
      And an event called "raced"
      And a handler registered for the example command that appends the events expecting version 2
      And the handler reads the stream again when its append is refused
      When the example command is sent while another append to the stream is underway
      Then the command refused read the stream again, finding 3 events

    Scenario: The stream holds only what the first append added
      Given an event store in Postgres
      And a mediator whose commands run in a transaction
      And a stream holding 2 events
      And an event called "raced"
      And a handler registered for the example command that appends the events expecting version 2
      And the handler waits for the other command before appending
      When two example commands are sent at the same time
      And the stream is read back
      Then the third event is "raced"
      And there are no more events

  Rule: Each event is given a number by the database, in the order it was kept

    A stream and a version say which event it is, and say nothing of where it
    is among every event the store has. A number the database gives each event
    as it is kept, which only goes up, does: somebody who has read as far as
    a number can ask for what came after it, without comparing every stream.
    It is the database's, and not the store's, so that it is given in whatever
    order the events are really kept in, whichever process kept them.

    Scenario: An event kept is given a number
      Given an event store in Postgres
      And a stream nobody has written to
      And an event called "opened"
      When the events are appended expecting version 0
      Then the first event of the stream is numbered

    Scenario: Events are numbered in the order they were kept
      Given an event store in Postgres
      And a stream nobody has written to
      And an event called "opened"
      And an event of the other kind called "moved"
      When the events are appended expecting version 0
      Then the second event of the stream is numbered after the first
