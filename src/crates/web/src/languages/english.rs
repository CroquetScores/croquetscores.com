//! The site's words in English, and the language every other falls back to for
//! a word it has not got. Keyed by what each word is for; a rule broken is keyed
//! by its code, so that every form saying it says it the same way.
use std::sync::LazyLock;

use croquetscores_domain::tournaments::value_objects::country_names::COUNTRY_NAMES;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_format::TournamentFormat;

use crate::languages::page_words::{Direction, Language, words};

/// English, and its catalogue.
///
/// # Panics
///
/// On first use, where its catalogue has two entries for the same thing, as `words` says. Its
/// feature reads it, so one that has fails there before a page could.
pub static ENGLISH: LazyLock<Language> = LazyLock::new(|| Language {
    tag: "en",
    name: "English",
    direction: Direction::LeftToRight,
    words: words(
        WRITTEN
            .iter()
            .map(|(key, said)| ((*key).to_owned(), (*said).to_owned()))
            .chain(named_by_the_domain()),
    ),
});

// What a tournament is played in and where, by code, as the API offers them to
// the admin's form. English takes the names the domain knows them by, rather
// than writing each out a second time to drift from it.
fn named_by_the_domain() -> impl Iterator<Item = (String, String)> {
    let sports = Sport::ALL
        .into_iter()
        .map(|sport| (format!("sport.{}", sport.code()), sport.name().to_owned()));
    let formats = TournamentFormat::ALL.into_iter().map(|format| {
        (
            format!("format.{}", format.code()),
            format.name().to_owned(),
        )
    });
    let countries = COUNTRY_NAMES
        .into_iter()
        .map(|(code, name)| (format!("country.{code}"), name.to_owned()));
    sports.chain(formats).chain(countries)
}

const WRITTEN: &[(&str, &str)] = &[
    // The site's own bars. What the site is called is not among them: a name
    // is not a word of anybody's language, so it is configured and filled into
    // the plea that names it.
    ("site.skipToContent", "Skip to content"),
    ("navigation.menu", "Menu"),
    ("navigation.label", "Primary"),
    ("navigation.home", "Home"),
    ("navigation.tournaments", "Tournaments"),
    ("navigation.help", "Help"),
    ("navigation.admin", "Admin"),
    ("sections.label", "Sections"),
    ("theme.label", "Theme"),
    ("theme.light", "Light"),
    ("theme.dark", "Dark"),
    ("theme.system", "System"),
    ("footer.donate", "Donate"),
    ("footer.plea", "Are you enjoying {siteName}? Please donate to help further development."),
    ("footer.copyright", "© Copyright {years}, {owner}"),
    ("footer.writeToOwner", "Send an email to {owner}"),
    ("footer.privacy", "Privacy"),
    ("footer.termsOfUse", "Terms of use"),
    ("footer.reportBug", "Report a bug"),
    ("footer.installSite", "Install the site"),
    ("footer.addToHomeScreen", "Add to home screen"),
    (
        "privacy.contact",
        "Questions about this page, or about what is kept about you: {emailAddress}",
    ),
    // The box a reader ticks to agree to the terms of use for those who write,
    // on the forms where writing begins. The link's words are found in the
    // box's and made the link, so they must be written exactly as they are
    // there.
    ("termsOfUse.agree", "I agree to the terms of use"),
    ("termsOfUse.link", "terms of use"),
    // Beneath the terms for those who write, as privacy.contact is beneath the
    // privacy statement.
    ("termsOfUse.report", "Report what was written, or ask about these terms: {emailAddress}"),
    ("TermsOfUse.NotAgreed", "Tick the box to agree to the terms of use."),
    // Said on every page of a try website, beneath the site bar.
    (
        "tryWebsite.banner",
        "This is a safe place to learn {siteName}. Anything entered here may be removed at any time.",
    ),

    ("language.label", "Language"),
    ("language.choose", "Change"),

    // The alert that tells a reader there is something new to read.
    ("whatsNew.public.message", "There is something new to read."),
    ("whatsNew.admin.message", "There is something new for the people who run tournaments."),
    ("whatsNew.view", "View what's new"),
    ("whatsNew.later", "Remind me next time"),
    ("whatsNew.never", "Never show me this alert"),

    // The panel at the top of the help that finds a page from a question.
    ("helpSearch.title", "Ask {siteName}"),
    ("helpSearch.label", "Your question"),
    ("helpSearch.submit", "Search"),
    ("helpSearch.none", "No page of the help answers that. Try other words."),
    ("helpSearch.tooLong", "A question can be no longer than {most} characters."),
    ("helpSearch.failed", "The help could not be searched. Try again."),

    ("form.otherwise", "Something here is not right. Check what was entered and try again."),

    // The account menu in the header: what the person stands for, and every
    // item it opens on.
    ("account.menu", "Account"),
    ("account.register", "Register"),
    ("account.signIn", "Sign In"),
    ("account.forgotPassword", "Forgot Password"),
    ("account.signOut", "Sign Out"),
    ("account.profile", "Profile"),
    ("account.changePassword", "Change Password"),
    ("account.changeEmailAddress", "Change Email Address"),
    ("account.changeName", "Change Name"),
    ("account.apiKeys", "API Keys"),
    ("account.setPassword", "Set Password"),
    ("account.forgetAccount", "Forget Account"),

    ("register.title", "Register"),
    ("register.emailAddress", "Email address"),
    ("register.submit", "Register"),
    ("register.withGoogle", "Register with Google"),
    ("register.or", "or"),
    // Said above the form when Google sent the reader back without them being
    // let in, each by the code the way back gave. The register page and the
    // sign in page both say them, so they say "use your email address" rather
    // than naming what either form does with it.
    (
        "SignInWithGoogle.EmailAddressNotVerified",
        "Google has not confirmed that email address is yours, so it cannot be used with Google here. Use your email address below instead.",
    ),
    (
        "SignInWithGoogle.LinkedToAnother",
        "That email address already has an account, linked to a different Google account. Sign in with that Google account, or with your email address and password.",
    ),
    (
        "SignInWithGoogle.NameMissing",
        "Google did not tell us your name, and an account needs one. Use your email address below instead.",
    ),
    (
        "Google.Unreachable",
        "Google could not be reached just now. Try again in a few minutes, or use your email address below.",
    ),
    (
        "Registration.NotAPerson",
        "This did not look like it came from a person. Try again, and if it keeps happening, wait a few minutes and come back.",
    ),

    // A rule the address can break, said beneath the field it is about.
    ("EmailAddress.Missing", "Enter an email address."),
    ("EmailAddress.NoAt", "An email address has an @ in it."),
    ("EmailAddress.MoreThanOneAt", "An email address has one @ in it."),
    ("EmailAddress.NoDomain", "An email address has a domain after the @, such as example.com."),

    ("welcome.title", "Check your email"),
    (
        "welcome.checkEmail",
        "An email is on its way to the address you gave. Follow the link in it to carry on.",
    ),
    (
        "welcome.nothingArrived",
        "If nothing arrives in a few minutes, look in your junk or spam folder.",
    ),
    ("welcome.home", "Back to {siteName}"),
    ("newConfirmationLink.title", "Get a new link"),
    (
        "newConfirmationLink.explanation",
        "The link to confirm your email address has expired. Ask for a new one and it will be sent to the address you registered with.",
    ),
    ("newConfirmationLink.send", "Send me a new link"),
    ("newConfirmationLink.home", "Back to {siteName}"),
    ("newConfirmationLink.signIn", "Sign in"),
    ("newConfirmationLink.sent.title", "Check your email"),
    (
        "newConfirmationLink.sent.explanation",
        "A new link is on its way. Follow it to confirm your email address. If nothing arrives in a few minutes, look in your junk or spam folder.",
    ),
    ("newConfirmationLink.alreadyConfirmed.title", "That email address is already confirmed"),
    (
        "newConfirmationLink.alreadyConfirmed.explanation",
        "There is nothing more to confirm. Sign in with the password you gave when you confirmed it.",
    ),
    ("newConfirmationLink.noLongerWorks.title", "That link no longer works"),
    (
        "newConfirmationLink.noLongerWorks.explanation",
        "Check that you followed the whole link from the email, without anything missing from the end of it. If it still does not work, register again and a new link will be sent.",
    ),
    ("newConfirmationLink.tooMany.title", "Try again later"),
    (
        "newConfirmationLink.tooMany.explanation",
        "Several links have been sent to this address lately. Wait an hour and ask again, and look in your junk or spam folder meanwhile.",
    ),

    ("forgotPassword.title", "Forgotten your password?"),
    ("forgotPassword.emailAddress", "Email address"),
    ("forgotPassword.submit", "Send me a way back in"),
    ("forgotPassword.home", "Back to {siteName}"),
    ("forgotPassword.sent.title", "Check your email"),
    (
        "forgotPassword.sent.explanation",
        "If that address has an account, a link to set a new password is on its way. Follow it within the hour. If nothing arrives in a few minutes, look in your junk or spam folder.",
    ),
    (
        "forgotPassword.tryAgainLater",
        "Too many ways back in have been asked for from here lately. Wait an hour and try again.",
    ),

    ("setNewPassword.title", "Set a new password"),
    ("setNewPassword.password", "Password"),
    ("setNewPassword.confirmPassword", "Confirm password"),
    ("setNewPassword.submit", "Set my new password"),
    ("setNewPassword.home", "Back to {siteName}"),
    ("setNewPassword.signIn", "Sign in"),
    ("setNewPassword.askAgain", "Ask for a new link"),
    ("setNewPassword.changed.title", "Your password has been changed"),
    (
        "setNewPassword.changed.explanation",
        "You have been signed out everywhere you were signed in. Sign in with your new password.",
    ),
    ("setNewPassword.changed.explanationKeysRevoked", "You have been signed out everywhere you were signed in. Sign in with your new password. Your API keys stopped working when your password was changed. Once you have signed in, make new ones on your API keys page for any app that still needs one."),
    ("setNewPassword.expired.title", "That link has expired"),
    (
        "setNewPassword.expired.explanation",
        "A link to set a new password works for an hour. Ask for another, and it will be sent to the same address.",
    ),
    ("setNewPassword.noLongerWorks.title", "That link no longer works"),
    (
        "setNewPassword.noLongerWorks.explanation",
        "It may already have been used, or something may be missing from the end of it. Ask for another if you still need one.",
    ),

    // Said above the fields when the breached password check cannot be asked.
    (
        "BreachedPasswords.Unreachable",
        "Your password cannot be checked just now, so it has not been changed. Try again in a few minutes; your link still works until it expires.",
    ),

    ("forgetAccount.title", "Forget your account"),
    (
        "forgetAccount.explanation",
        "Your name and email address can be made unreadable for good, and your account closed. To be sure it is you, we will email a link to your account's address first, and nothing is forgotten until you follow it.",
    ),
    ("forgetAccount.submit", "Email me the link"),
    ("forgetAccount.sent.title", "Check your email"),
    (
        "forgetAccount.sent.explanation",
        "We have emailed a link to your account's address. It works for 15 minutes, and only while you are signed in to this account.",
    ),
    ("forgetAccount.confirm.title", "Forget your account for good?"),
    (
        "forgetAccount.confirm.explanation",
        "Once forgotten, your name and email address can never be read again, by anybody, and your account cannot be signed in to. It cannot be undone.",
    ),
    ("forgetAccount.confirm.submit", "Forget my account"),
    ("forgetAccount.forgotten.title", "Your account has been forgotten"),
    (
        "forgetAccount.forgotten.explanation",
        "Your name and email address can no longer be read, and you have been signed out everywhere you were signed in.",
    ),
    ("forgetAccount.noLongerWorks.title", "That link no longer works"),
    (
        "forgetAccount.noLongerWorks.explanation",
        "It may have expired, been used already, or be for an account you are not signed in to. Ask again from your account if you still want it forgotten.",
    ),
    ("forgetAccount.lastAdministrator.title", "Your account cannot be forgotten"),
    (
        "forgetAccount.lastAdministrator.explanation",
        "You are this site's only administrator. Give the Administrator role to somebody else, and then your account can be forgotten.",
    ),
    ("forgetAccount.askAgain", "Ask again"),
    ("forgetAccount.home", "Back to {siteName}"),

    ("registrationsSuspended.title", "Registering is suspended for now"),
    (
        "registrationsSuspended.explanation",
        "A service registering needs cannot be reached just now, so nobody can register until it answers again. Nothing you typed was kept.",
    ),
    (
        "registrationsSuspended.tryAgainLater",
        "Try again in a little while. The site's administrator has been told.",
    ),
    ("registrationsSuspended.home", "Back to {siteName}"),

    ("signIn.title", "Sign in"),
    ("signIn.emailAddress", "Email address"),
    ("signIn.password", "Password"),
    ("signIn.submit", "Sign in"),
    ("signIn.forgotPassword", "Forgot Password?"),
    ("signIn.register", "Register"),
    ("signIn.withGoogle", "Sign in with Google"),
    ("signIn.or", "or"),
    (
        "signIn.tryAgainLater",
        "Too many attempts have been made lately. Wait an hour and try again.",
    ),

    // The one answer to a wrong password and to an address nobody registered.
    // It says neither which it was nor which it was not.
    ("SignIn.Failed", "The email address or password is incorrect. Please try again."),

    ("profile.title", "Profile"),
    // A label's colon is its words', since languages set it differently.
    ("profile.name", "Name:"),
    ("profile.emailAddress", "Email address:"),

    // The page where a reader makes the keys an app acts for them with.
    ("apiKeys.title", "API keys"),
    (
        "apiKeys.intro",
        "A key lets an app read, or read and write, for you without being given your password. Keep a key as secret as a password.",
    ),
    ("apiKeys.none", "You have no keys."),
    ("apiKeys.mayRead", "May read"),
    ("apiKeys.mayReadAndWrite", "May read and write"),
    ("apiKeys.made", "Made"),
    ("apiKeys.revoke", "Revoke"),
    ("apiKeys.revoke.title", "Revoke key"),
    (
        "apiKeys.revoke.question",
        "Revoke the key {label}? An app using it will stop working, and it cannot be undone.",
    ),
    ("apiKeys.revoke.confirm", "Revoke key"),
    ("apiKeys.add", "Add Key"),
    ("apiKeys.copy", "Copy"),
    ("apiKeys.copied", "Copied"),
    ("apiKeys.copyManually", "Press Ctrl+C"),
    (
        "apiKeys.shown",
        "For security reasons, your new key is only displayed once. Copy and store it securely now.",
    ),
    ("apiKeys.new.title", "Make a key"),
    ("apiKeys.new.label", "Label"),
    ("apiKeys.new.write", "The app may also write"),
    ("apiKeys.new.limit", "Tournaments"),
    ("apiKeys.new.limitAll", "All tournaments"),
    ("apiKeys.new.limitOne", "Limit to one tournament"),
    ("apiKeys.new.year", "Year"),
    ("apiKeys.new.sport", "Sport"),
    ("apiKeys.new.tournamentName", "Tournament name"),
    ("apiKeys.limitedTo", "Only {name}"),
    ("apiKeys.limitedToOne", "Only one tournament"),
    ("apiKeys.new.submit", "Make key"),
    ("changeName.title", "Change name"),
    ("changeName.name", "Name"),
    ("changeName.submit", "Change name"),

    ("setPassword.title", "Set a password"),
    (
        "setPassword.explanation",
        "Your account has no password: you sign in with Google. To sign in with a password as well, we will email a link to set one to {emailAddress}.",
    ),
    ("setPassword.submit", "Email me a link"),
    ("setPassword.sent.title", "Check your email"),
    (
        "setPassword.sent.explanation",
        "We have emailed you a link to set a password. It works for an hour.",
    ),
    ("setPassword.profile", "Back to your profile"),

    ("changePassword.title", "Change password"),
    ("changePassword.currentPassword", "Current password"),
    ("changePassword.password", "New password"),
    ("changePassword.passwordConfirmation", "Confirm password"),
    ("changePassword.forgotPassword", "Forgot Password?"),
    ("changePassword.submit", "Change password"),
    // Beneath the current password, which is the one it is about.
    ("ChangePassword.WrongPassword", "That is not your password."),

    ("changeEmailAddress.title", "Change email address"),
    ("changeEmailAddress.emailAddress", "New email address"),
    ("changeEmailAddress.currentPassword", "Current password"),
    ("changeEmailAddress.submit", "Send a link to confirm"),
    ("changeEmailAddress.sent.title", "Check your email"),
    (
        "changeEmailAddress.sent.explanation",
        "A link to confirm the move has been sent to the new email address. Follow it, signed in, to move your account there.",
    ),
    ("changeEmailAddress.confirm.title", "Move your account"),
    (
        "changeEmailAddress.confirm.explanation",
        "Your account will move to {emailAddress}. You will sign in with that address from now on.",
    ),
    ("changeEmailAddress.confirm.submit", "Move my account"),
    ("changeEmailAddress.noLongerWorks.title", "This link no longer works"),
    (
        "changeEmailAddress.noLongerWorks.explanation",
        "It has expired, has been used, or was not sent for the account you are signed in to. Ask again from your profile.",
    ),
    ("changeEmailAddress.taken.title", "Your account has not moved"),
    ("changeEmailAddress.profile", "Back to your profile"),
    // Beneath the field each is about.
    ("ChangeEmailAddress.WrongPassword", "That is not your password."),
    ("ChangeEmailAddress.Unchanged", "Your account is at this address already."),
    (
        "ChangeEmailAddress.Taken",
        "That email address has an account of its own now, so yours cannot move there.",
    ),

    ("confirmEmailAddress.title", "Confirm your email address"),
    ("confirmEmailAddress.name", "Name"),
    ("confirmEmailAddress.password", "Password"),
    ("confirmEmailAddress.confirmPassword", "Confirm password"),
    ("confirmEmailAddress.submit", "Confirm my email address"),
    ("confirmEmailAddress.signIn", "Sign in"),
    ("confirmEmailAddress.home", "Back to {siteName}"),
    ("confirmEmailAddress.confirmed.title", "Your email address is confirmed"),
    (
        "confirmEmailAddress.confirmed.explanation",
        "Your account is ready. Sign in with the email address and password you have just given.",
    ),
    ("confirmEmailAddress.expired.title", "That link has expired"),
    (
        "confirmEmailAddress.expired.explanation",
        "A link to confirm an email address works for 24 hours. Ask for a new one, and it will be sent to the same address.",
    ),
    ("confirmEmailAddress.expired.newLink", "Send me a new link"),
    ("confirmEmailAddress.noLongerWorks.title", "That link no longer works"),
    (
        "confirmEmailAddress.noLongerWorks.explanation",
        "Check that you followed the whole link from the email, without anything missing from the end of it. If it still does not work, register again and a new link will be sent.",
    ),
    ("confirmEmailAddress.alreadyConfirmed.title", "That email address is already confirmed"),
    (
        "confirmEmailAddress.alreadyConfirmed.explanation",
        "There is nothing more to do. Sign in with the password you gave when you confirmed it.",
    ),

    // A rule broken, keyed by its code, so that every form saying it says it
    // the same way. Said to whoever typed it, beneath the field it reads.
    ("ApiKeyLabel.Missing", "Enter a label for the key."),
    ("ApiKeyLabel.TooLong", "A label can be at most 60 characters."),
    ("ApiKeyTournament.NotFound", "There is no tournament of that name for that year and sport."),
    ("PersonName.Missing", "Enter a name."),
    ("PersonName.TooShort", "A name has to be at least 3 characters."),
    ("PersonName.TooLong", "A name can be at most 254 characters."),
    ("WorldRankingName.TooShort", "A world ranking name has to be at least 3 characters."),
    ("WorldRankingName.TooLong", "A world ranking name can be at most 254 characters."),
    ("Password.Missing", "Enter a password."),
    ("Password.TooShort", "A password has to be at least 12 characters."),
    ("Password.ConfirmationDiffers", "This is not the same as the password above. Type it again."),
    (
        "Password.Breached",
        "This password is one that has appeared in a data breach somewhere else, so it is not safe to use here. Choose another.",
    ),

    ("javaScriptRequired.title", "Scripting needed"),
    (
        "javaScriptRequired.explanation",
        "Registering needs scripting switched on for this site, so that it can check that whoever is registering is a person. Switch it on, then register again.",
    ),
    ("javaScriptRequired.register", "Back to registering"),
    (
        "javaScriptRequired.forgotPassword.explanation",
        "Asking for a way back in needs scripting switched on for this site, so that it can check that whoever is asking is a person. Switch it on, then ask again.",
    ),
    (
        "javaScriptRequired.forgotPassword.back",
        "Back to asking for a way back in",
    ),
    ("javaScriptRequired.home", "Back to {siteName}"),

    ("errors.backHome", "Back to {siteName}"),
    ("errors.notFound", "Not found"),
    ("errors.refused", "That could not be done"),
    ("errors.refusedDetail", "Something in what was sent was not right."),
    ("errors.sorry", "Sorry"),
    ("errors.sorryDetail", "That request could not be dealt with."),
    ("errors.failed", "Something went wrong"),
    ("errors.reference", "Reference {reference}."),
    (
        "errors.recorded",
        "The error has been logged and an email sent to the administrator. It helps to email the administrator with the reference and a description of what you were doing.",
    ),
    ("errors.message", "Email the administrator"),
    ("errors.messageSubject", "Error {reference} on {siteName}"),
    (
        "errors.messageBody",
        "What I was doing when this happened:

",
    ),
    ("errors.unavailable", "The site is unavailable"),
    (
        "errors.unavailableDetail",
        "The site cannot reach what it needs just now. Please try again later.",
    ),
    ("errors.maintenance", "The site is down for maintenance."),
    ("errors.maintenanceMinutes", "It is expected back in {minutes} minutes."),
    ("errors.maintenanceMinute", "It is expected back in 1 minute."),
    ("errors.maintenanceLonger", "It is taking longer than expected and will be back soon."),

    // The home page's two lists, what each says when it has nothing in it,
    // and the way beneath them to every tournament this year.
    ("home.recentResults", "Recent Results"),
    ("home.recentResults.none", "No games have been added in the last seven days."),
    // The tournaments this device has visited lately, listed above the recent
    // results once there is one (visited_tournaments.feature).
    ("home.visitedTournaments", "Your Recent Tournaments"),
    ("home.visitedTournaments.note", "Filter does not apply to Your Recent Tournaments"),
    ("home.visitedTournaments.remove", "Remove {name} from Your Recent Tournaments"),
    ("home.upcomingTournaments", "Upcoming Tournaments"),
    ("home.upcomingTournaments.none", "No tournaments start in the next sixty days."),
    ("home.allTournaments", "All tournaments in {year}"),
    // A year's page: its heading.
    ("meta.description", "Scores, results and rankings of tournaments, on {siteName}."),
    ("year.heading", "Tournaments in {year}"),
    // The months of a year's page, which are loaded when pressed.
    (
        "year.needsScripting",
        "The months of a year are opened with scripting, which is switched off. Please switch it on for this site.",
    ),
    ("year.showAll", "Show all"),
    ("year.hideAll", "Hide all"),
    ("year.monthNone", "No tournaments start in {month} {year}."),
    ("year.monthFailed", "The tournaments could not be loaded. Please try again."),
    // A sport's page in a year: the same, of the sport alone.
    ("yearSport.heading", "{sport} Tournaments in {year}"),
    ("yearSport.monthNone", "No {sport} tournaments start in {month} {year}."),
    // A tournament's page: its sections, what it says of a game, how long ago
    // one was added, and what it says when it has none.
    ("tournament.recent", "Recent"),
    ("tournament.summary", "Summary"),
    // A tournament played by teams' summary: its table's groups and columns.
    // A test's grid: what each match is the best of, the word between its
    // teams, and its totals beneath the matches.
    ("test.bestOf", "Each match is the best of {count}."),
    ("test.vs", "vs"),
    ("test.matches", "Matches"),
    ("test.games", "Games"),
    ("test.hoops", "Hoops"),
    ("teamSummary.tests", "Tests"),
    ("teamSummary.matches", "Matches"),
    ("teamSummary.games", "Games"),
    ("teamSummary.hoops", "Hoops"),
    ("teamSummary.wins", "Wins"),
    ("teamSummary.losses", "Losses"),
    ("teamSummary.draws", "Draws"),
    ("teamSummary.for", "For"),
    ("teamSummary.against", "Against"),
    ("teamSummary.net", "Net"),
    ("tournament.players", "Players"),
    ("search.label", "Search"),
    ("search.tournaments", "Tournaments"),
    ("search.competitions", "Competitions"),
    ("search.nothingFound", "Nothing was found."),
    ("players.search.label", "Search players"),
    ("players.search.prompt", "Type a player's name to find them."),
    ("players.search.none", "No players were found."),
    ("search.more", "Only the first {count} are shown. Add more of the name to narrow the search."),
    ("websitePlayer.tournament", "Tournament"),
    // A test in a tournament's sections: its two teams' short names.
    ("tournament.test", "{first} vs {second}"),
    ("tournament.notes", "Notes"),
    ("tournament.commentary", "Commentary"),
    ("tournament.beat", "beat"),
    ("tournament.drewWith", "drew with"),
    ("tournament.ago.seconds", "{count} sec"),
    ("tournament.ago.minutes", "{count} min"),
    ("tournament.ago.hour", "1 hour"),
    ("tournament.ago.hours", "{count} hours"),
    ("tournament.none", "No games have been played yet."),
    // A tournament's players' page, when it has none.
    ("players.none", "No players have been added yet."),
    // A tournament's commentaries page, in the words it has always
    // had: how a commentary is listed, and the link to start one.
    ("commentaries.by", "by"),
    ("commentaries.start", "Start new commentary"),
    // The page that starts a commentary.
    ("startCommentary.title", "Start new commentary"),
    ("startCommentary.titleField", "Title"),
    ("startCommentary.submit", "Start commentary"),
    // "New" is said to a screen reader in place of the red asterisk that marks
    // a note or a commentary not read as it is now.
    ("marks.new", "new"),
    // A tournament's Notes page, and a note's own page.
    // The page is headed Manager's Notes, while its section in the bar is Notes
    // (tournament.notes), which is all the room there is for it there.
    ("notes.heading", "Manager's Notes"),
    ("notes.none", "No notes yet."),
    ("note.edited", "edited"),
    // A commentary's page: what it says when it has no comments, what it says
    // of a comment, and the box its writer writes the next one in.
    ("commentary.none", "No comments have been written yet."),
    ("commentary.edited", "edited"),
    ("commentary.edit", "Edit"),
    ("commentary.delete", "Delete"),
    ("commentary.comment", "Comment"),
    ("commentary.add", "Add comment"),
    (
        "commentary.notSent",
        "The comment could not be sent. Load the page again to see whether it was kept.",
    ),
    // The page that changes a commentary's title.
    ("changeCommentaryTitle.title", "Change title"),
    ("changeCommentaryTitle.submit", "Save"),
    // A comment's own page, where its writer edits it or deletes it, and the
    // page that asks before it is deleted.
    ("editComment.title", "Edit comment"),
    ("editComment.save", "Save"),
    ("deleteComment.title", "Delete comment"),
    ("deleteComment.question", "Delete this comment? It cannot be undone."),
    ("deleteComment.confirm", "Delete comment"),
    ("deleteComment.keep", "Keep it"),
    // A player's page: its two parts, how a game is said as the player played
    // it, and what each part says when it has nothing in it.
    ("player.games", "Games"),
    ("player.competitions", "Competitions"),
    ("player.beat", "beat"),
    ("player.lostTo", "lost to"),
    ("player.drewWith", "drew with"),
    ("player.score", "{score} to {opponent}"),
    ("player.noGames", "No games have been played yet."),
    ("player.noCompetitions", "Not entered in any competition yet."),
    // A block's page: its grid's totals, what a score is for the row's player,
    // said aloud rather than shown, and a player who has withdrawn.
    ("block.wins", "Wins"),
    ("block.matches", "Matches"),
    ("block.netGames", "Net Games"),
    ("block.games", "Games"),
    ("block.netHoops", "Net Hoops"),
    ("block.netSf", "Net SF%"),
    ("block.carryForward", "Carry Forward"),
    ("block.carried", "Carry Forward {total}"),
    ("block.won", "won"),
    ("block.lost", "lost"),
    ("block.drawn", "drawn"),
    ("block.withdrawn", "withdrawn"),
    // A game withdrawn, which Spanish says otherwise than a player.
    ("block.gameWithdrawn", "withdrawn"),
    ("block.losses", "Losses"),
    // The column of places at the end of a block's grid, summary and print,
    // and what is said beneath each about how players level on matches won
    // are told apart. Net hoops come first in the second, for a block whose
    // matches are a single game, where net games would only say again what
    // wins have.
    ("block.placing", "#"),
    (
        "block.tieBreak.netGamesNetHoopsWhoBeatWho",
        "Tie breaks are decided by net games then net hoops then who beat who.",
    ),
    (
        "block.tieBreak.netGamesNetSfWhoBeatWho",
        "Tie breaks are decided by net games then net SF% then who beat who.",
    ),
    ("block.tieBreak.netHoopsWhoBeatWho", "Tie breaks are decided by net hoops then who beat who."),
    ("block.tieBreak.netSfWhoBeatWho", "Tie breaks are decided by net SF% then who beat who."),
    ("block.tieBreak.whoBeatWho", "Tie breaks are decided by who beat who."),
    ("block.tieBreak.other", "There is no known tie break method."),
    // The three views of a block, offered beneath its heading.
    ("competition.views", "Views"),
    ("competition.view.grid", "Grid"),
    ("competition.view.summary", "Summary"),
    ("competition.view.orderOfPlay", "Order of Play"),
    ("competition.print", "Print"),
    ("competition.playedTo", "Played to {hoops} hoops"),
    (
        "competition.advantage",
        "Played as Advantage Golf Croquet. Each score is a player's hoops as a percentage of their target (SF%), with their hoops and target beside it.",
    ),
    ("orderOfPlay.none", "No games have been played yet."),
    ("orderOfPlay.column.game", "Game"),
    ("orderOfPlay.column.date", "Date"),
    // A knockout's rounds, named, counted back from the last, and a bye drawn
    // in place of a player.
    ("knockout.round.final", "Final"),
    ("knockout.round.semis", "Semi Finals"),
    ("knockout.round.quarters", "Quarter Finals"),
    ("knockout.round.number", "Round {number}"),
    ("knockout.bye", "Bye"),
    ("knockout.bestOf", "Best of {count}"),
    // A Swiss's table: what each player has played and won, and their results.
    ("swiss.games", "Games"),
    ("swiss.wins", "Wins"),
    ("swiss.winShare", "Win %"),
    ("swiss.results", "Results"),
    // The arrows that scroll a knockout's grid across to its final, and back
    // to its first round.
    ("knockout.onward", "Later rounds"),
    ("knockout.back", "Earlier rounds"),
    // What every list of tournaments shares, on the home page and a year's:
    // the columns each is a table of, and what narrows them.
    ("tournamentList.column.date", "Date"),
    ("tournamentList.column.name", "Name"),
    // A flag, which narrows the lists to its country, named by what it does.
    ("tournamentList.onlyIn", "Only tournaments in {country}"),
    ("tournamentList.usualOrder", "Back to the usual order"),
    ("tournamentList.filter.country", "Country"),
    ("tournamentList.filter.anyCountry", "Any country"),
    ("tournamentList.filter.region", "Region"),
    ("tournamentList.filter.anyRegion", "Any region"),
    (
        "tournamentList.filter.noRegionsBefore",
        "Tournaments added to Croquet Scores prior to November 2026 may not have regions.",
    ),
    ("tournamentList.filter.sport", "Sport"),
    ("tournamentList.filter.anySport", "Any sport"),
    ("tournamentList.filter.submit", "Filter"),
    ("tournamentList.filter.from", "From"),
    ("tournamentList.filter.to", "To"),
    ("tournamentsInDays.heading", "Tournaments from {from} to {to}"),
    ("tournamentsInDays.headingFrom", "Tournaments from {from}"),
    ("tournamentsInDays.headingAll", "Tournaments"),
    ("tournamentsInDays.none", "No tournaments start in these days."),
    ("tournamentsInDays.previous", "Previous"),
    ("tournamentsInDays.next", "Next"),
    ("tournamentsInDays.page", "Page {page} of {last}"),
    // The years there are tournaments in, the secondary navigation of both.
    ("years.label", "Years"),
    // The drop-down list holding the years that do not fit as tabs.
    ("years.earlier", "Earlier years"),

    // The admin's words. The admin draws them in the browser, so the server
    // says them into its page as it sends it: these, and the tournament's
    // refusals below.
    ("admin.newerBuild.message", "A newer version of this site is available."),
    ("admin.newerBuild.reload", "Reload"),
    ("admin.title", "Admin"),
    ("admin.tournaments.new", "New Tournament"),
    ("admin.tournaments.none", "No tournaments"),
    ("admin.tournaments.filter.none", "No tournaments match"),
    ("admin.tournaments.show", "Show"),
    ("admin.tournaments.managerScorer", "Manager/Scorer"),
    ("admin.tournaments.worldRanking", "World Ranking"),
    ("admin.tournaments.notWorldRanking", "Not World Ranking"),
    // Said to a screen reader, since a line through a name is not read out.
    ("admin.tournaments.archived", "Archived"),
    ("admin.tournaments.manage", "Manage"),
    ("admin.tournaments.edit", "Edit"),
    // The administrator's, beside a tournament in the list, to read the events
    // kept of it (events.feature). In English alone (written_in_english_only.rs).
    ("admin.events.open", "Events"),
    ("admin.events.back", "Back to the tournaments"),
    ("admin.events.otherwise", "The events of this tournament cannot be read."),
    ("admin.events.none", "No events"),
    ("EventsOfTournament.NoSuchTournament", "There is no such tournament."),
    ("admin.tournaments.archive", "Archive"),
    ("admin.tournaments.restore", "Restore"),
    ("admin.tournaments.scores", "Scores"),
    ("admin.tournaments.players", "Players"),
    ("admin.years.label", "Years"),
    // What the drop-down list of years says while the year chosen is a tab.
    ("admin.years.earlier", "Earlier years"),
    ("admin.tournament.name", "Name"),
    ("admin.tournament.starts", "Starts"),
    ("admin.tournament.finishes", "Finishes"),
    ("admin.tournament.format", "Format"),
    ("admin.tournament.sport", "Sport"),
    ("admin.tournament.country", "Country"),
    ("admin.tournament.region", "Region"),
    ("admin.tournament.subtitle", "Subtitle"),
    ("admin.rules.handicap", "Played with handicaps"),
    ("admin.rules.drawsAllowed", "Allows drawn results"),
    ("admin.rules.advantage", "Advantage Golf Croquet"),
    ("admin.tournament.levelTestsDrawn", "Level tests are drawn"),
    ("admin.rules.worldRankings", "Counts toward world rankings"),
    ("admin.rules.maximumHoops", "Maximum hoops"),
    ("admin.tournament.national", "National‑level event"),
    ("admin.tournament.international", "International‑level event"),
    ("admin.tournament.optional", "Optional"),
    // Asked of a new tournament named like a test, over the form.
    ("admin.tournament.testTitle", "Is this a test?"),
    (
        "admin.tournament.testQuestion",
        "The name of this tournament looks like a test. A tournament saved here is kept and listed for everybody to see. To try the site out, use the try website, where what you enter may be removed at any time.",
    ),
    ("admin.tournament.testSave", "Save This Tournament"),
    // A refusal with no words of its own, above the fields.
    ("admin.tournament.otherwise", "This cannot be accepted as it is."),
    ("admin.newTournament.title", "New Tournament"),
    ("admin.newTournament.submit", "Create Tournament"),
    ("admin.editTournament.title", "Edit Tournament"),
    ("admin.editTournament.submit", "Update Tournament"),
    // Said in place of the form, for a refusal with no words of its own.
    ("admin.editTournament.otherwise", "This tournament cannot be changed."),
    // A tournament's page, and the tabs what there is to run is in.
    ("admin.view.tabs", "Tournament"),
    ("admin.view.players", "Players"),
    ("admin.view.competitions", "Competitions"),
    ("admin.view.managers", "Managers"),
    ("admin.view.notes", "Notes"),
    ("admin.view.scorers", "Scorers"),
    ("admin.view.rankings", "Rankings"),
    (
        "admin.rankings.file",
        "The world rankings will use the tournament's results through this function, so managers do not need to do anything.",
    ),
    ("admin.rankings.download", "Download games for world ranking"),
    ("admin.rankings.downloadWithGameDate", "Download games for world ranking with game date"),
    // Beneath the links: which competitions the file leaves out, and why, one reason to each.
    ("admin.rankings.allIncluded", "All competitions are included."),
    ("admin.rankings.notIncluded", "The following competitions are not included:"),
    ("admin.rankings.why.handicap", "(played under handicap)"),
    ("admin.rankings.why.drawsAllowed", "(allows drawn results)"),
    ("admin.rankings.why.advantage", "(Advantage Golf Croquet)"),
    ("admin.rankings.why.saidNotTo", "(not ticked to count toward world rankings)"),
    // The world ranking names the site changed to follow the rankings, which the tab lists beneath
    // its links, and the team of a player renamed in one.
    ("admin.rankings.renames", "World ranking names changed by the site, to follow the world rankings:"),
    ("admin.rankings.renamed", "{from} became {to}"),
    ("admin.rankings.renamedInTeam", "({team})"),
    ("rankings.notAvailable", "Rankings are not available"),
    (
        "rankings.notAvailable.sport",
        "This tournament's sport has no world rankings, so there are no rankings to send.",
    ),
    (
        "rankings.notAvailable.notCounted",
        "None of this tournament's competitions counts towards the world rankings.",
    ),
    // Said in place of the tabs, for a refusal with no words of its own.
    ("admin.view.otherwise", "This tournament cannot be run from here."),
    // The administrator's, to delete a tournament that was only a test and tell
    // its managers (delete_tournament.feature). In English alone, as the email
    // it sends is (written_in_english_only.rs).
    ("admin.deleteTournament.open", "Delete"),
    ("admin.deleteTournament.title", "Delete this tournament?"),
    (
        "admin.deleteTournament.explanation",
        "This email is sent to every manager of the tournament, as it is written here.",
    ),
    ("admin.deleteTournament.message", "Email to the managers"),
    (
        "admin.deleteTournament.begun",
        "Hi,

Please use {tryAddress}/ for testing and learning how to use {siteName}.

I have archived the {tournament} tournament.

Regards,
{administratorName}
{siteName}",
    ),
    ("admin.deleteTournament.told", "Its managers have been emailed."),
    ("admin.deleteTournament.emailOnly", "Send Email Only"),
    ("admin.deleteTournament.emailAndArchive", "Send Email and Archive"),
    ("admin.deleteTournament.otherwise", "Something went wrong on the site."),
    ("DeleteTournament.MessageMissing", "Write something to tell the managers."),
    // A competition's page, and the tabs what there is to run is in.
    ("admin.competitionView.tabs", "Competition"),
    ("admin.competitionView.players", "Players"),
    ("admin.competitionView.scores", "Scores"),
    ("admin.competitionView.losers", "Losers"),
    ("admin.losers.add", "Add Losers Knockout"),
    ("admin.losers.round", "Losers of"),
    ("admin.losers.option", "{round} ({count} losers)"),
    ("admin.losers.name", "Losers knockout name"),
    ("admin.losers.none", "No losers knockouts."),
    ("admin.losers.noRounds", "This knockout has no round whose losers could play on."),
    ("admin.losers.remove", "Remove"),
    (
        "admin.losers.readOnly",
        "This knockout's players are the losers of another knockout, put here as each match is decided.",
    ),
    ("admin.hover.losers.add", "Add a knockout for the losers of one of this knockout's rounds"),
    ("Tournament.NoSuchRound", "The knockout has no such round that sends losers on."),
    (
        "Tournament.KnockoutHasLosersKnockouts",
        "Another knockout takes the losers of this one, so its places and its kind cannot be changed.",
    ),
    (
        "Tournament.KnockoutHasLosersKnockoutsInUse",
        "Another knockout in use takes the losers of this one, so archive that one first.",
    ),
    (
        "Tournament.LosersKnockoutSourceArchived",
        "This losers knockout takes the losers of a knockout that is archived, so restore that one first.",
    ),
    (
        "Tournament.LosersKnockoutPlacesFixed",
        "A losers knockout has as many places as the round it takes losers from has matches.",
    ),
    (
        "Competition.PlayersSetAutomatically",
        "The players of a losers knockout are put there as matches are decided, not by hand.",
    ),
    // The section bar of a tournament's page and its competitions' pages.
    ("admin.sections.label", "The tournament and its competitions"),
    ("admin.sections.tournament", "Tournament"),
    // The section bar of the administrator's pages.
    ("admin.administrator.sections.label", "The administrator's pages"),
    ("admin.administrator.sections.tournaments", "Tournaments"),
    ("admin.administrator.sections.accounts", "Accounts"),
    ("admin.administrator.sections.worldRankings", "World Rankings"),
    ("admin.administrator.sections.logs", "Logs"),
    ("admin.administrator.sections.databaseStatus", "Database Access"),
    ("admin.administrator.sections.countries", "Countries"),
    ("admin.administrator.sections.apiKeys", "API Keys"),
    ("admin.administrator.sections.anonymise", "Anonymise"),
    // The page where an administrator changes the limits of a key, in English
    // alone (written_in_english_only.rs).
    ("admin.apiKeys.title", "API Keys"),
    ("admin.apiKeys.none", "No keys work."),
    ("admin.apiKeys.mayRead", "May read"),
    ("admin.apiKeys.mayReadAndWrite", "May read and write"),
    ("admin.apiKeys.keyName", "Key name"),
    ("admin.apiKeys.perMinute", "Requests a minute"),
    ("admin.apiKeys.perDay", "Requests a day"),
    ("admin.apiKeys.save", "Save"),
    ("admin.apiKeys.otherwise", "Something went wrong on the site."),
    ("ApiKeyLimits.NoneAMinute", "Requests a minute must be a whole number above none."),
    ("ApiKeyLimits.NoneADay", "Requests a day must be a whole number above none."),
    ("ChangeApiKeyLimits.NoSuchApiKey", "There is no such key."),
    ("admin.databaseStatus.title", "Database Access"),
    ("admin.databaseStatus.on", "Database access is on."),
    ("admin.databaseStatus.off", "Database access is off."),
    ("admin.databaseStatus.expected", "The site is expected back in {minutes} minutes."),
    ("admin.databaseStatus.expectedOne", "The site is expected back in 1 minute."),
    ("admin.databaseStatus.longer", "It is taking longer than expected."),
    ("admin.databaseStatus.told", "Readers are told: {words}"),
    ("admin.databaseStatus.toldUsual", "Readers are told the usual sentence."),
    ("admin.databaseStatus.minutes", "Minutes expected"),
    ("admin.databaseStatus.words", "Words for readers"),
    ("admin.databaseStatus.turnOff", "Turn off"),
    ("admin.databaseStatus.change", "Change"),
    ("admin.databaseStatus.turnOn", "Turn on"),
    ("admin.databaseStatus.minutesNeeded", "The minutes are needed."),
    ("admin.databaseStatus.otherwise", "Something went wrong on the site."),
    ("DatabaseAccess.MinutesNotWhole", "The minutes must be a whole number."),
    ("DatabaseAccess.MinutesOutOfRange", "The minutes must be from 1 to 1440."),
    ("DatabaseAccess.WordsTooLong", "The words must be no more than 500 characters."),
    ("DatabaseAccess.NotOff", "Database access is not off."),
    ("admin.administrator.title", "Administrator"),
    // The accounts page, a section for each role.
    ("admin.accounts.title", "Accounts"),
    ("admin.roles.add", "Add"),
    ("admin.roles.administrator.heading", "Administrators"),
    ("admin.roles.administrator.none", "No other administrators"),
    ("admin.roles.administrator.removeTitle", "Remove Administrator"),
    (
        "admin.roles.administrator.removeExplanation",
        "{name} will no longer be an administrator of this site.",
    ),
    ("admin.roles.ac-world-ranking-officer.heading", "Association Croquet World Ranking Officers"),
    ("admin.roles.ac-world-ranking-officer.none", "No Association Croquet world ranking officers"),
    (
        "admin.roles.ac-world-ranking-officer.removeTitle",
        "Remove Association Croquet World Ranking Officer",
    ),
    (
        "admin.roles.ac-world-ranking-officer.removeExplanation",
        "{name} will no longer be an Association Croquet world ranking officer.",
    ),
    ("admin.roles.gc-world-ranking-officer.heading", "Golf Croquet World Ranking Officers"),
    ("admin.roles.gc-world-ranking-officer.none", "No Golf Croquet world ranking officers"),
    (
        "admin.roles.gc-world-ranking-officer.removeTitle",
        "Remove Golf Croquet World Ranking Officer",
    ),
    (
        "admin.roles.gc-world-ranking-officer.removeExplanation",
        "{name} will no longer be a Golf Croquet world ranking officer.",
    ),
    // For a refusal with no words of its own, beneath the field or in place
    // of the list. Not about the address, since it may be the session that
    // ended or the site that failed.
    // The page where the world ranking players are imported, and its log, a
    // line for each thing the import says. A count is said after a colon,
    // so that one player and many are said the same way.
    ("admin.worldRankings.title", "Import World Ranking Players"),
    ("admin.worldRankings.import", "Import"),
    ("admin.worldRankings.log", "How the import went"),
    ("admin.worldRankings.ac.reading", "Reading the association croquet list"),
    ("admin.worldRankings.ac.read", "Association croquet players read: {players}"),
    ("admin.worldRankings.ac.kept", "Association croquet players kept: {players}"),
    (
        "admin.worldRankings.ac.refused",
        "The association croquet list could not be read, so its players were left as they were.",
    ),
    ("admin.worldRankings.gc.reading", "Reading the golf croquet list"),
    ("admin.worldRankings.gc.read", "Golf croquet players read: {players}"),
    ("admin.worldRankings.gc.kept", "Golf croquet players kept: {players}"),
    (
        "admin.worldRankings.gc.refused",
        "The golf croquet list could not be read, so its players were left as they were.",
    ),
    ("admin.worldRankings.finished", "Finished"),
    ("admin.worldRankings.failed", "The import did not finish."),
    // For a refusal with no words of its own, as a failure of the site's.
    ("admin.worldRankings.otherwise", "Something went wrong on the site."),
    ("WorldRankingLists.Unreachable", "The world rankings' site could not be reached."),
    // The three below are for the administrator who ran the import, and are
    // written in English only (written_in_english_only.rs).
    (
        "WorldRankingLists.DuplicateNames",
        "The association croquet list gives one full name to more than one player, so none of it was kept. The administrator has been emailed which names.",
    ),
    (
        "WorldRankingLists.DuplicateNumbers",
        "The association croquet list gives one world ranking number to more than one name, so none of it was kept.",
    ),
    (
        "WorldRankingLists.NameTaken",
        "The association croquet list gives a name to a player when the site already keeps it for another, so none of it was kept. The administrator has been emailed which names.",
    ),
    (
        "WorldRankingLists.Unreadable",
        "The list is not laid out as the world rankings lay theirs out: a line in it could not be read, it has nobody on it, or it is not written in UTF-8.",
    ),
    ("admin.countries.title", "Countries"),
    ("admin.countries.none", "No tournament is played in a country the lists do not name"),
    ("admin.countries.otherwise", "Something went wrong on the site."),
    // The page for taking the site over, and what it refuses with.
    ("admin.emergency.title", "In case of emergency"),
    (
        "admin.emergency.warning",
        "PLEASE ONLY USE THIS PAGE IF YOU GENUINELY CANNOT CONTACT {administratorName}. DO NOT TEST THE PAGE.",
    ),
    (
        "admin.emergency.emailed",
        "I have emailed {administrator} and have not heard back from them in the last 48 hours.",
    ),
    (
        "admin.emergency.notEmailed",
        "Tick the box to say you have emailed the administrator and waited 48 hours.",
    ),
    (
        "admin.emergency.wait",
        "YOU HAVE ALREADY ASKED. YOU MUST WAIT UNTIL {when} BEFORE YOU CAN ASK AGAIN.",
    ),
    (
        "admin.emergency.explanation",
        "Use this page if the person who runs this site cannot, and you have come to take it over. What you say is emailed to the people who hold the site's passwords. They decide whether to give them to you, and they answer you themselves, at the email address of your account.",
    ),
    ("admin.emergency.question", "Say who you are, who asked you or why you are taking this on"),
    ("admin.emergency.send", "Send"),
    ("admin.hover.emergency.send", "Check what you have said, and then send it"),
    ("admin.emergency.confirmTitle", "Send this?"),
    (
        "admin.emergency.confirm",
        "What you have said is emailed to the people who hold the site's passwords, and cannot be taken back. Send it?",
    ),
    ("admin.emergency.yes", "Yes, send it"),
    ("admin.hover.emergency.yes", "Email what you have said to them"),
    (
        "admin.emergency.sent",
        "Your message was sent. The people who hold the site's passwords will answer you themselves.",
    ),
    (
        "EmergencyAccess.MessageMissing",
        "Say who you are, who asked you or why you are taking this on.",
    ),
    ("EmergencyAccess.MessageTooLong", "That is too long. Keep it to 2000 characters."),
    (
        "EmergencyAccess.NoContacts",
        "This site has nobody to ask. It has not been told who holds its passwords.",
    ),
    ("EmergencyAccess.NoSuchAccount", "Your account could not be found. Sign in again."),
    (
        "EmergencyAccess.TooSoon",
        "You have asked already. The people asked may be slow to answer, so you can ask again in two days.",
    ),
    ("admin.emergency.otherwise", "Something went wrong on the site."),
    // The page an administrator judges a national or an international
    // tournament on, in English only (written_in_english_only.rs).
    ("admin.notableTournament.title", "Notable tournament"),
    ("admin.notableTournament.tournament", "Tournament"),
    ("admin.notableTournament.adminTournament", "Admin tournament"),
    ("admin.notableTournament.removeNational", "Remove national event status"),
    ("admin.notableTournament.removeInternational", "Remove international event status"),
    (
        "admin.notableTournament.confirmNational",
        "Remove the national event status from {name}? Its managers will be emailed to say so, and that cannot be taken back.",
    ),
    (
        "admin.notableTournament.confirmInternational",
        "Remove the international event status from {name}? Its managers will be emailed to say so, and that cannot be taken back.",
    ),
    ("admin.notableTournament.yes", "Yes, remove it"),
    ("admin.notableTournament.neither", "This tournament is neither national nor international"),
    ("admin.notableTournament.otherwise", "Something went wrong on the site."),
    ("admin.hover.notableTournament.remove", "Ask to take this tournament's status away"),
    (
        "admin.hover.notableTournament.yes",
        "Take the status away and email the tournament's managers",
    ),
    // The page where an administrator anonymises a player, in English only
    // (written_in_english_only.rs).
    ("admin.anonymisePlayer.title", "Anonymise a Player"),
    (
        "admin.anonymisePlayer.warning",
        "Anonymising cannot be undone. Be sure the person asked for it, themselves or through somebody they asked: the site cannot tell.",
    ),
    ("admin.anonymisePlayer.name", "Name"),
    ("admin.anonymisePlayer.search", "Search"),
    ("admin.anonymisePlayer.none", "No players were found."),
    (
        "admin.anonymisePlayer.more",
        "More players were found than are listed. More words find fewer.",
    ),
    (
        "admin.anonymisePlayer.moreWriting",
        "More commentaries and notes were found than are listed. More words find fewer.",
    ),
    ("admin.anonymisePlayer.commentaryOf", "A commentary of"),
    ("admin.anonymisePlayer.noteOf", "A manager's note of"),
    ("admin.anonymisePlayer.selectAll", "Select All"),
    ("admin.anonymisePlayer.team", "for {team}"),
    ("admin.anonymisePlayer.archived", "archived"),
    (
        "admin.anonymisePlayer.comesOff",
        "{name} comes off; their partner keeps their name",
    ),
    (
        "admin.anonymisePlayer.wholePair",
        "Both names come off, since the search cannot tell which is the person",
    ),
    ("admin.anonymisePlayer.anonymise", "Anonymise"),
    ("admin.anonymisePlayer.dialogTitle", "Anonymise players"),
    (
        "admin.anonymisePlayer.confirmOne",
        "1 player is to be anonymised. This cannot be undone.",
    ),
    (
        "admin.anonymisePlayer.confirm",
        "{count} players are to be anonymised. This cannot be undone.",
    ),
    (
        "admin.anonymisePlayer.takeOutOne",
        "\u{201c}{name}\u{201d} is to be taken out of 1 commentary or note. This cannot be undone.",
    ),
    (
        "admin.anonymisePlayer.takeOut",
        "\u{201c}{name}\u{201d} is to be taken out of {count} commentaries and notes. This cannot be undone.",
    ),
    ("admin.anonymisePlayer.yes", "Yes, anonymise them"),
    ("admin.anonymisePlayer.comment", "The request"),
    (
        "admin.anonymisePlayer.commentExplanation",
        "Paste the email that asked for it, and say how you checked who sent it.",
    ),
    ("admin.anonymisePlayer.doneOne", "1 player was anonymised."),
    ("admin.anonymisePlayer.done", "{count} players were anonymised."),
    (
        "admin.anonymisePlayer.takenOutOne",
        "The name was taken out of 1 commentary or note.",
    ),
    (
        "admin.anonymisePlayer.takenOut",
        "The name was taken out of {count} commentaries and notes.",
    ),
    ("admin.anonymisePlayer.otherwise", "Something went wrong on the site."),
    ("admin.anonymisePlayer.before", "Anonymised Before"),
    (
        "admin.anonymisePlayer.noneBefore",
        "Nobody has been anonymised yet.",
    ),
    ("admin.anonymisePlayer.doneBy", "by {name}"),
    (
        "admin.anonymisePlayer.doneByForgotten",
        "by an account since forgotten",
    ),
    ("admin.anonymisePlayer.playersOne", "1 player anonymised"),
    ("admin.anonymisePlayer.players", "{count} players anonymised"),
    (
        "admin.anonymisePlayer.writingOne",
        "the name taken out of 1 commentary or note",
    ),
    (
        "admin.anonymisePlayer.writing",
        "the name taken out of {count} commentaries and notes",
    ),
    ("admin.hover.anonymisePlayer.search", "Find the players with this name"),
    (
        "admin.hover.anonymisePlayer.anonymise",
        "Ask to anonymise the players ticked and take the name out of the writing ticked",
    ),
    (
        "admin.hover.anonymisePlayer.yes",
        "Take the name of every player ticked off the site, and out of every commentary and note ticked",
    ),
    ("admin.logs.title", "Logs"),
    ("admin.logs.from", "From"),
    ("admin.logs.to", "To"),
    ("admin.logs.severity", "Severity"),
    ("admin.logs.text", "Look up"),
    ("admin.logs.show", "Show"),
    ("admin.logs.reading", "Reading log file"),
    ("admin.logs.none", "No log entries"),
    ("admin.logs.otherwise", "Something went wrong on the site."),
    ("admin.logs.older", "Older entries"),
    ("admin.logs.newer", "Newer entries"),
    ("admin.logs.newest", "Newest entries"),
    ("admin.hover.logs.show", "Show the entries that match"),
    ("admin.competitionView.otherwise", "This competition cannot be run from here."),
    // The Competitions tab: each competition's kind, what can be done with it,
    // and the heading the archived ones are under.
    ("admin.competitions.block", "Block"),
    ("admin.competitions.knockout", "Knockout"),
    ("admin.competitions.swiss", "Swiss"),
    ("admin.competitions.view", "View"),
    ("admin.competitions.edit", "Edit"),
    ("admin.competitions.up", "Up"),
    ("admin.competitions.down", "Down"),
    ("admin.competitions.archive", "Archive"),
    ("admin.competitions.restore", "Restore"),
    ("admin.competitions.archived", "Archived competitions"),
    ("admin.competitions.none", "No competitions"),
    ("admin.competitions.add", "Add Competition"),
    // The competition dialog.
    ("admin.competition.addTitle", "Add Competition"),
    ("admin.competition.editTitle", "Edit Competition"),
    ("admin.competition.name", "Name"),
    ("admin.competition.kind", "Kind"),
    ("admin.competition.bestOf", "Best of"),
    ("admin.competition.rounds", "Rounds"),
    ("admin.competition.rounds.single", "Single Round Robin"),
    ("admin.competition.rounds.double", "Double Round Robin"),
    ("admin.competition.rounds.triple", "Triple Round Robin"),
    ("admin.competition.tieBreaks", "Tie Breaks"),
    (
        "admin.competition.tieBreak.net-games-net-hoops-who-beat-who",
        "Net games then net hoops then who beat who",
    ),
    (
        "admin.competition.tieBreak.net-games-net-sf-who-beat-who",
        "Net games then net SF% then who beat who",
    ),
    ("admin.competition.tieBreak.who-beat-who", "Who beat who"),
    ("admin.competition.tieBreak.other", "Other"),
    ("admin.competition.places", "Places"),
    ("admin.competition.round", "Round {number}"),
    ("admin.competition.bestOfs", "Best ofs"),
    ("admin.competition.quarters", "Quarters"),
    ("admin.competition.semis", "Semis"),
    ("admin.competition.final", "Final"),
    ("admin.competition.add", "Add"),
    ("admin.competition.save", "Save"),
    ("admin.competition.added", "{name} was added."),
    // Above the fields, for a refusal with no words of its own.
    ("admin.competition.otherwise", "This competition cannot be kept as it is."),
    ("CompetitionName.Missing", "Enter a name."),
    ("CompetitionName.TooLong", "A name can be at most 254 characters."),
    ("CompetitionName.NoLetterOrDigit", "A name needs a letter or a digit in it."),
    (
        "Tournament.KnockoutPlayerHasGames",
        "Players in this draw have games, so its places cannot change.",
    ),
    (
        "Tournament.KnockoutRoundHasDecidedMatch",
        "A round with a decided match cannot be made a shorter best-of.",
    ),
    (
        "Tournament.KnockoutLaterRoundHasGames",
        "A round cannot be changed once a game has been played in a later round.",
    ),
    (
        "Tournament.CompetitionNameTaken",
        "Another competition in this tournament already has that name.",
    ),
    (
        "Tournament.MaximumHoopsInvalid",
        "Enter a whole number of hoops, at least 1, or leave it empty for no maximum.",
    ),
    ("BestOf.NotWhole", "Enter a whole number of games."),
    ("BestOf.TooSmall", "A match has to be the best of at least 1 game."),
    ("Rounds.NotWhole", "Enter a whole number of rounds."),
    ("Rounds.TooSmall", "A block has to be played in at least 1 round."),
    (
        "KnockoutDraw.EvenBestOf",
        "A knockout's match has to have a winner, so it is the best of an odd number of games.",
    ),
    // Every modal dialog's way out, since the page beneath cannot be reached.
    ("admin.hover.tournaments.new", "Create a new tournament"),
    (
        "admin.hover.tournaments.manage",
        "Manage this tournament's players, teams, competitions and scores",
    ),
    ("admin.hover.tournaments.edit", "Change this tournament's details"),
    ("admin.hover.events.open", "Read every event kept of this tournament"),
    ("admin.hover.events.back", "Go back to the list of tournaments"),
    ("admin.hover.tournaments.scores", "Enter this tournament's scores"),
    ("admin.hover.tournaments.players", "Look after this tournament's players"),
    (
        "admin.hover.competitions.view",
        "Open this competition to see and enter its players and scores",
    ),
    ("admin.hover.tests.view", "Open this test to see and enter its scores"),
    ("admin.hover.teams.view", "Open this team to see and manage its players"),
    ("admin.hover.dialog.player.add", "Add this player to the tournament"),
    ("admin.hover.dialog.player.save", "Keep the changes to this player"),
    ("admin.hover.dialog.team.add", "Add this team to the tournament"),
    ("admin.hover.dialog.team.save", "Keep the changes to this team"),
    ("admin.hover.dialog.test.add", "Add this test to the tournament"),
    ("admin.hover.dialog.test.save", "Keep the changes to this test"),
    ("admin.hover.dialog.competition.add", "Add this competition to the tournament"),
    ("admin.hover.dialog.competition.save", "Keep the changes to this competition"),
    ("admin.hover.dialog.score.add", "Add this score to the competition"),
    ("admin.hover.dialog.score.save", "Keep the correction to this score"),
    (
        "admin.hover.dialog.score.withdrawOpponent",
        "Withdraw the loser from the competition instead of adding this game",
    ),
    ("admin.hover.dialog.score.addScore", "Add this game as it was typed"),
    ("admin.hover.dialog.carryForward.save", "Carry this player's results forward"),
    (
        "admin.hover.dialog.tournament.testSave",
        "Save this tournament here, though its name looks like a test",
    ),
    ("admin.hover.dialog.tournament.new", "Create this tournament"),
    ("admin.hover.dialog.tournament.edit", "Keep the changes to this tournament"),
    ("admin.hover.modal.cancel", "Close this without keeping anything"),
    ("admin.hover.modal.ok", "Close this message"),
    ("admin.hover.tab", "Show the {name} tab"),
    ("admin.hover.deleteTournament.open", "Delete this tournament, and tell its managers"),
    (
        "admin.hover.deleteTournament.emailOnly",
        "Tell its managers, and leave the tournament as it is",
    ),
    (
        "admin.hover.deleteTournament.emailAndArchive",
        "Tell its managers, and archive the tournament; it can be restored",
    ),
    ("admin.hover.tournaments.archive", "Archive this tournament; it can be restored"),
    ("admin.hover.tournaments.restore", "Bring this archived tournament back"),
    ("admin.hover.players.add", "Add a player to this tournament"),
    ("admin.hover.players.addMany", "Add several players to this tournament at once"),
    ("admin.hover.dialog.players.add", "Add these players to the tournament"),
    ("admin.hover.players.edit", "Change this player's details"),
    ("admin.hover.players.up", "Move this player up the list"),
    ("admin.hover.players.down", "Move this player down the list"),
    ("admin.hover.players.drag", "Drag to put this player in another place"),
    ("admin.hover.players.archive", "Archive this player; they can be restored"),
    ("admin.hover.players.restore", "Bring this archived player back"),
    ("admin.hover.teams.add", "Add a team to this tournament"),
    ("admin.hover.teams.edit", "Change this team's details"),
    ("admin.hover.teams.up", "Move this team up the list"),
    ("admin.hover.teams.down", "Move this team down the list"),
    ("admin.hover.teams.archive", "Archive this team; it can be restored"),
    ("admin.hover.teams.restore", "Bring this archived team back"),
    ("admin.hover.competitions.add", "Add a competition to this tournament"),
    ("admin.hover.competitions.edit", "Change this competition's details"),
    ("admin.hover.competitions.up", "Move this competition up the list"),
    ("admin.hover.competitions.down", "Move this competition down the list"),
    ("admin.hover.competitions.drag", "Drag to put this competition in another place"),
    ("admin.hover.competitions.archive", "Archive this competition; it can be restored"),
    ("admin.hover.competitions.restore", "Bring this archived competition back"),
    ("admin.hover.tests.add", "Add a test between two teams"),
    ("admin.hover.tests.edit", "Change this test's details"),
    ("admin.hover.tests.up", "Move this test up the list"),
    ("admin.hover.tests.down", "Move this test down the list"),
    ("admin.hover.tests.archive", "Archive this test; it can be restored"),
    ("admin.hover.tests.restore", "Bring this archived test back"),
    ("admin.hover.tests.toTeams", "Go to the Teams tab to add the teams a test needs"),
    ("admin.hover.scores.add", "Add a game's score to this competition"),
    ("admin.hover.scores.edit", "Correct this score"),
    (
        "admin.hover.scores.archive",
        "Archive this score so that it stops counting; it can be restored",
    ),
    ("admin.hover.scores.restore", "Bring this archived score back, so that it counts again"),
    ("admin.hover.scores.withdraw", "Keep this score on the list but stop it counting"),
    ("admin.hover.scores.unwithdraw", "Make this withdrawn score count again"),
    ("admin.hover.scores.up", "Move this score earlier in the list"),
    ("admin.hover.scores.down", "Move this score later in the list"),
    ("admin.hover.competitionPlayers.add", "Put the chosen player into this competition"),
    ("admin.hover.competitionPlayers.up", "Move this player up the list"),
    ("admin.hover.competitionPlayers.down", "Move this player down the list"),
    ("admin.hover.competitionPlayers.drag", "Drag to put this player in another place"),
    ("admin.hover.competitionPlayers.remove", "Take this player out of the competition"),
    ("admin.hover.competitionPlayers.withdraw", "Withdraw this player from the competition"),
    (
        "admin.hover.competitionPlayers.unwithdraw",
        "Put this withdrawn player back in the competition",
    ),
    (
        "admin.hover.competitionPlayers.carryForward",
        "Carry this player's results forward from another competition",
    ),
    ("admin.hover.notes.add", "Write a new note for this tournament"),
    ("admin.hover.notes.edit", "Change this note"),
    ("admin.hover.notes.delete", "Delete this note"),
    ("admin.hover.note.add", "Keep this note and add it to the tournament"),
    ("admin.hover.note.save", "Keep the changes to this note"),
    ("admin.hover.people.add", "Give this person the role"),
    ("admin.hover.people.remove", "Take the role from this person"),
    ("admin.hover.worldRankings.import", "Fetch the world rankings and add their players"),
    ("admin.modal.cancel", "Cancel"),
    // The one button of a modal dialog that only tells the reader something.
    ("admin.modal.ok", "OK"),
    // The Managers and Scorers tabs, each of which makes somebody one by their
    // email address and takes one off.
    ("admin.people.emailAddress", "Email address"),
    ("admin.people.remove", "Remove"),
    ("admin.people.otherwise", "That could not be done."),
    // Beside the reader's own name among the managers.
    ("admin.managers.you", "You"),
    ("admin.managers.add", "Add Manager"),
    ("admin.managers.email", "Email Managers"),
    // Never said, since a tournament always has a manager, but a list says
    // what it says when it is empty.
    ("admin.managers.none", "No managers"),
    ("admin.managers.removeTitle", "Remove Manager"),
    ("admin.managers.removeExplanation", "{name} will no longer be able to run this tournament."),
    (
        "admin.managers.removeYourself.explanation",
        "You will no longer be able to run this tournament, and nobody here can undo that for you. Another manager can make you one again.",
    ),
    ("admin.managers.otherwise", "That address cannot be made a manager."),
    // The Players tab.
    // A competition's Players tab.
    ("admin.competitionPlayers.add", "Add Player"),
    // Beneath the drop-down, for a refusal with no words of its own.
    ("admin.competitionPlayers.otherwise", "This player cannot be added."),
    ("admin.competitionPlayers.addSeveral", "Add Several"),
    (
        "admin.hover.competitionPlayers.addSeveral",
        "Choose several of the tournament's players to put into this competition at once",
    ),
    ("admin.addPlayers.title", "Add Players"),
    ("admin.addPlayers.selectAll", "Select all"),
    ("admin.addPlayers.add", "Add Selected"),
    ("admin.hover.dialog.addPlayers.add", "Put the selected players into this competition"),
    ("admin.addPlayers.otherwise", "These players cannot be added."),
    ("admin.addPlayers.someRefusedTitle", "Some Players Cannot Be Added"),
    (
        "admin.addPlayers.someRefusedQuestion",
        "The players listed cannot be added. Do you want to add the rest of those you selected?",
    ),
    ("admin.addPlayers.addTheRest", "Add the Rest"),
    (
        "admin.hover.dialog.addPlayers.addTheRest",
        "Put the players who can be added into this competition, and leave out the others",
    ),
    ("Competition.PlayerAlreadyEntered", "Already in the competition"),
    ("TournamentPlayer.Archived", "Set aside in the tournament"),
    ("Tournament.NoSuchPlayer", "Not a player of the tournament"),
    ("Competition.DrawFixed", "The draw is fixed, since a game has been entered"),
    ("admin.competitionPlayers.choose", "Player to add"),
    ("admin.competitionPlayers.nobody", "Choose a player"),
    // Offered in a knockout's drop-down, and what a bye is listed as.
    ("admin.competitionPlayers.bye", "Bye"),
    ("admin.competitionPlayers.all", "Every player is in the competition"),
    ("admin.competitionPlayers.none", "No players"),
    ("admin.competitionPlayers.up", "Up"),
    ("admin.competitionPlayers.down", "Down"),
    ("admin.competitionPlayers.remove", "Remove"),
    ("admin.competitionPlayers.withdraw", "Withdraw"),
    ("admin.competitionPlayers.unwithdraw", "Unwithdraw"),
    ("admin.competitionPlayers.withdrawn", "Withdrawn players"),
    ("admin.competitionPlayers.removeTitle", "Remove Player"),
    (
        "admin.competitionPlayers.removeQuestion",
        "{name} will be taken out of the competition. This cannot be undone.",
    ),
    ("admin.competitionPlayers.withdrawTitle", "Withdraw Player"),
    (
        "admin.competitionPlayers.withdrawQuestion",
        "{name} will play no more of the competition, and the games they have not played will be decided without them.",
    ),
    ("admin.competitionPlayers.carryForward", "Carry Forward"),
    // The carry forward dialog, over a competition's Players tab.
    ("admin.carryForward.title", "Carry Forward - {name}"),
    ("admin.carryForward.save", "Save"),
    // Above the counts, for a refusal with no words of its own.
    ("admin.carryForward.otherwise", "This carry forward cannot be kept."),
    ("admin.carryForward.matchWins", "Match wins"),
    ("admin.carryForward.matchLosses", "Match losses"),
    ("admin.carryForward.gameWins", "Game wins"),
    ("admin.carryForward.gameLosses", "Game losses"),
    ("admin.carryForward.hoopsFor", "Hoops for"),
    ("admin.carryForward.hoopsAgainst", "Hoops against"),
    ("admin.carryForward.netSf", "Net SF%"),
    ("CarryForward.MatchWinsNotWhole", "Enter a whole number of match wins."),
    ("CarryForward.MatchWinsBelowZero", "Enter 0 or more match wins."),
    ("CarryForward.MatchLossesNotWhole", "Enter a whole number of match losses."),
    ("CarryForward.MatchLossesBelowZero", "Enter 0 or more match losses."),
    ("CarryForward.GameWinsNotWhole", "Enter a whole number of game wins."),
    ("CarryForward.GameWinsBelowZero", "Enter 0 or more game wins."),
    ("CarryForward.GameLossesNotWhole", "Enter a whole number of game losses."),
    ("CarryForward.GameLossesBelowZero", "Enter 0 or more game losses."),
    ("CarryForward.HoopsForNotWhole", "Enter a whole number of hoops for."),
    ("CarryForward.HoopsForBelowZero", "Enter 0 or more hoops for."),
    ("CarryForward.HoopsAgainstNotWhole", "Enter a whole number of hoops against."),
    ("CarryForward.HoopsAgainstBelowZero", "Enter 0 or more hoops against."),
    ("CarryForward.NetSfNotWhole", "Enter a whole number for net SF%."),
    // A competition's Scores tab and the score dialog.
    ("admin.scores.add", "Add Score"),
    ("admin.scores.none", "No scores"),
    ("admin.scores.edit", "Edit"),
    ("admin.scores.drawNotFilledTitle", "Draw Not Filled"),
    ("admin.scores.archive", "Archive"),
    ("admin.scores.up", "Up"),
    ("admin.scores.down", "Down"),
    ("admin.scores.restore", "Restore"),
    ("admin.scores.archived", "Archived scores"),
    ("admin.scores.archivedSaid", "Archived"),
    ("admin.scores.withdraw", "Withdraw"),
    ("admin.scores.unwithdraw", "Unwithdraw"),
    ("admin.scores.withdrawnSaid", "Withdrawn"),
    // Above the list, for a refusal with no words of its own.
    ("admin.scores.otherwise", "That could not be done."),
    ("admin.score.title", "Add Score"),
    ("admin.score.add", "Add Game"),
    ("admin.score.winner", "Winner"),
    ("admin.score.winnerScore", "Winner's score"),
    ("admin.score.loser", "Loser"),
    ("admin.score.loserScore", "Loser's score"),
    ("admin.score.hoops", "Hoops"),
    ("admin.score.target", "Target"),
    ("admin.score.beat", "beat"),
    ("admin.score.added", "The game {winner} won against {loser} was added."),
    ("admin.score.otherwise", "The game could not be added."),
    (
        "admin.score.playersUnread",
        "The players could not be read. Close this dialog and open it again.",
    ),
    ("admin.score.correctTitle", "Edit Score"),
    ("admin.score.save", "Save"),
    ("admin.score.notCorrected", "The score could not be corrected."),
    // The question a new score that says walkover is asked, over the dialog.
    ("admin.score.walkoverTitle", "Walkover"),
    (
        "admin.score.walkoverQuestion",
        "{name} did not play. It is better to withdraw them than to add the game as a walkover, since a withdrawn player plays no more of the competition and the games they have not played are decided without them.",
    ),
    ("admin.score.withdrawOpponent", "Withdraw opponent"),
    ("admin.score.addScore", "Add score"),
    ("Game.WinnerMissing", "Choose the winner."),
    ("Game.WinnerScoreMissing", "Type the winner's score."),
    ("Game.LoserMissing", "Choose the loser."),
    ("Game.LoserScoreMissing", "Type the loser's score."),
    ("ScoringFraction.HoopsNotWhole", "Hoops are a whole number."),
    ("ScoringFraction.HoopsNegative", "Hoops cannot be fewer than 0."),
    ("ScoringFraction.TargetNotWhole", "A target is a whole number."),
    ("ScoringFraction.TargetTooSmall", "A target is at least 1."),
    ("ScoringFraction.HoopsAboveTarget", "Hoops cannot be more than the target."),
    ("Game.WinnerHoopsMissing", "Type the winner's hoops."),
    ("Game.WinnerTargetMissing", "Type the winner's target."),
    ("Game.LoserHoopsMissing", "Type the loser's hoops."),
    ("Game.LoserTargetMissing", "Type the loser's target."),
    ("Score.NoPoints", "A score begins with its number of points."),
    ("Game.SamePlayer", "Nobody plays themselves."),
    (
        "Game.WinnerNotAhead",
        "The winner's score has to be more than the loser's, or marked as won.",
    ),
    ("Game.WinnerMarkedNotLevel", "A w can only be used where both sides made the same SF%."),
    ("Game.LoserMarked", "The loser's score cannot be marked as won."),
    (
        "Game.ResultChanged",
        "A correction keeps the result: a game won stays won, and a drawn game stays drawn.",
    ),
    ("Competition.MatchDecided", "Their match is already decided."),
    ("Competition.DrawFull", "Cannot add the player because the knockout is full."),
    (
        "Competition.DrawNotFilled",
        "Scores cannot be added until every place in the knockout is filled with a player or a bye.",
    ),
    ("Competition.ByeOutsideKnockout", "Only a knockout can have a bye."),
    (
        "Competition.NotDrawnToMeet",
        "These players are not currently drawn to play each other in the knockout.",
    ),
    (
        "Competition.WinnerHasPlayedOn",
        "The winner of this match has already played their next game, so who won it cannot change.",
    ),
    ("CompetitionPlayer.Withdrawn", "A withdrawn player plays no more."),
    ("admin.players.add", "Add Player"),
    ("admin.players.addPair", "Add Pair"),
    ("admin.hover.players.addPair", "Make a doubles pair from two of the tournament's players"),
    ("admin.pair.title", "Add Pair"),
    ("admin.pair.first", "First player"),
    ("admin.pair.second", "Second player"),
    ("admin.pair.choose", "Choose a player"),
    ("admin.hover.dialog.pair.add", "Make the pair from the two players chosen"),
    ("admin.pair.otherwise", "This pair cannot be added."),
    ("AddPair.SamePlayerTwice", "Choose two different players."),
    ("admin.players.addMany", "Add Players"),
    ("admin.players.none", "No players"),
    ("admin.players.edit", "Edit"),
    ("admin.players.archive", "Archive"),
    ("admin.players.restore", "Restore"),
    ("admin.players.up", "Up"),
    ("admin.players.down", "Down"),
    // Asked before archiving a player who is in competitions, since archiving
    // removes them from each, and restoring them does not put them back.
    ("admin.players.archiveTitle", "Archive Player"),
    ("admin.players.archiveQuestion", "{name} will be removed from these competitions:"),
    (
        "admin.players.archive.explanation",
        "Restoring them will not put them back in these competitions.",
    ),
    ("admin.players.archived", "Archived players"),
    // Said to a screen reader, since a line through a name is not read out.
    ("admin.players.archivedSaid", "Archived"),
    // The player dialog.
    ("admin.player.addTitle", "Add Player"),
    ("admin.player.editTitle", "Edit Player"),
    ("admin.player.name", "Name"),
    ("admin.player.handicap", "Handicap"),
    ("admin.player.representing", "Representing"),
    ("admin.player.worldRankingName", "World Ranking Player Name"),
    // Beside the world ranking name: whether the world rankings know it.
    ("admin.player.worldRankingKnown", "The world rankings know this name."),
    (
        "admin.player.worldRankingQuestioned",
        "The world rankings have no player of this name. It may be misspelled, or the player may be new to the rankings.",
    ),
    ("admin.player.flag", "Flag"),
    ("admin.player.add", "Add"),
    ("admin.player.save", "Save"),
    ("admin.player.added", "{name} was added."),
    // The players dialog (players.feature): several players written in one box.
    ("admin.players.addManyTitle", "Add Players"),
    // A link in the title bar of a dialog, to the help that explains it.
    ("admin.dialog.help", "Help"),
    ("admin.players.many", "Players"),
    ("admin.players.line", "Line {line}: {words}"),
    ("AddPlayers.FieldsMissing", "Write the names of the fields on the first line."),
    (
        "AddPlayers.FirstRowNotFields",
        "First row must be field names, see {help} for more information.",
    ),
    ("AddPlayers.NameMissing", "The fields must include Name."),
    (
        "AddPlayers.FieldNotAllowed",
        "A field can be Name, Representing, Flag, Handicap or WorldRankingPlayerName.",
    ),
    ("AddPlayers.FieldRepeated", "A field can be named only once."),
    ("AddPlayers.PlayersMissing", "Write a player on each line after the first."),
    (
        "AddPlayers.TooManyPlayers",
        "A list can hold at most 500 players. Add the rest in another list.",
    ),
    (
        "AddPlayers.ValuesMismatched",
        "Each player needs a value, or nothing, for every field named on the first line.",
    ),
    // Above the fields, for a refusal with no words of its own.
    ("admin.player.otherwise", "This player cannot be kept as they are."),
    ("Tournament.PlayerNameTaken", "Another player in this tournament already has that name."),
    ("TournamentPlayer.NoSuchFlag", "Choose one of the flags there are."),
    (
        "TournamentPlayer.HandicapMalformed",
        "Write the handicap as a number. For example: -1.5, -1, 0, 1, 2.5, 24.",
    ),
    ("TournamentPlayer.NamedBye", "A player cannot be called Bye."),
    ("TournamentPlayer.NoLetterOrDigit", "A name needs a letter or a digit in it."),
    // The dialog over the player dialog when a player is named as a bye.
    ("admin.player.byesTitle", "Byes need no adding"),
    (
        "admin.player.byes",
        "A bye is not one of the tournament's players. A knockout offers Bye whenever its players are added, as many times as its draw needs.",
    ),
    // A tournament played by teams (view.feature): its Teams and Tests tabs,
    // a team's page, and their dialogs.
    ("admin.view.teams", "Teams"),
    ("admin.view.tests", "Tests"),
    ("admin.teams.add", "Add Team"),
    ("admin.teams.none", "No teams"),
    ("admin.teams.edit", "Edit"),
    ("admin.teams.view", "View"),
    ("admin.teams.archive", "Archive"),
    ("admin.teams.restore", "Restore"),
    ("admin.teams.up", "Up"),
    ("admin.teams.down", "Down"),
    ("admin.teams.archived", "Archived teams"),
    ("admin.teams.archivedSaid", "Archived"),
    ("admin.team.addTitle", "Add Team"),
    ("admin.team.editTitle", "Edit Team"),
    ("admin.team.name", "Name"),
    ("admin.team.shortName", "Short Name"),
    ("admin.team.shortName.explanation", "What the team's tests are called by, as AUS v ENG."),
    ("admin.team.flag", "Flag"),
    ("admin.team.add", "Add"),
    ("admin.team.save", "Save"),
    ("admin.team.added", "{name} was added."),
    // Above the fields, for a refusal with no words of its own.
    ("admin.team.otherwise", "This team cannot be kept as it is."),
    ("admin.teamView.otherwise", "This team cannot be seen from here."),
    ("admin.teamView.players", "Players"),
    ("TeamName.Missing", "Say what the team is called."),
    ("TeamName.TooLong", "That name is too long."),
    ("admin.notes.add", "Add Note"),
    ("admin.notes.none", "No notes"),
    ("admin.notes.edit", "Edit"),
    ("admin.notes.delete", "Delete"),
    // Asked before deleting a note, since a note deleted is gone for good.
    ("admin.notes.deleteTitle", "Delete Note"),
    ("admin.notes.deleteQuestion", "Delete the note “{title}”?"),
    (
        "admin.notes.delete.explanation",
        "A note deleted is gone for good, and cannot be brought back.",
    ),
    // Above the list, for a refusal with no words of its own.
    ("admin.notes.otherwise", "That could not be done."),
    // The note dialog, its description's tabs and the toolbar above its box.
    ("admin.note.addTitle", "Add Note"),
    ("admin.note.editTitle", "Edit Note"),
    ("admin.note.title", "Title"),
    ("admin.note.description", "Description"),
    ("admin.note.write", "Write"),
    ("admin.note.preview", "Preview"),
    ("admin.note.toolbar", "Formatting"),
    ("admin.note.tool.heading", "Heading"),
    ("admin.note.tool.bold", "Bold"),
    ("admin.note.tool.italic", "Italic"),
    ("admin.note.tool.quote", "Quote"),
    ("admin.note.tool.code", "Code"),
    ("admin.note.tool.link", "Link"),
    ("admin.note.tool.numberedList", "Numbered list"),
    ("admin.note.tool.bulletedList", "Bulleted list"),
    ("admin.note.tool.taskList", "Task list"),
    ("admin.note.add", "Add"),
    ("admin.note.save", "Save"),
    // Above the fields, for a refusal with no words of its own.
    ("admin.note.otherwise", "This note cannot be kept as it is."),
    ("ManagerNoteTitle.Missing", "Give the note a title."),
    ("ManagerNoteTitle.TooLong", "That title is too long."),
    ("ManagerNoteTitle.NoLetterOrDigit", "A title needs a letter or a digit in it."),
    ("ManagerNoteDescription.TooLong", "That description is too long."),
    (
        "ManagerNoteToEdit.NoSuchManagerNote",
        "That note is no longer there. Another manager may have deleted it.",
    ),
    (
        "EditManagerNote.NoSuchManagerNote",
        "That note is no longer there. Another manager may have deleted it.",
    ),
    (
        "DeleteManagerNote.NoSuchManagerNote",
        "That note is no longer there. Another manager may have deleted it.",
    ),
    ("ManagerNote.Deleted", "That note has been deleted. Another manager may have deleted it."),
    ("CommentaryTitle.Missing", "Give the commentary a title."),
    ("CommentaryTitle.TooLong", "That title is too long."),
    ("CommentaryTitle.NoLetterOrDigit", "A title needs a letter or a digit in it."),
    ("Commentary.TitleTaken", "Another commentary already has that title."),
    ("CommentText.Missing", "Write something in the comment."),
    ("CommentText.TooLong", "That comment is too long."),
    ("TeamShortName.Missing", "Give the team a short name."),
    ("TeamShortName.TooLong", "A short name can be at most 10 characters."),
    ("TeamShortName.NoLetterOrDigit", "A short name needs a letter or a digit in it."),
    ("Team.ShortNameLongerThanName", "A short name cannot be longer than the team's name."),
    ("Team.NoSuchFlag", "Choose one of the flags there are."),
    ("Team.Archived", "That team is archived, and is restored first."),
    ("Team.InATest", "That team plays in a test, and cannot be archived."),
    ("Team.PlayerNameTaken", "Another player in this team already has that name."),
    ("TeamPlayer.NamedBye", "A player cannot be called Bye."),
    ("TeamPlayer.Archived", "That player is archived, and is restored first."),
    ("TeamPlayer.HasGames", "That player has played, and cannot be archived."),
    ("Tournament.TeamNameTaken", "Another team in this tournament already has that name."),
    (
        "Tournament.TeamShortNameTaken",
        "Another team in this tournament already has that short name.",
    ),
    ("Tournament.NoSuchTeam", "This tournament has no team at this address."),
    (
        "Tournament.TeamArchived",
        "This team is archived, and can only be restored from the Teams tab.",
    ),
    ("admin.tests.add", "Add Test"),
    ("admin.tests.none", "No tests"),
    ("admin.tests.edit", "Edit"),
    ("admin.tests.view", "View"),
    ("admin.tests.archive", "Archive"),
    ("admin.tests.restore", "Restore"),
    ("admin.tests.up", "Up"),
    ("admin.tests.down", "Down"),
    ("admin.tests.archived", "Archived tests"),
    ("admin.tests.twoTeamsNeeded", "A test is between two teams, so two teams are needed first."),
    ("admin.tests.toTeams", "Go to Teams"),
    ("admin.tests.matches.one", "{count} match"),
    ("admin.tests.matches.other", "{count} matches"),
    ("admin.tests.bestOf", "best of {games}"),
    // Beside the list, for a refusal with no words of its own.
    ("admin.tests.otherwise", "That could not be done."),
    ("admin.test.addTitle", "Add Test"),
    ("admin.test.editTitle", "Edit Test"),
    ("admin.test.firstTeam", "Team A"),
    ("admin.test.secondTeam", "Team B"),
    ("admin.test.versus", "v"),
    ("admin.test.starts", "Starts"),
    ("admin.test.finishes", "Finishes"),
    ("admin.test.expectedMatches", "Expected Matches"),
    ("admin.test.bestOf", "Best Of"),
    ("admin.test.group", "Group"),
    ("admin.test.add", "Add"),
    ("admin.test.save", "Save"),
    ("admin.test.added", "{name} was added."),
    ("admin.test.otherwise", "This test cannot be kept as it is."),
    ("admin.testView.otherwise", "This test cannot be seen from here."),
    ("AddTest.FirstTeamMissing", "Choose the first team."),
    ("AddTest.SecondTeamMissing", "Choose the second team."),
    ("UpdateTest.FirstTeamMissing", "Choose the first team."),
    ("UpdateTest.SecondTeamMissing", "Choose the second team."),
    ("ExpectedMatches.NotWhole", "Enter a whole number of matches."),
    ("ExpectedMatches.TooSmall", "A test has to be expected to have at least 1 match."),
    ("TestGroup.TooLong", "That group is too long."),
    ("Tournament.TestAgainstItself", "A team does not play a test against itself."),
    ("Tournament.FormatHasNoGroups", "A test in this format is not put in a group."),
    ("Tournament.TestFinishesBeforeStarts", "A test cannot finish before it starts."),
    ("Tournament.TestStartsBeforeTournament", "A test cannot start before its tournament does."),
    ("Tournament.TestFinishesAfterTournament", "A test cannot finish after its tournament does."),
    (
        "Tournament.TestHasGamesInUse",
        "This test has games, so it cannot be archived until they are.",
    ),
    ("Tournament.TestHasGames", "This test has games now, so its teams can no longer be changed."),
    (
        "Tournament.AdvantageHasGames",
        "This competition has games, so it cannot be switched to or from Advantage Golf Croquet.",
    ),
    (
        "Tournament.CompetitionHasGames",
        "This competition has games, so its kind can no longer be changed.",
    ),
    (
        "Tournament.LosersKnockoutKindFixed",
        "A losers knockout takes its players from another knockout, so its kind cannot be changed.",
    ),
    (
        "Tournament.NotABlockKnockoutOrSwiss",
        "Only a block, a knockout or a Swiss can be made another kind.",
    ),
    ("Tournament.CompetitionAlreadyThatKind", "The competition is already that kind."),
    (
        "Tournament.AdvantageWithHandicap",
        "A competition cannot be both Advantage Golf Croquet and played with handicaps.",
    ),
    ("Tournament.ExpectedMatchesBelowStarted", "More matches than that have started already."),
    ("Tournament.BestOfBelowGamesPlayed", "Two players have already played more games than that."),
    (
        "Competition.ExpectedMatchesReached",
        "This test has started as many matches as it is expected to have.",
    ),
    ("Competition.SameTeam", "Two players of the same team do not play each other."),
    ("AddManager.NoSuchAccount", "That address has no account that can be made a manager."),
    ("admin.scorers.add", "Add Scorer"),
    ("admin.scorers.none", "No scorers"),
    ("admin.scorers.removeTitle", "Remove Scorer"),
    (
        "admin.scorers.removeExplanation",
        "{name} will no longer be able to enter the scores of this tournament.",
    ),
    // Beneath the field, for a refusal with no words of its own.
    ("admin.scorers.otherwise", "That address cannot be made a scorer."),
    ("AddScorer.NoSuchAccount", "That address has no account that can be made a scorer."),
    // Giving, taking and listing roles, which only an administrator can do.
    ("Account.NotAnAdministrator", "Only an administrator can do that."),
    ("LogEntries.Unreadable", "The log cannot be read."),
    ("LogEntries.EndsBeforeItStarts", "The range ends before it starts."),
    ("AddRole.NoSuchAccount", "That address has no account that can be given the role."),
    ("AddRole.NoSuchRole", "There is no such role."),
    ("RemoveRole.NoSuchAccount", "There is no such account."),
    ("RemoveRole.NoSuchRole", "There is no such role."),
    ("RemoveRole.Yourself", "You cannot take the Administrator role from yourself."),
    ("AccountsWithRole.NoSuchRole", "There is no such role."),
    (
        "Tournament.AlreadyAManager",
        "That account manages the tournament already, and can do everything a scorer can.",
    ),

    // A tournament's refusals, keyed by their codes as every rule broken is.
    // Beneath the field each is about, or in place of the form where the page
    // itself is refused.
    ("TournamentName.Missing", "Say what the tournament is called."),
    ("TournamentName.TooShort", "That name is too short."),
    ("TournamentName.TooLong", "That name is too long."),
    ("TournamentName.AllLowerCase", "A name may not be all lower case."),
    ("TournamentName.AllCapitals", "A name may not be all capitals."),
    ("TournamentName.NoLetterOrDigit", "A name needs a letter or a digit in it."),
    ("ReadOnlyDate.Unreadable", "Give the day."),
    ("Tournament.FinishesBeforeStarts", "A tournament cannot finish before it starts."),
    ("Tournament.StartsAfterNextYear", "A tournament cannot start after next year."),
    ("Tournament.FinishesAfterNextYear", "A tournament cannot finish after next year."),
    ("CreateTournament.NoSuchCountry", "Choose the country."),
    ("TournamentSubtitle.TooLong", "A subtitle can be no longer than 2000 characters."),
    ("Tournament.NotAManager", "Only a manager of this tournament can change it."),
    ("Tournament.NotAManagerOrScorer", "Only a manager or a scorer of this tournament can see it."),
    (
        "Tournament.Archived",
        "This tournament is archived, and is restored before it can be changed.",
    ),
    ("UpdateTournament.NoSuchTournament", "There is no tournament at this address."),

    // An email is two entries: its subject, which is text, and its body, which
    // is the whole of its markup. This is the one place a catalogue holds
    // markup, and it holds it because an email is written and translated as a
    // piece of writing rather than as a list of phrases somewhere else puts in
    // order: whoever writes one sees what its reader will see. Only what fills
    // an email in is escaped, so nothing given to one can become markup; the
    // markup here is the site's own. `{link}` is the link the email carries,
    // `{site}` the site's address, for a link to one of its own pages,
    // `{buttonBackgroundColour}` and `{buttonTextColour}` what a button is
    // painted with, `{emailFromName}` the name the site's emails are sent
    // from, which each email is signed off with, and `{siteName}` what the
    // site is called, which is the same name its pages call it. The last four
    // are the site's own and are filled in by the writer, never by what queued
    // the email. A button is painted where it stands, because a mail program
    // reads no stylesheet. None greets its reader by name, so that nothing
    // about a person but the address an email goes to need be put in the queue.

    ("Email.ConfirmAddress.subject", "Confirm your email address for {siteName}"),
    (
        "Email.ConfirmAddress.body",
        r#"
<p>Hi,</p>

<p>
    Thanks for creating an account with <strong>{siteName}</strong>.<br />
    Before you can start using your account, please confirm your email address by 
    clicking the button below:
</p>

<p>
    <a href="{link}" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Confirm my email address
    </a>
</p>

<p>
    If the button doesn't work, you can also confirm your email address by opening this link in your browser:<br />
    <a href="{link}">{link}</a>
</p>

<p>
    If you didn't create this account, you can safely ignore this email.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    (
        "Email.ConfirmAddressAgain.subject",
        "A new link to confirm your email address for {siteName}",
    ),
    (
        "Email.ConfirmAddressAgain.body",
        r#"
<p>Hi,</p>

<p>
    You recently requested a new email to confirm your email address for <strong>{siteName}</strong>.<br />
    Please confirm your email address by clicking the button below:
</p>

<p>
    <a href="{link}" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Confirm my email address
    </a>
</p>

<p>
    If the button doesn't work, you can also confirm your email address by opening this link in your browser:<br />
    <a href="{link}">{link}</a>
</p>

<p>
    Once confirmed, you'll be able to continue using your account without interruption.
</p>

<p>
    If you didn't request this email, you can safely ignore it.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    ("Email.AlreadyRegistered.subject", "Somebody tried to register with your email address"),
    (
        "Email.AlreadyRegistered.body",
        r#"
<p>Hi,</p>

<p>
    Somebody tried to register with <strong>{siteName}</strong> using this
    email address, which already has an account. Nothing about your account has
    changed.<br />
    If it was you, you already have an account, and can sign in to it:
</p>

<p>
    <a href="{site}/account/sign-in" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Sign In
    </a>
</p>

<p>
    If you have forgotten your password, you can reset it here:
</p>

<p>
    <a href="{site}/account/forgot-password" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Forgot Password
    </a>
</p>

<p>
    If it was not you, you need do nothing. Nobody has been given a way into
    your account.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    (
        "Email.ConfirmNewEmailAddress.subject",
        "Confirm moving your {siteName} account to this address",
    ),
    (
        "Email.ConfirmNewEmailAddress.body",
        r#"
<p>Hi,</p>

<p>
    Somebody signed in to a <strong>{siteName}</strong> account asked to move it
    to this email address. If it was you, confirm it here, signed in to that
    account. The link works for 24 hours.
</p>

<p>
    <a href="{link}" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Move My Account
    </a>
</p>

<p>
    Or copy this address into your browser:<br />
    {link}
</p>

<p>
    If it was not you, you need do nothing. No account will move here.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    (
        "Email.AlreadyHasAnAccount.subject",
        "Somebody asked to move an account to your email address",
    ),
    (
        "Email.AlreadyHasAnAccount.body",
        "
<p>Hi,</p>

<p>
    Somebody signed in to a <strong>{siteName}</strong> account asked to move it
    to this email address, which already has an account of its own. Nothing
    has moved, and nothing about your account has changed.
</p>

<p>
    If it was you, you already have an account at this address, and can sign in
    to it.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
",
    ),

    ("Email.EmailAddressChanged.subject", "Your {siteName} account has moved"),
    (
        "Email.EmailAddressChanged.body",
        "
<p>Hi,</p>

<p>
    Your <strong>{siteName}</strong> account was just moved to another email
    address, {emailAddress}, and signs in with that address from now on.
</p>

<p>
    If it was not you, somebody else has your account. Reply to this email and
    tell us.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
",
    ),

    ("Email.PasswordChanged.subject", "Your {siteName} password was changed"),
    (
        "Email.PasswordChanged.body",
        r#"
<p>Hi,</p>

<p>
    The password for your <strong>{siteName}</strong> account was just
    changed, and every other browser signed in to it was signed out.<br />
    If it was you, you need do nothing.
</p>

<p>
    If it was not you, somebody else has your password. Set a new one here, and
    they will be signed out:
</p>

<p>
    <a href="{site}/account/forgot-password" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Forgot Password
    </a>
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),
    ("Email.PasswordChangedKeysRevoked.subject", "Your {siteName} password was changed"),
    ("Email.PasswordChangedKeysRevoked.body", r#"
<p>Hi,</p>

<p>
    The password for your <strong>{siteName}</strong> account was just
    changed, and every other browser signed in to it was signed out.
</p>

<p>
    Your API keys were revoked with it, so any app using one has stopped. If it was you, make new keys on your API keys page for the apps that still need them.
</p>

<p>
    If it was not you, somebody else has your password. Set a new one here, and
    they will be signed out:
</p>

<p>
    <a href="{site}/account/forgot-password" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Forgot Password
    </a>
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#),

    ("Email.SetNewPassword.subject", "Set a new password for {siteName}"),
    (
        "Email.SetNewPassword.body",
        r#"
<p>Hi,</p>

<p>
    You recently requested to reset your password for <strong>{siteName}</strong>.<br />
    You can reset your password by clicking the button below:
</p>

<p>
    <a href="{link}" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Reset Password
    </a>
</p>

<p>
    If the button doesn't work, you can also reset your password by opening this link in your browser:<br />
    <a href="{link}">{link}</a>
</p>

<p>
    If you didn't request a password reset, you can safely ignore this email.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    ("Email.SetPassword.subject", "Set a password for {siteName}"),
    (
        "Email.SetPassword.body",
        r#"
<p>Hi,</p>

<p>
    Your <strong>{siteName}</strong> account has no password: you sign in with Google.<br />
    You asked to set one, so that you can sign in with your email address and a password as well.
    You can set it by clicking the button below:
</p>

<p>
    <a href="{link}" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Set Password
    </a>
</p>

<p>
    If the button doesn't work, you can also set your password by opening this link in your browser:<br />
    <a href="{link}">{link}</a>
</p>

<p>
    The link works for an hour. If you didn't ask to set a password, you can safely ignore this email.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    ("Email.RegisterInstead.subject", "There is no {siteName} account for this email address"),
    (
        "Email.RegisterInstead.body",
        r#"
<p>Hi,</p>

<p>
    A request was made to reset the password for an email address that is 
    not associated with an account on <strong>{siteName}</strong>.
</p>

<p>
    If you would like to use our service, you can create a new account by visiting:<br />
    <a href="{site}/account/register">{site}/account/register</a>
</p>

<p>
    If you did not make this request, you can safely ignore this email.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    ("Email.ConfirmForgetting.subject", "Confirm that your {siteName} account is to be forgotten"),
    (
        "Email.ConfirmForgetting.body",
        r#"
<p>Hi,</p>

<p>
    You asked for your <strong>{siteName}</strong> account to be
    forgotten.<br />
    Follow the button below to see what that means, and to say for certain
    that you want it:
</p>

<p>
    <a href="{link}" style="
        background-color:{buttonBackgroundColour};
        color:{buttonTextColour};
        font-weight:bold;
        padding:12px 24px;
        border-radius:4px;
        text-decoration:none;
        display:inline-block;
    ">
        Forget my account
    </a>
</p>

<p>
    If the button does not work, you can also open this link in your browser:<br />
    <a href="{link}">{link}</a>
</p>

<p>
    Once forgotten, your name and email address can never be read again, by
    anybody, and your account cannot be signed in to. It cannot be undone.
</p>

<p>
    The link works once, until 15 minutes after you asked for it, and only
    while you are signed in to this account. After that, ask again from your
    account.
</p>

<p>
    If you did not ask, nothing will happen unless the link is followed.
    Somebody signed in to your account asked, though, so set a new password
    from the forgot password page to be sure they cannot sign in again.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    ("Email.EmergencyAccessAsked.subject", "{senderName} is asking to take over {siteName}"),
    (
        "Email.EmergencyAccessAsked.body",
        r#"
<p>Nicole &amp; Dad</p>

<p>
    This email has been generated by {siteName} via the in case of emergency
    page. If I am alive and kicking then ignore the email, I have been sent the
    same email and will deal with it.
</p>

<p>
    The requestor is {senderName}, whose email address is
    {senderEmailAddress}. They created their account {accountAge}, and
    asked at {when}.
</p>

<p>
    If you are satisfied they are who they say, reply to this email, which
    goes to the requestor at {senderEmailAddress}, with the following.
    Put the password in place of ??? and do not send it with the ??? still in:
</p>

<p style="white-space: pre-wrap; border-left: 3px solid #999999; padding-left: 12px;">Everything you need is at https://lastpass.com/vault/. The user name is croquetscores@gmail.com and password is ???.</p>

<p>What the requestor said:</p>

<p style="white-space: pre-wrap; border-left: 3px solid #999999; padding-left: 12px;">{message}</p>

<p>
    Replying to this email answers {senderName}. {siteName} does not know
    whether what was said is true.
</p>
"#,
    ),

    (
        "Email.RegistrationsSuspended.subject",
        "Registering is suspended: {service} cannot be reached",
    ),
    (
        "Email.RegistrationsSuspended.body",
        "
<p>Hi,</p>

<p>
    {siteName} could not reach {service} at {when}. Until it answers,
    readers who need it, to register or to set a new password, are told to
    try again later.
</p>

<p>
    Nothing needs lifting. Each attempt asks {service} afresh, and the pages
    work again the moment it answers.
</p>

<p>
    While {service} stays down, you will be emailed about it at most once an
    hour.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
",
    ),

    // Written in English only, in no other catalogue: it goes to the
    // administrator, and every other language falls back to these words.
    (
        "Email.WorldRankingDuplicateNames.subject",
        "The association croquet world rankings list gives one name to two players",
    ),
    (
        "Email.WorldRankingDuplicateNames.body",
        "
<p>Hi,</p>

<p>
    The import of the association croquet world rankings list was refused,
    and none of it was kept, because the list gives one full name to more
    than one player. Each name is followed by the world ranking numbers it is
    given to:
</p>

<p>{names}</p>

<p>
    It will be refused again, and you will be told again, by every import
    until the list at the world rankings is corrected.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
",
    ),
    (
        "Email.WorldRankingNameTaken.subject",
        "The association croquet world rankings list gives a name the site keeps for another player",
    ),
    (
        "Email.WorldRankingNameTaken.body",
        "
<p>Hi,</p>

<p>
    The import of the association croquet world rankings list was refused,
    and none of it was kept, because the list gives these names to players
    other than the ones the site keeps them for. A player may have been
    renamed to the name of one the rankings no longer list, or two players may
    have swapped names:
</p>

<p>{names}</p>

<p>
    It will be refused again, and you will be told again, by every import
    until the list at the world rankings is corrected.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
",
    ),
    ("Email.NotableTournament.subject", "A {level} tournament was {change}: {tournament}"),
    (
        "Email.NotableTournament.body",
        r#"
<p>Hi,</p>

<p>
    A {level} tournament was {change} on {siteName}:
    <a href="{site}/admin/administrator/notable-tournament?url={address}">{tournament}</a>.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    // Written in English only too, to the administrator: a tournament whose
    // name suggests it was only a test, with a link to remove it from.
    ("Email.PossibleTestTournament.subject", "A possible test tournament was added: {tournament}"),
    (
        "Email.PossibleTestTournament.body",
        r#"
<p>Hi,</p>

<p>
    A tournament was added to {siteName} whose name suggests it may be a test:
    <a href="{site}/admin/{address}">{tournament}</a>.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
"#,
    ),

    // Written in English only too: the administrator's own words, as typed in
    // the box the page of the tournament offers, so they are the whole of what
    // the email says.
    ("Email.TournamentDeleted.subject", "{siteName} - {tournament}"),
    (
        "Email.TournamentDeleted.body",
        r#"
<p style="white-space: pre-wrap;">{message}</p>
"#,
    ),

    // Written in English only too, in the administrator's own voice: one for
    // each level, since what is said of why it is not that level differs.
    ("Email.NationalStatusRemoved.subject", "{siteName} - {tournament}"),
    (
        "Email.NationalStatusRemoved.body",
        r#"
<p>Hi,</p>

<p>You recently created the tournament:</p>

<p><a href="{site}/{address}">{site}/{address}</a></p>

<p>and classified it as a national-level event.</p>

<p>
    National-level events are intended for tournaments such as the
    Australian Open and other competitions of comparable national significance.
    Based on my understanding, {tournament} does not appear to meet that
    criterion, so I have removed the national-level classification.
</p>

<p>
    If you believe the tournament should be classified as a national-level
    event, I would be interested to hear the reasoning behind that assessment.
</p>

<p>
    Regards,<br />
    {emailFromName}
</p>
"#,
    ),

    ("Email.InternationalStatusRemoved.subject", "{siteName} - {tournament}"),
    (
        "Email.InternationalStatusRemoved.body",
        r#"
<p>Hi,</p>

<p>You recently created the tournament:</p>

<p><a href="{site}/{address}">{site}/{address}</a></p>

<p>and classified it as an international-level event.</p>

<p>
    International-level events are intended for tournaments such as the
    WCF Association Croquet Singles and other competitions of comparable
    international significance. Based on my understanding, {tournament} does
    not appear to meet that criterion, so I have
    removed the international-level classification.
</p>

<p>
    If you believe the tournament should be classified as an international-level
    event, I would be interested to hear the reasoning behind that assessment.
</p>

<p>
    Regards,<br />
    {emailFromName}
</p>
"#,
    ),

    ("Email.DatabaseUnreachable.subject", "{siteName} cannot reach its database"),
    (
        "Email.DatabaseUnreachable.body",
        "
<p>Hi,</p>

<p>
    {siteName} could not reach its database at {when}. Until it answers, every page that needs it tells readers the site is unavailable and to try again later.
</p>

<p>
    Nothing needs lifting. Each request asks for a connection afresh, and the site works again the moment the database answers.
</p>

<p>
    While the database stays down, you will be emailed about it at most once every {minutes} minutes.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
",
    ),

    ("Email.UnhandledError.subject", "{siteName} failed on a request"),
    (
        "Email.UnhandledError.body",
        "
<p>Hi,</p>

<p>
    {siteName} failed at {when} on a request for {asked}. The reader was shown the reference {reference}, and the log has the cause under it.
</p>

<p>
    A site that is broken tends to fail on every request, so you will be emailed about failures at most 4 times in an hour. The ones after that are in the log all the same.
</p>

<p>
    {emailFromName}<br />
    {siteName}
</p>
",
    ),
];
