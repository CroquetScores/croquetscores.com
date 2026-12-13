Feature: Telling one thing from another

  Everything that lasts — an account, a tournament, a game — is known by an id,
  and an id has to do three things. It has to say what kind of thing it names,
  so that an account's id is never mistaken for a tournament's. It has to be
  unlike every other id ever minted, without anything having to be asked first.
  And it has to be written down and read back, into a database column, a URL
  or a log line, and come back the same.

  So an id is written as the kind of thing, a slash, then a uuid in its plain
  form: thirty-six characters of lowercase hex and hyphens. That form needs no
  quoting or escaping anywhere it goes, sorts and compares as plain text, and
  is what every database and language already knows how to read.

  The uuid is random rather than drawn from the time. Nothing in the domain
  reads a clock, and an id drawn from one would be the first thing that did.

  An id cannot be altered once it is made, since one that could would name
  nothing in particular: whatever held it could point it at some other thing.
  There is nothing to say of that here beyond that nothing is given that
  changes one.

  This is the same behaviour as the old site's, which is specified in
  specs/domain/common/id. What each kind of id is called belongs to the thing
  it names, and this feature is written with an example kind, which exists only
  to exercise what every kind of id has in common. A writing is text by its
  type here, so the scenario of a writing that is not text at all has nothing
  to say.

  Rule: An id says what kind of thing it names

    Scenario: A new id begins with its kind
      Given the example kind of id
      When a new id is minted
      Then it begins with "example/"

    Scenario: The rest of a new id is a uuid in its plain form
      Given the example kind of id
      When a new id is minted
      Then the rest of it is a uuid in its plain form

  Rule: No two ids minted are alike

    Scenario: Two new ids differ
      Given the example kind of id
      When a new id is minted
      And another new id is minted
      Then the two ids differ

  Rule: The uuid of an id can be had without its kind

    The part of an id after its kind is what some places want on their own: an
    address that names a thing by it, or a slug that nothing else can be found
    at, since no other id has it. It is the same whether the id is held as an
    id or only as the text it is written as, as it is in a page that was handed
    a row of a read model.

    Scenario: An id gives its uuid
      Given the example kind of id
      When an id is read from "example/123e4567-e89b-42d3-a456-426614174000"
      Then its uuid is "123e4567-e89b-42d3-a456-426614174000"

    Scenario: A writing gives its uuid
      When the uuid is taken from the writing "example/123e4567-e89b-42d3-a456-426614174000"
      Then the uuid taken is "123e4567-e89b-42d3-a456-426614174000"

    Scenario: A writing with no kind is answered whole
      When the uuid is taken from the writing "123e4567-e89b-42d3-a456-426614174000"
      Then the uuid taken is "123e4567-e89b-42d3-a456-426614174000"

  Rule: An id written down reads back as the same id

    Scenario: An id read from its own writing is the same id
      Given the example kind of id
      And a new id
      When it is written down
      And an id is read from what was written
      Then the two ids are the same

    Scenario: An id read from a writing is written the same way
      Given the example kind of id
      When an id is read from "example/123e4567-e89b-42d3-a456-426614174000"
      And it is written down
      Then what was written is "example/123e4567-e89b-42d3-a456-426614174000"

    Scenario: Two ids read from the same writing are the same
      Given the example kind of id
      When an id is read from "example/123e4567-e89b-42d3-a456-426614174000"
      And another id is read from "example/123e4567-e89b-42d3-a456-426614174000"
      Then the two ids are the same

    Scenario: Two ids read from different writings differ
      Given the example kind of id
      When an id is read from "example/123e4567-e89b-42d3-a456-426614174000"
      And another id is read from "example/123e4567-e89b-42d3-a456-426614174001"
      Then the two ids differ

  Rule: Only a writing of this kind, in this form, is read

    An id is compared as the text it is written in, so anything read back has
    to be written exactly as it would have been minted. A copy in capitals
    would be a different id from the one it was copied from, and is refused
    rather than quietly corrected.

    Scenario Outline: A writing that is not of this kind is refused
      Given the example kind of id
      When an id is read from "<writing>"
      Then it is refused for breaking "Id.WrongKind"

      Examples:
        | writing                                           | because                   |
        | account/123e4567-e89b-42d3-a456-426614174000      | it is another kind        |
        | 123e4567-e89b-42d3-a456-426614174000              | it has no kind            |
        | examples/123e4567-e89b-42d3-a456-426614174000     | its kind is longer        |
        | Example/123e4567-e89b-42d3-a456-426614174000      | its kind is in capitals   |
        | example                                           | it is the kind alone      |
        |                                                   | it is empty               |

    Scenario Outline: A writing whose uuid is not in its plain form is refused
      Given the example kind of id
      When an id is read from "<writing>"
      Then it is refused for breaking "Id.Malformed"

      Examples:
        | writing                                           | because                              |
        | example/not-a-uuid                                | it is no uuid                        |
        | example/123E4567-E89B-42D3-A456-426614174000      | it is in capitals                    |
        | example/                                          | there is nothing after the kind      |
        | example/123e4567-e89b-42d3-a456-42661417400       | it is one short                      |
        | example/123e4567-e89b-42d3-a456-4266141740000     | it is one long                       |
        | example/123e4567e89b42d3a456426614174000          | it has no hyphens                    |
        | example/123e4567-e89b-42d3-a456-42661417400g      | it is not hex                        |
        | example/123e4567-e89b-42d3-a456-426614174000/x    | it goes on after the uuid            |
        | example//123e4567-e89b-42d3-a456-426614174000    | there are two slashes                |

    Scenario: An id can be read after a reading that was refused
      Given the example kind of id
      When an id is read from "example/not-a-uuid"
      And an id is read from "example/123e4567-e89b-42d3-a456-426614174000"
      Then it is not refused
