@browser
Feature: Forms are shown in a dialog

  Every form on the site is shown the same way, so that a reader who has filled
  in one knows where to look on the next: what the form is for across the top,
  what to fill in beneath that, and the buttons beneath that, the one that does
  it first.

  A form is the whole of the page it is on. It takes the place of the white
  panel other content sits in, and stands on the page's own background.

  This covers forms that are a page's purpose — registering, signing in. The
  theme choice in the footer is a control rather than a form of that kind, and
  keeps the shape it has.

  The register page is the first form, and until there are accounts it is a
  stand-in: it has the shape registering will need and does not pretend to
  register anyone. It is here so that the dialog has a real page to be shown on,
  and it is replaced by the real thing when accounts arrive.

  The register page needs scripting, because registering is guarded by
  reCAPTCHA, so the scenarios that open it switch scripting on first. The
  dialog itself does not need it: the example form's scenarios, with scripting
  off, are what hold it to that.

  A form shows a message only when its field needs attention, which is
  specified with the form. How a message looks is specified here, against the
  example form once it has been refused, because the stand-in has nothing that
  could refuse it.

  Only what needs the example form is here. The rest is asked of the running
  site, in `specs/web/common/dialog`, and the register page with it.

  Rule: A field that needs attention says so beneath itself

    A message is shown only when its field needs attention. These scenarios
    check where a message sits, how it looks and how it is announced, on the
    example form once it has been sent a start below zero, no end and no
    passphrase, so that several fields have a message to look at.

    A field nobody has typed in is not in error, and a screen reader should not
    be told it is.

    Scenario: A message sits beneath its field
      Given a viewport 1200 pixels wide
      And the example form is open
      And "-1" is typed into the start field
      And the dialog is submitted
      Then every message in the dialog sits beneath its field

    Scenario: The messages are bold
      Given a viewport 1200 pixels wide
      And the example form is open
      And "-1" is typed into the start field
      And the dialog is submitted
      Then every message in the dialog is bold

    Scenario: A message is announced with its field
      Given a viewport 1200 pixels wide
      And the example form is open
      And "-1" is typed into the start field
      And the dialog is submitted
      Then every message in the dialog is announced with its field

    Scenario Outline: The messages are red
      Given a viewport 1200 pixels wide
      And a machine that prefers <theme>
      And the example form is open
      And "-1" is typed into the start field
      And the dialog is submitted
      Then every message in the dialog is red

      Examples:
        | theme |
        | light |
        | dark  |

    Scenario Outline: The messages can be read
      Given a viewport 1200 pixels wide
      And a machine that prefers <theme>
      And the example form is open
      And "-1" is typed into the start field
      And the dialog is submitted
      Then every message in the dialog reads against its content at no less than 4.5 to 1

      Examples:
        | theme |
        | light |
        | dark  |
