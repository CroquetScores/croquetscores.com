@postgres
Feature: The export says what it did, and emails an error to the administrator

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_files.feature`, beside it.

  Background:
    Given the application's tournaments
    And the moment "2026-10-03T10:00:00Z"
    And a folder for the export that is a Git repository, there and empty
    And the folder has a remote of its own
    And the administrator is "administrator@example.com"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And the tournament is to finish at "2026-10-03T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And the block is to be the best of 1
    And "organiser@example.com" has added the block "Block A"
    And the competition looked at is "Block A"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition

  Rule: It says what it did

    Scenario: It says how many it wrote
      When the export script is run with "--folder export"
      Then the export script says 1 tournament was written

    Scenario: It says how many were already as they should be
      Given the export script has been run with "--folder export"
      When the export script is run with "--folder export"
      Then the export script says 1 tournament was already as it should be

    Scenario: It says how many it removed
      Given the export script has been run with "--folder export"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the export script is run with "--folder export"
      Then the export script says 1 file was removed

    Scenario: It exits with success
      When the export script is run with "--folder export"
      Then the export script exits with success

    Scenario: A website with no tournaments writes nothing and says so
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the export script is run with "--folder export"
      Then the export script says 0 tournaments were written

    Scenario: A website with no tournaments is not a failure
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the export script is run with "--folder export"
      Then the export script exits with success

    Scenario: A failure is said, and exits with failure
      Given writing a file fails
      When the export script is run with "--folder export"
      Then the export script says writing a file failed

    Scenario: A failed run exits with failure
      Given writing a file fails
      When the export script is run with "--folder export"
      Then the export script exits with failure

    Scenario: It says how many it wrote where there were more than one
      Given "organiser@example.com" has created the tournament "Autumn Open"
      When the export script is run with "--folder export"
      Then the export script says 2 tournaments were written

    Scenario: It says how many were already as they should be where there were more than one
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the export script has been run with "--folder export"
      When the export script is run with "--folder export"
      Then the export script says 2 tournaments were already as they should be

    Scenario: It says how many it removed where there were more than one
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the export script has been run with "--folder export"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      When the export script is run with "--folder export"
      Then the export script says 2 files were removed

    Scenario: A tournament already as it should be is not said to be written
      Given the export script has been run with "--folder export"
      When the export script is run with "--folder export"
      Then the export script says 0 tournaments were written

    Scenario: A tournament written is not said to be already as it should be
      When the export script is run with "--folder export"
      Then the export script says 0 tournaments were already as they should be

    Scenario: A file kept is not said to be removed
      When the export script is run with "--folder export"
      Then the export script says 0 files were removed

    Scenario: Only the file taken away is said to be removed
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the export script has been run with "--folder export"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      When the export script is run with "--folder export"
      Then the export script says 1 file was removed

  Rule: An error is emailed to the administrator

    Scenario: A folder that is not there is emailed
      Given the folder for the export is not there
      When the export script is run with "--folder export"
      Then an email was sent to "administrator@example.com"

    Scenario: A folder that is not there is said in the email
      Given the folder for the export is not there
      When the export script is run with "--folder export"
      Then the email says the folder is not there

    Scenario: A folder that is not a repository is emailed
      Given the folder for the export is not a Git repository
      When the export script is run with "--folder export"
      Then an email was sent to "administrator@example.com"

    Scenario: A repository with no remote is emailed
      Given the folder has no remote
      When the export script is run with "--folder export"
      Then an email was sent to "administrator@example.com"

    Scenario: A pull that failed is emailed
      Given the remote cannot be pulled from
      When the export script is run with "--folder export"
      Then an email was sent to "administrator@example.com"

    Scenario: A pull that failed is said in the email
      Given the remote cannot be pulled from
      When the export script is run with "--folder export"
      Then the email says the failure was pulling the folder

    Scenario: A folder that has gone its own way is emailed
      Given the folder has a commit that the remote does not
      And the remote has a commit that the folder does not
      When the export script is run with "--folder export"
      Then an email was sent to "administrator@example.com"

    Scenario: A file that could not be written is emailed
      Given writing a file fails
      When the export script is run with "--folder export"
      Then an email was sent to "administrator@example.com"

    Scenario: A file that could not be written is said in the email
      Given writing a file fails
      When the export script is run with "--folder export"
      Then the email says the failure was writing a file

    Scenario: A push that failed is emailed
      Given pushing to the remote fails
      When the export script is run with "--folder export"
      Then an email was sent to "administrator@example.com"

    Scenario: A push that failed is said in the email
      Given pushing to the remote fails
      When the export script is run with "--folder export"
      Then the email says the failure was pushing the folder

    Scenario: The email says why
      Given pushing to the remote fails because "the remote rejected it"
      When the export script is run with "--folder export"
      Then the email says why: "the remote rejected it"

    Scenario: The email subject warns
      Given writing a file fails
      When the export script is run with "--folder export"
      Then the email subject is "WARNING: Croquet Scores tournament export FAILED"

    Scenario: The email names no account
      Given writing a file fails
      When the export script is run with "--folder export"
      Then the email does not contain "organiser@example.com"

    Scenario: The email does not say the remote's address
      Given the remote's address holds the password "s3cret"
      And pushing to the remote fails
      When the export script is run with "--folder export"
      Then the email does not contain "s3cret"

    Scenario: The email does not say the remote's host
      Given the remote's address holds the password "s3cret"
      And pushing to the remote fails
      When the export script is run with "--folder export"
      Then the email does not contain "git.example.com"

    Scenario: The email's words are not read as markup
      Given pushing to the remote fails because "the remote said <no> & stopped"
      When the export script is run with "--folder export"
      Then the email says why: "the remote said &lt;no&gt; &amp; stopped"

    Scenario: A run that worked sends no email
      When the export script is run with "--folder export"
      Then no email was sent

    Scenario: A run that changed nothing sends no email
      Given the export script has been run with "--folder export"
      When the export script is run with "--folder export"
      Then no email was sent

    Scenario: A flag that is missing is not emailed
      When the export script is run with ""
      Then no email was sent

    Scenario: A flag that is not known is not emailed
      When the export script is run with "--folder export --force"
      Then no email was sent

    Scenario: An email that cannot be sent is a failure
      Given writing a file fails
      And email cannot be sent
      When the export script is run with "--folder export"
      Then the export script exits with failure

    Scenario: An email that cannot be sent is said on the screen
      Given writing a file fails
      And email cannot be sent
      When the export script is run with "--folder export"
      Then the export script says the administrator could not be told

    Scenario: An email that cannot be sent does not undo the run
      Given pushing to the remote fails
      And email cannot be sent
      When the export script is run with "--folder export"
      Then the folder has 1 commit
