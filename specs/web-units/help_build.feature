Feature: The help is built from its markdown into what the site reads

  The help is written as markdown in docs/help, one folder for each language,
  named for the language in English. The build turns each page into a file of
  what the site reads, beneath a folder named by the language's tag, and puts
  each language's pictures beneath images, in a folder for that language. The
  site reads what it wrote (`help_library.feature`).

  The build is the program croquetscores-build-help. It fails, rather than
  writes what it can, where the help is wrong in a way a reader would only
  find out one click at a time, and nobody else would.

  Rule: Each page is written beneath its language's tag

    Scenario: A page is written where the site reads it
      Given the help has the "english" page "privacy.md" called "Privacy"
      When the help is built
      Then the built help has the "en" page "privacy" called "Privacy"

    Scenario: The page of a folder is written as the folder's index
      Given the help has the "english" page "readers/index.md" called "Readers"
      When the help is built
      Then the built help has the "en" page "readers" called "Readers"

    Scenario: A page of another language is written beneath its own tag
      Given the help has the "welsh" page "privacy.md" called "Preifatrwydd"
      When the help is built
      Then the built help has the "cy" page "privacy" called "Preifatrwydd"

    Scenario: A page of what's new is written with when it was released
      Given the help has the "english" page "whats-new.md" released on "2026-10-13"
      When the help is built
      Then the built "en" page "whats-new" says it was released on "2026-10-13"

    Scenario: A page is written with its words, for the help to be searched
      Given the help has the "english" page "privacy.md" called "Privacy"
      And the "english" page "privacy.md" also says "We keep little."
      When the help is built
      Then the built "en" page "privacy" can be searched for "little"

  Rule: Each picture is written beneath the language that made it

    A picture is a photograph of the site in its language, so it is kept
    under the language that made it, less the folder of pictures it sits in.

    Scenario: An English picture is written beneath the English tag
      Given the help has the "english" picture "readers/images/scores.png"
      When the help is built
      Then the built help has the "en" picture "readers/scores.png"

    Scenario: A Welsh picture is written beneath the Welsh tag
      Given the help has the "welsh" picture "readers/images/scores.png"
      When the help is built
      Then the built help has the "cy" picture "readers/scores.png"

  Rule: The build fails where a page links to a page that is not there

    Every language is held to the pages English has, since a link in a
    translation names a file the same way.

    Scenario: A link to an English page that is there
      Given the help has the "english" page "players.md" called "Players"
      And the help has the "welsh" page "index.md" linking to "players.md"
      When the help is built
      Then the build works

    Scenario: A link to a page that is not there
      Given the help has the "english" page "index.md" linking to "players.md"
      When the help is built
      Then the build fails saying "english/index.md links to \"players\", which is not there."

    Scenario: A link to a page only the translation has
      Given the help has the "welsh" page "players.md" called "Chwaraewyr"
      And the help has the "welsh" page "index.md" linking to "players.md"
      When the help is built
      Then the build fails saying "welsh/index.md links to \"players\", which is not there."

  Rule: The build fails where a page shows a picture that is not there

    Scenario: A picture that is there
      Given the help has the "english" picture "images/scores.png"
      And the help has the "english" page "index.md" showing "images/scores.png"
      When the help is built
      Then the build works

    Scenario: A picture that is not there
      Given the help has the "english" page "index.md" showing "images/scores.png"
      When the help is built
      Then the build fails saying "english/index.md shows \"scores.png\", which is not there."

  Rule: The build fails where a page has no heading to be called by

    Scenario: A page with no heading
      Given the help has the "english" page "privacy.md" saying "We keep little."
      When the help is built
      Then the build fails saying "english/privacy.md has no heading to be called by."

  Rule: The build fails where the English page of what's new does not say when it was released

    The alert goes by the English page of what's new, so one that does not
    say when it was released would silently never be announced.

    Scenario: The English page of what's new says nothing of when
      Given the help has the "english" page "whats-new.md" called "What's new"
      When the help is built
      Then the build fails saying "english/whats-new.md does not say when it was released, by a heading \"## Released 2026-10-13\"."

    Scenario: A page of what's new in another language need not say
      Given the help has the "welsh" page "whats-new.md" called "Beth sy'n newydd"
      When the help is built
      Then the build works

  Rule: The build fails where a folder is named for no language of the site

    Scenario: A folder named for no language
      Given the help has the "klingon" page "index.md" called "Help"
      When the help is built
      Then the build fails saying "docs/help/klingon has no language of that name."

  Rule: A build that fails leaves the help that was there

    Scenario: The help built before is kept
      Given the help was built with the "english" page "privacy.md" called "Privacy"
      And the help has the "english" page "terms-of-use.md" saying "No heading."
      When the help is built
      Then the build fails
      And the built help has the "en" page "privacy" called "Privacy"

    Scenario: A page that was not built is not left
      Given the help was built with the "english" page "privacy.md" called "Privacy"
      And the help has the "english" page "terms-of-use.md" saying "No heading."
      When the help is built
      Then the build fails
      And the built help has no "en" page "terms-of-use"

  Rule: A build that works replaces the help that was there

    Scenario: A page taken out of the help is gone from the built help
      Given the help was built with the "english" page "privacy.md" called "Privacy"
      And the "english" page "privacy.md" is taken out of the help
      And the help has the "english" page "index.md" called "Help"
      When the help is built
      Then the built help has no "en" page "privacy"
