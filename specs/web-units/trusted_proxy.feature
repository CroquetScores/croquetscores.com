Feature: The IP address a request is counted as coming from

  Two of the site's limits count by the IP address a request came from: how
  often one address may ask for a way back in (the TypeScript site's
  `forgotPassword.feature`), and how often signing in may fail from one (its
  `signIn.feature`). Each is worth exactly as much as the address it counts,
  and where that address is read from depends on what sits in front of the
  site.

  With nothing in front, it is the address the connection came in on, and that
  is the truth of it: whoever is asking is at the other end.

  Behind a load balancer or a reverse proxy, every connection comes in from the
  proxy. Counting by the connection then counts every reader as one, and the
  first ten askings in an hour spend the limit for everybody, which locks the
  site's own readers out of the one page that exists for readers who cannot get
  in. The reader's own address is in the request instead, put there by the
  proxy — and it is a header like any other. Anything that can reach the site
  can send one saying whatever it likes, so a site that believes every such
  header has no limit at all: each request names an address nobody has asked
  from before, and every one of them is the first.

  So the site is told which proxy to believe, and believes a forwarded address
  from that proxy and from nowhere else. It is a setting on whatever serves the
  site, like the host the site answers to (the TypeScript site's
  `crossSite.feature`), and it belongs on the same deployment checklist. In
  development nothing sits in front, so it stays blank, and the connection's
  address is the reader's.

  The setting names the proxy rather than answering yes or no, because yes is
  the dangerous answer: yes believes every sender, which is the state described
  above. Naming it means the site is in no doubt about which senders it trusts,
  and the answer does not become wrong the day something else can reach it.

  Believing a proxy is believing the rest of what it says a request arrived
  with, the host it was addressed to among it, which is a second reason to name
  what is believed rather than to trust whatever connects. The host it was
  addressed to decides which website a request is for, and so what the site
  does with it is the TypeScript site's `unknownHost.feature`'s and
  `crossSite.feature`'s.

  Only the setting being refused is here, which is the config loader's. Where the
  address is read from is asked of the running site, in
  `specs/web/common/trusted-proxy`.

  Rule: A setting that names no proxy stops the site starting

    A misspelling here is not something to carry on from. Ignoring it would
    leave a deployed site counting every reader as its proxy, and the first
    anybody would know of it is readers being told to try again later for
    something none of them had done. Refused at startup, it is found by whoever
    is deploying, while they are deploying.

    Scenario: The site refuses to start when what it is told to trust is not an address
      Given the site is told requests are forwarded by "our load balancer"
      When the site starts
      Then it refuses to start
      And what it says names the setting

    Scenario: The site starts when it is told nothing forwards requests to it
      Given the site is told nothing forwards requests to it
      When the site starts
      Then it starts

  Rule: A range that fixes no bits is every address, and stops the site starting

    A range says an address and how many of its leading bits are fixed, so /0
    fixes nothing and is every address there is. Written here it would mean
    believing a forwarded address from whatever could reach the site, which is
    the yes this setting exists to make impossible: no limit at all, and
    nothing to notice. So it is refused with the rest, while somebody is
    deploying.

    Scenario Outline: The site refuses to start when told to trust every address
      Given the site is told requests are forwarded by "<trusted>"
      When the site starts
      Then it refuses to start
      And what it says names the setting

      Examples:
        | trusted    |
        | 0.0.0.0/0  |
        | ::/0       |
        | 10.0.0.0/0 |
