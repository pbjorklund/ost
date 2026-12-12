//! CLDR's plural categories in Teams' languages, lists, digits and the
//! catalogue's edge cases.

use super::*;

/// The categories of 0..=30, 101, 111, 1_000_000 in `lang`.
fn categories(lang: &str, ns: &[u64]) -> Vec<&'static str> {
    ns.iter().map(|&n| plural_category(lang, n)).collect()
}

#[test]
fn plural_categories_follow_cldr() {
    let n = [0, 1, 2, 3, 4, 5, 6, 11, 12, 21, 22, 25, 101, 111];
    assert_eq!(
        categories("ar", &n),
        [
            "zero", "one", "two", "few", "few", "few", "few", "many", "many", "many", "many",
            "many", "other", "many"
        ]
    );
    assert_eq!(
        categories("cy", &n),
        [
            "zero", "one", "two", "few", "other", "other", "many", "other", "other", "other",
            "other", "other", "other", "other"
        ]
    );
    assert_eq!(
        categories("he", &[1, 2, 3, 20]),
        ["one", "two", "other", "other"]
    );
    assert_eq!(
        categories("uk", &[1, 2, 5, 11, 12, 21, 22, 25]),
        ["one", "few", "many", "many", "many", "one", "few", "many"]
    );
    assert_eq!(
        categories("hr", &[1, 3, 5, 11, 13, 21, 23]),
        ["one", "few", "other", "other", "other", "one", "few"]
    );
    assert_eq!(categories("sr", &[31]), ["one"]);
    assert_eq!(categories("bs", &[14]), ["other"]);
    assert_eq!(
        categories("pl", &[1, 2, 5, 12, 21, 24]),
        ["one", "few", "many", "many", "many", "few"]
    );
    assert_eq!(
        categories("cs", &[1, 2, 4, 5, 0]),
        ["one", "few", "few", "other", "other"]
    );
    assert_eq!(categories("sk", &[3]), ["few"]);
    assert_eq!(
        categories("lt", &[1, 2, 9, 10, 11, 19, 21, 22]),
        ["one", "few", "few", "other", "other", "other", "one", "few"]
    );
    assert_eq!(
        categories("lv", &[0, 10, 11, 1, 21, 2]),
        ["zero", "zero", "zero", "one", "one", "other"]
    );
    assert_eq!(
        categories("ro", &[1, 0, 2, 19, 20, 101, 102]),
        ["one", "few", "few", "few", "other", "other", "few"]
    );
    assert_eq!(
        categories("sl", &[1, 2, 3, 4, 5, 101, 102, 103]),
        ["one", "two", "few", "few", "other", "one", "two", "few"]
    );
    assert_eq!(
        categories("mt", &[1, 2, 0, 3, 10, 11, 19, 20]),
        ["one", "two", "few", "few", "few", "many", "many", "other"]
    );
    assert_eq!(
        categories("is", &[1, 11, 21, 2]),
        ["one", "other", "one", "other"]
    );
    assert_eq!(categories("mk", &[31]), ["one"]);
    assert_eq!(
        categories("pt-br", &[0, 1, 2, 1_000_000]),
        ["one", "one", "other", "many"]
    );
    assert_eq!(
        categories("es", &[0, 1, 2, 1_000_000, 2_000_000]),
        ["other", "one", "other", "many", "many"]
    );
    assert_eq!(categories("it", &[1]), ["one"]);
    assert_eq!(categories("ca", &[5]), ["other"]);
    assert_eq!(categories("pt", &[1_000_000]), ["many"]);
    assert_eq!(categories("hi", &[0, 1, 2]), ["one", "one", "other"]);
    assert_eq!(categories("fa", &[3]), ["other"]);
    assert_eq!(
        categories("fil", &[1, 2, 3, 4, 5, 6, 9, 10, 14, 16, 19, 24]),
        [
            "one", "one", "one", "other", "one", "other", "other", "one", "other", "other",
            "other", "other"
        ]
    );
    for lang in ["ja", "ko", "zh", "th", "vi", "id", "ms", "lo", "km"] {
        assert_eq!(categories(lang, &[0, 1, 2]), ["other"; 3], "{lang}");
    }
    assert_eq!(categories("nl", &[0, 1, 2]), ["other", "one", "other"]);
}

#[test]
fn lists_are_joined_in_the_languages_words() {
    let items = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(list_and(&items(&["A", "B"]), ""), "A and B");
    assert_eq!(list_and(&items(&["A", "B", "C"]), "en-us"), "A, B, and C");
    assert_eq!(list_and(&items(&["A", "B", "C"]), "de-de"), "A, B und C");
    assert_eq!(list_and(&items(&["A", "B", "C"]), "ja-jp"), "A、B、C");
    assert_eq!(list_and(&items(&["A"]), "fr-fr"), "A");
    assert_eq!(list_and(&[], "fr-fr"), "");
    // Hebrew's conjunction joins with an ordinary hyphen, as Teams writes it.
    let he = list_and(&items(&["A", "B", "C"]), "he-il");
    assert!(he.ends_with("ו-C"), "{he}");
    assert!(!he.contains('\u{2011}'));
    // Not a locale: English.
    assert_eq!(list_and(&items(&["A", "B"]), "!!"), "A and B");
}

#[test]
fn digits_follow_the_language() {
    assert_eq!(number_in(-42, '0'), "-42");
    assert_eq!(number_in(1907, '\u{6f0}'), "۱۹۰۷");
    assert_eq!(number_in(-3, '\u{660}'), "-٣");
    let fa = Catalogue::new("[]", Some(r#"{"strings":{"x":"y"}}"#), "fa-ir").unwrap();
    assert_eq!(fa.zero, '\u{6f0}');
    assert_eq!(fa.lang, "fa");
    let br = Catalogue::new("[]", Some(r#"{"strings":{"x":"y"}}"#), "pt-br").unwrap();
    assert_eq!(br.lang, "pt-br");
    assert_eq!(br.zero, '0');
}

#[test]
fn catalogues_that_are_not_catalogues_are_refused() {
    assert!(Catalogue::new("[]", Some("not json"), "de-de").is_err());
    assert!(Catalogue::new("[]", Some(r#"{"other":{}}"#), "de-de").is_err());
    assert!(Catalogue::new("[]", Some(r#"{"strings":[1]}"#), "de-de").is_err());
    assert!(Catalogue::new("{", None, "en-us").is_err());
    assert!(install(Some("[]"), "de-de").is_err());
}

#[test]
fn rows_without_a_form_or_count_give_nothing() {
    let ids = r#"[["plain","","ns:a",[]],["forms","","ns:b",[],{"one":"%n thing"}],["segs","","ns:c",[],["x",{"var":"n","forms":{"other":"%n"}}]],["bad","","ns:d",[],[1]]]"#;
    let en = Catalogue::new(ids, None, "en-us").unwrap();
    // No translation and no English forms: OST's English (None).
    assert_eq!(en.lookup("plain", "", Some(2)), None);
    // A plural with no "other" and no matching category.
    assert_eq!(en.lookup("forms", "", Some(5)), None);
    assert_eq!(en.lookup("forms", "", Some(1)).as_deref(), Some("1 thing"));
    // Asked by the id, or by an unknown disambiguation falling back to the
    // source alone.
    assert_eq!(
        en.lookup("forms", "ns:b", Some(1)).as_deref(),
        Some("1 thing")
    );
    assert_eq!(
        en.lookup("forms", "elsewhere", Some(1)).as_deref(),
        Some("1 thing")
    );
    // Several counts: a missing count, a segment of the wrong kind, a row
    // that isn't segmented.
    assert_eq!(
        en.lookup_counts("segs", "", &[("n", 3)]).as_deref(),
        Some("x3")
    );
    assert_eq!(en.lookup_counts("segs", "", &[("m", 3)]), None);
    assert_eq!(en.lookup_counts("bad", "", &[]), None);
    assert_eq!(en.lookup_counts("forms", "", &[("n", 1)]), None);
    // A segmented row read as a plain string gives nothing either.
    assert_eq!(en.lookup("segs", "", None), None);
    // A translated plain string with a count fills it in.
    let de = Catalogue::new(ids, Some(r#"{"strings":{"ns:a":"%n mal (%N)"}}"#), "ar-eg").unwrap();
    assert_eq!(
        de.lookup("plain", "", Some(12)).as_deref(),
        Some("١٢ mal (12)")
    );
}

/// In English only the rows with OST's plural forms are kept (the rest
/// read as their English anyway), and a plain row whose text has plural
/// forms in another context stays, so asking by that text and its own
/// context still finds nothing there (TASK-0492).
#[test]
fn english_keeps_only_the_rows_it_needs() {
    let ids = r#"[["plain","","ns:a",[]],["forms","","ns:b",[],{"one":"%n thing"}],["forms","menu","ns:e",[]],["other","","ns:f",[]]]"#;
    let en = Catalogue::new(ids, None, "en-us").unwrap();
    assert_eq!(en.rows.len(), 2);
    assert_eq!(en.lookup("plain", "", None), None);
    assert_eq!(en.lookup("other", "ns:f", None), None);
    assert_eq!(en.lookup("forms", "", Some(1)).as_deref(), Some("1 thing"));
    // "forms" in the menu has no forms of its own: still nothing, not the
    // other context's forms.
    assert_eq!(en.lookup("forms", "menu", Some(1)), None);
    // A translated catalogue keeps every row.
    let de = Catalogue::new(ids, Some(r#"{"strings":{"ns:a":"schlicht"}}"#), "de-de").unwrap();
    assert_eq!(de.rows.len(), 4);
    assert_eq!(de.lookup("plain", "", None).as_deref(), Some("schlicht"));
}

#[test]
fn the_public_helpers_fall_back_to_english() {
    // The app's own English (nothing installed on this thread's reads that
    // differs): a string OST doesn't have reads as given.
    assert_eq!(tr_n("%n apples", 3), "3 apples");
    assert_eq!(tr_id("Not a Teams string", "ns:none"), "Not a Teams string");
    assert_eq!(tr_id_n("%n pears", "ns:none", 2), "2 pears");
    assert_eq!(
        tr_id_counts("label", "ns:none", &[("hour", 1), ("min", 5)]),
        "1 hour 5 min"
    );
    assert_eq!(in_english(|| number(42)), "42");
    assert_eq!(in_english(|| tr("Call ended")), "Call ended");
    assert!(in_english(|| lookup("Not OST's", "", None)).is_none());
}
