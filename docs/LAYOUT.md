# LAYOUT.md — Copying the Current Site's Layout

Taking the shape of https://croquetscores.com/ — its green header, its dark green secondary navigation and its green footer — and rebuilding it here in the vocabulary `docs/STYLE.md` sets out. The body between the green bars is not part of this: what goes there arrives with the features that specify it.

`docs/SETUP.md` says how the repository is built. `docs/STYLE.md` says what things are called and what the scales are. This says what the site looks like.

---

## 1. What is copied, and what is not

- **Copied**: The header bar, the secondary navigation bar, the footer bar: their colours, their proportions, the way they stack, and how they behave as the screen narrows
- **Copied**: Content sitting in a white panel on a coloured page, which is the arrangement the current site's tables already have and the reason the page behind them can be tinted at all
- **Not copied**: The body content. Tables of tournaments, game scores, commentary — all of it arrives with its own feature and is specified there
- **Not copied**: The current site's markup and CSS. This is a rebuild to the same result, not a transplant: the current navigation is a plain always-visible list, and what replaces it is the `<details>` disclosure the public side already requires

---

## 2. What the current site actually does

Measured from the live site, rather than taken from a screenshot by eye. Recorded here because a value nobody wrote down is a value somebody will later guess at.

- **Header and footer green**: `rgb(70, 165, 70)` — `#46a546`
- **Secondary navigation green**: `rgb(7, 134, 0)` — `#078600`
- **Body background**: `#ffffff`
- **Body text**: `#333333`
- **Family**: `"Helvetica Neue", Helvetica, Arial, sans-serif` at `14px`
- **Site name**: `28px`, bold, white
- **Page title, second line of the header**: `24.5px`, bold, white
- **Header navigation links**: `15.4px`, regular, white, `5px 10px` padding
- **Secondary navigation tabs**: `15.4px`, white, `8px 12px` padding, `5px` radius
- **The tab you are on**: Black background, white text — not a lighter green
- **Header height**: `40px` for the bar alone; `147px` with a page title beneath it
- **Secondary navigation height**: `62px`
- **Footer height**: `87px`
- **Content width**: Full width. No centred column, and a gutter of about `20px`
- **The top bar**: `position: fixed; top: 0` — pinned. The name strip and the section bar below it scroll away

---

## 3. The page, as bars

```
┌─────────────────────────────────────────────┐
│  Croquet Scores      Home  Help …   Account │  pinned bar, green, white
├─────────────────────────────────────────────┤  stays as the page scrolls
│  19th Spanish Championship…                 │  name strip, on a page of a
│  Lunch is at noon                           │  tournament or with a name
├─────────────────────────────────────────────┤  of its own. Scrolls away
│  [Recent]  Commentary  Block A  Block B     │  sections, dark green, only
├─────────────────────────────────────────────┤  when there are any
│    ┌─────────────────────────────────────┐  │
│    │  Latest Tournaments                 │  │  white panel, near-black text
│    │                                     │  │  on the light green page
│    └─────────────────────────────────────┘  │
├─────────────────────────────────────────────┤
│  Donate    …            © 2012–2026, …      │  footer green, white
└─────────────────────────────────────────────┘
```

**The bars run the full width of the window**, at every size, and nothing is centred in a column.

**The top bar is pinned to the top of the window** and stays there as the page scrolls, as the current site's does. It holds the site's name, the search, the navigation and the account, and nothing else, so it is the same one row on every page. Everything below it — the name strip, the section bar — scrolls away. That is what keeps a three-line tournament name off a phone screen once reading has started, while the site name and the way out remain in reach.

The last thing in the pinned bar is the account menu, drawn as a filled person: pressed, it opens on what a reader can do with their account — registering, signing in and asking for a way back in, or, once they are signed in, their own pages and the way out (`account_menu.feature`). It opens with no scripting, as a summary and the details beneath it, and its items are a panel hanging under the bar, in the dialog's surfaces (`docs/STYLE.md` §5b) rather than the bar's green, so that what is read against them is read against white. The person is drawn inline rather than fetched or set in a font: it is one shape, it costs no request, and it takes the colour of the words beside it. It is named in words as well, for a reader who cannot see it. Whichever of its pages is being read is marked inside the menu, as the section bar marks its own, because the pages an account has are in here rather than in the navigation beside it.

Where the links are behind the menu button, on a phone and on a tablet held upright, the way home is in the pinned bar as well, beside the button: the house, as among the links, at least `44px` each way since it is pressed with a thumb, and marked on the home page as the page being read is (`navigation.feature`). The house among the links was two presses away there, and the site's name, the only way home in sight, does not look like a link. The menu keeps its own house, so that it offers the same links at every width, and where the links are in the open the house in the bar is not drawn, so that there is one way home and not two. Between the house and the button is the word `Tournaments`, leading to this year's page (`/2026`), shown and hidden as the house is and marked on this year's page alone: the home page lists only what is being played now or starts soon, and a tournament further off or long finished is on its year's page, which was a scroll down the home page away. It is the year by the server's clock in UTC, as the home page's `All tournaments in` takes it. It is a word and not a second name for home, which the house already is. At `320px` in Welsh, the longest word, the bar stays on one line, the site's name wrapping within it.

That pinning decides the markup. A sticky element only sticks within its own container, so a bar nested inside a header would scroll away the moment the header did. The pinned bar is therefore a `<header>` in its own right, and the name strip is a separate green strip beneath it rather than a second line of the same block.

On a try website a strip sits at the very top of the page, above the pinned bar, saying in bold that this is a safe place to learn the site and that anything entered may be removed at any time (`layout.feature`). It is centred, black on bright yellow (17:1), as a warning is. It scrolls away with the rest, since once read it has said what it has to say. Nowhere else carries it, development included, so that a page worked on there looks as it will where it is served.

On a tournament's pages, its name is on a strip of the header's green beneath the pinned bar, set as the site's name is and on the same green with no line between, so that at the top of the page the two read as one title. The bar keeps its own padding beneath the site's name, since once the page has scrolled it stands alone, and it leads to the tournament's page. Its subtitle, where it has one, is beneath the name on the same strip (`layout.feature`). The pages of the search and of the players name themselves on that strip in the same way (`search.feature`, `website_players.feature`). It scrolls away with the rest, at every width, so that a name or a subtitle of several lines does not keep a phone's screen from what the page says. What is given up is the tournament's name in sight once a player's or a block's page has been scrolled; the page's own heading still says what is being read.

The section bar appears only on pages with sections to move between, and is absent everywhere else rather than present and empty. A tournament's **competitions are tiles only as wide as their names**, with no minimum width: a short name does not stand in a tile wider than it needs, and a name too long for the bar, such as "Championship Singles Block A", wraps within its tile onto tight lines of its own. The tournament's own sections, Recent, Players, Notes and Commentary, are only as wide as their words too. While the tournament has a note its managers wrote that the reader has not read as it is now, Notes is marked with a red asterisk beside it, in the middle of a small pale circle, since red alone is lost on the bar's dark green (`notes.feature`); and Commentary likewise while it has a commentary the reader has not read as it is now (`commentaries.feature`). In such a bar the section being read is a **black tile as tall as its own words**, not as its row: a tile reaching the bar's edges beside a name of three lines was a tall block of black. A team tournament's tests in a group are not tiles of their own but the group's one tile, and the group's page and each of its tests' pages offer Summary and the group's tests in a row of their own above the heading, drawn as a competition's views are, the one being read filled (`group.feature`). A bar of no competitions, such as the years', has the same 8px of green above and below its tiles, with the black of the one being read filling its tab between them.

Content sits in a **white panel with near-black text** on the light green page. That is what makes the tint work: the green is the surface the page is laid on, not the surface anything is read against.

A page whose purpose is a form has no panel. The form is a dialog standing on the light green page instead, centred, with its own title bar, content and buttons (`docs/STYLE.md` §5b).

Everything in a bar lines up with the text inside that panel — the site name, the tabs, the donate button — rather than with the panel's edge. One token carries the offset, so the alignment is a fact stated once instead of a number copied into four rules.

As the window narrows, the bars stay and their contents wrap. The current site wraps its secondary tabs onto two and three rows at `390px` and collapses nothing, which is the behaviour to keep: those tabs are the page's own sections, and hiding them would hide the page.

**An alert says when there is something new to read** (`whats_new.feature`). It is a bordered box on the panel at the top of the home page, and between the site bar and the admin's content on the admin's first page, and on no other page. It is set in light yellow (`#fff48f`) with near-black text, the same in light and dark, so that it stands out from the panel. Beside the message are the way to read it, a light button, and two outlined buttons: to be reminded next time, and to never be shown it. It wraps beneath the message on a phone, and every one of its controls is at least 44 pixels tall. It is yellow, neither the brand green nor the red of a fault, because it is news.

---

## 4. The differences from the current site

1. **The header navigation is short, and ends in the account menu.** Registering, signing in and the rest are inside that menu rather than beside it, so the bar carries one item for an account however many pages an account has. Beside it are `Home`, `Tournaments`, which is this year's page, `Players` and `Help`, and `Admin` for a reader who is signed in: the admin shows nothing to anybody else, so offering it to them would only send them to sign in (`navigation.feature`). `Help` is the pages written in `src/help`, shown in the language the rest of the site is in (`help.feature`). Most of the menu's pages do not exist yet, so each of them answers `404` until the feature that provides it lands — which is the honest state of a layout built before its pages, and worth knowing before anyone reports it as a fault.
2. **The body is out of scope.** Between the bars there is a panel with a heading in it and nothing else until a feature says otherwise.
3. **The page behind the panel is a very light green**, where the current site is white.
4. **The secondary navigation is kept**: dark green, tabs with a `5px` radius, the current one on black.

---

## 5. What changes in the style foundation

`docs/STYLE.md` and `src/assets/site.css` were written before this brief. Three things in them change, each named here so it is a decision rather than a drift.

**The centred column gives way to full-width bars.** The foundation holds everything to `--page-max`. The bars now run edge to edge, and `.page` keeps its job of holding the _contents_ of a bar off the window edge. Prose stays held to `--measure`, because a line of text spanning a desktop window is tiring to read whatever the bars do.

**The palette changes, and gains a panel.** `--accent` becomes `#46a546`, a new `--accent-strong` carries the secondary navigation's `#078600`, `--surface` becomes the light green, and `--panel` with `--panel-ink` carry the white and the black that content is actually read in. This is what the tokens were for: a palette swap is one `:root` block, and any rule outside it that needs touching was wrong.

**The disclosure earns its place.** With four items rather than one, the `<details>` menu below `40rem`, and on a tablet held upright, is doing real work, and the existing browser scenarios covering it still apply unchanged.

---

## 6. Dark, and choosing it

Light was settled first, so that every change was checked against the theme somebody was actually looking at. It is settled, so dark is here, and so is a way to ask for it.

Dark is not light inverted. Three things change beyond lightness. The bars give up the brand's green for black, since a full-width band of green glares at night: the section bar is the darker black, and the header and footer a black a little lighter, as in light the section bar is the darker green. The tile marking the current section turns pale — black on a dark bar reads as a hole rather than as a selection. And links take a colour of their own, because the dark green that works on white disappears on a dark panel.

**The two palettes are one block.** Each token pairs its light and dark value in a single `light-dark()` declaration, and which one applies follows `color-scheme`. A second palette kept in step with the first is a thing that goes out of step, so there is not one.

Those pairs sit behind `@supports (color: light-dark(#000, #fff))`, and the plain light values on `:root` in front of them are the whole palette for a browser that cannot answer that query. It is written that way because the obvious alternative does not work. Writing each token twice — the plain value, then the `light-dark()` one — looks like a fallback and is not: a custom property is not checked when it is declared, so a browser that cannot evaluate `light-dark()` accepts the second line all the same and throws the plain value away. The failure only surfaces when `background: var(--surface)` is worked out, and a property that is invalid at that point falls back to transparent. The page would have lost its colours rather than landed on light. That was reproduced, not reasoned: written twice, an unknown colour function leaves the background transparent; behind `@supports`, the light value is kept.

**Choosing a theme is therefore one property.** `color-scheme: light` or `color-scheme: dark` on `<html>`, set from a `data-theme` attribute the server renders. No rule below the palette knows a choice was made.

**The choice is made without JavaScript**, because the public side has none. The control is a form of three submit buttons in the footer — Light, Dark, System — which posts to `/theme`. That records the choice in a cookie and answers `303` back to the page the reader was on, so the back button does not offer to post it again. System is not a third theme: it clears the cookie, because choosing it is choosing not to have chosen.

The cookie is `HttpOnly`, `SameSite=Lax`, a year long, and **always `Secure`**. It is not worked out from the request: behind whatever terminates HTTPS in front of the application, the connection that reaches it is plain HTTP, so `request.protocol` would say `http` on every request and the cookie would never be `Secure` where it most needs to be — and reading `X-Forwarded-Proto` instead means trusting a header any client can send. Chromium and Firefox treat `localhost` and `127.0.0.1` as secure contexts, so development over plain HTTP loses nothing there. Safari has historically not, so a developer checking the theme choice in Safari against `http://localhost` should expect it not to stick.

**Another site cannot make the choice.** A page elsewhere could otherwise put a button in front of a reader that posts to `/theme`, and the reader's browser would carry the result back and keep it for a year. Such a post is refused with `403`, by the same guard that stands in front of every change on this site (`docs/SETUP.md` §7.7).

**A page that depends on a cookie is not a page anyone else may cache.** The public pages were `public, max-age=60`; they are now `private, no-cache` with `Vary: Cookie`. The `ETag` still does the work — a revalidation that finds nothing changed costs a `304` and no body — but a shared cache can no longer hand one reader's theme to another.

The admin SPA's page is built by Vite ahead of time, and the server says the choice into it as it sends it, putting `data-theme` on `<html>` as it does on every other page (`admin.feature`). The SPA does not read the cookie, and is not made to: loosening `HttpOnly` for a colour would loosen it for whatever is copied from it later. The admin offers the same choice beneath whatever it draws: the public footer's own form, said into its page with the rest, posting to the same `/theme` and coming back to the admin, so that there is one choice rather than two.

---

## 7. Settled

- **The page title in the header** is optional from the start, so the shape is right when the first page brings one.
- **The footer keeps the PayPal donate button**, alongside the plea and the copyright line.
- **The footer's links are on a row of their own, at the right**: Privacy, Terms of use and Report a bug, in that order, beneath the donation, the plea and the copyright and above the theme and language choices, which they end level with (`layout.feature`). They are for finding and not for reading, so they do not share a line with what is read. The one exception is the administrator's name in the copyright line, which is a link that opens an email to the administrator headed "Croquet Scores Enquiry" (`layout.feature`): it is a part of that phrase, not one of the footer's links, and is left where the phrase puts it.
- **The footer says which version of the site the page came from**, as `v276` after the copyright: the number of times `main` has moved, counted when the site is built (`build_version.feature`). It is a number and not words so that it needs no translating, and it is absent, not "unknown", where the site has none, as in development.
- **The content green** is chosen from four candidates rendered against the real bars and a white panel. `A #f4f9f4` is so faint the panel all but disappears into it; `D #dcecdc` is definite and starts to feel heavy. **The recommendation is `C #e6f2e6`**, where the panel reads as a distinct surface and the green is unmistakably green without competing with the header. `B #eef6ee` is the quieter alternative if `C` looks too present once it is on a real page.

---

## 8. Settled while building

- **The content green is `C #e6f2e6`.**
- **Panel text is the foundation's near-black `--ink`** (`#16181c`) rather than pure `#000`: black to look at, slightly kinder to read.
- **A long tournament name wraps** onto as many lines as it needs, as the current site's does. The name is the page, and truncating it would lose the one thing the reader came for.
- **The bars are tight.** The pinned bar is `44px`. The section bar is the exception, by choice: each tab has `10px` of padding on every side of its words and the bar has `8px` of green above and below its tabs, which makes it about `63px` at the body size, worked out from the rules and not measured. Inline navigation items are `36px` at least, while the ones inside the disclosure keep `44px`: those are pressed with a thumb, these are pointed at with a mouse. `36px` still clears the `24px` that WCAG 2.2 asks for. That exception is for the inline navigation and nothing else: the theme buttons in the footer are on screen on a phone and pressed with a thumb, so they are `44px` at every width, like the Donate button beside them.
- **Competitions are tiles; the active tab hugs its words beside them.** In a bar with competitions, each competition is a tile as wide as its name and every tab is as tall as its own words, so that a name wrapped onto three lines does not make the current tab beside it a tall block of black. Elsewhere the active tab fills the height of its row, with no row gap on the section list, so the black runs between wrapped rows. The list has 8px of padding above and below it, so that the black is a tile in the green bar rather than the bar itself.
- **Bar contents align with panel text**, through `--panel-inset`.

---

## 9. Done when

- A public page renders as bars — pinned header, optional title strip, optional sections, content, footer — full width at every size, with the content in a white panel on light green.
- The top bar is still at the top of the window after the page has been scrolled, and everything below it has gone.
- The section bar has 8px of green above and below its tabs, and the current section's black does not reach the top or bottom of the bar.
- The site name, the section tabs and the donate button all start at the same left edge as the text in the panel.
- The header holds the site name and four links, and they are reachable at `390px`: shown plainly from `40rem` while the window is wider than it is tall, behind the disclosure otherwise, with the house and `Tournaments` beside the disclosure where they are behind it.
- A page with sections renders the dark green secondary navigation beneath the header, the current section on black, wrapping rather than collapsing as the screen narrows.
- Nothing outside the token block names a colour.
- A reader whose machine is set to dark gets dark, and every measured pairing in it meets WCAG AA.
- A reader can choose Light, Dark or System in the footer with JavaScript switched off, is taken at their word on every other page, and is still taken at their word on the next visit.
- `npm run lint`, `npm run typecheck` and `npm run build` are clean, and the scenarios of the pages and the layout pass, the browser ones covering the navigation among them (`cargo test --locked --test web` and the web crate's layout and theme targets, in `src/`).
