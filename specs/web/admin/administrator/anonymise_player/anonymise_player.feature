@browser @postgres
Feature: The page where an administrator anonymises a player

  The page at /admin/administrator/anonymise-player is one of the
  administrator's pages (`administrator.feature`), under their section bar
  (`administrator_sections.feature`). It is where an administrator takes off
  the site the name of a person who asked for it, in every tournament they
  played in (`anonymise_players.feature`).

  It is headed Anonymise a Player, and says, before anything else, that what
  it does cannot be undone, and that the administrator is to be sure the
  person asked for it, since the site cannot tell.

  The administrator searches for the person by name, and the page lists every
  tournament's player the search finds (`players_to_anonymise.feature`), each
  on its own, since the site does not decide who is the same person. Each says
  the player's name, the tournament and the day it starts, the website it is
  on, the team they played for, where they did, and that they are archived,
  where they are, so that the administrator can tell which are the person.
  Nothing is listed before a search, and a search that finds nobody says so.
  Where there are more than are listed, the page says so, and that more words
  find fewer. A doubles pair listed says which of its two names is to come off
  and that the other stays, where the search found it by one of them; where it
  cannot tell, as for a last name the two share, it says the whole pair's name
  comes off.

  Each player listed has a tick box, and nobody is ticked to begin with, so
  that nobody is anonymised who was not chosen. Select All ticks every player
  listed, and unticking it unticks them all again. Anonymise anonymises the
  players ticked, and cannot be pressed while nobody is. It asks first, in a
  modal dialog that says how many players are to be anonymised and that it
  cannot be undone, and that has a comment field, where the administrator
  pastes the email that asked for it, so that it is kept with what was done
  (`anonymise_players.feature`). Yes cannot be pressed until something is
  written there, other than spaces and line breaks. Yes anonymises them, and
  the page says how many were, and searches again, so that those anonymised
  are listed no more. Cancel leaves everything as it was, and the comment is
  not kept for the next time the dialog is opened, since it is about these
  players and no others. A comment the site refused is kept, so that a long
  email is not pasted again.

  What is refused is said by its code, and nobody is anonymised.

  A player anonymised is no longer named in what people wrote of their
  tournament either, its commentaries' titles and comments and its manager
  notes, wherever their name was written out whole
  (`player_event_anonymising.feature`). The person may be named in writing of
  a tournament they did not play in, so the search lists, after the players,
  every commentary and note that says what was searched for written out whole
  (`players_to_anonymise.feature`), each with its title, whether it is a
  commentary or a note, its tournament and the day it starts, and the website
  it is on. Each has a tick box, as a player has, and Select All ticks them
  too. Anonymise can be pressed while a player or a piece of writing is
  ticked. The dialog says what is to be taken out of how many commentaries and
  notes, which is what was searched for, as it was typed, and Yes takes it out
  of the ones ticked (`anonymise_players.feature`), and the page says out of
  how many it was taken.

  Beneath the search, headed Anonymised Before, the page lists every
  anonymising done before, newest first (`anonymisings_done.feature`), so that
  an administrator can say who asked for a name to be taken off, when, and how
  it was checked. Each says when it was done, to the minute in the reader's
  own time, the name of the administrator who did it, how many players it
  anonymised, how many commentaries and notes the name was taken out of where
  there were any, and the comment, with its lines as they were written, since
  it is a copy of an email. It is listed before any search, since it is about what was done and
  not about who is found, and says so where nothing has been done yet. An
  anonymising Yes has just done is listed first. The comment names the person
  who asked, which is why the list is on an administrator's page and on no
  other.

  The admin draws the page itself, so every scenario here runs scripts, and it
  is read on a phone's width, as the rest of the admin is.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "admin@example.com" has an account, confirmed, called "Ada Administrator", with the password "another horse battery staple"
    And "admin@example.com" has been given the role "Administrator"
    And the reader has signed in as "admin@example.com" with the password "another horse battery staple"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Tom Someone" to "Spring Open"

  Rule: The page warns before anything is searched

    Scenario: The page is headed by its name
      When the page at "/admin/administrator/anonymise-player" is opened
      Then the page's heading is "Anonymise a Player"

    Scenario: The page says it cannot be undone
      When the page at "/admin/administrator/anonymise-player" is opened
      Then the page warns that anonymising cannot be undone

    Scenario: Nothing is listed before a search
      When the page at "/admin/administrator/anonymise-player" is opened
      Then no players are listed to anonymise

  Rule: A search lists every tournament's player it finds

    Scenario: A search lists the players it finds
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "someone"
      Then 2 players are listed to anonymise

    Scenario: A player listed is named
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "sam"
      Then the first player listed to anonymise is called "Sam Someone"

    Scenario: A player listed names their tournament
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "sam"
      Then the first player listed to anonymise is of the tournament "Spring Open"

    Scenario: A player listed says the day their tournament starts
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "sam"
      Then the first player listed to anonymise is of a tournament that starts on "2026-10-03"

    Scenario: A player listed names their tournament's website
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "sam"
      Then the first player listed to anonymise is of a tournament on "croquetscores.com"

    Scenario: A player of a team listed names their team
      Given the tournament is to be played in the format "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the player "Pat Player" to the team "Australia" of "Spring Tests"
      And the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "pat"
      Then the first player listed to anonymise is of the team "Australia"

    Scenario: An archived player listed is said to be archived
      Given "organiser@example.com" has archived the player "Sam Someone" in "Spring Open"
      And the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "sam"
      Then the first player listed to anonymise is said to be archived

    Scenario: A player in use listed is not said to be archived
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "sam"
      Then the first player listed to anonymise is not said to be archived

    Scenario: A search that finds nobody says so
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "nobody"
      Then the page says no players were found to anonymise

    Scenario: A search that finds more than are listed says so
      Given 101 players are called "Pat" followed by a number in "Spring Open"
      And the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "pat"
      Then the page says more players were found than are listed

  Rule: A pair listed says which of its names comes off

    Scenario: A pair found by one name says that name comes off
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another" to "Spring Open"
      And the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "alex"
      Then the player listed to anonymise "Sam Someone & Alex Another" says "Alex Another" comes off

    Scenario: A pair the search cannot split says the whole pair comes off
      Given "organiser@example.com" has added the player "Peter & Rosie Landrebe" to "Spring Open"
      And the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "landrebe"
      Then the player listed to anonymise "Peter & Rosie Landrebe" says the whole pair comes off

    Scenario: Yes anonymising a pair keeps the partner's name
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another" to "Spring Open"
      And the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "alex"
      And the player listed to anonymise "Sam Someone & Alex Another" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Alex Another" is written in the comment field
      When "Yes, anonymise them" is pressed in the modal dialog
      Then the pair "Sam Someone & Alex Another" of "Spring Open" keeps the partner "Sam Someone"

    Scenario: A pair listed is in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has added the player "Sam Someone & Alex Another" to "Spring Open"
      And the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "alex"
      Then every word in the admin's content but its names, dates and websites is in the test locale

  Rule: The players to anonymise are ticked, one by one or all together

    Scenario: Nobody is ticked to begin with
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "someone"
      Then no player listed to anonymise is ticked

    Scenario: Anonymise cannot be pressed while nobody is ticked
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "someone"
      Then "Anonymise" cannot be pressed

    Scenario: A player can be ticked on their own
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      When the player listed to anonymise "Sam Someone" is ticked
      Then 1 player listed to anonymise is ticked

    Scenario: Anonymise can be pressed once a player is ticked
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      When the player listed to anonymise "Sam Someone" is ticked
      Then "Anonymise" can be pressed

    Scenario: Select All ticks every player listed
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      When "Select All" is ticked
      Then 2 players listed to anonymise are ticked

    Scenario: Unticking Select All unticks every player listed
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And "Select All" is ticked
      When "Select All" is unticked
      Then no player listed to anonymise is ticked

  Rule: Anonymise asks first, then anonymises the players ticked

    Scenario: Anonymise asks in a modal dialog
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      When the page's button "Anonymise" is pressed
      Then the modal dialog titled "Anonymise players" is open

    Scenario: The dialog says how many players are to be anonymised
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And "Select All" is ticked
      When the page's button "Anonymise" is pressed
      Then the modal dialog says 2 players are to be anonymised

    Scenario: The dialog's first button is Yes
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      When the page's button "Anonymise" is pressed
      Then the modal dialog's first button is "Yes, anonymise them"

    Scenario: The dialog asks for the request
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      When the page's button "Anonymise" is pressed
      Then the modal dialog has a comment field labelled "The request"

    Scenario: The comment field starts with nothing in it
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      When the page's button "Anonymise" is pressed
      Then the comment field holds nothing

    Scenario: Yes cannot be pressed while the comment is empty
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      When the page's button "Anonymise" is pressed
      Then "Yes, anonymise them" cannot be pressed in the modal dialog

    Scenario: Yes cannot be pressed while the comment is nothing but spaces
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      When "   " is written in the comment field
      Then "Yes, anonymise them" cannot be pressed in the modal dialog

    Scenario: Yes can be pressed once a comment is written
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      When "Please take my name off the site. Sam Someone" is written in the comment field
      Then "Yes, anonymise them" can be pressed in the modal dialog

    Scenario: A comment written before Cancel is not kept
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      And "Cancel" is pressed in the modal dialog
      When the page's button "Anonymise" is pressed
      Then the comment field holds nothing

    Scenario: A comment the site refused is kept for the next time
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      And "admin@example.com" has had the role "Administrator" taken away
      And "Yes, anonymise them" is pressed in the modal dialog
      And the page says it is refused with "Account.NotAnAdministrator"
      When the page's button "Anonymise" is pressed
      Then the comment field still holds "Please take my name off the site. Sam Someone"

    Scenario: Cancel anonymises nobody
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      When "Cancel" is pressed in the modal dialog
      Then the player "Sam Someone" of "Spring Open" is not anonymised

    Scenario: Yes anonymises the player ticked
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      When "Yes, anonymise them" is pressed in the modal dialog
      Then the player "Sam Someone" of "Spring Open" is anonymised

    Scenario: Yes leaves a player not ticked as they were
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      When "Yes, anonymise them" is pressed in the modal dialog
      Then the player "Tom Someone" of "Spring Open" is not anonymised

    Scenario: Yes says how many were anonymised
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And "Select All" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      When "Yes, anonymise them" is pressed in the modal dialog
      Then the page says 2 players were anonymised

    Scenario: Those anonymised are listed no more
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      When "Yes, anonymise them" is pressed in the modal dialog
      Then 1 player is listed to anonymise

    Scenario: Anonymising once the reader's role has been taken says so
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      And "admin@example.com" has had the role "Administrator" taken away
      When "Yes, anonymise them" is pressed in the modal dialog
      Then the page says it is refused with "Account.NotAnAdministrator"

    Scenario: Anonymising once the reader's role has been taken anonymises nobody
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      And "admin@example.com" has had the role "Administrator" taken away
      When "Yes, anonymise them" is pressed in the modal dialog
      Then the player "Sam Someone" of "Spring Open" is not anonymised

  Rule: Yes pressed twice asks once

    Anonymising cannot be undone and is kept with its comment, so a second
    press by mistake is passed over while the first is being answered. Yes
    works again once it has been, refused or not. Nor does Anonymise ask again
    until then: a dialog that closed having sent nothing would leave somebody
    named who was thought to be anonymised.

    Scenario: Yes pressed twice anonymises once
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      When "Yes, anonymise them" is pressed twice at once in the modal dialog
      Then 1 player is listed to anonymise
      And the site was asked for one change

    Scenario: Anonymise does not ask again while the last is being answered
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      And the answer to the next change is held back
      And "Yes, anonymise them" is pressed twice at once in the modal dialog
      And "Cancel" is pressed in the modal dialog
      When the page's button "Anonymise" is pressed
      Then no modal dialog is open

    Scenario: Yes works again after a refusal
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      And "admin@example.com" has had the role "Administrator" taken away
      And "Yes, anonymise them" is pressed in the modal dialog
      And the page says it is refused with "Account.NotAnAdministrator"
      And "admin@example.com" has been given the role "Administrator"
      And the page's button "Anonymise" is pressed
      When "Yes, anonymise them" is pressed in the modal dialog
      Then 1 player is listed to anonymise

  Rule: Every word the page says is in the reader's language

    The test locale shows it (`language.feature`). A number, a date, a name
    and a website are nobody's language, and neither is a code.

    Scenario: The page is in the reader's language
      Given a browser that asks for "en-XA"
      And the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "someone"
      Then every word in the admin's content but its names, dates and websites is in the test locale

    Scenario: The dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      When the way to anonymise is pressed
      Then every word in the dialog asking to anonymise is in the test locale

  Rule: The page is laid out for a phone first

    Scenario: Anonymise can be pressed with a thumb
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "someone"
      Then "Anonymise" is at least 44 pixels tall

    Scenario: A player's tick box can be ticked with a thumb
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "someone"
      Then the player listed to anonymise "Sam Someone" is at least 44 pixels tall

    Scenario: The page is no wider than the window
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "someone"
      Then the page is no wider than the window

  Rule: A player anonymised is no longer named in what was written of their tournament

    Scenario: A comment that named the player names the anonymous player instead
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And "organiser@example.com" has added the comment "Sam Someone won the final" to "Day one" of "Spring Open"
      And the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      And "Yes, anonymise them" is pressed in the modal dialog
      And the player "Sam Someone" of "Spring Open" is anonymised
      When the page at "/2026/ac/spring-open/commentaries/day-one" is opened
      Then the first comment says "{name} won the final", where {name} is what "Sam Someone" of "Spring Open" is called once anonymised

    Scenario: A commentary's title that named the player names the anonymous player instead
      Given "organiser@example.com" has started the commentary "Sam Someone wins" on "Spring Open"
      And the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      And "Yes, anonymise them" is pressed in the modal dialog
      And the player "Sam Someone" of "Spring Open" is anonymised
      When the page at "/2026/ac/spring-open/commentaries" is opened
      Then the first commentary listed is "{name} wins", where {name} is what "Sam Someone" of "Spring Open" is called once anonymised

  Rule: A search lists the commentaries and notes that say the name, to have it taken out

    Background:
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"

    Scenario: A commentary that says the name is listed
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "alan honey"
      Then 1 commentary or note is listed to anonymise

    Scenario: A commentary listed says its title
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "alan honey"
      Then the first commentary or note listed to anonymise is called "Alan Honey v John Levick"

    Scenario: A commentary listed says it is a commentary of its tournament
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "alan honey"
      Then the first commentary or note listed to anonymise is a commentary of "Spring Open"

    Scenario: No commentary listed is ticked to begin with
      Given the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "alan honey"
      Then no commentary or note listed to anonymise is ticked

    Scenario: Select All ticks the commentaries listed
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "alan honey"
      When "Select All" is ticked
      Then 1 commentary or note listed to anonymise is ticked

    Scenario: Anonymise can be pressed with only a commentary ticked
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "alan honey"
      When the commentary or note listed to anonymise "Alan Honey v John Levick" is ticked
      Then "Anonymise" can be pressed

    Scenario: The dialog says what is to be taken out of how many commentaries and notes
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "alan honey"
      And the commentary or note listed to anonymise "Alan Honey v John Levick" is ticked
      When the page's button "Anonymise" is pressed
      Then the modal dialog says "alan honey" is to be taken out of 1 commentary or note

    Scenario: Yes takes the name out of the commentary ticked
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "alan honey"
      And the commentary or note listed to anonymise "Alan Honey v John Levick" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Alan Honey" is written in the comment field
      When "Yes, anonymise them" is pressed in the modal dialog
      Then the page says the name was taken out of 1 commentary or note

    Scenario: A commentary the name was taken out of is listed no more
      Given the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "alan honey"
      And the commentary or note listed to anonymise "Alan Honey v John Levick" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Alan Honey" is written in the comment field
      When "Yes, anonymise them" is pressed in the modal dialog
      Then no commentaries or notes are listed to anonymise

    Scenario: Every word about the commentaries listed is in the test locale
      Given a browser that asks for "en-XA"
      And the page at "/admin/administrator/anonymise-player" is open
      When the players to anonymise are searched for "alan honey"
      Then every word in the admin's content but its names, dates and websites is in the test locale

  Rule: The anonymisings done before are listed beneath the search

    Scenario: The list is headed Anonymised Before
      When the page at "/admin/administrator/anonymise-player" is opened
      Then the page has a heading "Anonymised Before"

    Scenario: The list says when nobody has been anonymised yet
      When the page at "/admin/administrator/anonymise-player" is opened
      Then the page says nobody has been anonymised before

    Scenario: An anonymising done before is listed before any search
      Given the comment given is "Please take my name off the site. Sam Someone"
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And "admin@example.com" has anonymised the players chosen
      When the page at "/admin/administrator/anonymise-player" is opened
      Then 1 anonymising is listed as done before

    Scenario: An anonymising listed says when it was done
      Given the comment given is "Please take my name off the site. Sam Someone"
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And "admin@example.com" has anonymised the players chosen
      When the page at "/admin/administrator/anonymise-player" is opened
      Then the first anonymising listed says it was done at "2026-10-03T10:00:00Z"

    Scenario: An anonymising listed names the administrator
      Given the comment given is "Please take my name off the site. Sam Someone"
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And "admin@example.com" has anonymised the players chosen
      When the page at "/admin/administrator/anonymise-player" is opened
      Then the first anonymising listed says it was done by "Ada Administrator"

    Scenario: An anonymising listed says how many players it anonymised
      Given the comment given is "Please take my name off the site. Sam Someone"
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And "admin@example.com" has anonymised the players chosen
      When the page at "/admin/administrator/anonymise-player" is opened
      Then the first anonymising listed says it anonymised 1 player

    Scenario: An anonymising listed has its comment
      Given the comment given is "Please take my name off the site. Sam Someone"
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And "admin@example.com" has anonymised the players chosen
      When the page at "/admin/administrator/anonymise-player" is opened
      Then the first anonymising listed has the comment "Please take my name off the site. Sam Someone"

    Scenario: An anonymising listed keeps its comment's lines
      Given the comment given is "From: Sam Someone\n\nPlease take my name off."
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And "admin@example.com" has anonymised the players chosen
      When the page at "/admin/administrator/anonymise-player" is opened
      Then the first anonymising listed shows its comment on 3 lines

    Scenario: An anonymising Yes has just done is listed first
      Given the comment given is "An earlier request"
      And "Tom Someone" of "Spring Open" is chosen to be anonymised
      And "admin@example.com" has anonymised the players chosen
      And the page at "/admin/administrator/anonymise-player" is open
      And the players to anonymise have been searched for "someone"
      And the player listed to anonymise "Sam Someone" is ticked
      And the page's button "Anonymise" is pressed
      And "Please take my name off the site. Sam Someone" is written in the comment field
      When "Yes, anonymise them" is pressed in the modal dialog
      Then the first anonymising listed has the comment "Please take my name off the site. Sam Someone"

    Scenario: The anonymisings listed are in the reader's language
      Given a browser that asks for "en-XA"
      And the comment given is "Please take my name off the site. Sam Someone"
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And "admin@example.com" has anonymised the players chosen
      When the page at "/admin/administrator/anonymise-player" is opened
      Then every word in the admin's content but its names, dates and comments is in the test locale
