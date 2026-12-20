@postgres
Feature: A tournament's manager notes through the API

  A manager of a tournament, or an app with their key, adds a note to it by
  sending `POST /api/v1/tournaments/{id}/notes` with the note's title and its
  description, with the tournament named by the part of its id after
  "tournament/". It is answered `201` with the note's id. A note's description
  may be far longer than anything else the API is sent, so the body this takes
  is larger than the others are held to.

  The notes are listed with `GET /api/v1/tournaments/{id}/notes`, and one is
  opened with `GET .../notes/{note}`, with the note named by the part of its id
  after "manager-note/". One is edited by sending `POST .../notes/{note}/edit`
  its title and its description, said again together, and deleted for good by
  sending `POST .../notes/{note}/delete` with no body; each is answered `204`.

  Only a manager may do any of it, a scorer among those who may not: what the
  tournament refuses is answered with its code, as the API answers any refusal
  (`errors.feature`), and so is what breaks a rule, with the field it is about.
  A change is asked for as `writer.feature` says of every change. A read is
  answered for the key sent, which may be one made only to read, or, where none
  is sent, for the reader signed in, and to nobody else, so it is not to be
  kept.

  Each was at `/api/site/tournaments/{id}/notes`, which the website's pages
  called. It is no longer there, so that there is one address for it to be at.
  A read there was refused when another website's page asked it through a
  reader's browser; here, as every read of the API is, it is not. Another
  website's page still cannot read what is answered, since no CORS headers are
  sent, and the session is sent with such a request only when the reader
  follows a link, which shows the answer to the reader and to nobody else.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "stranger@example.com" has an account, confirmed, called "Sam Stranger"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
    And the manager note is to say "Lunch is at noon."
    And "organiser@example.com" has added the manager note "Lunch" to "Spring Open"

  Rule: A manager adds a note

    Scenario: A manager adds a note
      Given the caller is signed in as "organiser@example.com"
      When the note "Bring tea" is added to "Spring Open"
      Then the API answers 201
      And the API says the id of the note

    Scenario: A note added is listed
      Given the caller is signed in as "organiser@example.com"
      And the note "Bring tea" is added to "Spring Open"
      When the notes of "Spring Open" are asked for
      Then the notes listed hold "Bring tea"

    Scenario: A note with no title is refused with the field at fault
      Given the caller is signed in as "organiser@example.com"
      When the note "" is added to "Spring Open"
      Then the API answers 422
      And the API says the field at fault is "title"

    Scenario: A note too big for any other request is let through
      Given the caller is signed in as "organiser@example.com"
      When a note with a description of 700000 accented letters is added to "Spring Open"
      Then the API answers 201

    Scenario: A key adds a note for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the note "Bring tea" is added to "Spring Open"
      Then the API answers 201

    Scenario: A reader who is not signed in may not add one
      When the note "Bring tea" is added to "Spring Open"
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not add one
      Given the caller is signed in as "stranger@example.com"
      When the note "Bring tea" is added to "Spring Open"
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the note "Bring tea" is added to "Spring Open" at the address it was at
      Then the API answers 404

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

    Scenario: A key lists them for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the notes of "Spring Open" are asked for
      Then the notes listed hold "Lunch"

    Scenario: A key made only to read lists them
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      When the notes of "Spring Open" are asked for
      Then the notes listed hold "Lunch"

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the notes of "Spring Open" are asked for
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "stranger@example.com"
      When the notes of "Spring Open" are asked for
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the notes of a tournament that is not there are asked for
      Then the API's code is "ManagerNotesOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is refused
      When the notes of "Spring Open" are asked for
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: The address they were at is gone
      Given the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for at the address they were at
      Then the API answers 404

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

    Scenario: A key made only to read opens it
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      When the note "Lunch" of "Spring Open" is asked for
      Then the note says its title is "Lunch"

    Scenario: A note the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When a note that is not there is asked for in "Spring Open"
      Then the API's code is "ManagerNoteToEdit.NoSuchManagerNote"

    Scenario: A note of another tournament is refused
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the manager note "Dinner" to "Autumn Open"
      And the caller is signed in as "organiser@example.com"
      When the note "Dinner" of "Autumn Open" is asked for in "Spring Open"
      Then the API's code is "ManagerNoteToEdit.NoSuchManagerNote"

    Scenario: A note that was deleted is refused
      Given "organiser@example.com" has deleted the manager note "Lunch" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the API's code is "ManagerNoteToEdit.NoSuchManagerNote"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When a note of a tournament that is not there is asked for
      Then the API's code is "ManagerNoteToEdit.NoSuchTournament"

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "stranger@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is refused
      When the note "Lunch" of "Spring Open" is asked for
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is asked for at the address it was at
      Then the API answers 404

  Rule: A manager edits a note

    Its title and what it says, said again together, what it says left empty
    being nothing. Any manager of the tournament may edit any of its notes.

    Scenario: A note's title is edited
      Given the caller is signed in as "organiser@example.com"
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the API answers 204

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

    Scenario: A key edits it for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the API answers 204

    Scenario: A key made only to read may not edit it
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the API answers 403
      And the API's code is "ApiKey.ReadOnly"

    Scenario: A title that is missing is refused with the field at fault
      Given the caller is signed in as "organiser@example.com"
      And the note is to be titled ""
      When the note "Lunch" of "Spring Open" is edited
      Then the API answers 422
      And the API says the field at fault is "title"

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
      Then the API's code is "EditManagerNote.NoSuchManagerNote"

    Scenario: A note that was deleted is refused
      Given "organiser@example.com" has deleted the manager note "Lunch" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the API's code is "ManagerNote.Deleted"

    Scenario: A scorer may not edit it
      Given the caller is signed in as "scorer@example.com"
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not edit it
      Given the caller is signed in as "stranger@example.com"
      And the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader who is not signed in may not edit it
      Given the note is to be titled "Lunch at one"
      When the note "Lunch" of "Spring Open" is edited
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      And the note is to be titled "Lunch at one"
      And the note "Lunch" of "Spring Open" is edited at the address it was at
      When the note "Lunch" of "Spring Open" is asked for
      Then the note says its title is "Lunch"

  Rule: A manager deletes a note

    For good: nothing of it is listed or opened afterwards.

    Scenario: A note is deleted
      Given the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is deleted
      Then the API answers 204

    Scenario: A deleted note is not listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the note "Lunch" of "Spring Open" is deleted
      When the notes of "Spring Open" are asked for
      Then the notes listed do not hold "Lunch"

    Scenario: A key deletes it for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the note "Lunch" of "Spring Open" is deleted
      Then the API answers 204

    Scenario: A note that was deleted already is refused
      Given "organiser@example.com" has deleted the manager note "Lunch" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the note "Lunch" of "Spring Open" is deleted
      Then the API's code is "ManagerNote.Deleted"

    Scenario: A note the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When a note that is not there is deleted in "Spring Open"
      Then the API's code is "DeleteManagerNote.NoSuchManagerNote"

    Scenario: A scorer may not delete it
      Given the caller is signed in as "scorer@example.com"
      When the note "Lunch" of "Spring Open" is deleted
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A refusal for want of being a manager deletes nothing
      Given the caller is signed in as "scorer@example.com"
      And the note "Lunch" of "Spring Open" is deleted
      And the caller is signed in as "organiser@example.com"
      When the notes of "Spring Open" are asked for
      Then the notes listed hold "Lunch"

    Scenario: A reader who is not signed in may not delete it
      When the note "Lunch" of "Spring Open" is deleted
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      And the note "Lunch" of "Spring Open" is deleted at the address it was at
      When the notes of "Spring Open" are asked for
      Then the notes listed hold "Lunch"
