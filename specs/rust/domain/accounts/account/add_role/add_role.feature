Feature: Adding a role to an account

  An account can hold three roles: Administrator, AC World Ranking Officer and
  GC World Ranking Officer. Each lets whoever holds it do something an account
  without it cannot, and each is held or not on its own: holding one says
  nothing about the others.

  Adding a role is an event of its own, saying which role was added, so that
  rebuilding the account from its stream gives the roles it holds now. Unlike
  every other account event, it is caused by somebody other than whoever the
  account is: a role is given, not taken, so what is recorded says who gave
  it. Whether whoever asks may give it is not the account's to decide, since
  the account knows nothing of anyone else's roles; that is specified with
  the command that asks.

  An account brought over from the old site begins with no role, whatever it
  held there, and is given the roles it keeps the same way, by whatever
  brings it over: being brought over says what the account was, and a role
  is something given to it here.

  An account holds a role once: adding a role it already holds records
  nothing, so that a request sent twice leaves one event and not two.

  An account whose email address is not confirmed is refused with
  `Account.NotConfirmed`: nobody has yet shown that the address is theirs, and
  a role given to it would be given to whoever turns out to own it. A
  forgotten account is refused with `Account.Forgotten`, as it is for
  everything else.

  This is the old site's behaviour, held to the same scenarios in the same words, except
  that a step carries one thing (a moment is said in milliseconds, and what an account is
  given beside its address, a name or a hash or a reference, is said on its own), and the
  port has to keep the same and refuse the same, since what it keeps is read by the old site
  after a rollback. A character that cannot be seen is written \u and four hexadecimal
  digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1789812000000 milliseconds after the start of 1970
    And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"

  Rule: Adding a role records it, and the account then holds it

    Scenario Outline: Adding a role records it
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the role "<role>" is added to the account
      Then it has recorded 1 event
      And the first thing it recorded is its being given a role

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

    Scenario Outline: What adding a role recorded says which role was added
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the role "<role>" is added to the account
      Then its being given a role says the role "<role>"

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

    Scenario: What adding a role recorded says who gave it
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the role "Administrator" is added to the account
      Then what it recorded was caused by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario Outline: An account a role was added to holds it
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the role "<role>" is added to the account
      Then the account holds the role "<role>"

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

    Scenario Outline: A role is added to an account brought over from the old site
      Given the name "Sam Someone"
      And a stream where an account was brought over at "someone@example.com"
      And the account is rebuilt from the stream
      When the role "<role>" is added to the account
      Then the account holds the role "<role>"

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

    Scenario Outline: An account rebuilt after a role was added holds it
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the role "<role>" was added to it
      When the account is rebuilt from the stream
      Then the account holds the role "<role>"

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

  Rule: Holding one role says nothing about the others

    Scenario Outline: Adding one role does not add the other
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the role "<added>" is added to the account
      Then the account does not hold the role "<other>"

      Examples:
        | added                    | other                    |
        | Administrator            | AC World Ranking Officer |
        | AC World Ranking Officer | Administrator            |
        | AC World Ranking Officer | GC World Ranking Officer |
        | GC World Ranking Officer | AC World Ranking Officer |

    Scenario: An account can hold both roles
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the role "Administrator" was added to it
      And the role "AC World Ranking Officer" was added to it
      When the account is rebuilt from the stream
      Then the account holds the role "Administrator"
      And the account holds the role "AC World Ranking Officer"

  Rule: A role is added once

    Scenario Outline: Adding a role the account holds records nothing
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the role "<role>" was added to it
      And the account is rebuilt from the stream
      When the role "<role>" is added to the account
      Then it has recorded 0 events

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

  Rule: A role is added only to a confirmed account that is not forgotten

    Scenario: Adding a role to an account that is not confirmed is refused
      Given a stream where an account was registered at "someone@example.com"
      And the account is rebuilt from the stream
      When the role "Administrator" is added to the account
      Then it is refused for breaking "Account.NotConfirmed"

    Scenario: Adding a role to an account that is not confirmed records nothing
      Given a stream where an account was registered at "someone@example.com"
      And the account is rebuilt from the stream
      When the role "Administrator" is added to the account
      Then it has recorded 0 events

    Scenario: Adding a role to a forgotten account is refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And it was forgotten
      And the account is rebuilt from the stream
      When the role "Administrator" is added to the account
      Then it is refused for breaking "Account.Forgotten"
