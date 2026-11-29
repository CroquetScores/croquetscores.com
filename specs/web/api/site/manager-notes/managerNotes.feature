@postgres
Feature: A tournament's managers' notes, through the website's own interface

  A manager lists a tournament's notes, opens one to edit, changes it, and
  deletes it. A tournament and a note are named in the address by the part of
  their ids after the slash.

  Each is asked of the website's own interface, which knows the reader by the
  session their browser holds and by nothing else: a key does not stand in for
  the session. A reader who is not signed in is told so. Only a manager may
  ask, a scorer among those who may not: a scorer, and a reader with no part in
  the tournament, are refused with `Tournament.NotAManager`.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
    And the manager note is to say "Lunch is at noon."
    And "organiser@example.com" has added the manager note "Lunch" to "Spring Open"

  Rule: A manager lists a tournament's notes

    The most recently written first, each without what it says, which a list
    has no use for.

    Scenario: A note is listed
      Given the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the notes listed hold "Lunch"

    Scenario: The most recently written note is first
      Given the server's clock reads "2026-10-03T10:05:00Z"
      And "organiser@example.com" has added the manager note "Parking" to "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the notes listed hold "Parking" before "Lunch"

    Scenario: A note says where it is found
      Given the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the note "Lunch" listed is found at "lunch"

    Scenario: A note does not say what it says
      Given the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the notes listed say nothing of what the notes say

    Scenario: A note of another tournament is not listed
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the manager note "Dinner" to "Autumn Open"
      And the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the notes listed do not hold "Dinner"

    Scenario: A note that was deleted is not listed
      Given "organiser@example.com" has deleted the manager note "Lunch" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the notes listed do not hold "Lunch"

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the notes of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the notes of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the notes of a tournament that is not there are asked for
      Then the website refuses it with "ManagerNotesOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the notes of "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the notes of "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager opens a note as it is, to edit it

    Asked for by itself once it is chosen, since the list it is chosen from
    holds no description.

    Scenario: A note says its title
      Given the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the note says its title is "Lunch"

    Scenario: A note says what it says
      Given the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the note says it says "Lunch is at noon."

    Scenario: A note that says nothing says nothing
      Given the manager note is to say ""
      And "organiser@example.com" has added the manager note "Silent" to "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the note "Silent" of "Spring Open" is asked for
      Then the note says it says nothing

    Scenario: A note the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When a note that is not there is asked for in "Spring Open"
      Then the website refuses it with "ManagerNoteToEdit.NoSuchManagerNote"

    Scenario: A note of another tournament is refused
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the manager note "Dinner" to "Autumn Open"
      And the caller is signed in as "organiser@example.com"
      When the note "Dinner" of "Autumn Open" is asked for in "Spring Open"
      Then the website refuses it with "ManagerNoteToEdit.NoSuchManagerNote"

    Scenario: A note that was deleted is refused
      Given "organiser@example.com" has deleted the manager note "Lunch" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the website refuses it with "ManagerNoteToEdit.NoSuchManagerNote"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When a note of a tournament that is not there is asked for
      Then the website refuses it with "ManagerNoteToEdit.NoSuchTournament"

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the note "Lunch" of "Spring Open" is asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the note "Lunch" of "Spring Open" is asked for
      Then the website says the reader is not signed in

  Rule: A manager edits a note

    Its title and what it says, said again together. Any manager of the
    tournament may edit any of its notes.

    Scenario: A note's title is edited
      Given the caller is signed in as "organiser@example.com"
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the website accepts it

    Scenario: The new title is the one listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the note is to be titled "Lunch at one"
      And the note "Lunch" of "Spring Open" is edited
      When the notes of "Spring Open" are asked for
      Then the notes listed hold "Lunch at one"

    Scenario: What it says is edited
      Given the caller is signed in as "organiser@example.com"
      And the note is to say "Lunch is at one."
      And the note "Lunch" of "Spring Open" is edited
      When the note "Lunch" of "Spring Open" is asked for
      Then the note says it says "Lunch is at one."

    Scenario: A title that is missing is refused
      Given the caller is signed in as "organiser@example.com"
      And the note is to be titled ""
      When the note "Lunch" of "Spring Open" is edited
      Then the website names the broken rule "ManagerNoteTitle.Missing"

    Scenario: A refused edit leaves the note as it was
      Given the caller is signed in as "organiser@example.com"
      And the note is to be titled ""
      And the note "Lunch" of "Spring Open" is edited
      When the note "Lunch" of "Spring Open" is asked for
      Then the note says its title is "Lunch"

    Scenario: A note the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the note is to be titled "Lunch at one"
      When a note that is not there is edited in "Spring Open"
      Then the website refuses it with "EditManagerNote.NoSuchManagerNote"

    Scenario: A note that was deleted is refused
      Given "organiser@example.com" has deleted the manager note "Lunch" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the website refuses it with "ManagerNote.Deleted"

    Scenario: A scorer may not edit it
      Given the caller is signed in as "scorer@example.com"
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not edit it
      Given the caller is signed in as "reader@example.com"
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader who is not signed in is told so
      Given the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the website says the reader is not signed in

  Rule: A manager deletes a note

    For good: nothing of it is listed or opened afterwards.

    Scenario: A note is deleted
      Given the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is deleted
      Then the website accepts it

    Scenario: A deleted note is not listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the note "Lunch" of "Spring Open" is deleted
      When the notes of "Spring Open" are asked for
      Then the notes listed do not hold "Lunch"

    Scenario: A note that was deleted already is refused
      Given "organiser@example.com" has deleted the manager note "Lunch" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is deleted
      Then the website refuses it with "ManagerNote.Deleted"

    Scenario: A note the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When a note that is not there is deleted in "Spring Open"
      Then the website refuses it with "DeleteManagerNote.NoSuchManagerNote"

    Scenario: A scorer may not delete it
      Given the caller is signed in as "scorer@example.com"
      When the note "Lunch" of "Spring Open" is deleted
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not delete it
      Given the caller is signed in as "reader@example.com"
      When the note "Lunch" of "Spring Open" is deleted
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A refusal for want of being a manager deletes nothing
      Given the caller is signed in as "scorer@example.com"
      And the note "Lunch" of "Spring Open" is deleted
      And the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the notes listed hold "Lunch"

    Scenario: A reader who is not signed in is told so
      When the note "Lunch" of "Spring Open" is deleted
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the note "Lunch" of "Spring Open" is deleted
      Then the website says the reader is not signed in
