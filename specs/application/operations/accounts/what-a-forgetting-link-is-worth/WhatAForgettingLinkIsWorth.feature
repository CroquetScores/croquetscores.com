@postgres
Feature: What a link to confirm forgetting an account is worth

  Asking what a link is worth is how the page a link to confirm forgetting
  opens knows what to put on it: the button that forgets the account, when the
  link would forget it, and otherwise the reason there is nothing to press. A
  reader whose link stopped working while the email sat unread is owed that on
  arrival, rather than after pressing a button that was never going to work.

  It is the question forgetting asks itself before it forgets anything, asked
  without forgetting anything. Both ask it of the same place
  (`forgettingLinks.ts`), so what a reader was shown when the page opened and
  what pressing the button is answered with are judged the same way, and
  differ only where something happened in between: the link running out while
  the page was open, or being used in another tab. The scenarios below follow
  forgetting's (`ForgetAccount.feature`), once for the asking and once for the
  doing.

  The answers are the codes forgetting is refused with — `Link.NoLongerWorks`
  and `ForgetAccount.LastAdministrator` — and one more, `Link.Works`, for the
  link that would forget. Every way a link is worth nothing is the one code,
  since a new link is asked for from the account rather than traded for an old
  one, so there is nothing to tell them apart for. The last administrator is
  told apart, because what would let them be forgotten is giving the role to
  somebody else, which the page can say.

  A link is worth something only to the reader signed in to the account it was
  sent for, so the reader is part of the question: the same link followed
  signed in as somebody else is worth nothing. The reader is the account the
  session names, so one written as no account's id is a mistake in whatever
  asked, and is refused rather than answered.

  Nothing is recorded. The account the link names is read and put down again,
  and the administrators are read without being held, since nothing is decided
  here that another request could undo: forgetting asks again, holding them.
  Asking twice answers twice the same.

  These scenarios run against Postgres, with the application's event store and
  read models, and read the link out of the email the email queue holds.

  Background:
    Given the application's forgetting of accounts
    And the moment "2026-09-19T10:00:00Z"
    And "someone@example.com" has an account, confirmed

  Rule: A link that would forget is worth forgetting

    Scenario: The link asking sent would forget the account
      Given forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then the link is worth "Link.Works"

    Scenario: A link a minute short of 15 minutes old would still forget
      Given forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And the moment "2026-09-19T10:14:00Z"
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then the link is worth "Link.Works"

  Rule: Asking changes nothing

    Scenario: Asking what a link is worth forgets nothing
      Given forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then there is an account for "someone@example.com"

    Scenario: Asking twice answers the same
      Given forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And the reader signed in to the account for "someone@example.com" has asked what that link is worth
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then both askings answer the same

  Rule: A link is worth nothing once 15 minutes have passed

    Scenario: A link a minute over 15 minutes old is worth nothing
      Given forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And the moment "2026-09-19T10:16:00Z"
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then the link is worth "Link.NoLongerWorks"

  Rule: A link that has been altered is worth nothing

    Scenario: A link whose signature does not match what it carries is worth nothing
      Given forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And that link is altered
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then the link is worth "Link.NoLongerWorks"

  Rule: A link the site made for something else is worth nothing here

    Scenario: A link to confirm an address is worth nothing here
      Given a link to confirm the email address, sent to "someone@example.com"
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then the link is worth "Link.NoLongerWorks"

  Rule: A link is worth something only to the reader signed in to its own account

    Scenario: A link followed signed in to another account is worth nothing
      Given "other@example.com" has an account, confirmed
      And forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account for "other@example.com" asks what that link is worth
      Then the link is worth "Link.NoLongerWorks"

    Scenario: A reader written as something that is not an account's id is refused
      Given forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account written as "account/nothing" asks what that link is worth
      Then it is refused with "Id.Malformed"

  Rule: A link is worth nothing once its account has been forgotten

    Scenario: A link used once is worth nothing afterwards
      Given the account for "someone@example.com" is taken hold of
      And forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And forgetting has been confirmed with that link, signed in to that account
      When the reader signed in to that account asks what that link is worth
      Then the link is worth "Link.NoLongerWorks"

  Rule: A link for the site's last administrator says so

    The last administrator is told so rather than that the link no longer
    works, since the link is good and what stands in the way is the role, which
    they can give to somebody else. It is said only of a link that would
    otherwise forget: a link of the last administrator's that has run out is
    worth nothing, as anybody's is.

    Scenario: A link for the last administrator says they are the last
      Given "someone@example.com" has been given the role "Administrator"
      And forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then the link is worth "ForgetAccount.LastAdministrator"

    Scenario: A link for an administrator who is not the last would forget
      Given "someone@example.com" has been given the role "Administrator"
      And "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"
      And forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then the link is worth "Link.Works"

    Scenario: A link for the last administrator that has run out is worth nothing
      Given "someone@example.com" has been given the role "Administrator"
      And forgetting has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And the moment "2026-09-19T10:16:00Z"
      When the reader signed in to the account for "someone@example.com" asks what that link is worth
      Then the link is worth "Link.NoLongerWorks"
