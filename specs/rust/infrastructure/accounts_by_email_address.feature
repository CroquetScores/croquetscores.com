@postgres
Feature: Finding an account by its email address

  Registering asks whether an address already has an account, and asking for a
  way back in asks which account an address belongs to. Neither can replay
  every account's events to find out, so a read model keeps the answer: a
  table of accounts by email address, kept by a projection as accounts are
  registered or brought over from the old site, and asked by a query.

  The table does not hold the address. It holds a keyed hash of the address in
  lower case — an HMAC, whose key is a setting like any other secret — which is
  enough to find an account by, and useless to anyone who takes the table
  without the key: a plain hash of an address can be matched by hashing
  guesses, and would tell them which addresses have accounts.

  An account that is forgotten keeps its row, with no address once its
  forgetting is projected, and a row with none is never found: the account is
  not to be found by its old address, and the address is free to be
  registered again as a new account, with a row of its own. No row is ever
  deleted, and nothing in the table says that an account is forgotten but its
  having no address: that it was is the account's key's to say.

  An address has one account at a time: the table holds each hash once, and a
  second is refused with `AccountsByEmailAddress.AddressTaken`. That is what stops two registrations
  of one new address, sent at the same moment, from each looking, finding
  nothing, and each making an account: the projection runs in the transaction
  of the append that registers, so the second append is refused with it, and
  nothing of the second account is kept.

  The hash is made when the account is registered, and carried in the event
  that says so, beside the address encrypted with the account's own key. The
  projection takes it from there rather than making it, so that rebuilding
  the read model needs no account's key: a forgotten account's key is gone,
  and its address can no longer be read to be hashed. The hash outlives
  forgetting in the event, so whoever holds the site's hash key and guesses a
  forgotten account's address can tell from the events that it was that
  account's. That is accepted: it tells them an address they already had, and
  nothing else about the person. The table gives it up with the account.

  Rebuilding is a deliberate act rather than a background one, and an
  infrastructure task rather than an application one, as SETUP.md §5 says of
  every read model: a maintenance script reads every event kept and puts the
  table together again from them. That script is not written yet, and until it
  is, only the scenarios rebuild; the application neither offers rebuilding nor
  needs it, since a read model is never behind.

  It holds whether each account is confirmed as well, for whatever gives an
  account something by its address: a role, or a part in a tournament as a
  manager or a scorer. Each may give only an account that is confirmed and
  not forgotten, and asking the table that is one query, where loading the
  account would replay every event it has, a sign-in among them for every
  time its owner signed in. An account is confirmed when its address is, or
  when it came over from the old site, where every account was, and is never
  unconfirmed afterwards.

  The projection is safe to run twice, as rebuilding the read model does:
  projecting an account's registering again changes nothing, and projecting
  it again after its forgetting leaves it forgotten.

  Background:
    Given the accounts by email address read model, with its key

  Rule: An account is found by its address, in any case

    Scenario: A registered account is found by its address
      Given an account for "someone@example.com" is registered
      When the account for "someone@example.com" is looked for
      Then it is found

    Scenario: It is found by its address in another case
      Given an account for "someone@example.com" is registered
      When the account for "Someone@Example.COM" is looked for
      Then it is found

    Scenario: An address nobody registered finds nothing
      Given an account for "someone@example.com" is registered
      When the account for "nobody@example.com" is looked for
      Then nothing is found

  Rule: An account brought over from the old site is found the same way

    An account that came over from the old site never registered here, so it
    has no registering to project. It has an address all the same, and is
    found by it exactly as a registered account is: its owner signs in with
    the password they already had, and signing in finds the account by the
    address they type.

    Scenario: An account brought over is found by its address
      Given an account for "someone@example.com" is brought over from the old site
      When the account for "someone@example.com" is looked for
      Then it is found

    Scenario: It is found by its address in another case
      Given an account for "someone@example.com" is brought over from the old site
      When the account for "Someone@Example.COM" is looked for
      Then it is found

    Scenario: An account brought over holds the address of one already registered
      Given an account for "someone@example.com" is registered
      And an account for "someone@example.com" is brought over from the old site
      Then the read model holds 1 row

  Rule: The table does not hold the address

    Scenario: No row holds the address
      Given an account for "someone@example.com" is registered
      Then no row of the read model contains "someone@example.com"

    Scenario: No row holds a plain hash of the address
      Given an account for "someone@example.com" is registered
      Then no row of the read model contains the SHA-256 of "someone@example.com"

  Rule: A forgotten account is not found, and its address can be found again

    Scenario: A forgotten account is not found by its address
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is forgotten
      When the account for "someone@example.com" is looked for
      Then nothing is found

    Scenario: A forgotten account keeps its row
      Given an account for "someone@example.com" is registered
      When the account for "someone@example.com" is forgotten
      Then the read model holds 1 row

    Scenario: A forgotten account's row holds no address
      Given an account for "someone@example.com" is registered
      When the account for "someone@example.com" is forgotten
      Then the read model holds no address hash

    Scenario: The address of a forgotten account finds the new account registered with it
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is forgotten
      And another account for "someone@example.com" is registered
      When the account for "someone@example.com" is looked for
      Then the other account is found

  Rule: A moved account is found by its new address, and its old one is free

    An account that moves to another address (`changeEmailAddress.feature`)
    keeps its one row, with the new address's hash in place of the old: it is
    the same account, found somewhere else. The old address is then no row's,
    and free to be registered again. Moving to an address that has an account
    is refused as registering one is, with
    `AccountsByEmailAddress.AddressTaken`, since that is what stops an address
    being given to two accounts by a move and a registering sent at the same
    moment.

    Scenario: A moved account is found by its new address
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is moved to "sam@example.org"
      When the account for "sam@example.org" is looked for
      Then it is found

    Scenario: A moved account is not found by its old address
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is moved to "sam@example.org"
      When the account for "someone@example.com" is looked for
      Then nothing is found

    Scenario: A moved account keeps its one row
      Given an account for "someone@example.com" is registered
      When the account for "someone@example.com" is moved to "sam@example.org"
      Then the read model holds 1 row

    Scenario: The old address finds the new account registered with it
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is moved to "sam@example.org"
      And another account for "someone@example.com" is registered
      When the account for "someone@example.com" is looked for
      Then the other account is found

    Scenario: Moving to an address that has an account is refused
      Given an account for "someone@example.com" is registered
      And another account for "sam@example.org" is registered
      When the account for "someone@example.com" is moved to "sam@example.org"
      Then it is refused with "AccountsByEmailAddress.AddressTaken"

    Scenario: Moving to the address of a forgotten account is kept
      Given an account for "someone@example.com" is registered
      And another account for "sam@example.org" is registered
      And the account for "sam@example.org" is forgotten
      When the account for "someone@example.com" is moved to "sam@example.org"
      Then it is not refused

    Scenario: A move projected twice is still found by its new address
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is moved to "sam@example.org"
      When its move is projected again
      And the account for "sam@example.org" is looked for
      Then it is found

  Rule: Projecting the same events again changes nothing

    Scenario: An account's registering projected twice is one row
      Given an account for "someone@example.com" is registered
      When its registering is projected again
      Then the read model holds 1 row

    Scenario: An account's forgetting projected twice leaves it not found
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is forgotten
      When its forgetting is projected again
      And the account for "someone@example.com" is looked for
      Then nothing is found

  Rule: An address has one account at a time

    Scenario: A second account for an address that has one is refused
      Given an account for "someone@example.com" is registered
      When another account for "someone@example.com" is registered
      Then it is refused with "AccountsByEmailAddress.AddressTaken"

    Scenario: A second account for an address in another case is refused
      Given an account for "someone@example.com" is registered
      When another account for "Someone@Example.COM" is registered
      Then it is refused with "AccountsByEmailAddress.AddressTaken"

    Scenario: A second account refused for its address leaves one row
      Given an account for "someone@example.com" is registered
      When another account for "someone@example.com" is registered
      Then the read model holds 1 row

    Scenario: A second account for the address of one forgotten is kept
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is forgotten
      When another account for "someone@example.com" is registered
      Then the read model holds 2 rows

  Rule: Only a confirmed account not forgotten is found as one that can be given something

    Scenario: An account waiting to be confirmed is not found as one that can be given something
      Given an account for "someone@example.com" is registered
      When the confirmed account for "someone@example.com" is looked for
      Then nothing is found

    Scenario: A confirmed account is found as one that can be given something
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      When the confirmed account for "someone@example.com" is looked for
      Then it is found

    Scenario: It is found as one that can be given something by its address in another case
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      When the confirmed account for "Someone@Example.COM" is looked for
      Then it is found

    Scenario: An account brought over is found as one that can be given something
      Given an account for "someone@example.com" is brought over from the old site
      When the confirmed account for "someone@example.com" is looked for
      Then it is found

    Scenario: A forgotten account is not found as one that can be given something
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the account for "someone@example.com" is forgotten
      When the confirmed account for "someone@example.com" is looked for
      Then nothing is found

    Scenario: A moved account is found as one that can be given something by its new address
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the account for "someone@example.com" is moved to "sam@example.org"
      When the confirmed account for "sam@example.org" is looked for
      Then it is found

    Scenario: A confirming projected twice is still found as one that can be given something
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      When its confirming is projected again
      And the confirmed account for "someone@example.com" is looked for
      Then it is found

    Scenario: An account brought over onto the address reserved for it is found as one that can be given something
      Given the address "someone@example.com" is reserved for a new account
      And that account is brought over from the old site at "someone@example.com"
      When the confirmed account for "someone@example.com" is looked for
      Then it is found

  Rule: The read model is rebuilt from the events alone, forgotten and moved accounts and all

    A rebuild is handed every event there is, one stream at a time, and which
    stream comes first says nothing: nothing records an order across streams,
    and a stream is named by a random uuid. So a rebuild works out which
    accounts were forgotten, and the address each account ended up at, before
    it writes a single row, and writes each row once, already marked and at its
    last address. Reading a stream and writing as it goes would refuse
    an address as taken whenever the account that has it now was read before
    the one that gave it up.

    Every scenario here says the rebuild did not fail as well as what the
    table holds afterwards, because a rebuild that fails is rolled back with
    the transaction it ran in, which leaves the table exactly as it was before
    and every other assertion true.

    Scenario: A forgotten account rebuilt is still not found
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is forgotten
      When the read model is rebuilt from the events
      And the account for "someone@example.com" is looked for
      Then it is rebuilt without failing
      And nothing is found

    Scenario: A forgotten account rebuilt keeps its row
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is forgotten
      When the read model is rebuilt from the events
      Then it is rebuilt without failing
      And the read model holds 1 row

    Scenario: The address of a forgotten account finds the new account once rebuilt
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is forgotten
      And another account for "someone@example.com" is registered
      When the read model is rebuilt from the events
      And the account for "someone@example.com" is looked for
      Then it is rebuilt without failing
      And the other account is found

    Scenario: The address of a forgotten account finds the new account whichever account's stream is read first
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is forgotten
      And another account for "someone@example.com" is registered
      When the read model is rebuilt from the events, the newest account first
      And the account for "someone@example.com" is looked for
      Then it is rebuilt without failing
      And the other account is found

    Scenario: A moved account rebuilt is found by its new address
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is moved to "sam@example.org"
      When the read model is rebuilt from the events
      And the account for "sam@example.org" is looked for
      Then it is rebuilt without failing
      And it is found

    Scenario: The address an account moved away from finds the new account registered with it, whichever stream is read first
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is moved to "sam@example.org"
      And another account for "someone@example.com" is registered
      When the read model is rebuilt from the events, the newest account first
      And the account for "someone@example.com" is looked for
      Then it is rebuilt without failing
      And the other account is found

    Scenario: A confirmed account rebuilt is found as one that can be given something
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      When the read model is rebuilt from the events
      And the confirmed account for "someone@example.com" is looked for
      Then it is rebuilt without failing
      And it is found

    Scenario: An account waiting to be confirmed rebuilt is not found as one that can be given something
      Given an account for "someone@example.com" is registered
      When the read model is rebuilt from the events
      And the confirmed account for "someone@example.com" is looked for
      Then it is rebuilt without failing
      And nothing is found

    Scenario: An account brought over rebuilt is found as one that can be given something
      Given an account for "someone@example.com" is brought over from the old site
      When the read model is rebuilt from the events
      And the confirmed account for "someone@example.com" is looked for
      Then it is rebuilt without failing
      And it is found

    Scenario: Rebuilding needs no account's key
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" is forgotten
      And every account's key is deleted
      When the read model is rebuilt from the events
      Then it is rebuilt without failing
