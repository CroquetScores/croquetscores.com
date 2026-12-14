@postgres @browser
Feature: The help's pictures are taken of the site in each language

  The guide for tournament managers shows the screens it talks about, and
  each language's guide shows them in its own words. The pictures are taken
  by the program croquetscores-help-screenshots, in place of
  scripts/help-screenshots.mjs for the TypeScript site, run by hand with the
  language folders of docs/help to take them in, such as "welsh".

  It works the way a manager does. It makes a database of its own and runs
  the site over it, so that nothing of the development database is touched
  and no development server need be running. A browser signs in and walks the
  guide in order, creating the example tournaments through the admin's own
  forms and dialogs, and takes each picture at the moment the guide
  describes it. The example names and scores are the same in every language,
  so that a picture in one language can be held beside another's.

  These scenarios take one or two pictures each and not the whole guide,
  which takes minutes for each language and is looked at by a person before
  it is kept.

  Rule: What it is asked is checked before anything is made

    A mistyped option or a folder that is not a language is said at once, and
    not after a database, a site and a browser have been made for it.

    Scenario: No language folder is named
      When the pictures are taken with nothing named
      Then the program fails saying "Say which language folders, such as: welsh french"
      And no database was made for it

    Scenario: A folder that is not a language folder of docs/help
      When the pictures are taken in "klingon"
      Then the program fails saying "\"klingon\" is not a language folder of docs/help."
      And no database was made for it

    Scenario: A folder that would climb out of docs/help
      When the pictures are taken in "../english"
      Then the program fails saying "\"../english\" is not a language folder of docs/help."

    Scenario: A mistyped option
      When the pictures are taken in "english" with the option "--onyl"
      Then the program fails saying "--onyl is not an option. The options are --out and --only."
      And no database was made for it

    Scenario: An option with nothing after it
      When the pictures are taken in "english" with the option "--out" and nothing after it
      Then the program fails saying "--out needs a directory after it."
      And no database was made for it

  Rule: A picture is written into its language's images folder, beside the pages that show it

    Scenario: An English picture is written beside the English page
      When the pictures are taken in "english", only "new-tournament"
      Then the "english" help has the picture "tournament-managers/standard-tournament/images/new-tournament.png"

    Scenario: A Welsh picture is written beside the Welsh page
      When the pictures are taken in "welsh", only "new-tournament"
      Then the "welsh" help has the picture "tournament-managers/standard-tournament/images/new-tournament.png"

  Rule: Only the pictures named are taken, where they are named

    Scenario: A picture that is not named is not taken
      When the pictures are taken in "english", only "new-tournament"
      Then the "english" help has no new picture "tournament-managers/standard-tournament/images/add-player-dialog.png"

    Scenario: Each picture named is taken
      When the pictures are taken in "english", only "new-tournament,add-player-dialog"
      Then the "english" help has the picture "tournament-managers/standard-tournament/images/new-tournament.png"
      And the "english" help has the picture "tournament-managers/standard-tournament/images/add-player-dialog.png"

  Rule: Pictures can be written beneath another directory

    So that a language's pictures can be looked at beside those kept, before
    any of them replaces one.

    Scenario: The picture is written beneath the directory given
      Given a directory to write the pictures beneath
      When the pictures are taken in "english", only "new-tournament", beneath that directory
      Then that directory has the picture "english/tournament-managers/standard-tournament/images/new-tournament.png"

    Scenario: The help's own picture is left as it was
      Given a directory to write the pictures beneath
      When the pictures are taken in "english", only "new-tournament", beneath that directory
      Then the "english" help has no new picture "tournament-managers/standard-tournament/images/new-tournament.png"

  Rule: Buttons and tabs are found by the language's words, with English standing in

    The fields are found by the ids the forms give them, which are the same in
    every language, but what a button or a tab says is the language's. Where a
    language has no words for one, the site says English's, and so the
    program looks for English's.

    Scenario: A Welsh button is found by its Welsh words
      When the pictures are taken in "welsh", only "add-player-dialog"
      Then the "welsh" help has the picture "tournament-managers/standard-tournament/images/add-player-dialog.png"

    Scenario: The words of a language are its own
      When the label for "admin.players.add" is looked for in "welsh"
      Then the label looked for is "Ychwanegu chwaraewr"

    Scenario: A label the language has no words for is looked for in English
      Given the "welsh" words have none for "admin.players.add"
      When the label for "admin.players.add" is looked for in "welsh"
      Then the label looked for is "Add Player"

  Rule: The database it made is dropped when it is done

    Even where it fails part of the way, so that a run that went wrong leaves
    nothing behind beside the development database.

    Scenario: A run that works drops its database
      When the pictures are taken in "english", only "new-tournament"
      Then no database it made is left

    Scenario: A run that fails after its database is made drops it
      Given the browser cannot be started
      When the pictures are taken in "english", only "new-tournament"
      Then the program fails
      And no database it made is left
