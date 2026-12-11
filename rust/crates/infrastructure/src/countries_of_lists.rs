//! The site's country for each way the world rankings' lists write one: the association croquet
//! list by name, as it keeps them, and the golf croquet list by the three letters used for a
//! country in that sport (`world_ranking_website.feature`, `file_world_ranking_countries.feature`).

use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::country::Country;

// Kept as the old sites had it, stray spaces and all, since the lookups match against it as it is,
// and the golf croquet list's codes were found in it.
//
// Each country's two-letter code, three-letter code and name in capitals, prepared by the old
// sites from http://www.worldatlas.com/aatlas/ctycodes.htm. The countries of the United Kingdom at
// the end have a three-letter code alone.
const COUNTRIES: &[(Option<&str>, &str, &str)] = &[
    (Some("AF"), "AFG", "AFGHANISTAN"),
    (Some("AL"), "ALB", "ALBANIA"),
    (Some("DZ"), "DZA", "ALGERIA"),
    (Some("AS"), "ASM", "AMERICAN SAMOA"),
    (Some("AD"), "AND", "ANDORRA"),
    (Some("AO"), "AGO", "ANGOLA"),
    (Some("AI"), "AIA", "ANGUILLA"),
    (Some("AQ"), "ATA", "ANTARCTICA"),
    (Some("AG"), "ATG", "ANTIGUA AND BARBUDA"),
    (Some("AR"), "ARG", "ARGENTINA"),
    (Some("AM"), "ARM", "ARMENIA"),
    (Some("AW"), "ABW", "ARUBA"),
    (Some("AU"), "AUS", "AUSTRALIA"),
    (Some("AT"), "AUT", "AUSTRIA"),
    (Some("AZ"), "AZE", "AZERBAIJAN"),
    (Some("BS"), "BHS", "BAHAMAS"),
    (Some("BH"), "BHR", "BAHRAIN"),
    (Some("BD"), "BGD", "BANGLADESH"),
    (Some("BB"), "BRB", "BARBADOS"),
    (Some("BY"), "BLR", "BELARUS"),
    (Some("BE"), "BEL", "BELGIUM"),
    (Some("BZ"), "BLZ", "BELIZE"),
    (Some("BJ"), "BEN", "BENIN"),
    (Some("BM"), "BMU", "BERMUDA"),
    (Some("BT"), "BTN", "BHUTAN"),
    (Some("BO"), "BOL", "BOLIVIA"),
    (Some("BA"), "BIH", "BOSNIA AND HERZEGOWINA"),
    (Some("BW"), "BWA", "BOTSWANA"),
    (Some("BV"), "BVT", "BOUVET ISLAND"),
    (Some("BR"), "BRA", "BRAZIL"),
    (Some("IO"), "IOT", "BRITISH INDIAN OCEAN TERRITORY"),
    (Some("BN"), "BRN", "BRUNEI DARUSSALAM"),
    (Some("BG"), "BGR", "BULGARIA"),
    (Some("BF"), "BFA", "BURKINA FASO"),
    (Some("BI"), "BDI", "BURUNDI"),
    (Some("KH"), "KHM", "CAMBODIA"),
    (Some("CM"), "CMR", "CAMEROON"),
    (Some("CA"), "CAN", "CANADA"),
    (Some("CV"), "CPV", "CAPE VERDE"),
    (Some("KY"), "CYM", "CAYMAN ISLANDS"),
    (Some("CF"), "CAF", "CENTRAL AFRICAN REPUBLIC"),
    (Some("TD"), "TCD", "CHAD"),
    (Some("CL"), "CHL", "CHILE"),
    (Some("CN"), "CHN", "CHINA"),
    (Some("CX"), "CXR", "CHRISTMAS ISLAND"),
    (Some("CC"), "CCK", "COCOS (KEELING) ISLANDS"),
    (Some("CO"), "COL", "COLOMBIA"),
    (Some("KM"), "COM", "COMOROS"),
    (Some("CG"), "COG", "CONGO"),
    (Some("CD"), "COD", "CONGO, THE DRC"),
    (Some("CK"), "COK", "COOK ISLANDS"),
    (Some("CR"), "CRI", "COSTA RICA"),
    (Some("CI"), "CIV", "COTE D'IVOIRE"),
    (Some("HR"), "HRV", "CROATIA (local name: Hrvatska)"),
    (Some("CU"), "CUB", "CUBA"),
    (Some("CY"), "CYP", "CYPRUS"),
    (Some("CZ"), "CZE", "CZECH REPUBLIC"),
    (Some("DK"), "DNK", "DENMARK"),
    (Some("DJ"), "DJI", "DJIBOUTI"),
    (Some("DM"), "DMA", "DOMINICA"),
    (Some("DO"), "DOM", "DOMINICAN REPUBLIC"),
    (Some("TP"), "TMP", "EAST TIMOR"),
    (Some("EC"), "ECU", "ECUADOR"),
    (Some("EG"), "EGY", "EGYPT"),
    (Some("SV"), "SLV", "EL SALVADOR"),
    (Some("GQ"), "GNQ", "EQUATORIAL GUINEA"),
    (Some("ER"), "ERI", "ERITREA"),
    (Some("EE"), "EST", "ESTONIA"),
    (Some("ET"), "ETH ", "ETHIOPIA"),
    (Some("FK"), "FLK", "FALKLAND ISLANDS (MALVINAS)"),
    (Some("FO"), "FRO", "FAROE ISLANDS"),
    (Some("FJ"), "FJI", "FIJI"),
    (Some("FI"), "FIN", "FINLAND"),
    (Some("FR"), "FRA", "FRANCE"),
    (Some("FX"), "FXX", "FRANCE, METROPOLITAN"),
    (Some("GF"), "GUF", "FRENCH GUIANA"),
    (Some("PF"), "PYF", "FRENCH POLYNESIA"),
    (Some("TF"), "ATF", "FRENCH SOUTHERN TERRITORIES"),
    (Some("GA"), "GAB", "GABON"),
    (Some("GM"), "GMB", "GAMBIA"),
    (Some("GE"), "GEO", "GEORGIA"),
    (Some("DE"), "DEU", "GERMANY"),
    (Some("GH"), "GHA", "GHANA"),
    (Some("GI"), "GIB", "GIBRALTAR"),
    (Some("GR"), "GRC", "GREECE"),
    (Some("GL"), "GRL", "GREENLAND"),
    (Some("GD"), "GRD", "GRENADA"),
    (Some("GP"), "GLP", "GUADELOUPE"),
    (Some("GU"), "GUM", "GUAM"),
    (Some("GT"), "GTM", "GUATEMALA"),
    (Some("GN"), "GIN", "GUINEA"),
    (Some("GW"), "GNB", "GUINEA-BISSAU"),
    (Some("GY"), "GUY", "GUYANA"),
    (Some("HT"), "HTI", "HAITI"),
    (Some("HM"), "HMD", "HEARD AND MC DONALD ISLANDS"),
    (Some("VA"), "VAT", "HOLY SEE (VATICAN CITY STATE)"),
    (Some("HN"), "HND", "HONDURAS"),
    (Some("HK"), "HKG", "HONG KONG"),
    (Some("HU"), "HUN", "HUNGARY"),
    (Some("IS"), "ISL", "ICELAND"),
    (Some("IN"), "IND", "INDIA"),
    (Some("ID"), "IDN", "INDONESIA"),
    (Some("IR"), "IRN", "IRAN (ISLAMIC REPUBLIC OF)"),
    (Some("IQ"), "IRQ", "IRAQ"),
    (Some("IE"), "IRL", "IRELAND"),
    (Some("IL"), "ISR", "ISRAEL"),
    (Some("IT"), "ITA", "ITALY"),
    (Some("JM"), "JAM", "JAMAICA"),
    (Some("JP"), "JPN", "JAPAN"),
    (Some("JO"), "JOR", "JORDAN"),
    (Some("KZ"), "KAZ", "KAZAKHSTAN"),
    (Some("KE"), "KEN", "KENYA"),
    (Some("KI"), "KIR", "KIRIBATI"),
    (Some("KP"), "PRK", "KOREA, D.P.R.O."),
    (Some("KR"), "KOR", "KOREA, REPUBLIC OF"),
    (Some("KW"), "KWT", "KUWAIT"),
    (Some("KG"), "KGZ", "KYRGYZSTAN"),
    (Some("LA"), "LAO", "LAOS "),
    (Some("LV"), "LVA", "LATVIA"),
    (Some("LB"), "LBN", "LEBANON"),
    (Some("LS"), "LSO", "LESOTHO"),
    (Some("LR"), "LBR", "LIBERIA"),
    (Some("LY"), "LBY", "LIBYAN ARAB JAMAHIRIYA"),
    (Some("LI"), "LIE", "LIECHTENSTEIN"),
    (Some("LT"), "LTU", "LITHUANIA"),
    (Some("LU"), "LUX", "LUXEMBOURG"),
    (Some("MO"), "MAC", "MACAU"),
    (Some("MK"), "MKD", "MACEDONIA"),
    (Some("MG"), "MDG", "MADAGASCAR"),
    (Some("MW"), "MWI", "MALAWI"),
    (Some("MY"), "MYS", "MALAYSIA"),
    (Some("MV"), "MDV", "MALDIVES"),
    (Some("ML"), "MLI", "MALI"),
    (Some("MT"), "MLT", "MALTA"),
    (Some("MH"), "MHL", "MARSHALL ISLANDS"),
    (Some("MQ"), "MTQ", "MARTINIQUE"),
    (Some("MR"), "MRT", "MAURITANIA"),
    (Some("MU"), "MUS", "MAURITIUS"),
    (Some("YT"), "MYT", "MAYOTTE"),
    (Some("MX"), "MEX", "MEXICO"),
    (Some("FM"), "FSM", "MICRONESIA, FEDERATED STATES OF"),
    (Some("MD"), "MDA", "MOLDOVA, REPUBLIC OF"),
    (Some("MC"), "MCO", "MONACO"),
    (Some("MN"), "MNG", "MONGOLIA"),
    (Some("MS"), "MSR", "MONTSERRAT"),
    (Some("MA"), "MAR", "MOROCCO"),
    (Some("MZ"), "MOZ", "MOZAMBIQUE"),
    (Some("MM"), "MMR", "MYANMAR (Burma) "),
    (Some("NA"), "NAM", "NAMIBIA"),
    (Some("NR"), "NRU", "NAURU"),
    (Some("NP"), "NPL", "NEPAL"),
    (Some("NL"), "NLD", "NETHERLANDS"),
    (Some("AN"), "ANT", "NETHERLANDS ANTILLES"),
    (Some("NC"), "NCL", "NEW CALEDONIA"),
    (Some("NZ"), "NZL", "NEW ZEALAND"),
    (Some("NI"), "NIC", "NICARAGUA"),
    (Some("NE"), "NER", "NIGER"),
    (Some("NG"), "NGA", "NIGERIA"),
    (Some("NU"), "NIU", "NIUE"),
    (Some("NF"), "NFK", "NORFOLK ISLAND"),
    (Some("MP"), "MNP", "NORTHERN MARIANA ISLANDS"),
    (Some("NO"), "NOR", "NORWAY"),
    (Some("OM"), "OMN", "OMAN"),
    (Some("PK"), "PAK", "PAKISTAN"),
    (Some("PW"), "PLW", "PALAU"),
    (Some("PA"), "PAN", "PANAMA"),
    (Some("PG"), "PNG", "PAPUA NEW GUINEA"),
    (Some("PY"), "PRY", "PARAGUAY"),
    (Some("PE"), "PER", "PERU"),
    (Some("PH"), "PHL", "PHILIPPINES"),
    (Some("PN"), "PCN", "PITCAIRN"),
    (Some("PL"), "POL", "POLAND"),
    (Some("PT"), "PRT", "PORTUGAL"),
    (Some("PR"), "PRI", "PUERTO RICO"),
    (Some("QA"), "QAT", "QATAR"),
    (Some("RE"), "REU", "REUNION"),
    (Some("RO"), "ROM", "ROMANIA"),
    (Some("RU"), "RUS", "RUSSIAN FEDERATION"),
    (Some("RW"), "RWA", "RWANDA"),
    (Some("KN"), "KNA", "SAINT KITTS AND NEVIS"),
    (Some("LC"), "LCA", "SAINT LUCIA"),
    (Some("VC"), "VCT", "SAINT VINCENT AND THE GRENADINES"),
    (Some("WS"), "WSM", "SAMOA"),
    (Some("SM"), "SMR", "SAN MARINO"),
    (Some("ST"), "STP", "SAO TOME AND PRINCIPE"),
    (Some("SA"), "SAU", "SAUDI ARABIA"),
    (Some("SN"), "SEN", "SENEGAL"),
    (Some("SC"), "SYC", "SEYCHELLES"),
    (Some("SL"), "SLE", "SIERRA LEONE"),
    (Some("SG"), "SGP", "SINGAPORE"),
    (Some("SK"), "SVK", "SLOVAKIA (Slovak Republic)"),
    (Some("SI"), "SVN", "SLOVENIA"),
    (Some("SB"), "SLB", "SOLOMON ISLANDS"),
    (Some("SO"), "SOM", "SOMALIA"),
    (Some("ZA"), "ZAF", "SOUTH AFRICA"),
    (Some("GS"), "SGS", "SOUTH GEORGIA AND SOUTH S.S."),
    (Some("ES"), "ESP", "SPAIN"),
    (Some("LK"), "LKA", "SRI LANKA"),
    (Some("SH"), "SHN", "ST. HELENA"),
    (Some("PM"), "SPM", "ST. PIERRE AND MIQUELON"),
    (Some("SD"), "SDN", "SUDAN"),
    (Some("SR"), "SUR", "SURINAME"),
    (Some("SJ"), "SJM", "SVALBARD AND JAN MAYEN ISLANDS"),
    (Some("SZ"), "SWZ", "SWAZILAND"),
    (Some("SE"), "SWE", "SWEDEN"),
    (Some("CH"), "CHE", "SWITZERLAND"),
    (Some("SY"), "SYR", "SYRIAN ARAB REPUBLIC"),
    (Some("TW"), "TWN", "TAIWAN, PROVINCE OF CHINA"),
    (Some("TJ"), "TJK", "TAJIKISTAN"),
    (Some("TZ"), "TZA", "TANZANIA, UNITED REPUBLIC OF"),
    (Some("TH"), "THA", "THAILAND"),
    (Some("TG"), "TGO", "TOGO"),
    (Some("TK"), "TKL", "TOKELAU"),
    (Some("TO"), "TON", "TONGA"),
    (Some("TT"), "TTO", "TRINIDAD AND TOBAGO"),
    (Some("TN"), "TUN", "TUNISIA"),
    (Some("TR"), "TUR", "TURKEY"),
    (Some("TM"), "TKM", "TURKMENISTAN"),
    (Some("TC"), "TCA", "TURKS AND CAICOS ISLANDS"),
    (Some("TV"), "TUV", "TUVALU"),
    (Some("UG"), "UGA", "UGANDA"),
    (Some("UA"), "UKR", "UKRAINE"),
    (Some("AE"), "ARE", "UNITED ARAB EMIRATES"),
    (Some("GB"), "GBR", "UNITED KINGDOM"),
    (Some("US"), "USA", "UNITED STATES"),
    (Some("UM"), "UMI", "U.S. MINOR ISLANDS"),
    (Some("UY"), "URY", "URUGUAY"),
    (Some("UZ"), "UZB", "UZBEKISTAN"),
    (Some("VU"), "VUT", "VANUATU"),
    (Some("VE"), "VEN", "VENEZUELA"),
    (Some("VN"), "VNM", "VIET NAM"),
    (Some("VG"), "VGB", "VIRGIN ISLANDS (BRITISH)"),
    (Some("VI"), "VIR", "VIRGIN ISLANDS (U.S.)"),
    (Some("WF"), "WLF", "WALLIS AND FUTUNA ISLANDS"),
    (Some("EH"), "ESH", "WESTERN SAHARA"),
    (Some("YE"), "YEM", "YEMEN"),
    (Some("ZM"), "ZMB", "ZAMBIA"),
    (Some("ZW"), "ZWE ", "ZIMBABWE"),
    (None, "ENG", "ENGLAND"),
    (None, "SCO", "SCOTLAND"),
    (None, "WAL", "WALES"),
];

// The flags the old sites showed for these, whatever the table above says.
const FLAGS_BY_REPRESENTING: &[(&str, &str)] = &[
    ("nz", "nz"),
    ("usa", "us"),
    ("united states of america", "us"),
    ("england", "england"),
    ("eng", "england"),
    ("scotland", "scotland"),
    ("sco", "scotland"),
    ("wales", "wales"),
    ("wal", "wales"),
    ("jersey", "je"),
    ("jey", "je"),
    ("isle of man", "iom"),
    ("iom", "iom"),
    ("great britain", "gb"),
    ("gb", "gb"),
];

fn country_named(
    name: &str,
) -> Option<&'static (Option<&'static str>, &'static str, &'static str)> {
    let upper = name.to_uppercase();
    COUNTRIES.iter().find(|(_, _, called)| *called == upper)
}

// The name of the flag the old sites showed beside a player representing `representing`, or
// nothing where they showed none: one of the few they knew by name, or a country found by its
// three-letter code, its two-letter code, or its name, in any case.
fn old_flag_of(representing: &str) -> Option<String> {
    let lower = representing.to_lowercase();
    if let Some((_, flag)) = FLAGS_BY_REPRESENTING
        .iter()
        .find(|(known, _)| *known == lower)
    {
        return Some((*flag).to_owned());
    }
    let upper = representing.to_uppercase();
    let by_letters = match upper.chars().count() {
        3 => COUNTRIES.iter().find(|(_, three, _)| *three == upper),
        2 => COUNTRIES
            .iter()
            .find(|(two, _, _)| *two == Some(upper.as_str())),
        _ => None,
    };
    by_letters
        .or_else(|| country_named(representing))
        .and_then(|(two, _, _)| two.map(str::to_lowercase))
}

// The names of countries the association croquet list gives in its own words.
const AC_COUNTRY_ALIASES: &[(&str, &str)] = &[
    ("czech rep", "cz"),
    ("usa", "us"),
    ("bosnia", "ba"),
    ("russia", "ru"),
    ("palestine", "ps"),
    ("iran", "ir"),
];

/// The country the association croquet list calls `name`, if the site has it.
///
/// # Panics
///
/// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
#[must_use]
pub fn country_named_in_list(name: &str) -> Option<&'static Country> {
    let lower = name.trim().to_lowercase();
    let countries = Countries::there_are();
    if let Some((_, code)) = AC_COUNTRY_ALIASES.iter().find(|(alias, _)| *alias == lower) {
        return countries.find(code);
    }
    countries
        .all()
        .into_iter()
        .find(|country| country.name().to_lowercase() == lower)
}

// Letters the golf croquet list uses that the table above does not have under them: Denmark, the
// Isle of Man and Palestine, which that sport writes as DEN, IMN and PSE. Found in the list of its
// players.
const GOLF_CROQUET_LETTERS: &[(&str, &str)] = &[("den", "dk"), ("imn", "im"), ("pse", "ps")];

/// The country the golf croquet list gives as `letters`, if the site has it.
///
/// # Panics
///
/// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
#[must_use]
pub fn country_of_letters(letters: &str) -> Option<&'static Country> {
    let trimmed = letters.trim();
    let lower = trimmed.to_lowercase();
    let countries = Countries::there_are();
    if let Some((_, code)) = GOLF_CROQUET_LETTERS
        .iter()
        .find(|(known, _)| *known == lower)
    {
        return countries.find(code);
    }
    old_flag_of(trimmed).and_then(|flag| countries.find(&flag))
}
