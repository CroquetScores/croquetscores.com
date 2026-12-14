@postgres
Feature: A sitemap lists every page a search engine should find

  A search engine finds a page by following links to it, which reaches a
  tournament that is linked to from the home page or a year and misses one
  that is not, and does not know what else is there. A sitemap says what is
  there: one file, at "/sitemap.xml", that the robots file points to
  (`search_engines.feature`), listing the pages that are for a reader to find.

  It lists the home page, each year that has a tournament in it, each sport in
  a year that has one, and each tournament's page: the pages a reader lands on
  by searching for a tournament, a year or a sport. A tournament's own sections
  (its players, its rankings, its notes) are not listed, since a search for a
  player's name is answered by the tournament, and a crowd of near-copies of
  its page would be a worse answer than the one page. A page that is not for a
  reader to find, such as the admin and the sign-in, is not listed, and nor is
  anything the robots file asks to be left alone.

  Each website has its own, listing its own tournaments at its own address, so
  that croquetscores.com's names no page of gateballscores.com. A tournament is
  listed once, at the address it has now: one it has moved on from leads there
  for good (`tournament.feature`), and is not a page of its own to find.

  A sitemap is for the websites that are found. Where search engines are not
  welcome, and on a try website or a developer's computer whatever the setting
  says (`search_engines.feature`), there is none: asking for it is a page that
  is not there, since a list of what to find on a website that is not to be
  found would say the opposite of the robots file.

  Only the splitting of a sitemap is here. It needs fifty thousand pages, which
  are made up for the scenario since a running site cannot be given that many
  tournaments; the rest is in `specs/web/common/sitemap`. These scenarios ask
  the application in process, with the sitemap mounted and each request placed
  on the website its host names, as the site will once it is served.

  Rule: A sitemap holds no more than a search engine reads

    A search engine reads at most fifty thousand addresses from a sitemap. A
    website with more is given an index at "/sitemap.xml" naming sitemaps of
    its own, each of no more than that, so that what is past the limit is not
    quietly left unread.

    Scenario: A website with fifty thousand pages has a sitemap of its pages
      Given the site is told search engines are welcome
      And a website with 50000 pages to list
      When the sitemap is asked for at "croquetscores.com"
      Then it is an XML sitemap

    Scenario: A website with more than fifty thousand pages has an index
      Given the site is told search engines are welcome
      And a website with 50001 pages to list
      When the sitemap is asked for at "croquetscores.com"
      Then it is an XML sitemap index

    Scenario: The index names the first sitemap
      Given the site is told search engines are welcome
      And a website with 50001 pages to list
      When the sitemap is asked for at "croquetscores.com"
      Then it names the sitemap "https://croquetscores.com/sitemap-1.xml"

    Scenario: The index names the second sitemap
      Given the site is told search engines are welcome
      And a website with 50001 pages to list
      When the sitemap is asked for at "croquetscores.com"
      Then it names the sitemap "https://croquetscores.com/sitemap-2.xml"

    Scenario: The first sitemap lists fifty thousand pages
      Given the site is told search engines are welcome
      And a website with 50001 pages to list
      When the sitemap "sitemap-1.xml" is asked for at "croquetscores.com"
      Then it lists 50000 pages

    Scenario: The second sitemap lists the page that is left
      Given the site is told search engines are welcome
      And a website with 50001 pages to list
      When the sitemap "sitemap-2.xml" is asked for at "croquetscores.com"
      Then it lists 1 page
