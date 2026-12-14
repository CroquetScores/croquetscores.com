//! How a tournament is dated in a list, as `dates.ts` dates it for the TypeScript site: the days
//! it runs, with the month said once where both days are in it, so that the dates take as little
//! of a phone's width as they can. A tournament of one day is dated by that day. Only the dates of
//! a list of one year are here so far, which the home page's lists and a year's months are; a list
//! over several years says each year as well, and comes with the list that does. The months' own
//! names, as a year's page lists them, are here too.
//!
//! Each day is written as the year, the month and the day, which is how the read models hand it
//! over, so the day is read off the writing rather than through a moment that a time zone could
//! move to the day before.

/// The months as the TypeScript site's runtime writes them short (`Intl.DateTimeFormat` with
/// `month: "short"`), for each language the site is written in, by its tag. Written out rather
/// than asked of ICU, since the workspace has no formatting of dates of ICU's and these are a
/// dozen words a language: copied from what Node says, so that both sites date a tournament
/// alike, which is what a reader comparing them would see.
const MONTHS: [(&str, [&str; 12]); 12] = [
    (
        "en",
        [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ],
    ),
    (
        "af",
        [
            "Jan.", "Feb.", "Mrt.", "Apr.", "Mei", "Jun.", "Jul.", "Aug.", "Sep.", "Okt.", "Nov.",
            "Des.",
        ],
    ),
    (
        "cs",
        [
            "led", "úno", "bře", "dub", "kvě", "čvn", "čvc", "srp", "zář", "říj", "lis", "pro",
        ],
    ),
    (
        "ar-EG",
        [
            "يناير",
            "فبراير",
            "مارس",
            "أبريل",
            "مايو",
            "يونيو",
            "يوليو",
            "أغسطس",
            "سبتمبر",
            "أكتوبر",
            "نوفمبر",
            "ديسمبر",
        ],
    ),
    (
        "de",
        [
            "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
        ],
    ),
    (
        "el",
        [
            "Ιαν", "Φεβ", "Μαρ", "Απρ", "Μαΐ", "Ιουν", "Ιουλ", "Αυγ", "Σεπ", "Οκτ", "Νοε", "Δεκ",
        ],
    ),
    (
        "lv",
        [
            "janv.", "febr.", "marts", "apr.", "maijs", "jūn.", "jūl.", "aug.", "sept.", "okt.",
            "nov.", "dec.",
        ],
    ),
    (
        "nb",
        [
            "jan", "feb", "mar", "apr", "mai", "jun", "jul", "aug", "sep", "okt", "nov", "des",
        ],
    ),
    (
        "pt",
        [
            "jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.",
            "dez.",
        ],
    ),
    (
        "es",
        [
            "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
        ],
    ),
    (
        "sv",
        [
            "jan.", "feb.", "mars", "apr.", "maj", "juni", "juli", "aug.", "sep.", "okt.", "nov.",
            "dec.",
        ],
    ),
    (
        "cy",
        [
            "Ion", "Chw", "Maw", "Ebr", "Mai", "Meh", "Gor", "Awst", "Medi", "Hyd", "Tach", "Rhag",
        ],
    ),
];

/// The months as the TypeScript site's runtime names them whole and on their own
/// (`Intl.DateTimeFormat` with `month: "long"` and nothing else), which is how a list of them is
/// read: some languages name a month one way alone and another within a date. Copied from what
/// Node says, as the short ones are.
const MONTHS_LONG: [(&str, [&str; 12]); 12] = [
    (
        "en",
        [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
    ),
    (
        "af",
        [
            "Januarie",
            "Februarie",
            "Maart",
            "April",
            "Mei",
            "Junie",
            "Julie",
            "Augustus",
            "September",
            "Oktober",
            "November",
            "Desember",
        ],
    ),
    (
        "cs",
        [
            "leden",
            "únor",
            "březen",
            "duben",
            "květen",
            "červen",
            "červenec",
            "srpen",
            "září",
            "říjen",
            "listopad",
            "prosinec",
        ],
    ),
    (
        "ar-EG",
        [
            "يناير",
            "فبراير",
            "مارس",
            "أبريل",
            "مايو",
            "يونيو",
            "يوليو",
            "أغسطس",
            "سبتمبر",
            "أكتوبر",
            "نوفمبر",
            "ديسمبر",
        ],
    ),
    (
        "de",
        [
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ],
    ),
    (
        "el",
        [
            "Ιανουαρίου",
            "Φεβρουαρίου",
            "Μαρτίου",
            "Απριλίου",
            "Μαΐου",
            "Ιουνίου",
            "Ιουλίου",
            "Αυγούστου",
            "Σεπτεμβρίου",
            "Οκτωβρίου",
            "Νοεμβρίου",
            "Δεκεμβρίου",
        ],
    ),
    (
        "lv",
        [
            "janvāris",
            "februāris",
            "marts",
            "aprīlis",
            "maijs",
            "jūnijs",
            "jūlijs",
            "augusts",
            "septembris",
            "oktobris",
            "novembris",
            "decembris",
        ],
    ),
    (
        "nb",
        [
            "januar",
            "februar",
            "mars",
            "april",
            "mai",
            "juni",
            "juli",
            "august",
            "september",
            "oktober",
            "november",
            "desember",
        ],
    ),
    (
        "pt",
        [
            "janeiro",
            "fevereiro",
            "março",
            "abril",
            "maio",
            "junho",
            "julho",
            "agosto",
            "setembro",
            "outubro",
            "novembro",
            "dezembro",
        ],
    ),
    (
        "es",
        [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ],
    ),
    (
        "sv",
        [
            "januari",
            "februari",
            "mars",
            "april",
            "maj",
            "juni",
            "juli",
            "augusti",
            "september",
            "oktober",
            "november",
            "december",
        ],
    ),
    (
        "cy",
        [
            "Ionawr",
            "Chwefror",
            "Mawrth",
            "Ebrill",
            "Mai",
            "Mehefin",
            "Gorffennaf",
            "Awst",
            "Medi",
            "Hydref",
            "Tachwedd",
            "Rhagfyr",
        ],
    ),
];

// The month of `day` named short in the language tagged `language`. A language the table does not
// have, the test locale among them, is written in English, as the runtime writes a language it
// has no months of its own for.
fn month(day: &str, language: &str) -> &'static str {
    let names = MONTHS
        .iter()
        .find(|(tag, _)| *tag == language)
        .map_or(&MONTHS[0].1, |(_, names)| names);
    let number: usize = day
        .get(5..7)
        .and_then(|month| month.parse().ok())
        .unwrap_or(1);
    names[number.clamp(1, 12) - 1]
}

/// The month numbered `month`, from 1 for January, named whole in the language tagged `language`,
/// or in English where the table has no months of that language's, as the short ones are.
#[must_use]
pub fn month_named(month: u32, language: &str) -> &'static str {
    let names = MONTHS_LONG
        .iter()
        .find(|(tag, _)| *tag == language)
        .map_or(&MONTHS_LONG[0].1, |(_, names)| names);
    let index = usize::try_from(month.clamp(1, 12)).unwrap_or(1) - 1;
    names[index]
}

fn day_of(day: &str) -> &str {
    day.get(8..10).unwrap_or_default()
}

fn month_of(day: &str) -> &str {
    day.get(0..7).unwrap_or_default()
}

/// The days from `starts` to `finishes`, as "03-05 Oct", "29 Sep-02 Oct" or "03 Oct", with the
/// months named in the language tagged `language`.
#[must_use]
pub fn dated(starts: &str, finishes: &str, language: &str) -> String {
    if starts == finishes {
        return format!("{} {}", day_of(starts), month(starts, language));
    }
    if month_of(starts) == month_of(finishes) {
        return format!(
            "{}-{} {}",
            day_of(starts),
            day_of(finishes),
            month(finishes, language)
        );
    }
    format!(
        "{} {}-{} {}",
        day_of(starts),
        month(starts, language),
        day_of(finishes),
        month(finishes, language)
    )
}

/// The day `day` alone, as "03 Oct", with its month named in the language tagged `language`.
#[must_use]
pub fn day_written(day: &str, language: &str) -> String {
    dated(day, day, language)
}

/// The days from `starts` to `finishes` with their year, as "03-05 Oct 2026" or
/// "30 Dec 2027-02 Jan 2028", for a list that is of tournaments of more than one year, where the
/// home page's lists are of one.
#[must_use]
pub fn dated_with_year(starts: &str, finishes: &str, language: &str) -> String {
    let start_year = starts.get(0..4).unwrap_or_default();
    let finish_year = finishes.get(0..4).unwrap_or_default();
    if start_year == finish_year {
        return format!("{} {finish_year}", dated(starts, finishes, language));
    }
    format!(
        "{} {start_year}-{} {finish_year}",
        day_written(starts, language),
        day_written(finishes, language)
    )
}
