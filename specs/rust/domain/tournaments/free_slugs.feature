Feature: Finding a slug that nothing else of its kind has

  A thing of a tournament is found at a slug made from its name: a note at
  "2026/ac/spring-open/notes/lunch-is-at-noon". Two names that are not the same can
  make the same slug, and two things may even have the same name, so a slug another
  thing of the tournament has is followed by "-01", then "-02", up to "-99", each
  written in two digits, and should all of them be taken, by the thing's id's own
  characters, which nothing else has and so are never taken.

  A slug that is taken stays taken, a deleted thing's included, so that a link kept
  to it never leads to another thing. That is for whatever adds the thing, which is
  told which slugs the tournament's other things have and says them here: this is
  only the search, and it knows no more of a thing than its slug and its id.

  This is the old site's behaviour, and the port has to find the same slug, since a
  slug is kept in the event that adds a thing and the link to it is read by the old
  site after a rollback.

  Rule: A thing is found at its own slug where nothing else has it

    Scenario: Nothing is taken
      Given the slug "lunch"
      And the id "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the first free slug is found
      Then the slug found is "lunch"

    Scenario Outline: A slug that is only like it is not it
      Given the slug "lunch"
      And the id "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And "<taken>" is taken
      When the first free slug is found
      Then the slug found is "lunch"

      Examples:
        | taken     | because                                         |
        | dinner    | it is another slug                              |
        | lunch-01  | its numbered one is taken, and it is not        |
        | lunch-1   | the number is written in two digits             |
        | lunch-100 | the numbers stop at 99                          |

  Rule: A slug another has is followed by the first number nobody has

    Scenario: Its own slug is taken
      Given the slug "lunch"
      And the id "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And "lunch" is taken
      When the first free slug is found
      Then the slug found is "lunch-01"

    Scenario: The next after a taken number
      Given the slug "lunch"
      And the id "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And "lunch" is taken
      And "lunch-01" is taken
      When the first free slug is found
      Then the slug found is "lunch-02"

    Scenario: The first number nobody has, and not the next after the highest
      Given the slug "lunch"
      And the id "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And "lunch" is taken
      And "lunch-01" is taken
      And "lunch-03" is taken
      When the first free slug is found
      Then the slug found is "lunch-02"

    Scenario: The last number
      Given the slug "lunch"
      And the id "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And "lunch" is taken
      And the first 98 slugs numbered after it are taken
      When the first free slug is found
      Then the slug found is "lunch-99"

  Rule: Should every one be taken, the thing's id's own characters are the slug

    Scenario: All of its numbers are taken
      Given the slug "lunch"
      And the id "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And "lunch" is taken
      And the first 99 slugs numbered after it are taken
      When the first free slug is found
      Then the slug found is "lunch-0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: Its own characters are always the last it is tried at
      Given the slug "lunch"
      And the id "manager-note/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the slugs it may be found at are listed
      Then there are 101 of them
      And the first is "lunch"
      And the second is "lunch-01"
      And the one before the last is "lunch-99"
      And the last is "lunch-0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
