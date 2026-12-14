Feature: The help is read from the pages the build wrote

  The help is written once for each language and built into a folder for
  each, a page "a/b" as a/b.json and the page of a folder "a" as a/index.json.
  A page is read from there when it is asked for, by the language it is in and
  its name, which comes from an address a reader typed.

  A site that has not been built has no help, and says so with pages and
  pictures that are not there rather than failing, since nothing else on it
  needs the help.

  Rule: A page is read by its language and its name

    Scenario: A page is read from its own file
      Given the built help has the "en" page "privacy" called "Privacy"
      When the "en" page "privacy" is read
      Then the page read is called "Privacy"

    Scenario: The page of a folder is read from the folder's index
      Given the built help has the "en" page "readers/index" called "Readers"
      When the "en" page "readers" is read
      Then the page read is called "Readers"

    Scenario: The first page is read from the language's index
      Given the built help has the "en" page "index" called "Help"
      When the "en" page "" is read
      Then the page read is called "Help"

    Scenario: A page of another language is not read
      Given the built help has the "en" page "privacy" called "Privacy"
      When the "cy" page "privacy" is read
      Then no page is read

  Rule: A page has one address

    Scenario: A folder's index is not a page at its own name
      Given the built help has the "en" page "readers/index" called "Readers"
      When the "en" page "readers/index" is read
      Then no page is read

  Rule: Nothing outside the help is read

    Scenario Outline: A name that climbs out of the help reads nothing
      Given the built help has the "en" page "privacy" called "Privacy"
      And a file "secret.json" beside the built help
      When the "en" page "<name>" is read
      Then no page is read

      Examples:
        | name                 |
        | ../../secret         |
        | ../../help/../secret |

    Scenario: A name climbing into another language reads that language's page
      Given the built help has the "en" page "privacy" called "Privacy"
      When the "cy" page "../en/privacy" is read
      Then the page read is called "Privacy"

  Rule: A page of what's new says when it was released

    The alert that announces a page of what's new goes by when the page says
    it was released, which the build writes beside the page.

    Scenario: A page that says when it was released is read with it
      Given the built help has the "en" page "whats-new" called "What's new"
      And the "en" page "whats-new" says it was released on "2026-10-13"
      When the "en" page "whats-new" is read
      Then the page read says it was released on "2026-10-13"

    Scenario: A page that does not say is read without it
      Given the built help has the "en" page "whats-new" called "What's new"
      When the "en" page "whats-new" is read
      Then the page read does not say when it was released

  Rule: A help that was never built has no pages

    Scenario: No folder at all
      Given the help was never built
      When the "en" page "privacy" is read
      Then no page is read

    Scenario: No pictures at all
      Given the help was never built
      When the "en" picture "players.png" is read
      Then no picture is read

  Rule: A picture is read by the language that made it and its name

    The pictures are photographs of the site, made in each language, and the
    build puts them in a folder of their own, images, with a folder in it for
    each language. Which language's picture a page shows is the site's to
    decide, so a picture a language has not made is not read in its place.

    Scenario: A picture is read from its language's folder
      Given the built help has the "cy" picture "players.png"
      When the "cy" picture "players.png" is read
      Then the picture read is the "cy" one

    Scenario: A picture of another language is not read
      Given the built help has the "en" picture "players.png"
      When the "cy" picture "players.png" is read
      Then no picture is read

    Scenario: A name that climbs out of the help reads no picture
      Given a file "secret.json" beside the built help
      When the "en" picture "../../../secret.json" is read
      Then no picture is read
