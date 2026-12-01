Feature: What every command says about itself

  A command is something the application is asked to change: open a
  tournament, record a game, register an account. Whatever else it asks, every
  command says when it was asked for, and who asked if anybody signed in did.
  Both are decided once, at the edge, and handed down with it. Nothing below the
  web layer reads a clock or wonders who is signed in.

  Every event says which account caused it, whether or not anybody signed in
  asked for the command that recorded it. So a command asked for by nobody
  leaves the account to its handler, which is the one in a position to know:
  registering an account makes the account, and uses its new id; signing in
  finds the account by its email address, and uses that one's.

  A command that cannot say when it was asked for is refused where it is made,
  before there is a command to send. That is why the mediator does not ask: by
  the time a command reaches it, it can say when.

  When it was asked for is a read-only date, and who asked, when anybody did, is
  an account's id, read as one. Neither is anything else that could be passed
  for it, and neither can be changed once the command exists, so a behaviour
  that held the command could not move who asked or when between the command
  being checked and its events being stamped.

  This feature is written with an example command, which exists only to exercise
  what every command has in common.

  Rule: A command says when it was asked for, and who asked if anybody did

    Scenario: A command says when it was asked for
      Given the account "account/123e4567-e89b-42d3-a456-426614174000"
      And the moment "2026-09-18T10:00:00Z"
      When the example command is made
      Then it was asked for at "2026-09-18T10:00:00.000Z"

    Scenario: A command says who asked for it
      Given the account "account/123e4567-e89b-42d3-a456-426614174000"
      And the moment "2026-09-18T10:00:00Z"
      When the example command is made
      Then it was asked for by "account/123e4567-e89b-42d3-a456-426614174000"

    Scenario: A command may be asked for by nobody signed in
      Given the moment "2026-09-18T10:00:00Z"
      When the example command is made without saying who asked for it
      Then it was asked for by nobody

  Rule: A command that cannot say when it was asked for is refused where it is made

    Scenario: A command that does not say when it was asked for is refused
      Given the account "account/123e4567-e89b-42d3-a456-426614174000"
      When the example command is made without saying when it was asked for
      Then making it is refused with "Command.RequestedAtMissing"
