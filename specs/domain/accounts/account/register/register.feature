Feature: Registering an account

  An account begins as an email address and nothing else. Registering asks for
  no name and no password, because whoever registers has not yet shown the
  address is theirs, and anything kept of what they typed would be kept for
  whoever does turn out to own it: a stranger who registered somebody else's
  address first would have chosen the name on their account, and the password
  to it. So an account begins unconfirmed, unnamed and with no password, and
  is given all three at once, by whoever follows the link sent to the address
  and says who they are (`confirm.feature`).

  The account's own id is given it by whatever registers it, and names its
  stream. Registering is the account's first event, and says everything the
  account began with. Registering is also given a keyed hash of the email
  address, made by whatever registers the account, since the key is the site's
  and not the domain's, and says it, so that anything finding accounts by
  their address can be made from the events alone.

  An account is registered once. Registering its address again, confirmed or
  not, changes nothing about it: what is sent to the address instead is
  specified with registering.

  This is the old site's behaviour, held to the same scenarios in the same words, except
  that a step carries one thing (a moment is said in milliseconds, and what an account is
  given beside its address, a name or a hash or a reference, is said on its own), and the
  port has to keep the same and refuse the same, since what it keeps is read by the old site
  after a rollback. A character that cannot be seen is written \u and four hexadecimal
  digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1789812000000 milliseconds after the start of 1970

  Rule: Registering begins an account with an email address and nothing else

    Scenario: Registering records that the account was registered
      When an account is registered at "someone@example.com"
      Then it has recorded 1 event
      And the first thing it recorded is its registering

    Scenario: A registered account is reached at the address it was registered at
      When an account is registered at "someone@example.com"
      Then the account is reached at "someone@example.com"

    Scenario: A registered account is not yet confirmed
      When an account is registered at "someone@example.com"
      Then the account is not confirmed

    Scenario: A registered account is not yet called anything
      When an account is registered at "someone@example.com"
      Then the account has no name

    Scenario: A registered account has no password yet
      When an account is registered at "someone@example.com"
      Then the account has no password

    Scenario Outline: A registered account holds no role
      When an account is registered at "someone@example.com"
      Then the account does not hold the role "<role>"

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

    Scenario: Registering records the hash of the email address it was given
      Given the email address hash "hash-of-someone"
      When an account is registered at "someone@example.com"
      Then its registering says the email address hash "hash-of-someone"

  Rule: An account rebuilt from its stream is as registering left it

    Scenario: An account rebuilt from its registering is reached where it was registered
      Given a stream where an account was registered at "someone@example.com"
      When the account is rebuilt from the stream
      Then the account is reached at "someone@example.com"

    Scenario: An account rebuilt from its registering is not confirmed
      Given a stream where an account was registered at "someone@example.com"
      When the account is rebuilt from the stream
      Then the account is not confirmed

    Scenario: An account rebuilt from its registering has no name
      Given a stream where an account was registered at "someone@example.com"
      When the account is rebuilt from the stream
      Then the account has no name

    Scenario: An account rebuilt from its registering has no password
      Given a stream where an account was registered at "someone@example.com"
      When the account is rebuilt from the stream
      Then the account has no password

  Rule: A stream that did not begin by registering the account is not an account's

    Every account's stream begins by registering it, or by bringing it over, so one that does
    not was never an account's, and the old site finds out when something asks the account where
    it is reached, and throws. Here it is found out when the account is rebuilt, and refused,
    and not made into half of an account.

    Scenario: A stream that begins with something other than registering is refused
      Given a stream that begins with the account being forgotten
      When the account is rebuilt from the stream
      Then it is refused for breaking "Account.NotRegistered"

    Scenario: No stream at all is no account's
      When the account is rebuilt from the stream
      Then it is refused for breaking "Account.NotRegistered"

  Rule: A stream with something in it that cannot be read is refused

    The old site refuses to read what was kept when an address, a name, a moment, a scope or a
    limit in it is not what it would have made, and so does this, whole, rather than making
    half of an account from what could be read.

    Scenario: An address that cannot be read is refused
      Given a stream where an account was registered at "someone@example.com"
      And the last thing kept has the email address "nonsense"
      When the account is rebuilt from the stream
      Then it is refused for breaking "Account.Unreadable"

    Scenario: A moment that cannot be read is refused
      Given a stream where an account was registered at "someone@example.com"
      And the last thing kept has the moment "yesterday"
      When the account is rebuilt from the stream
      Then it is refused for breaking "Account.Unreadable"

    Scenario: A name that cannot be read is refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the last thing kept has the name ""
      When the account is rebuilt from the stream
      Then it is refused for breaking "Account.Unreadable"

    Scenario: A scope that cannot be read is refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the last thing kept has the scope "write"
      When the account is rebuilt from the stream
      Then it is refused for breaking "Account.Unreadable"

    Scenario: Limits that cannot be read are refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the last thing kept has 0 requests a minute
      When the account is rebuilt from the stream
      Then it is refused for breaking "Account.Unreadable"
