//! The time zone a tournament is played in, which the country and region it is played in say.
//! Written down here rather than found in a library because the site needs one answer per place
//! and no more; the names are the zone database's, which is what the day of a moment is then
//! worked out by.
//!
//! A country with several zones is given its most easterly, which is the earliest in the day:
//! where a tournament's region does not say which zone it is in, that one is used, so that
//! Australia with no state is Sydney's time and not Perth's. Regions are listed only for the
//! countries that have several zones and whose regions say which.

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;

use crate::read_only_date::ReadOnlyDate;

/// The zone of each country, by its code, which for one with several is its most easterly.
const COUNTRY_ZONES: [(&str, &str); 245] = [
    ("ad", "Europe/Andorra"),
    ("ae", "Asia/Dubai"),
    ("af", "Asia/Kabul"),
    ("ag", "America/Antigua"),
    ("ai", "America/Anguilla"),
    ("al", "Europe/Tirane"),
    ("am", "Asia/Yerevan"),
    ("ao", "Africa/Luanda"),
    ("ar", "America/Argentina/Buenos_Aires"),
    ("as", "Pacific/Pago_Pago"),
    ("at", "Europe/Vienna"),
    ("au", "Australia/Sydney"),
    ("aw", "America/Aruba"),
    ("ax", "Europe/Mariehamn"),
    ("az", "Asia/Baku"),
    ("ba", "Europe/Sarajevo"),
    ("bb", "America/Barbados"),
    ("bd", "Asia/Dhaka"),
    ("be", "Europe/Brussels"),
    ("bf", "Africa/Ouagadougou"),
    ("bg", "Europe/Sofia"),
    ("bh", "Asia/Bahrain"),
    ("bi", "Africa/Bujumbura"),
    ("bj", "Africa/Porto-Novo"),
    ("bm", "Atlantic/Bermuda"),
    ("bn", "Asia/Brunei"),
    ("bo", "America/La_Paz"),
    ("br", "America/Noronha"),
    ("bs", "America/Nassau"),
    ("bt", "Asia/Thimphu"),
    ("bv", "Europe/Oslo"),
    ("bw", "Africa/Gaborone"),
    ("by", "Europe/Minsk"),
    ("bz", "America/Belize"),
    ("ca", "America/St_Johns"),
    ("catalonia", "Europe/Madrid"),
    ("cc", "Indian/Cocos"),
    ("cd", "Africa/Lubumbashi"),
    ("cf", "Africa/Bangui"),
    ("cg", "Africa/Brazzaville"),
    ("ch", "Europe/Zurich"),
    ("ci", "Africa/Abidjan"),
    ("ck", "Pacific/Rarotonga"),
    ("cl", "America/Santiago"),
    ("cm", "Africa/Douala"),
    ("cn", "Asia/Shanghai"),
    ("co", "America/Bogota"),
    ("cr", "America/Costa_Rica"),
    ("cu", "America/Havana"),
    ("cv", "Atlantic/Cape_Verde"),
    ("cx", "Indian/Christmas"),
    ("cy", "Asia/Nicosia"),
    ("cz", "Europe/Prague"),
    ("de", "Europe/Berlin"),
    ("dj", "Africa/Djibouti"),
    ("dk", "Europe/Copenhagen"),
    ("dm", "America/Dominica"),
    ("do", "America/Santo_Domingo"),
    ("dz", "Africa/Algiers"),
    ("ec", "America/Guayaquil"),
    ("ee", "Europe/Tallinn"),
    ("eg", "Africa/Cairo"),
    ("eh", "Africa/El_Aaiun"),
    ("england", "Europe/London"),
    ("er", "Africa/Asmara"),
    ("es", "Europe/Madrid"),
    ("et", "Africa/Addis_Ababa"),
    ("fi", "Europe/Helsinki"),
    ("fj", "Pacific/Fiji"),
    ("fk", "Atlantic/Stanley"),
    ("fm", "Pacific/Pohnpei"),
    ("fo", "Atlantic/Faroe"),
    ("fr", "Europe/Paris"),
    ("ga", "Africa/Libreville"),
    ("gb", "Europe/London"),
    ("gd", "America/Grenada"),
    ("ge", "Asia/Tbilisi"),
    ("gf", "America/Cayenne"),
    ("gh", "Africa/Accra"),
    ("gi", "Europe/Gibraltar"),
    ("gl", "America/Nuuk"),
    ("gm", "Africa/Banjul"),
    ("gn", "Africa/Conakry"),
    ("gp", "America/Guadeloupe"),
    ("gq", "Africa/Malabo"),
    ("gr", "Europe/Athens"),
    ("gs", "Atlantic/South_Georgia"),
    ("gt", "America/Guatemala"),
    ("gu", "Pacific/Guam"),
    ("gw", "Africa/Bissau"),
    ("gy", "America/Guyana"),
    ("hk", "Asia/Hong_Kong"),
    ("hm", "Indian/Kerguelen"),
    ("hn", "America/Tegucigalpa"),
    ("hr", "Europe/Zagreb"),
    ("ht", "America/Port-au-Prince"),
    ("hu", "Europe/Budapest"),
    ("id", "Asia/Jayapura"),
    ("ie", "Europe/Dublin"),
    ("il", "Asia/Jerusalem"),
    ("im", "Europe/Isle_of_Man"),
    ("in", "Asia/Kolkata"),
    ("io", "Indian/Chagos"),
    ("iq", "Asia/Baghdad"),
    ("ir", "Asia/Tehran"),
    ("is", "Atlantic/Reykjavik"),
    ("it", "Europe/Rome"),
    ("je", "Europe/Jersey"),
    ("jm", "America/Jamaica"),
    ("jo", "Asia/Amman"),
    ("jp", "Asia/Tokyo"),
    ("ke", "Africa/Nairobi"),
    ("kg", "Asia/Bishkek"),
    ("kh", "Asia/Phnom_Penh"),
    ("ki", "Pacific/Kiritimati"),
    ("km", "Indian/Comoro"),
    ("kn", "America/St_Kitts"),
    ("kp", "Asia/Pyongyang"),
    ("kr", "Asia/Seoul"),
    ("kw", "Asia/Kuwait"),
    ("ky", "America/Cayman"),
    ("kz", "Asia/Almaty"),
    ("la", "Asia/Vientiane"),
    ("lb", "Asia/Beirut"),
    ("lc", "America/St_Lucia"),
    ("li", "Europe/Vaduz"),
    ("lk", "Asia/Colombo"),
    ("lr", "Africa/Monrovia"),
    ("ls", "Africa/Maseru"),
    ("lt", "Europe/Vilnius"),
    ("lu", "Europe/Luxembourg"),
    ("lv", "Europe/Riga"),
    ("ly", "Africa/Tripoli"),
    ("ma", "Africa/Casablanca"),
    ("mc", "Europe/Monaco"),
    ("md", "Europe/Chisinau"),
    ("me", "Europe/Podgorica"),
    ("mg", "Indian/Antananarivo"),
    ("mh", "Pacific/Majuro"),
    ("mk", "Europe/Skopje"),
    ("ml", "Africa/Bamako"),
    ("mm", "Asia/Yangon"),
    ("mn", "Asia/Ulaanbaatar"),
    ("mo", "Asia/Macau"),
    ("mp", "Pacific/Saipan"),
    ("mq", "America/Martinique"),
    ("mr", "Africa/Nouakchott"),
    ("ms", "America/Montserrat"),
    ("mt", "Europe/Malta"),
    ("mu", "Indian/Mauritius"),
    ("mv", "Indian/Maldives"),
    ("mw", "Africa/Blantyre"),
    ("mx", "America/Cancun"),
    ("my", "Asia/Kuala_Lumpur"),
    ("mz", "Africa/Maputo"),
    ("na", "Africa/Windhoek"),
    ("nc", "Pacific/Noumea"),
    ("ne", "Africa/Niamey"),
    ("nf", "Pacific/Norfolk"),
    ("ng", "Africa/Lagos"),
    ("ni", "America/Managua"),
    ("nl", "Europe/Amsterdam"),
    ("no", "Europe/Oslo"),
    ("np", "Asia/Kathmandu"),
    ("nr", "Pacific/Nauru"),
    ("nu", "Pacific/Niue"),
    ("nz", "Pacific/Auckland"),
    ("om", "Asia/Muscat"),
    ("pa", "America/Panama"),
    ("pe", "America/Lima"),
    ("pf", "Pacific/Tahiti"),
    ("pg", "Pacific/Port_Moresby"),
    ("ph", "Asia/Manila"),
    ("pk", "Asia/Karachi"),
    ("pl", "Europe/Warsaw"),
    ("pm", "America/Miquelon"),
    ("pn", "Pacific/Pitcairn"),
    ("pr", "America/Puerto_Rico"),
    ("ps", "Asia/Gaza"),
    ("pt", "Europe/Lisbon"),
    ("pw", "Pacific/Palau"),
    ("py", "America/Asuncion"),
    ("qa", "Asia/Qatar"),
    ("re", "Indian/Reunion"),
    ("ro", "Europe/Bucharest"),
    ("rs", "Europe/Belgrade"),
    ("ru", "Asia/Kamchatka"),
    ("rw", "Africa/Kigali"),
    ("sa", "Asia/Riyadh"),
    ("sb", "Pacific/Guadalcanal"),
    ("sc", "Indian/Mahe"),
    ("scotland", "Europe/London"),
    ("sd", "Africa/Khartoum"),
    ("se", "Europe/Stockholm"),
    ("sg", "Asia/Singapore"),
    ("sh", "Atlantic/St_Helena"),
    ("si", "Europe/Ljubljana"),
    ("sj", "Arctic/Longyearbyen"),
    ("sk", "Europe/Bratislava"),
    ("sl", "Africa/Freetown"),
    ("sm", "Europe/San_Marino"),
    ("sn", "Africa/Dakar"),
    ("so", "Africa/Mogadishu"),
    ("sr", "America/Paramaribo"),
    ("st", "Africa/Sao_Tome"),
    ("sv", "America/El_Salvador"),
    ("sy", "Asia/Damascus"),
    ("sz", "Africa/Mbabane"),
    ("tc", "America/Grand_Turk"),
    ("td", "Africa/Ndjamena"),
    ("tf", "Indian/Kerguelen"),
    ("tg", "Africa/Lome"),
    ("th", "Asia/Bangkok"),
    ("tj", "Asia/Dushanbe"),
    ("tk", "Pacific/Fakaofo"),
    ("tl", "Asia/Dili"),
    ("tm", "Asia/Ashgabat"),
    ("tn", "Africa/Tunis"),
    ("to", "Pacific/Tongatapu"),
    ("tr", "Europe/Istanbul"),
    ("tt", "America/Port_of_Spain"),
    ("tv", "Pacific/Funafuti"),
    ("tw", "Asia/Taipei"),
    ("tz", "Africa/Dar_es_Salaam"),
    ("ua", "Europe/Kyiv"),
    ("ug", "Africa/Kampala"),
    ("um", "Pacific/Midway"),
    ("us", "America/New_York"),
    ("uy", "America/Montevideo"),
    ("uz", "Asia/Tashkent"),
    ("va", "Europe/Vatican"),
    ("vc", "America/St_Vincent"),
    ("ve", "America/Caracas"),
    ("vg", "America/Tortola"),
    ("vi", "America/St_Thomas"),
    ("vn", "Asia/Ho_Chi_Minh"),
    ("vu", "Pacific/Efate"),
    ("wales", "Europe/London"),
    ("wf", "Pacific/Wallis"),
    ("ws", "Pacific/Apia"),
    ("ye", "Asia/Aden"),
    ("yt", "Indian/Mayotte"),
    ("za", "Africa/Johannesburg"),
    ("zm", "Africa/Lusaka"),
    ("zw", "Africa/Harare"),
];

// One zone to a region, by the region codes (country_regions.rs). A region not named here has
// its country's. A state in two zones has the one most of its people live in, since the rest of
// it is a few counties.
const REGION_ZONES: [(&str, &[(&str, &str)]); 3] = [
    (
        "au",
        &[
            ("act", "Australia/Sydney"),
            ("nsw", "Australia/Sydney"),
            ("nt", "Australia/Darwin"),
            ("qld", "Australia/Brisbane"),
            ("sa", "Australia/Adelaide"),
            ("tas", "Australia/Hobart"),
            ("vic", "Australia/Melbourne"),
            ("wa", "Australia/Perth"),
        ],
    ),
    (
        "ca",
        &[
            ("alb", "America/Edmonton"),
            ("bc", "America/Vancouver"),
            ("man", "America/Winnipeg"),
            ("nb", "America/Moncton"),
            ("nal", "America/St_Johns"),
            ("nt", "America/Yellowknife"),
            ("ns", "America/Halifax"),
            ("nun", "America/Iqaluit"),
            ("ont", "America/Toronto"),
            ("pei", "America/Halifax"),
            ("que", "America/Toronto"),
            ("sas", "America/Regina"),
            ("yuk", "America/Whitehorse"),
        ],
    ),
    (
        "us",
        &[
            ("ala", "America/Chicago"),
            ("ala01", "America/Anchorage"),
            ("ari", "America/Phoenix"),
            ("ark", "America/Chicago"),
            ("cal", "America/Los_Angeles"),
            ("col", "America/Denver"),
            ("con", "America/New_York"),
            ("del", "America/New_York"),
            ("flo", "America/New_York"),
            ("geo", "America/New_York"),
            ("haw", "Pacific/Honolulu"),
            ("ida", "America/Boise"),
            ("ill", "America/Chicago"),
            ("ind", "America/Indiana/Indianapolis"),
            ("iow", "America/Chicago"),
            ("kan", "America/Chicago"),
            ("ken", "America/New_York"),
            ("lou", "America/Chicago"),
            ("mai", "America/New_York"),
            ("mar", "America/New_York"),
            ("mas", "America/New_York"),
            ("mic", "America/Detroit"),
            ("min", "America/Chicago"),
            ("mis", "America/Chicago"),
            ("mis01", "America/Chicago"),
            ("mon", "America/Denver"),
            ("neb", "America/Chicago"),
            ("nev", "America/Los_Angeles"),
            ("nh", "America/New_York"),
            ("nj", "America/New_York"),
            ("nm", "America/Denver"),
            ("ny", "America/New_York"),
            ("nc", "America/New_York"),
            ("nd", "America/Chicago"),
            ("ohi", "America/New_York"),
            ("okl", "America/Chicago"),
            ("ore", "America/Los_Angeles"),
            ("pen", "America/New_York"),
            ("ri", "America/New_York"),
            ("sc", "America/New_York"),
            ("sd", "America/Chicago"),
            ("ten", "America/Chicago"),
            ("tex", "America/Chicago"),
            ("uta", "America/Denver"),
            ("ver", "America/New_York"),
            ("vir", "America/New_York"),
            ("was", "America/Los_Angeles"),
            ("wv", "America/New_York"),
            ("wis", "America/Chicago"),
            ("wyo", "America/Denver"),
        ],
    ),
];

/// The time zone, by its name in the zone database, of a tournament played in the country coded
/// `country` and, where it has one, the region coded `region`. A country not listed is on
/// Greenwich's time, which is how a game is kept, so that a gap in the table shows as a day that
/// is nobody's wrong by more than a few hours rather than as a failure.
#[must_use]
pub fn time_zone_of(country: &str, region: Option<&str>) -> &'static str {
    let in_region = region.and_then(|region| {
        REGION_ZONES
            .iter()
            .find(|(code, _)| *code == country)
            .and_then(|(_, regions)| regions.iter().find(|(code, _)| *code == region))
            .map(|(_, zone)| *zone)
    });
    in_region
        .or_else(|| {
            COUNTRY_ZONES
                .iter()
                .find(|(code, _)| *code == country)
                .map(|(_, zone)| *zone)
        })
        .unwrap_or("UTC")
}

/// The moments that `written`, a date and a time to the minute as "2026-10-09T20:00", could be on a
/// clock in the time zone `time_zone`, the earlier and then the later. They are the one moment but
/// where the clocks change: an hour that happens twice is two, and one that does not happen is
/// taken as the clock was before the change and as it is after. Nothing, where `written` is not
/// such a date and time or the zone database has no zone of that name.
#[must_use]
pub fn moments_in_time_zone(
    written: &str,
    time_zone: &str,
) -> Option<(ReadOnlyDate, ReadOnlyDate)> {
    let zone = TimeZone::get(time_zone).ok()?;
    let clock = DateTime::strptime("%Y-%m-%dT%H:%M", written).ok()?;
    let moment = |at: Timestamp| ReadOnlyDate::from_millis(at.as_millisecond()).ok();
    let could_be = zone.to_ambiguous_timestamp(clock);
    Some((
        moment(could_be.earlier().ok()?)?,
        moment(could_be.later().ok()?)?,
    ))
}

/// The day, as "2026-10-03", that the moment `at` falls on in the time zone `time_zone`, or on
/// Greenwich's where the zone database has no zone of that name, as a gap in the table above is.
#[must_use]
pub fn day_in_time_zone(at: ReadOnlyDate, time_zone: &str) -> String {
    let zone = TimeZone::get(time_zone).unwrap_or(TimeZone::UTC);
    // A moment the zone database cannot hold, thousands of years off, is none a game was kept at;
    // it is put on the furthest day it can, rather than failing a page over it.
    let moment = Timestamp::from_millisecond(at.to_millis()).unwrap_or(if at.to_millis() < 0 {
        Timestamp::MIN
    } else {
        Timestamp::MAX
    });
    moment
        .to_zoned_datetime(zone)
        .date()
        .strftime("%Y-%m-%d")
        .to_string()
}
