Feature: The keys an app uses in place of a password

  A key is 32 random bytes, 256 bits, written so that it can go in a header
  unchanged, after "cs_", which tells whoever finds one in a log or a
  repository whose it is, so that it can be revoked. The site keeps only its
  SHA-256, written in hexadecimal, so that nothing it holds can be turned back
  into a way in. The scenario below holds the hash to a value worked out apart
  from the code, so that a change to how it is made, which would lose every
  key already made, is found out.

  Rule: A key is long, random and marked as the site's

    Scenario: A key begins with the site's mark
      When a key is made
      Then the key begins with "cs_"

    Scenario: A key carries 256 bits, written as 43 characters
      When a key is made
      Then the key is 46 characters long

    Scenario: A key is written so that it can go in a header unchanged
      When a key is made
      Then the key holds nothing but letters, digits, "-" and "_"

    Scenario: Two keys made are two keys
      When a key is made
      And another key is made
      Then the two keys differ

  Rule: The site keeps a key's SHA-256, never the key

    Scenario: A key is hashed to its SHA-256
      When the key "cs_an-example-key" is hashed
      Then the hash is "95aee3a8c9c2703deab3efca7fcb8633f78029211b39c1881308b46d594e7d4f"

    Scenario: A key made comes with its own hash
      When a key is made
      Then the hash made with it is the key's hash

    Scenario: The hash does not hold the key
      When a key is made
      Then the hash made with it does not hold the key
