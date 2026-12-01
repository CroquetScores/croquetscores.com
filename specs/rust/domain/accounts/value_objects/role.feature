Feature: The roles an account can hold

  An account can hold three roles, Administrator, AC World Ranking Officer and
  GC World Ranking Officer (`addRole.feature`). The two officers are apart
  because the people who look after Association Croquet's world rankings are
  not those who look after Golf Croquet's. Each is kept in the account's
  stream by a spelling of its own, "administrator", "ac-world-ranking-officer"
  and "gc-world-ranking-officer", and that spelling is
  kept for good: a stream written years ago has to be read back as it was
  written, so a role once kept is never spelled another way.

  What is read back from a stream came from a table something else could have
  written to, so a kept role is taken exactly as it is written and anything
  that is not one of the three is not a role, rather than the nearest one.
  "Administrator" is how a reader sees the role, not how it is kept.

  This is the old site's behaviour, held to the same scenarios in the same words,
  and the port has to keep the same and refuse the same, since what it keeps is read by
  the old site after a rollback. A character that cannot be seen is written \u and four
  hexadecimal digits, and a line break \n.

  Rule: There are three roles

    Scenario: Every role is listed
      When every role is listed
      Then there are 3 roles

    Scenario Outline: Each role is among them
      When every role is listed
      Then "<kept>" is one of the roles

      Examples:
        | kept                     |
        | administrator            |
        | ac-world-ranking-officer |
        | gc-world-ranking-officer |

  Rule: A role is read back only as it is kept

    Scenario Outline: A role as it is kept is a role
      When "<kept>" is read back as a role
      Then it is a role

      Examples:
        | kept                     |
        | administrator            |
        | ac-world-ranking-officer |
        | gc-world-ranking-officer |

    Scenario Outline: Anything else is not a role
      When "<written>" is read back as a role
      Then it is not a role

      Examples:
        | written                  |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |
        | ac-World-ranking-officer |
        | world-ranking-officer    |
        | world ranking officer    |
        | admin                    |
        |                          |
