@postgres
Feature: What a link to set a new password is worth

  Asking what a link is worth is how the page a link to set a new password
  opens knows what to put on it: the form, when the link would set one, and
  otherwise the reason there is nothing to fill in. A reader whose link has
  expired, or has already been used, is owed that on arrival rather than after
  choosing a password that was never going to be kept.

  It is the question setting a new password asks itself before it changes
  anything, asked without changing anything. Both ask it of the same place
  (`setNewPasswordLinks.ts`), so what a reader was shown when the page opened
  and what their submission is answered with are judged the same way, and
  differ only where something happened in between: the link expiring while
  the form was filled in, or being used in another tab. The scenarios below
  follow setting's (`SetNewPassword.feature`), once for the asking where those
  are for the doing.

  The answers are the codes setting is refused with for its link —
  `Link.Expired` and `Link.NoLongerWorks` — and one more, `Link.Works`, for
  the link that would set a password. They are codes rather than sentences because
  what a reader is shown for each is the page's to decide.

  The order they are answered in is the substance of it. A link is only called
  expired once nothing else is wrong with it: an altered link, one made for
  something else, one for a forgotten account, and one already spent are worth
  nothing however old they are, because there is nothing to be had for them,
  and an expired link is one a reader can usefully ask again for.

  Nothing is recorded. Asking does not spend the link, which only a setting
  that was kept does, and asking twice answers twice the same.

  These scenarios run against Postgres, with the application's asking for a
  way back in and its confirming, the event store, read models and record of
  requests carried out the two share. The link is read out of the email the
  email queue holds, as a reader reads it out of their mail.

  Background:
    Given the application's asking for a way back in
    And the application's confirming
    And the moment "2026-09-19T10:00:00Z"

  Rule: A link that would set a password is worth setting one

    Scenario: The link asking for a way back in sent would set a password
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.Works" for setting a password

    Scenario: A link a minute short of an hour old would still set a password
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And 59 minutes have passed
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.Works" for setting a password

  Rule: Asking changes nothing

    Scenario: Asking what a link is worth does not spend it
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And what the link is worth for setting a password has been asked
      When the new password "a different long password" is set with that link
      Then "a different long password" is the password of the account for "someone@example.com"

    Scenario: Asking twice answers the same
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And what the link is worth for setting a password has been asked
      When what the link is worth for setting a password is asked
      Then both askings about setting a password answer the same

  Rule: A link over an hour old has expired

    Scenario: A link a minute over an hour old has expired
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And an hour and a minute have passed
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.Expired" for setting a password

  Rule: A link that has been spent no longer works

    Scenario: A link used once no longer works
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And the new password "a different long password" has been set with that link
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.NoLongerWorks" for setting a password

    Scenario: A link used once is worth nothing rather than expired
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And the new password "a different long password" has been set with that link
      And an hour and a minute have passed
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.NoLongerWorks" for setting a password

    Scenario: A link made before the password was last set no longer works
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the moment "2026-09-19T10:01:00Z"
      And a way back in is asked for "someone@example.com"
      And the second link emailed to "someone@example.com" is taken out of it
      And the new password "a different long password" has been set with that link
      And the link emailed to "someone@example.com" is taken out of it
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.NoLongerWorks" for setting a password

    Scenario: A link made before the account moved to another address no longer works
      Given "someone@example.com" has an account, confirmed, with the password "correct horse battery staple"
      And a way back in is asked for "someone@example.com"
      And the moment "2026-09-19T10:01:00Z"
      And moving to "sam@example.org" has been asked for by the reader signed in to the account for "someone@example.com", with the password "correct horse battery staple"
      And the link emailed to "sam@example.org" is taken out of it
      And moving has been confirmed with that link, signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.NoLongerWorks" for setting a password

  Rule: A link that could set nothing no longer works

    Scenario: A link that has been altered is worth nothing
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link in that email is altered
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.NoLongerWorks" for setting a password

    Scenario: An altered link is worth nothing whatever its age
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link in that email is altered
      And an hour and a minute have passed
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.NoLongerWorks" for setting a password

    Scenario: A link to confirm an email address is worth nothing here
      Given "someone@example.com" has an account, not confirmed
      And a link to confirm the email address, sent to "someone@example.com"
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.NoLongerWorks" for setting a password

    Scenario: A link for an account that has been forgotten is worth nothing
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And the account for "someone@example.com" has been forgotten
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.NoLongerWorks" for setting a password

    Scenario: An expired link for a forgotten account is worth nothing rather than expired
      Given "someone@example.com" has an account, confirmed
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And the account for "someone@example.com" has been forgotten
      And an hour and a minute have passed
      When what the link is worth for setting a password is asked
      Then the link is worth "Link.NoLongerWorks" for setting a password
