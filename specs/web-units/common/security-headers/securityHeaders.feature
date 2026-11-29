Feature: Telling the reader's browser how to treat what it is sent

  A browser does what it is allowed to do with a page unless the page says
  otherwise: it will guess a file's kind from its contents, let another site
  put this one in a frame, and run a script from anywhere the page names. Each
  of those is a way for someone else to use the reader's session, and each is
  closed by a header the site sends with every answer.

  They are sent from one place, and to every answer, an error and a file as
  much as a page, so that a route added later cannot be the one that forgot.

  The policy for what a page may load is as narrow as the site allows. It still
  lets the pages' own inline scripts and styles run, since the pages are
  written with them; moving those out so that the policy can refuse them is a
  change of its own. What it refuses already is everything from another place
  except the few the site uses: Google's reCAPTCHA, to tell people from
  programs, Cloudflare's web analytics, to count the pages read, and PayPal
  and Google's sign-in, which a form is sent on to.

  The policy is not a defence against a script slipped into a page: inline
  scripts are allowed, and Google's address as a whole is, so it is not to be
  leaned on for that. What it stops is a page loading from, sending a form to,
  or being framed by places the site has not named.

  An answer that already carries its own policy keeps it, so that a page that
  needs a stricter one, or to be framed, can say so.

  Only an answer that keeps a policy of its own is here, which needs a route that
  sets one. The rest is asked of the running site, in
  `specs/web/common/security-headers`.

  Rule: Every answer says so

    Scenario: An answer that sets its own policy keeps it
      When a reader asks for a page that sets its own policy
      Then its policy is the page's own
      And it asks that its kind is not guessed
