@postgres
Feature: Running a command inside one transaction

  Everything a command changes stands or falls together. The events it
  recorded, the read models those events drive, whatever a repository wrote on
  the way through: all of it, or none of it. So a command is run inside a
  transaction on one connection, opened before the handler is given the command
  and finished once the handler has answered — committed when it answered,
  rolled back when it failed. A command that failed left nothing behind.

  Whoever needs that connection asks for it rather than being handed it. A
  repository, the event store and a projection all ask, and all get the
  connection belonging to the request being served, because a second connection
  would be a second transaction: half of the command could then commit while
  the other half rolled back, and the events would say one thing while the read
  models said another.

  This is the command side. A query is run inside a transaction too, a read-only
  one it does not write in, and that is specified with the read-only transaction
  behaviour.

  These scenarios run against Postgres. A fake that reports it committed says
  nothing about whether anything was written, and whether anything was written
  is the whole of what is worth knowing here. They use an example command, an
  example projection the handler runs, and a place to keep notes, none of which
  mean anything: they exist only to exercise the behaviour.

  Background:
    Given a mediator whose commands run in a transaction

  Rule: A command that answers is committed

    Scenario: What the command wrote is there once it has answered
      Given a place to keep notes
      And a handler registered for the example command that writes the note "opened"
      When the example command is sent
      Then the note "opened" is there

    Scenario: What the command answered reaches the sender
      Given a handler registered for the example command that answers "recorded"
      When the example command is sent
      Then the answer is "recorded"

  Rule: A command that fails is rolled back

    Scenario: What the command wrote before it failed is not there afterwards
      Given a place to keep notes
      And a handler registered for the example command that writes the note "opened"
      And the handler fails after writing the note
      When the example command is sent
      Then no notes are there

    Scenario: The handler's failure reaches the sender unchanged
      Given a handler registered for the example command that fails
      When the example command is sent
      Then sending it fails with the handler's own failure

    Scenario: A rollback that fails does not hide the failure that caused it
      Given a handler registered for the example command that fails
      And the rollback will fail
      When the example command is sent
      Then sending it fails with the handler's own failure

  Rule: Nothing sees what a command has written until it commits

    The transaction is what makes this true, so it is also how these scenarios
    know there is one. A note written inside the command and looked for from
    another connection while the command is still running is not there to find;
    the same note looked for once the command has answered is.

    Scenario: What the command has written is not there on another connection while it runs
      Given a place to keep notes
      And a handler registered for the example command that writes the note "opened"
      And the handler looks for the note on another connection before it answers
      When the example command is sent
      Then the handler did not find the note
      And the note "opened" is there

  Rule: Everything the command touches runs on the command's connection

    Scenario: A projection runs on the connection the handler ran on
      Given a place to keep notes
      And a handler registered for the example command that writes the note "opened"
      And an example projection that writes the note "projected"
      When the example command is sent
      Then the handler and the projection ran on the same connection

    Scenario: What a projection wrote is rolled back with the command
      Given a place to keep notes
      And a handler registered for the example command that writes the note "opened"
      And an example projection that writes the note "projected"
      And the handler fails once the projection has run
      When the example command is sent
      Then no notes are there

  Rule: What is left to the end of a command is done once, before it is committed

    Some work is worth doing only when everything else is done: what is worked
    out of several changes is worked out once from all of them, and a lock that
    others may be waiting for is held for the least time. It is the command's
    work all the same, so it stands or falls with the command.

    Scenario: What was left to the end is kept with the command
      Given a place to keep notes
      And a handler registered for the example command that writes the note "opened"
      And the handler leaves the note "closed" to be written at the end
      When the example command is sent
      Then the note "closed" is there

    Scenario: What was left to the end is not done while the handler runs
      Given a place to keep notes
      And a handler registered for the example command
      And the handler leaves the note "closed" to be written at the end
      And the handler looks for the note on its own connection before it answers
      When the example command is sent
      Then the handler did not find the note

    Scenario: What was left to the end twice is done once, for both
      Given a place to keep notes
      And a handler registered for the example command
      And the handler leaves the note "closed" to be written at the end
      And the handler leaves the note "counted" to be written at the end
      When the example command is sent
      Then the note "closed and counted" is there

    Scenario: The failure of what was left to the end reaches the sender
      Given a handler registered for the example command
      And the handler leaves work to the end that fails
      When the example command is sent
      Then sending it fails with the failure of what was left to the end

    Scenario: What the command wrote is not there when what was left to the end fails
      Given a place to keep notes
      And a handler registered for the example command that writes the note "opened"
      And the handler leaves work to the end that fails
      When the example command is sent
      Then no notes are there

  Rule: A command whose commit fails did not happen

    A commit can fail on its own account, after the handler has answered — a
    constraint held back until the end is the usual way. When it does, Postgres
    undoes the transaction itself, so nothing the command wrote stands. That is
    true of any transaction rather than something this behaviour could get
    wrong, and a command run without one is caught by the scenarios on rolling
    back, so it is not asserted again here.

    What this behaviour does decide is what the sender is told. It is told the
    command failed, rather than given the answer the handler gave, because an
    answer would say the change was recorded when nothing was.

    Scenario: A commit that fails reaches the sender
      Given a handler registered for the example command that answers "recorded"
      And the commit will fail
      When the example command is sent
      Then sending it fails with the commit's own failure

  Rule: The connection is given back however the command ends

    A connection still held after the command that borrowed it has finished is
    one the next request cannot have, and enough of them is a site that has
    stopped answering. It is given back whether the command answered, failed,
    or failed on the way out.

    And it is given back with no transaction open on it. A connection handed on
    mid-transaction is worse than one never handed on at all: the next request
    to borrow it carries on inside the failed command's transaction, and its
    commit makes what the failed command wrote stand.

    Scenario: The connection is given back when the command answers
      Given a handler registered for the example command
      When the example command is sent
      Then every connection has been given back

    Scenario: The connection is given back when the command fails
      Given a handler registered for the example command that fails
      When the example command is sent
      Then every connection has been given back

    Scenario: The connection is given back when the commit fails
      Given a handler registered for the example command
      And the commit will fail
      When the example command is sent
      Then every connection has been given back

    Scenario: No transaction is left open on a connection given back after a failure
      Given a place to keep notes
      And a handler registered for the example command that writes the note "opened"
      And the handler fails after writing the note
      When the example command is sent
      Then no connection is left in a transaction

  Rule: A command that leaves its connection held is told so, unless it failed for itself

    A connection can be held past the end of the command that borrowed it, by
    something the handler started and left running. The command's transaction
    is on that connection, so it cannot be committed, and the sender is told the
    connection was still in use rather than given an answer that says the change
    was recorded. Where the handler failed, nothing was going to be committed
    anyway, and the sender is told the handler's own failure, since that is what
    went wrong: the connection still being held is a second mistake, and
    reporting it instead would hide the first.

    Scenario: A command that answers while its connection is still held is refused
      Given a handler registered for the example command that leaves its connection held
      When the example command is sent
      Then sending it is refused with "UnitOfWork.ConnectionInUse"

    Scenario: A command that fails while its connection is still held fails with its own failure
      Given a handler registered for the example command that leaves its connection held
      And the handler fails after leaving its connection held
      When the example command is sent
      Then sending it fails with the handler's own failure

  Rule: A connection belongs to the request being served, and there is none outside one

    Asking for a connection where no request is being served is a mistake in
    whatever asked — a maintenance script, or something started during a request
    and left running after it. Handing one out would be handing out a connection
    nobody is going to commit or give back, so it is refused instead.

    Scenario: Asking for a connection when nothing is being served is refused
      When the connection is asked for
      Then asking is refused with "UnitOfWork.NothingUnderway"

    Scenario: Asking for a connection once the command has answered is refused
      Given a handler registered for the example command
      When the example command is sent
      And the connection is asked for
      Then asking is refused with "UnitOfWork.NothingUnderway"

  Rule: A command may not send a command

    One command is one unit of work. A second command sent from inside the first
    would be a second unit of work sharing the first's transaction: it would
    commit only if the outer command did, and an outer rollback would undo work
    whoever sent the inner one had been told was recorded. Giving it a
    transaction of its own is no better, because the outer command could then
    fail and leave the inner one's work standing on its own.

    Where a handler wants what another command does, that work belongs
    somewhere both can reach — the domain, or a service the application names —
    rather than behind a second trip through the mediator. So it is refused
    where it is attempted, rather than quietly joined.

    Scenario: A command sent while a command is underway is refused
      Given a handler registered for the example command that sends the other command
      And a handler registered for the other command
      When the example command is sent
      Then sending it is refused with "UnitOfWork.AlreadyUnderway"
      And the other command's handler has not been called

    Scenario: A command that runs its own transactions sent while a command is underway is refused
      Given a handler registered for the example command that sends the other command
      And the other command runs its own transactions
      And a handler registered for the other command
      When the example command is sent
      Then sending it is refused with "UnitOfWork.AlreadyUnderway"
      And the other command's handler has not been called

    Scenario: The command that sent it is rolled back
      Given a place to keep notes
      And a handler registered for the example command that writes the note "opened"
      And the handler sends the other command once it has written the note
      And a handler registered for the other command
      When the example command is sent
      Then no notes are there

  Rule: Two commands at once are two transactions

    Two commands being served at the same time have nothing to do with one
    another, and neither is in a position to commit the other's work. Each has
    a connection of its own for as long as it runs.

    Scenario: Two commands sent at the same time run on connections of their own
      Given a handler registered for the example command that waits until both commands have a connection
      When two example commands are sent at the same time
      Then the two commands ran on different connections

  Rule: A command that runs its own transactions is given none

    Nearly every command wants one transaction around the whole of it, and gets
    it here without having to ask. A few cannot have it. A command that must ask
    another site something partway through would, wrapped this way, hold a
    connection open across the network for as long as that site took to answer,
    and enough of those at once leaves the site with no connections at all. Such
    a command reads what it needs, lets go of what it read on, asks, and only
    then opens the transaction it writes in — and it can only do that if nothing
    has opened one around it already, since a second transaction inside the
    first is refused.

    So a command says whether it runs its own, and one that does is passed
    straight through to its handler with nothing underway. Saying so is the
    command's rather than the handler's because this behaviour is never given
    the handler: the command is all it sees. What such a command gives up is
    everything the rest of this feature guarantees, and it takes the whole of it
    on itself, which is specified with the handler that does so.

    Scenario: A command that runs its own transactions reaches its handler with nothing underway
      Given the example command runs its own transactions
      And a handler registered for the example command that looks for a transaction
      When the example command is sent
      Then the handler found nothing underway

    Scenario: A command that says nothing is given a transaction as before
      Given a handler registered for the example command that looks for a transaction
      When the example command is sent
      Then the handler found a transaction underway

    Scenario: A command that runs its own transactions is still handled
      Given the example command runs its own transactions
      And a handler registered for the example command that answers "recorded"
      When the example command is sent
      Then the answer is "recorded"
