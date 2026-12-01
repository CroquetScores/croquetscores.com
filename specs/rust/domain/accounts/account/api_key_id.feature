Feature: What one of an account's keys is known by

  A key an account makes is known by an api key id, written as the words api-key, a slash, and a
  uuid in its plain form. It is an id like any other (what every id does is specified with the
  id) and this says only what is its own: it names a key, and nothing that names anything else
  can be read as one.

  A key's id is not the key. The id is shown in lists and used to revoke, so it says nothing
  that would let anybody act as the key.

  This is the old site's behaviour, held to the same scenarios in the same words, and the port
  has to read and write the same ids, since an id is kept in every event that names the thing
  and read by the old site after a rollback.

  Rule: An api key id names a key

    Scenario: A new api key id begins with "api-key/"
      Given the api key kind of id
      When a new id is minted
      Then it begins with "api-key/"

    Scenario: An api key id read from its writing is written the same way
      Given the api key kind of id
      When an id is read from "api-key/123e4567-e89b-42d3-a456-426614174000"
      And it is written down
      Then what was written is "api-key/123e4567-e89b-42d3-a456-426614174000"

    Scenario: An account id cannot be read as an api key id
      Given the api key kind of id
      When an id is read from "account/123e4567-e89b-42d3-a456-426614174000"
      Then it is refused for breaking "Id.WrongKind"
