Feature: What an account is known by

  An account is known by an id, written as the word account, a slash, and a uuid
  in its plain form: thirty-six characters of lowercase hex and hyphens. What an
  id is in general is specified in specs/rust/domain/id.feature, with an example
  kind. This says that an account's id is that kind of id, written `account`,
  since every event says which account caused it and the events kept before
  there was a Rust site are read by it.

  Rule: An account's id begins with account

    Scenario: A new account's id begins with account
      When a new account id is minted
      Then it begins with "account/"

    Scenario: An account id is read from its writing and written the same way
      When an account id is read from "account/123e4567-e89b-42d3-a456-426614174000"
      Then it is written "account/123e4567-e89b-42d3-a456-426614174000"

  Rule: Only a writing of an account is read as one

    Scenario Outline: A writing that is not of an account is refused
      When an account id is read from "<writing>"
      Then it is refused for breaking "Id.WrongKind"

      Examples:
        | writing                                       | because                   |
        | tournament/123e4567-e89b-42d3-a456-426614174000 | it is another kind        |
        | 123e4567-e89b-42d3-a456-426614174000          | it has no kind            |
        | accounts/123e4567-e89b-42d3-a456-426614174000 | its kind is longer        |

    Scenario Outline: A writing of an account with a uuid that is not plain is refused
      When an account id is read from "<writing>"
      Then it is refused for breaking "Id.Malformed"

      Examples:
        | writing                                       | because                   |
        | account/123E4567-E89B-42D3-A456-426614174000  | the uuid is in capitals   |
        | account/not-a-uuid                            | it is no uuid             |
        | account/                                      | nothing follows the kind  |

    Scenario: An account id can be read after a reading that was refused
      When an account id is read from "account/not-a-uuid"
      And an account id is read from "account/123e4567-e89b-42d3-a456-426614174000"
      Then it is not refused
