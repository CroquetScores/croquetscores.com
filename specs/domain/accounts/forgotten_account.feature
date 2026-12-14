Feature: What a forgotten account is called

  A forgotten account keeps nothing of the person, but it is still an account, and what reads
  one still has to find a name, an address and a link to show for it. These are made from its
  id alone, so that they read back the same every time, and are said once, for the sealing
  that rewrites an account's events when it is forgotten and for the importer that brings a
  forgotten account over, so that the two cannot drift apart.

  What it is called is "Forgotten Account" and its id's uuid. It is reached at an address at
  example.com, which belongs to nobody, so that nothing sent to it reaches anyone. It is linked
  to a Google account that none is known by, and a key of its that its maker typed a label for
  is labelled with its id's uuid.

  This is the old site's behaviour. The old site has no scenarios of its own for it, so these are
  written against its code, which was asked each of them, and the port has to keep the same and
  refuse the same, since what it keeps is read by the old site after a rollback.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"

  Rule: A forgotten account is called by its id alone

    Scenario: What a forgotten account is called
      Then a forgotten account is called "Forgotten Account 123e4567-e89b-42d3-a456-426614174000"

    Scenario: Where a forgotten account is reached
      Then a forgotten account is reached at "forgotten-account-123e4567e89b42d3a456426614174000@example.com"

    Scenario: The Google account a forgotten account is linked to
      Then a forgotten account is linked to the Google account "google-account-forgotten-123e4567-e89b-42d3-a456-426614174000"

    Scenario: What a forgotten account's key is labelled
      Then a forgotten account's key is labelled "Forgotten key 123e4567-e89b-42d3-a456-426614174000"

  Rule: What a forgotten account is called is a name, an address and a label as any is

    Scenario: The name is a name an account can have
      Then the name a forgotten account is called is a name

    Scenario: The address is an address an account can be reached at
      Then the address a forgotten account is reached at is an address

    Scenario: The label is a label a key can have
      Then the label a forgotten account's key has is a label
