Feature: Bringing an account over from the old site

  An account brought over from the old site does not begin the way a
  registered one does (`register.feature`). It was somebody's before this site
  was, so it begins with the name it had there, the hash of the password it
  had there, marked as the old site's, and confirmed: its owner gets in with
  the password they already have, and a link to confirm would ask them to
  choose a name and a password they chose long ago. Being brought over is an
  event of its own, and an account's first, as registering is.

  This is the old site's behaviour, held to the same scenarios in the same words, except
  that a step carries one thing (a moment is said in milliseconds, and what an account is
  given beside its address, a name or a hash or a reference, is said on its own), and the
  port has to keep the same and refuse the same, since what it keeps is read by the old site
  after a rollback. A character that cannot be seen is written \u and four hexadecimal
  digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1789812000000 milliseconds after the start of 1970

  Rule: An account brought over from the old site begins named, confirmed, and with its old password

    Scenario: Bringing an account over records it
      Given the name "Sam Someone"
      When an account is brought over at "someone@example.com"
      Then it has recorded 1 event
      And the first thing it recorded is its being brought over

    Scenario: An account brought over is called what it was called there
      Given the name "Sam Someone"
      When an account is brought over at "someone@example.com"
      Then the account is called "Sam Someone"

    Scenario: An account brought over is reached at the address it had there
      Given the name "Sam Someone"
      When an account is brought over at "someone@example.com"
      Then the account is reached at "someone@example.com"

    Scenario: An account brought over is confirmed
      Given the name "Sam Someone"
      When an account is brought over at "someone@example.com"
      Then the account is confirmed

    Scenario: An account brought over has the password hash it had there
      Given the name "Sam Someone"
      And the password hash "hash-from-the-old-site"
      When an account is brought over at "someone@example.com"
      Then the account's password hash is "hash-from-the-old-site"

    Scenario Outline: An account brought over holds no role
      Given the name "Sam Someone"
      When an account is brought over at "someone@example.com"
      Then the account does not hold the role "<role>"

      Examples:
        | role                     |
        | Administrator            |
        | AC World Ranking Officer |
        | GC World Ranking Officer |

    Scenario: Being brought over records the hash of the email address it was given
      Given the name "Sam Someone"
      And the email address hash "hash-of-someone"
      When an account is brought over at "someone@example.com"
      Then its being brought over says the email address hash "hash-of-someone"

    Scenario: An account rebuilt from its being brought over is confirmed
      Given the name "Sam Someone"
      And a stream where an account was brought over at "someone@example.com"
      When the account is rebuilt from the stream
      Then the account is confirmed
