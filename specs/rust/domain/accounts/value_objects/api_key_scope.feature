Feature: What a key may do

  A key either only reads, or reads and writes. Its scope is kept in an event by a spelling of
  its own, "read" or "read-and-write", and once kept is spelled that way for good, since a
  stream written years ago has to be read back as it was written. Every key may read, and one
  may write only where its scope says so.

  A scope is read from what was kept exactly as it is written, in the same case and the same
  words, and nothing else is one: not another case, not another word, and not nothing.

  This is the old site's behaviour. The old site has no scenarios of its own for it, so these are
  written against its code, which was asked each of them, and the port has to keep the same and
  refuse the same, since what it keeps is read by the old site after a rollback.

  Rule: There are two scopes

    Scenario Outline: A scope as it is kept is a scope
      When the api key scope "<scope>" is made
      Then it is not refused

      Examples:
        | scope          |
        | read           |
        | read-and-write |

    Scenario Outline: Anything else is no scope
      When the api key scope "<scope>" is made
      Then it is refused for breaking "ApiKeyScope.Unknown"

      Examples:
        | scope           |
        | Read             |
        | READ-AND-WRITE   |
        | write            |
        | read and write   |
        | read\\u0020      |
        | \\u0020read      |
        | read_and_write   |
        |                  |

  Rule: Every key may read, and only one that is told so may write

    Scenario: A key of the read scope may read
      When the api key scope "read" is made
      Then the key may read

    Scenario: A key of the read scope may not write
      When the api key scope "read" is made
      Then the key may not write

    Scenario: A key of the read-and-write scope may read
      When the api key scope "read-and-write" is made
      Then the key may read

    Scenario: A key of the read-and-write scope may write
      When the api key scope "read-and-write" is made
      Then the key may write

  Rule: A scope is kept as it is spelled

    Scenario Outline: A scope's code is the spelling it is kept by
      When the api key scope "<scope>" is made
      Then the api key scope's code is "<scope>"

      Examples:
        | scope          |
        | read           |
        | read-and-write |
