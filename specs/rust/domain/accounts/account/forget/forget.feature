Feature: Forgetting an account

  Forgetting is recorded as an event that holds nothing about the person,
  alongside rewriting the events that hold the account's name, email address
  and Google account: the rewriting replaces what is kept of them, and the
  event is what tells every read model to stop finding the account by what it
  holds, such as the row it is found by. A forgotten account
  cannot be signed in to, confirmed, registered again, have its password
  hashed again or be given a new one, or have a role added or removed, with
  `Account.Forgotten`; each of those refusals is specified with what it
  refuses. Its email address is free for a new account instead. An account is
  forgotten once: forgetting it again records nothing, so that whatever acts
  on its being forgotten acts once.

  A forgotten account holds no role, whatever it held before. Nobody can sign
  in to it to use one, but whatever asks an account what it may do should not
  have to know that to get the right answer.

  This is the old site's behaviour, held to the same scenarios in the same words, except
  that a step carries one thing (a moment is said in milliseconds, and what an account is
  given beside its address, a name or a hash or a reference, is said on its own), and the
  port has to keep the same and refuse the same, since what it keeps is read by the old site
  after a rollback. A character that cannot be seen is written \u and four hexadecimal
  digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1789812000000 milliseconds after the start of 1970

  Rule: A forgotten account is recorded as forgotten, once

    Scenario: Forgetting records it
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the account is forgotten
      Then it has recorded 1 event
      And the first thing it recorded is its being forgotten

    Scenario: What forgetting recorded holds nothing about the person
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the account is forgotten
      Then what it recorded does not contain "Sam Someone"
      And what it recorded does not contain "someone@example.com"

    Scenario: Forgetting a forgotten account records nothing
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And it was forgotten
      And the account is rebuilt from the stream
      When the account is forgotten
      Then it has recorded 0 events

  Rule: A forgotten account holds no role

    Scenario Outline: Forgetting an account takes away its roles
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the role "<role>" was added to it
      And the account is rebuilt from the stream
      When the account is forgotten
      Then the account does not hold the role "<role>"

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

    Scenario Outline: An account rebuilt after it was forgotten holds no role
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the role "<role>" was added to it
      And it was forgotten
      When the account is rebuilt from the stream
      Then the account does not hold the role "<role>"

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

  Rule: A forgotten account has no move waiting

    An address asked for is something kept of the person, and a link carrying
    its reference should find nothing once the account is forgotten.

    Scenario: Forgetting an account spends the moves asked for
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the reference "asking-1"
      And moving it to "sam@example.org" was asked for
      And the account is rebuilt from the stream
      When the account is forgotten
      Then no move is asked for as "asking-1"

    Scenario: An account rebuilt after it was forgotten has no move waiting
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the reference "asking-1"
      And moving it to "sam@example.org" was asked for
      And it was forgotten
      When the account is rebuilt from the stream
      Then no move is asked for as "asking-1"

  Rule: A forgotten account says it is forgotten, whether or not it was confirmed

    What an account not yet confirmed cannot do, a forgotten one cannot do
    either, and being forgotten is what it is told. An account forgotten
    before anybody confirmed its address is forgotten first and unconfirmed
    second: telling whoever asked that it is waiting to be confirmed would
    send them to confirm an account that is gone.

    Scenario Outline: A forgotten account never confirmed is refused as forgotten
      Given a stream where an account was registered at "someone@example.com"
      And it was forgotten
      And the account is rebuilt from the stream
      When <asking>
      Then it is refused for breaking "Account.Forgotten"

      Examples:
        | asking                                                                                   |
        | the account's name is changed to "Samantha Someone"                                      |
        | the account is signed in to                                                              |
        | a new password is set on the account                                                     |
        | the Google account "google-subject-1" is linked to the account                           |
        | the role "Administrator" is added to the account                                         |

    Scenario: A forgotten account never confirmed is refused as forgotten when moving it is asked for
      Given a stream where an account was registered at "someone@example.com"
      And it was forgotten
      And the account is rebuilt from the stream
      And the reference "asking-1"
      When moving the account to "sam@example.org" is asked for
      Then it is refused for breaking "Account.Forgotten"

    Scenario: A forgotten account never confirmed is refused as forgotten when it is moved
      Given a stream where an account was registered at "someone@example.com"
      And it was forgotten
      And the account is rebuilt from the stream
      And the email address hash "hash-of-sam"
      When the account is moved to "sam@example.org"
      Then it is refused for breaking "Account.Forgotten"
