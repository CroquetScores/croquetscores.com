@postgres
Feature: An administrator judges a tournament through the website's own interface

  An administrator takes a tournament's notable status away, deletes a test
  tournament, or finds and anonymises the players a person asked to have their
  name taken off, and reads back the anonymisings done before, from the
  website's admin pages. The administrator is known
  by the session their browser holds, and by nothing else: these two are not
  offered to apps, so a key does not stand in for the session.

  They were offered to apps for a while, and are not now
  (`tournament_actions.feature`). What the tournament refuses is answered with
  its code, as the website's interface answers any refusal.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "reader@example.com" has made a key that may only read
    And "admin@example.com" has an account, confirmed, called "Ada Administrator"
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: An administrator removes a tournament's notable status

    A tournament is national or international as its manager says, and an
    administrator who judges it is neither removes that, which no manager may.

    Scenario: An administrator removes its national status
      Given the tournament "Spring Open" is national
      And the caller is signed in as "admin@example.com"
      When the notable status of the tournament "Spring Open" is removed from the website
      Then the API answers 204

    Scenario: A tournament whose status was removed is no longer national
      Given the tournament "Spring Open" is national
      And the caller is signed in as "admin@example.com"
      And the notable status of the tournament "Spring Open" is removed from the website
      When the tournament "Spring Open" is read with that key
      Then the tournament read says it is not national

    Scenario: A reader who is not signed in may not remove it
      When the notable status of the tournament "Spring Open" is removed from the website
      Then the website says the reader is not signed in

    Scenario: A manager who is no administrator may not remove it
      Given the tournament "Spring Open" is national
      And the caller is signed in as "organiser@example.com"
      When the notable status of the tournament "Spring Open" is removed from the website
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: A key does not stand in for the session
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      When the notable status of the tournament "Spring Open" is removed from the website
      Then the website says the reader is not signed in

  Rule: An administrator deletes a test tournament

    "Deleting" is the administrator's word: nothing the site keeps is deleted,
    so the managers are told, and the tournament is archived where that is asked.

    Scenario: An administrator deletes a test tournament and archives it
      Given the caller is signed in as "admin@example.com"
      And the words "This was a test." are written to the managers
      And the tournament is to be archived
      When the tournament "Spring Open" is deleted from the website
      Then the API answers 204

    Scenario: A tournament deleted and archived is listed as archived
      Given the caller is signed in as "admin@example.com"
      And the words "This was a test." are written to the managers
      And the tournament is to be archived
      And the tournament "Spring Open" is deleted from the website
      When the archived tournaments are asked with that key
      Then the archived tournaments are "Spring Open"

    Scenario: A tournament deleted and not archived is not listed as archived
      Given the caller is signed in as "admin@example.com"
      And the words "This was a test." are written to the managers
      And the tournament is not to be archived
      And the tournament "Spring Open" is deleted from the website
      When the archived tournaments are asked with that key
      Then no tournaments are listed as archived

    Scenario: A reader who is not signed in may not delete it
      Given the words "This was a test." are written to the managers
      And the tournament is to be archived
      When the tournament "Spring Open" is deleted from the website
      Then the website says the reader is not signed in

    Scenario: A manager who is no administrator may not delete it
      Given the caller is signed in as "organiser@example.com"
      And the words "This was a test." are written to the managers
      And the tournament is to be archived
      When the tournament "Spring Open" is deleted from the website
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: An administrator who writes nothing to the managers is refused
      Given the caller is signed in as "admin@example.com"
      And nothing is written to the managers
      And the tournament is to be archived
      When the tournament "Spring Open" is deleted from the website
      Then the website refuses it with "DeleteTournament.MessageMissing"

    Scenario: A key does not stand in for the session
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      And the words "This was a test." are written to the managers
      And the tournament is to be archived
      When the tournament "Spring Open" is deleted from the website
      Then the website says the reader is not signed in

  Rule: An administrator searches for the players to anonymise

    The search is the application's (`players_to_anonymise.feature`), asked
    at /api/site/players-to-anonymise with what was typed as `search`, and
    answered with the players found, each with what names them to be
    anonymised, and whether there were more. A pair found says which of its
    sides the search found, as `side`: "first", "second", or nothing. The
    commentaries and notes that say the name written out whole are answered
    too, as `writing`, each with what it is, `commentary` or `note`, as
    `kind`, its title, its tournament and its id, and whether there were
    more.

    Scenario: An administrator finds a player to anonymise
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      When the players to anonymise are searched for "someone" on the website
      Then the website finds the player "Sam Someone" to anonymise

    Scenario: A pair found says which side the search found
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      When the players to anonymise are searched for "alex" on the website
      Then the website finds the player "Sam Someone & Alex Another" to anonymise by its "second" side

    Scenario: A reader who is not signed in may not search
      When the players to anonymise are searched for "someone" on the website
      Then the website says the reader is not signed in

    Scenario: A manager who is no administrator may not search
      Given the caller is signed in as "organiser@example.com"
      When the players to anonymise are searched for "someone" on the website
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: A key does not stand in for the session when searching
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      When the players to anonymise are searched for "someone" on the website
      Then the website says the reader is not signed in

  Rule: An administrator anonymises the players chosen

    The players chosen are sent to /api/site/players/anonymise, each as the
    search answered them, the side of a pair among it, with the comment the
    administrator wrote, and are
    anonymised as the application does it (`anonymise_players.feature`). A
    request sent with no comment is refused as one with an empty comment is.
    The commentaries and notes chosen are sent with them as `writing`, each
    with its `kind` and its id as the search answered them, and the name to
    take out of them, which is what was searched for, as `name`. A request
    sent with no name is refused as one with an empty name is.

    Scenario: An administrator anonymises a player found
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "someone" on the website
      And the comment to send is "Please take my name off the site. Sam Someone"
      When the players found are anonymised from the website
      Then the API answers 204

    Scenario: A player anonymised from the website is no longer found by their name
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "someone" on the website
      And the comment to send is "Please take my name off the site. Sam Someone"
      And the players found are anonymised from the website
      When the players to anonymise are searched for "someone" on the website
      Then the website finds no player to anonymise

    Scenario: Choosing nobody is refused
      Given the caller is signed in as "admin@example.com"
      And the comment to send is "Please take my name off the site. Sam Someone"
      When nobody is anonymised from the website
      Then the website refuses it with "Request.Invalid"

    Scenario: A reader who is not signed in may not anonymise
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "someone" on the website
      And the caller is signed out
      And the comment to send is "Please take my name off the site. Sam Someone"
      When the players found are anonymised from the website
      Then the website says the reader is not signed in

    Scenario: A manager who is no administrator may not anonymise
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "someone" on the website
      And the caller is signed in as "organiser@example.com"
      And the comment to send is "Please take my name off the site. Sam Someone"
      When the players found are anonymised from the website
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: Anonymising with no comment is refused
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "someone" on the website
      When the players found are anonymised from the website
      Then the website refuses it with "Request.Invalid"

    Scenario: Anonymising with no comment anonymises nobody
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "someone" on the website
      And the players found are anonymised from the website
      When the players to anonymise are searched for "someone" on the website
      Then the website finds the player "Sam Someone" to anonymise

    Scenario: Anonymising a pair found by one side keeps the partner's name
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "sam" on the website
      And the comment to send is "Please take my name off the site. Sam Someone"
      And the players found are anonymised from the website
      When the players to anonymise are searched for "another" on the website
      Then the website finds a pair to anonymise that keeps "Alex Another"

    Scenario: An administrator finds a commentary that says the name
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the caller is signed in as "admin@example.com"
      When the players to anonymise are searched for "alan honey" on the website
      Then the website finds the commentary "Alan Honey v John Levick" to anonymise

    Scenario: An administrator takes the name out of the commentaries found
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "alan honey" on the website
      And the comment to send is "Please take my name off the site. Alan Honey"
      And the commentaries and notes found are anonymised from the website, with the name "Alan Honey"
      When the players to anonymise are searched for "alan honey" on the website
      Then the website finds no commentary or note to anonymise

    Scenario: Taking the name out of a commentary with no name sent is refused
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "alan honey" on the website
      And the comment to send is "Please take my name off the site. Alan Honey"
      When the commentaries and notes found are anonymised from the website, with no name
      Then the website refuses it with "Request.Invalid"

  Rule: An administrator reads the anonymisings done before

    They are asked for at /api/site/anonymisings, and answered newest first,
    each with when it was done, who did it, how many players and how much
    writing it chose, and its comment (`anonymisings_done.feature`). The
    comment names the person who asked, so they are answered to an
    administrator alone.

    Scenario: An administrator reads an anonymising done
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the caller is signed in as "admin@example.com"
      And the players to anonymise have been searched for "someone" on the website
      And the comment to send is "Please take my name off the site. Sam Someone"
      And the players found are anonymised from the website
      When the anonymisings done are read from the website
      Then the website answers an anonymising with the comment "Please take my name off the site. Sam Someone"

    Scenario: A reader who is not signed in may not read the anonymisings
      When the anonymisings done are read from the website
      Then the website says the reader is not signed in

    Scenario: A manager who is no administrator may not read the anonymisings
      Given the caller is signed in as "organiser@example.com"
      When the anonymisings done are read from the website
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: A key does not stand in for the session when reading the anonymisings
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      When the anonymisings done are read from the website
      Then the website says the reader is not signed in
