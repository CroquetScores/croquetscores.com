Feature: Setting a new password on an account

  A reader who has forgotten their password is sent a link that sets a new one
  (`forgot_password.feature`), and a reader signed in who knows the one they
  have can change it (`change_password.feature`). The account records both the
  same way, since both are somebody choosing the password it is signed in
  with, and whether that somebody was entitled to is decided before the
  account is asked. What the account keeps of it is the new hash and the
  moment it was set, which is when somebody last chose the password the
  account is signed in with.

  An account confirmed with no password, as one confirmed by signing in with
  Google is, is given one the same way: it has been confirmed, so somebody has
  shown they read mail at the address, and until a password is set on it
  nobody has chosen one.

  An account that has not been confirmed is refused with
  `Account.NotConfirmed`: it has no password to replace, and giving it one
  here would let somebody who never showed they read mail at the address have
  an account at it. A forgotten account is refused with `Account.Forgotten`,
  as it is for everything else.

  A moment is said in milliseconds, and what an account is given beside its
  address, a name or a hash or a reference, is said on its own. A character that
  cannot be seen is written \u and four hexadecimal digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1789812000000 milliseconds after the start of 1970

  Rule: A new password replaces whatever hash the account had, and says when

    Scenario: Setting a new password records it
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then it has recorded 1 event
      And the first thing it recorded is its password being set

    Scenario: What setting a new password recorded does not hold the password
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the new password "correct horse battery staple" is set on the account
      Then what it recorded does not contain "correct horse battery staple"

    Scenario: An account rebuilt after a new password was set has the new hash
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a new password was set on the account
      When the account is rebuilt from the stream
      Then the account's password hash is the one it was set with

    Scenario: An account knows when its password was set
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the moment 1789815600000 milliseconds after the start of 1970
      And a new password was set on the account
      When the account is rebuilt from the stream
      Then the account's password was set at "2026-09-19T11:00:00.000Z"

    Scenario: An account knows when confirming gave it its password
      Given a stream where an account was registered at "someone@example.com"
      And the moment 1789813800000 milliseconds after the start of 1970
      And its email address was confirmed as "Sam Someone"
      When the account is rebuilt from the stream
      Then the account's password was set at "2026-09-19T10:30:00.000Z"

    Scenario: A new password can be set on an account confirmed with no password
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed with no password
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then the account's password hash is the one it was set with

    Scenario: An account confirmed with no password knows no moment its password was set
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed with no password
      When the account is rebuilt from the stream
      Then the account's password was never set

    Scenario: Setting a new password on an account that is not confirmed is refused
      Given a stream where an account was registered at "someone@example.com"
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then it is refused for breaking "Account.NotConfirmed"

    Scenario: Setting a new password on a forgotten account is refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And it was forgotten
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then it is refused for breaking "Account.Forgotten"

  Rule: A new password in place of one the account had revokes every key it has

    A new password chosen in place of the one an account had is its owner
    making sure that only the new password signs in to it, and a key made
    before is a way in that the old password stood behind. So every key the
    account has is revoked with it, recorded after the password, and its
    maker makes new keys where they still want them. A key revoked already is
    left as it is.

    Scenario: Setting a new password revokes the account's key
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then the key is revoked

    Scenario: Setting a new password revokes every key the account has
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And a second key labelled "Scoreboard" was made
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then every key the account has is revoked

    Scenario: Each key revoked is recorded with the password
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And a second key labelled "Scoreboard" was made
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then it has recorded 3 events

    Scenario: The password is recorded before the keys
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then the first thing it recorded is its password being set

    Scenario: The keys revoked stay in the account's list
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And a second key labelled "Scoreboard" was made
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then the account holds 2 keys

    Scenario: A key revoked already is not revoked again
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the key was revoked
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then it has recorded 1 event

  Rule: A first password, on an account that had none, leaves its keys as they are

    An account confirmed with no password, as one confirmed by signing in with
    Google is, replaces nothing when it is given one, and its owner has shut
    nobody out by it.

    Scenario: Setting a first password leaves the account's key unrevoked
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed with no password
      And a key labelled "CroquetUniverse" was made
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then the key is not revoked

    Scenario: Setting a first password records only the password
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed with no password
      And a key labelled "CroquetUniverse" was made
      And the account is rebuilt from the stream
      When a new password is set on the account
      Then it has recorded 1 event
