Feature: Telling the reader's browser how to treat what it is sent

  A browser does what it is allowed to do with a page unless the page says
  otherwise: it will guess a file's kind from its contents, let another site
  put this one in a frame, and run a script from anywhere the page names. Each
  of those is a way for someone else to use the reader's session, and each is
  closed by a header the site sends with every answer.

  They are sent from one place, and to every answer, an error and a file as
  much as a page, so that a route added later cannot be the one that forgot.

  The policy for what a page may load is as narrow as the site allows. It
  refuses everything from another place except the few the site uses:
  Google's reCAPTCHA, to tell people from programs, Cloudflare's web
  analytics, to count the pages read, and PayPal and Google's sign-in, which a
  form is sent on to. A script written into a page runs only where it is one
  of the site's own, named in the policy by its hash, in every browser that
  knows hashes; one too old to know them runs every script in a page, as all
  did before. The pages' own inline styles are still let through; a style can
  do much less than a script, and moving them out is a change of its own.

  Google's address as a whole is allowed scripts, since reCAPTCHA's are served
  from it, so the policy is not to be leaned on to stop everything. What it
  stops is a script slipped into a page, and a page loading from, sending a
  form to, or being framed by places the site has not named.

  An answer that already carries its own policy keeps it, so that a page that
  needs a stricter one, or to be framed, can say so.

  Only an answer that keeps a policy of its own is here, which needs a route that
  sets one. The rest is asked of the running site, in
  `specs/web/common/security_headers`.

  Rule: Every answer says so

    Scenario: An answer that sets its own policy keeps it
      When a reader asks for a page that sets its own policy
      Then its policy is the page's own
      And it asks that its kind is not guessed
