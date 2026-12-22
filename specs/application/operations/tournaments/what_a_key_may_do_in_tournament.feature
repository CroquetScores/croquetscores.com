@postgres
Feature: What a key may do in a tournament

  An app that writes results asks first what its key may do in a tournament,
  so that it can tell the reader before they try to send a score that they
  are not a manager or a scorer, and not after a write is refused. The answer
  says the part the key's account has in the tournament, as a manager, a
  scorer or neither, and whether the key may read and may write.

  A key may write where it was made able to write, its account is a manager
  or a scorer of the tournament, the tournament is not archived, and the key
  is not limited to another tournament. A key limited to another tournament
  may do nothing in this one, not even read. An administrator who is neither
  a manager nor a scorer is neither: the key is for the part its account
  plays in the tournament, not for what an administrator may do at the site.

  The part is asked of the tournaments by account read model, and never of
  the tournament's events, since an app asks on every request it makes
  (#699, `read_models/tournaments_by_account.feature`).

  A key that is not one that works is answered with nothing, and no more is
  said of which of the reasons it was (`identify_api_key.feature`). A
  tournament there is not is refused as
  `WhatAKeyMayDoInTournament.NoSuchTournament`, asked only once the key is
  known, so that presenting a key that does not work tells nobody which
  tournaments there are.

  A reader signed in to the website, whose app sends no key and is known by
  the session it holds, asks the same and is answered the same way (#1643):
  the part their account has, and whether they may read and may write. Their
  account may write where it is a manager or a scorer of the tournament and
  the tournament is not archived, as a key that was made able to write and is
  limited to no other tournament may, and reads as anybody may. An
  administrator with no part in it is neither, as their key is. A tournament
  there is not is refused as `WhatAReaderMayDoInTournament.NoSuchTournament`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments and API keys
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "someone@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And the key's label is given as "Scores"

  Rule: The part the key's account has in the tournament is said

    Scenario: A manager's key says the account is a manager
      Given the key may read and write
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the part of the key's account is "manager"

    Scenario: A scorer's key says the account is a scorer
      Given "someone@example.com" has been made a scorer of the tournament
      And the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the part of the key's account is "scorer"

    Scenario: The key of an account that is neither says neither
      Given the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the part of the key's account is "neither"

    Scenario: The key of a scorer taken off says neither
      Given "someone@example.com" has been made a scorer of the tournament
      And "someone@example.com" has been taken off the scorers of the tournament
      And the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the part of the key's account is "neither"

    Scenario: The key of an administrator with no part in it says neither
      Given "someone@example.com" has been given the role "Administrator"
      And the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the part of the key's account is "neither"

  Rule: A key writes only where its account may and the key was made able to

    Scenario: A manager's key made able to write may write
      Given the key may read and write
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may write to the tournament

    Scenario: A scorer's key made able to write may write
      Given "someone@example.com" has been made a scorer of the tournament
      And the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may write to the tournament

    Scenario: A key that may only read may not write
      Given the key may read
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may not write to the tournament

    Scenario: The key of an account that is neither may not write
      Given the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may not write to the tournament

    Scenario: The key of an administrator with no part in it may not write
      Given "someone@example.com" has been given the role "Administrator"
      And the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may not write to the tournament

    Scenario: A key may not write to an archived tournament
      Given the tournament has been archived
      And the key may read and write
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may not write to the tournament

  Rule: A key may read the tournament

    Scenario: A key that may read may read
      Given the key may read
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may read the tournament

    Scenario: A key may read an archived tournament
      Given the tournament has been archived
      And the key may read
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may read the tournament

  Rule: A key limited to one tournament does nothing in another

    Scenario: A key limited to this tournament may write here
      Given the key may read and write
      And the key is for the tournament called "Spring Open"
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may write to the tournament

    Scenario: A key limited to this tournament may read here
      Given the key may read and write
      And the key is for the tournament called "Spring Open"
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may read the tournament

    Scenario: A key limited to another tournament may not read here
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the key may read and write
      And the key is for the tournament called "Autumn Open"
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may not read the tournament

    Scenario: A key limited to another tournament may not write here
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the key may read and write
      And the key is for the tournament called "Autumn Open"
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the key may not write to the tournament

    Scenario: A key limited to another tournament still says the account's part here
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the key may read and write
      And the key is for the tournament called "Autumn Open"
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in "Spring Open"
      Then the part of the key's account is "manager"

  Rule: A key that does not work is answered with nothing

    Scenario: A key nobody made is answered with nothing
      When the key "cs_notakey" is asked what it may do in the tournament
      Then nothing is answered

    Scenario: A key revoked is answered with nothing
      Given the key may read and write
      And the reader signed in to the account for "organiser@example.com" has made a key
      And the reader signed in to the account for "organiser@example.com" has revoked that key
      When that key is asked what it may do in "Spring Open"
      Then nothing is answered

  Rule: A tournament there is not is refused once the key is known

    Scenario: A tournament there is not is refused
      Given the key may read and write
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in a tournament there is not
      Then it is refused with "WhatAKeyMayDoInTournament.NoSuchTournament"

    Scenario: Something that is not a tournament's id is refused as one there is not
      Given the key may read and write
      And the reader signed in to the account for "organiser@example.com" has made a key
      When that key is asked what it may do in the tournament written as "not-an-id"
      Then it is refused with "WhatAKeyMayDoInTournament.NoSuchTournament"

    Scenario: A key nobody made is not told whether the tournament is there
      When the key "cs_notakey" is asked what it may do in a tournament there is not
      Then nothing is answered

  Rule: A reader signed in may do what their account may

    Scenario: A manager signed in is a manager
      When the reader signed in to the account for "organiser@example.com" asks what they may do in "Spring Open"
      Then the part of the reader's account is "manager"

    Scenario: A scorer signed in is a scorer
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "someone@example.com" asks what they may do in "Spring Open"
      Then the part of the reader's account is "scorer"

    Scenario: A reader signed in who is neither says neither
      When the reader signed in to the account for "someone@example.com" asks what they may do in "Spring Open"
      Then the part of the reader's account is "neither"

    Scenario: An administrator signed in with no part in it says neither
      Given "someone@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "someone@example.com" asks what they may do in "Spring Open"
      Then the part of the reader's account is "neither"

    Scenario: A manager signed in may write
      When the reader signed in to the account for "organiser@example.com" asks what they may do in "Spring Open"
      Then the reader may write to the tournament

    Scenario: A scorer signed in may write
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "someone@example.com" asks what they may do in "Spring Open"
      Then the reader may write to the tournament

    Scenario: A reader signed in who is neither may not write
      When the reader signed in to the account for "someone@example.com" asks what they may do in "Spring Open"
      Then the reader may not write to the tournament

    Scenario: A manager signed in may not write to an archived tournament
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" asks what they may do in "Spring Open"
      Then the reader may not write to the tournament

    Scenario: A reader signed in who is neither may read
      When the reader signed in to the account for "someone@example.com" asks what they may do in "Spring Open"
      Then the reader may read the tournament

    Scenario: A reader signed in is refused a tournament there is not
      When the reader signed in to the account for "organiser@example.com" asks what they may do in a tournament there is not
      Then it is refused with "WhatAReaderMayDoInTournament.NoSuchTournament"
