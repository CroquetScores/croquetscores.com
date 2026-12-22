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
  did before. A page carries no styles written into it, only stylesheets the
  site serves, so styles are allowed from the site and from nowhere else.

  What it stops is a script slipped into a page, and a page loading from,
  sending a form to, or being framed by places the site has not named.

  An answer that already carries its own policy keeps it, so that a page that
  needs a stricter one, or to be framed, can say so.

  These scenarios ask the running site for its home page, a page that is not
  there and one of its files, and say nothing about what a page holds, which is
  each page's own. An answer that keeps a policy of its own is in
  `specs/web-units/requests/security_headers.feature`, which can mount a route that sets one.

  Rule: A browser is told to keep to the site over secure connections

    Scenario: A page asks to be reached only over a secure connection
      When a reader asks for a page
      Then it asks to be reached only over a secure connection
      And it asks for that for a year

    Scenario: A page does not ask the same of the sites beneath this one
      When a reader asks for a page
      Then it does not ask for that of the sites beneath this one

  Rule: A browser is told not to guess what a file is

    Scenario: A page asks for its kind to be believed
      When a reader asks for a page
      Then it asks that its kind is not guessed

  Rule: A browser is told not to let another site frame the site

    Scenario: A page asks not to be framed by older browsers
      When a reader asks for a page
      Then it asks not to be framed

    Scenario: A page asks not to be framed by current browsers
      When a reader asks for a page
      Then its policy allows no site to frame it

  Rule: A page runs only the scripts the site wrote into it

    The pages are written with scripts of their own, in the page, and a
    browser cannot tell one of those from one slipped in by something a
    reader wrote, such as a comment or a name. So the policy names each of
    the site's own by its hash, and a browser that knows hashes runs no other.

    It still lets every script in a page run for a browser too old to know
    hashes, which would otherwise run none of the site's: the menu, the
    search and registering all need them. A browser that knows hashes passes
    over that where a hash is named, so it is no way in for one.

    Scenario: A page names the scripts it may run by their hashes
      When a reader asks for a page
      Then its policy names the scripts written into a page by their hashes

    Scenario Outline: Every script written into <page> is one its policy allows
      When a reader asks for the page at "<address>"
      Then it has a script written into it
      And every script written into it is one its policy allows

      Examples:
        | page                      | address           |
        | the home page             | /                 |
        | the tournaments of a day  | /tournaments      |
        | the page to register      | /account/register |
        | the help                  | /help             |

  Rule: A page is styled only by the stylesheets the site serves

    A style slipped into a page, by something a reader wrote, runs no code,
    but it can hide a warning or draw something over a button, and a rule
    that loads a picture by a selector can read parts of a page. So no style
    is written into a page: where a page has rules of its own, such as those
    that fit the years to the window, the site serves them as a stylesheet
    the page links (`years_fitted.feature`), and the policy allows styles from
    the site alone. Styles a script sets on an element are not covered by the
    policy, and the site's scripts and the admin's set them that way.

    Scenario Outline: <page> has no style written into it
      When a reader asks for the page at "<address>"
      Then it has no style written into it

      Examples:
        | page                      | address           |
        | the home page             | /                 |
        | a year's page             | /2026             |
        | the page to register      | /account/register |
        | the help                  | /help             |

  Rule: A browser is told what a page may load

    Scenario: A page may load from the site and nowhere else by default
      When a reader asks for a page
      Then its policy allows loading from the site
      And its policy allows nothing else by default

    Scenario: A page may not carry a plug-in
      When a reader asks for a page
      Then its policy allows no plug-ins

    Scenario: A page may not change where its addresses are taken from
      When a reader asks for a page
      Then its policy allows no other base address

    Scenario Outline: A page may run a script from <place>
      When a reader asks for a page
      Then its policy allows scripts from "<place>"

      Examples:
        | place                                 |
        | https://www.google.com/recaptcha/     |
        | https://www.gstatic.com/recaptcha/    |
        | https://static.cloudflareinsights.com |

    Scenario Outline: A page may be sent to <place> by a form
      When a reader asks for a page
      Then its policy allows forms to be sent to "<place>"

      Examples:
        | place                       |
        | https://www.paypal.com      |
        | https://accounts.google.com |

    Scenario: A page may not send a form to any other place
      When a reader asks for a page
      Then its policy allows forms to be sent to nowhere else

    Scenario: A page may not run a script from any other place
      When a reader asks for a page
      Then its policy allows scripts from nowhere else

    Scenario: A page may not ask any other place for anything
      When a reader asks for a page
      Then its policy allows requests to nowhere else

    Scenario: A page may not load an image from any other place
      When a reader asks for a page
      Then its policy allows images from nowhere else

    Scenario: A page may not load a style from any other place
      When a reader asks for a page
      Then its policy allows styles from nowhere else

    Scenario: A page may not be framed from any other place
      When a reader asks for a page
      Then its policy allows frames from nowhere else

    Scenario: A page may carry the frame reCAPTCHA is shown in
      When a reader asks for a page
      Then its policy allows frames from "https://www.google.com/recaptcha/"

    Scenario: A page may carry a frame of the site's own
      When a reader asks for a page
      Then its policy allows frames from the site

    Scenario: A page may ask reCAPTCHA for its answer
      When a reader asks for a page
      Then its policy allows requests to "https://www.google.com/recaptcha/"

    Scenario: A page may tell Cloudflare's web analytics what was read
      When a reader asks for a page
      Then its policy allows requests to "https://cloudflareinsights.com"

  Rule: Google is allowed reCAPTCHA and nothing else of its own

    reCAPTCHA is served from Google's own addresses, and so is a great deal
    else, some of which can be made to answer with a script chosen by whoever
    asks for it. A policy that named the whole of an address would run that
    script as readily as reCAPTCHA's, which is a known way round a policy of
    this kind. So Google is named only where reCAPTCHA is: beneath
    "/recaptcha/", which is where its script, the frame it shows and what it
    asks for are all found, and where Google's own guidance for a policy of
    this kind names it.

    A browser leaves a source's path out once a request has been redirected,
    so this narrows what a page asks for, and not every redirect Google makes.

    That reCAPTCHA still works under these, with Google's real script, is not
    something these scenarios can see, since they stand in for reCAPTCHA.

    Scenario Outline: A page may not run a script from the rest of <place>
      When a reader asks for a page
      Then its policy does not allow scripts from "<place>"

      Examples:
        | place                   |
        | https://www.google.com  |
        | https://www.gstatic.com |

    Scenario: A page may not carry a frame from the rest of Google's address
      When a reader asks for a page
      Then its policy does not allow frames from "https://www.google.com"

    Scenario: A page may not ask the rest of Google's address for anything
      When a reader asks for a page
      Then its policy does not allow requests to "https://www.google.com"

  Rule: A browser is told to give another site no more than the site's address

    A link followed to another site tells it where the reader came from. The
    whole address of a page can say more than that: the tournament, the
    search, or a token in its query. Another site is given the site's address
    and no more, and only over a secure connection.

    Scenario: A page gives another site only the site's address
      When a reader asks for a page
      Then it asks that another site is told only the site's address

  Rule: A browser is told the site uses no camera, microphone or location

    The site asks for none of them, so nothing put in one of its pages can.

    Scenario Outline: A page may not ask for the <thing>
      When a reader asks for a page
      Then it may not ask for the "<thing>"

      Examples:
        | thing       |
        | camera      |
        | microphone  |
        | geolocation |

  Rule: A browser is told to keep the site's window from other sites

    A page the site opens, or one that opens it, could otherwise reach into
    its window. The site opens no window of its own, and Google's sign-in is a
    redirect rather than a window, so nothing it does needs that reach.

    Scenario: A page keeps its window from the pages of other sites
      When a reader asks for a page
      Then it keeps its window from the pages of other sites

  Rule: Every answer says so

    Scenario: An answer that is an error carries them
      When a reader asks for a page that is not there
      Then it asks to be reached only over a secure connection
      And it asks that its kind is not guessed
      And it asks not to be framed
      And it has a policy
      And it asks that another site is told only the site's address
      And it may not ask for the "camera"
      And it keeps its window from the pages of other sites

    Scenario: An answer that is not a page carries them
      When a reader asks for a file that is not a page
      Then it asks to be reached only over a secure connection
      And it asks that its kind is not guessed
      And it asks not to be framed
      And it has a policy
      And it asks that another site is told only the site's address
      And it may not ask for the "camera"
      And it keeps its window from the pages of other sites
