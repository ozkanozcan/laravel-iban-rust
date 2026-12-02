//! The framework-independent core: registry examples, formatting, parts, SEPA, policy and BIC.

use laravel_iban::{
    BicCode, BicError, IbanError, IbanNumber, IbanPolicy, SEPA_COUNTRIES, format_electronic, format_print,
    is_sepa_country, is_valid, is_valid_bic,
};

/// Example IBANs from the SWIFT IBAN registry (electronic format).
const REGISTRY_EXAMPLES: &[&str] = &[
    "AD1200012030200359100100",
    "AE070331234567890123456",
    "AL47212110090000000235698741",
    "AT611904300234573201",
    "AZ21NABZ00000000137010001944",
    "BA391290079401028494",
    "BE68539007547034",
    "BG80BNBG96611020345678",
    "BH67BMAG00001299123456",
    "BR1800360305000010009795493C1",
    "BY13NBRB3600900000002Z00AB00",
    "CH9300762011623852957",
    "CR05015202001026284066",
    "CY17002001280000001200527600",
    "CZ6508000000192000145399",
    "DE89370400440532013000",
    "DK5000400440116243",
    "DO28BAGR00000001212453611324",
    "EE382200221020145685",
    "EG380019000500000000263180002",
    "ES9121000418450200051332",
    "FI2112345600000785",
    "FO6264600001631634",
    "FR1420041010050500013M02606",
    "GB29NWBK60161331926819",
    "GE29NB0000000101904917",
    "GI75NWBK000000007099453",
    "GL8964710001000206",
    "GR1601101250000000012300695",
    "GT82TRAJ01020000001210029690",
    "HR1210010051863000160",
    "HU42117730161111101800000000",
    "IE29AIBK93115212345678",
    "IL620108000000099999999",
    "IS140159260076545510730339",
    "IT60X0542811101000000123456",
    "JO94CBJO0010000000000131000302",
    "KW81CBKU0000000000001234560101",
    "KZ86125KZT5004100100",
    "LB62099900000001001901229114",
    "LC55HEMM000100010012001200023015",
    "LI21088100002324013AA",
    "LT121000011101001000",
    "LU280019400644750000",
    "LV80BANK0000435195001",
    "MC5811222000010123456789030",
    "MD24AG000225100013104168",
    "ME25505000012345678951",
    "MK07250120000058984",
    "MR1300020001010000123456753",
    "MT84MALT011000012345MTLCAST001S",
    "MU17BOMM0101101030300200000MUR",
    "NL91ABNA0417164300",
    "NO9386011117947",
    "PL61109010140000071219812874",
    "PS92PALS000000000400123456702",
    "PT50000201231234567890154",
    "QA58DOHB00001234567890ABCDEFG",
    "RO49AAAA1B31007593840000",
    "RS35260005601001611379",
    "SA0380000000608010167519",
    "SC18SSCB11010000000000001497USD",
    "SE4550000000058398257466",
    "SI56263300012039086",
    "SK3112000000198742637541",
    "SM86U0322509800000000270100",
    "ST68000100010051845310112",
    "SV62CENR00000000000000700025",
    "TL380080012345678910157",
    "TN5910006035183598478831",
    "TR330006100519786457841326",
    "UA213223130000026007233566001",
    "VA59001123000012345678",
    "VG96VPVG0000012345678901",
    "XK051212012345678906",
];

fn print_format(electronic: &str) -> String {
    electronic
        .as_bytes()
        .chunks(4)
        .map(|chunk| std::str::from_utf8(chunk).unwrap())
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn registry_examples_cover_at_least_thirty_countries_and_all_parse() {
    let mut countries: Vec<&str> = REGISTRY_EXAMPLES.iter().map(|iban| &iban[..2]).collect();
    countries.sort_unstable();
    countries.dedup();
    assert!(countries.len() >= 30, "only {} countries", countries.len());

    for example in REGISTRY_EXAMPLES {
        let iban = IbanNumber::parse(example).unwrap_or_else(|error| panic!("{example}: {error}"));

        assert_eq!(iban.electronic(), *example);
        assert_eq!(iban.country_code(), &example[..2]);
        assert_eq!(iban.check_digits_str(), &example[2..4]);
        assert_eq!(iban.bban(), &example[4..]);
        assert_eq!(iban.print(), print_format(example), "{example}");
        assert_eq!(IbanNumber::parse(&iban.print()).unwrap(), iban, "{example}");
        assert!(is_valid(example));
    }
}

#[test]
fn a_changed_digit_breaks_the_checksum_for_every_example() {
    for example in REGISTRY_EXAMPLES {
        let mut broken: Vec<u8> = example.bytes().collect();
        // Change the last digit when there is one, which keeps the format and breaks mod 97.
        let position = broken.iter().rposition(u8::is_ascii_digit).unwrap();
        broken[position] = if broken[position] == b'0' { b'1' } else { b'0' };
        let broken = String::from_utf8(broken).unwrap();

        assert!(IbanNumber::parse(&broken).is_err(), "{broken} should be rejected");
    }
}

#[test]
fn the_turkish_example_has_a_bank_but_no_branch_identifier() {
    let iban = IbanNumber::parse("TR33 0006 1005 1978 6457 8413 26").unwrap();

    assert_eq!(iban.print(), "TR33 0006 1005 1978 6457 8413 26");
    assert_eq!(iban.bank_identifier(), Some("00061"));
    assert_eq!(iban.branch_identifier(), None);
    assert_eq!(iban.check_digits(), 33);
    assert_eq!(iban.bban(), "0006100519786457841326");
}

#[test]
fn bank_and_branch_identifiers_follow_the_registry() {
    let german = IbanNumber::parse("DE89370400440532013000").unwrap();
    assert_eq!(german.bank_identifier(), Some("37040044"));
    assert_eq!(german.branch_identifier(), None);

    let andorran = IbanNumber::parse("AD1200012030200359100100").unwrap();
    assert_eq!(andorran.bank_identifier(), Some("0001"));
    assert_eq!(andorran.branch_identifier(), Some("2030"));

    let french = IbanNumber::parse("FR1420041010050500013M02606").unwrap();
    assert_eq!(french.bank_identifier(), Some("20041"));
    assert_eq!(french.branch_identifier(), None);
}

#[test]
fn input_is_normalised() {
    for input in [
        "de89370400440532013000",
        "DE89 3704 0044 0532 0130 00",
        "  de89 3704 0044 0532 0130 00  ",
        "DE89\u{a0}3704\t0044 0532 0130 00",
    ] {
        assert_eq!(
            IbanNumber::parse(input).unwrap().electronic(),
            "DE89370400440532013000",
            "{input:?}"
        );
    }
}

#[test]
fn display_is_electronic_and_alternate_is_print() {
    let iban: IbanNumber = "GB29NWBK60161331926819".parse().unwrap();

    assert_eq!(format!("{iban}"), "GB29NWBK60161331926819");
    assert_eq!(format!("{iban:#}"), "GB29 NWBK 6016 1331 9268 19");
    assert_eq!(format!("{iban:?}"), "IbanNumber(GB29NWBK60161331926819)");
    assert_eq!(String::from(iban), "GB29NWBK60161331926819");
}

#[test]
fn malformed_input_gets_a_precise_error() {
    assert_eq!(IbanNumber::parse(""), Err(IbanError::InvalidFormat));
    assert_eq!(IbanNumber::parse("DE"), Err(IbanError::InvalidFormat));
    assert_eq!(
        IbanNumber::parse("DE89-3704-0044-0532-0130-00"),
        Err(IbanError::InvalidFormat)
    );
    assert_eq!(
        IbanNumber::parse("DE89370400440532013001"),
        Err(IbanError::InvalidChecksum)
    );
    // A valid mod 97 checksum for a country that is not in the registry.
    assert_eq!(
        IbanNumber::parse("ZZ47ABCD1234567890123"),
        Err(IbanError::UnknownCountry)
    );
    // Right checksum, wrong country length (DE needs 22 characters).
    assert!(matches!(
        IbanNumber::parse("DE92370400440532013"),
        Err(IbanError::InvalidBban | IbanError::InvalidChecksum)
    ));
    assert!(IbanError::InvalidChecksum.is_malformed());
    assert!(!IbanError::NotSepa("TR".into()).is_malformed());
}

#[test]
fn formatting_helpers_return_none_for_invalid_input() {
    assert_eq!(
        format_print("tr330006100519786457841326").as_deref(),
        Some("TR33 0006 1005 1978 6457 8413 26")
    );
    assert_eq!(
        format_electronic("TR33 0006 1005 1978 6457 8413 26").as_deref(),
        Some("TR330006100519786457841326")
    );
    assert_eq!(format_print("not an iban"), None);
    assert_eq!(format_electronic("TR33 0006 1005 1978 6457 8413 27"), None);
}

#[test]
fn sepa_membership_follows_the_epc_list() {
    assert_eq!(SEPA_COUNTRIES.len(), 42);
    assert!(SEPA_COUNTRIES.is_sorted());

    for country in [
        "DE", "FR", "GB", "CH", "NO", "IS", "LI", "MC", "SM", "VA", "AD", "GI", "AL", "RS", "ME", "MK", "MD", "HR",
    ] {
        assert!(is_sepa_country(country), "{country}");
    }
    for country in ["TR", "US", "RU", "UA", "BR", "AE", "XK", "GE", "BY"] {
        assert!(!is_sepa_country(country), "{country}");
    }
    assert!(is_sepa_country(" de "));

    assert!(IbanNumber::parse("DE89370400440532013000").unwrap().is_sepa());
    assert!(!IbanNumber::parse("TR330006100519786457841326").unwrap().is_sepa());
}

#[test]
fn every_sepa_country_with_an_example_is_flagged_sepa() {
    for example in REGISTRY_EXAMPLES {
        let iban = IbanNumber::parse(example).unwrap();

        assert_eq!(
            iban.is_sepa(),
            SEPA_COUNTRIES.contains(&iban.country_code()),
            "{example}"
        );
    }
}

#[test]
fn the_policy_restricts_countries_and_sepa() {
    let open = IbanPolicy::new();
    assert!(open.check("TR330006100519786457841326").is_ok());

    let turkey_germany = IbanPolicy::new().countries(["tr", " DE ", ""]);
    assert_eq!(turkey_germany.allowed_countries(), ["TR", "DE"]);
    assert!(turkey_germany.check("TR330006100519786457841326").is_ok());
    assert!(turkey_germany.check("DE89370400440532013000").is_ok());
    assert_eq!(
        turkey_germany.check("FR1420041010050500013M02606"),
        Err(IbanError::CountryNotAllowed("FR".into()))
    );

    let sepa = IbanPolicy::new().sepa_only(true);
    assert!(sepa.requires_sepa());
    assert!(sepa.check("FR1420041010050500013M02606").is_ok());
    assert_eq!(
        sepa.check("TR330006100519786457841326"),
        Err(IbanError::NotSepa("TR".into()))
    );

    let both = IbanPolicy::new().countries(["TR", "DE"]).sepa_only(true);
    assert!(both.check("DE89370400440532013000").is_ok());
    assert_eq!(
        both.check("TR330006100519786457841326"),
        Err(IbanError::NotSepa("TR".into()))
    );
    assert_eq!(
        both.check("FR1420041010050500013M02606"),
        Err(IbanError::CountryNotAllowed("FR".into()))
    );

    // A malformed value reports the malformation, not the policy.
    assert_eq!(both.check("DE"), Err(IbanError::InvalidFormat));
}

#[test]
fn valid_bics_in_both_lengths() {
    for (input, institution, country, location, branch) in [
        ("DEUTDEFF", "DEUT", "DE", "FF", None),
        ("DEUTDEFF500", "DEUT", "DE", "FF", Some("500")),
        ("TCZBTR2AXXX", "TCZB", "TR", "2A", Some("XXX")),
        ("NEDSZAJJ", "NEDS", "ZA", "JJ", None),
        ("BOFAUS3N", "BOFA", "US", "3N", None),
        ("CHASUS33XXX", "CHAS", "US", "33", Some("XXX")),
        ("  deutdeff  ", "DEUT", "DE", "FF", None),
        ("DEUT DE FF 500", "DEUT", "DE", "FF", Some("500")),
    ] {
        let bic = BicCode::parse(input).unwrap_or_else(|error| panic!("{input}: {error}"));

        assert_eq!(bic.institution_code(), institution, "{input}");
        assert_eq!(bic.country_code(), country, "{input}");
        assert_eq!(bic.location_code(), location, "{input}");
        assert_eq!(bic.branch_code(), branch, "{input}");
        assert!(is_valid_bic(input));
    }
}

#[test]
fn bic_forms_and_test_flag() {
    let short = BicCode::parse("DEUTDEFF").unwrap();
    assert_eq!(short.bic8(), "DEUTDEFF");
    assert_eq!(short.bic11(), "DEUTDEFFXXX");
    assert_eq!(short.to_string(), "DEUTDEFF");
    assert!(!short.is_test());

    let long = BicCode::parse("DEUTDEFF500").unwrap();
    assert_eq!(long.bic11(), "DEUTDEFF500");
    assert_eq!(long.as_str(), "DEUTDEFF500");

    assert!(BicCode::parse("DEUTDEF0").unwrap().is_test());
}

#[test]
fn invalid_bics_say_which_part_is_wrong() {
    assert_eq!(BicCode::parse(""), Err(BicError::InvalidLength));
    assert_eq!(BicCode::parse("DEUTDEF"), Err(BicError::InvalidLength));
    assert_eq!(BicCode::parse("DEUTDEFF5"), Err(BicError::InvalidLength));
    assert_eq!(BicCode::parse("DEUTDEFF50"), Err(BicError::InvalidLength));
    assert_eq!(BicCode::parse("DEUTDEFF5000"), Err(BicError::InvalidLength));
    assert_eq!(BicCode::parse("DEU1DEFF"), Err(BicError::InvalidInstitutionCode));
    assert_eq!(BicCode::parse("1234DEFF"), Err(BicError::InvalidInstitutionCode));
    assert_eq!(BicCode::parse("DEUT1EFF"), Err(BicError::InvalidCountryCode));
    assert_eq!(BicCode::parse("DEUTD1FF"), Err(BicError::InvalidCountryCode));
    assert_eq!(BicCode::parse("DEUTDEF!"), Err(BicError::InvalidLocationCode));
    assert_eq!(BicCode::parse("DEUTDEFF5-0"), Err(BicError::InvalidBranchCode));
    assert_eq!(BicCode::parse("DEUTDEFFÄÖÜ"), Err(BicError::InvalidLength));
    assert!(!is_valid_bic("hello"));
}
