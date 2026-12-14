//! More of Teams' HTML as terminal lines: entities, pictures, breaks,
//! tables, code, nested lists and the flow's quotes.

use super::*;

fn lines(html: &str) -> Vec<(Kind, String)> {
    from_html(html, false)
        .iter()
        .map(|l| (l.kind.clone(), l.text()))
        .collect()
}

fn fmt_of(line: &RichLine, text: &str) -> Fmt {
    line.spans
        .iter()
        .find(|(t, _)| t.contains(text))
        .unwrap_or_else(|| panic!("{text} in {line:?}"))
        .1
}

#[test]
fn entities_decode_and_the_rest_stays_as_written() {
    assert_eq!(decode("&#39;&#x41;&#X42;&#67;&apos;&quot;&gt;"), "'ABC'\">");
    assert_eq!(decode("&unknown; & x; &#xZZ;"), "&unknown; & x; &#xZZ;");
    assert_eq!(decode("&averyveryverylongname;"), "&averyveryverylongname;");
    assert_eq!(decode("a & b"), "a & b");
    assert_eq!(decode("tail &"), "tail &");
    assert_eq!(decode("&#1114112;"), "&#1114112;", "not a character");
}

#[test]
fn emoji_pictures_are_their_emoji_other_pictures_a_placeholder() {
    let l = from_html(
        r#"<p>hi <img itemtype="http://schema.skype.com/Emoji" alt="&#128512;" src="x"> <img class="emoji" alt="🎉"> <img src="photo.png" alt="cat"></p>"#,
        false,
    );
    assert_eq!(l.len(), 1);
    assert_eq!(l[0].text(), "hi 😀 🎉 [Image]");
    assert!(!fmt_of(&l[0], "😀").media);
    assert!(fmt_of(&l[0], "[Image]").media);
    // An emoji without its alt text is a picture too.
    let l = from_html(r#"<img class="emoji">"#, false);
    assert_eq!(l[0].text(), "[Image]");
}

#[test]
fn breaks_links_spans_and_strikes() {
    let l = from_html(
        r#"<p>one<br>two<br/><a href="https://x">link</a> <span style="font-weight:bold">heavy</span></p><p><del>gone</del> <strike>old</strike> <ins>new</ins> <em>it</em> <strong>b</strong></p>"#,
        false,
    );
    let t: Vec<String> = l.iter().map(|l| l.text()).collect();
    assert_eq!(t, ["one", "two", "link heavy", "gone old new it b"]);
    assert!(fmt_of(&l[2], "link").underline);
    assert!(fmt_of(&l[2], "heavy").bold);
    assert!(fmt_of(&l[3], "gone").strike && fmt_of(&l[3], "old").strike);
    assert!(fmt_of(&l[3], "new").underline);
    assert!(fmt_of(&l[3], "it").italic && fmt_of(&l[3], "b").bold);
}

#[test]
fn tables_read_cell_by_cell() {
    assert_eq!(
        lines("<table><tr><th>Name</th><th>Qty</th></tr><tr><td>tea</td><td>2</td></tr></table>"),
        [
            (Kind::Text, " | Name | Qty".to_string()),
            (Kind::Text, " | tea | 2".to_string()),
        ]
    );
}

#[test]
fn pre_blocks_keep_lines_and_spaces() {
    let l = from_html(
        "<pre><code>fn x() {\n    1 &amp; 2\n}</code></pre><p>after</p>",
        false,
    );
    let t: Vec<(Kind, String)> = l.iter().map(|l| (l.kind.clone(), l.text())).collect();
    assert_eq!(
        t,
        [
            (Kind::Code, "fn x() {".to_string()),
            (Kind::Code, "    1 & 2".to_string()),
            (Kind::Code, "}".to_string()),
            (Kind::Text, "after".to_string()),
        ]
    );
    assert!(fmt_of(&l[1], "1 & 2").code);
    // A break inside code starts a code line.
    let l = from_html("<pre>a<br>b</pre>", false);
    assert!(l.iter().all(|l| l.kind == Kind::Code), "{l:?}");
}

#[test]
fn lists_nest_with_indents_and_numbers() {
    assert_eq!(
        lines(
            "<ul><li>a<ol><li>b</li><li>c</li></ol></li><li>d</li></ul><ol><li>x</li><li>y</li></ol>"
        ),
        [
            (Kind::Item("• ".into()), "a".to_string()),
            (Kind::Item("  1. ".into()), "b".to_string()),
            (Kind::Item("  2. ".into()), "c".to_string()),
            (Kind::Item("• ".into()), "d".to_string()),
            (Kind::Item("1. ".into()), "x".to_string()),
            (Kind::Item("2. ".into()), "y".to_string()),
        ]
    );
    // An item outside any list still gets a bullet.
    assert_eq!(
        lines("<li>loose</li>"),
        [(Kind::Item("• ".into()), "loose".to_string())]
    );
}

#[test]
fn headings_bold_and_end_with_their_tag() {
    let l = from_html("<h1>Big</h1>plain<h7>not a heading</h7>", false);
    assert_eq!(l[0].kind, Kind::Heading(1));
    assert!(fmt_of(&l[0], "Big").bold);
    assert_eq!(l[1].kind, Kind::Text);
    assert!(!fmt_of(&l[1], "plain").bold);
    assert_eq!(l[1].text(), "plainnot a heading");
}

#[test]
fn whitespace_collapses_and_bad_markup_ends_the_text() {
    assert_eq!(
        lines("  \n <p>a   b\n\tc&nbsp;&nbsp;d</p>"),
        [(Kind::Text, "a b c d".to_string())]
    );
    // A tag never closed: what came before it is kept.
    assert_eq!(
        lines("<p>kept</p><b unfinished"),
        [(Kind::Text, "kept".to_string())]
    );
    // Inside a quote, every line is a quote line.
    let l = from_html("<p>one</p><p>two</p>", true);
    assert!(l.iter().all(|l| l.kind == Kind::Quote) && l.len() == 2);
    assert!(from_html("", false).is_empty());
}

#[test]
fn the_flow_gives_quotes_and_skips_empty_parts() {
    let flow = vec![
        FlowPart {
            quote: Some("<p>quoted text</p>".into()),
            ..FlowPart::default()
        },
        FlowPart::default(),
        FlowPart {
            html: "<p>reply</p>".into(),
            ..FlowPart::default()
        },
    ];
    let l = message_lines("<p>ignored: the flow wins</p>", &flow, &[]);
    let t: Vec<(Kind, String)> = l.iter().map(|l| (l.kind.clone(), l.text())).collect();
    assert_eq!(
        t,
        [
            (Kind::Quote, "quoted text".to_string()),
            (Kind::Text, "reply".to_string()),
        ]
    );
}

#[test]
fn blank_lines_never_lead_trail_or_double_but_code_keeps_them() {
    let l = message_lines(
        "<p> </p><p>a</p><br><br><br><p>b</p><p>&nbsp;</p>",
        &[],
        &[],
    );
    let t: Vec<String> = l.iter().map(|l| l.text()).collect();
    assert_eq!(t, ["a", "", "b"], "{l:?}");
    let flow = vec![FlowPart {
        code: Some(crate::api::messages::CodeBlock {
            lang: "plaintext".into(),
            name: "Plain Text".into(),
            header: true,
            text: "x\n\n\ny\n".into(),
        }),
        ..FlowPart::default()
    }];
    let t: Vec<String> = message_lines("", &flow, &[])
        .iter()
        .map(|l| l.text())
        .collect();
    assert_eq!(t, ["x", "", "", "y"]);
    // Files alone.
    let l = message_lines("", &[], &["a.txt".into(), "b.png".into()]);
    assert_eq!(l.len(), 2);
    assert!(l.iter().all(|l| l.spans[0].1.media));
    assert_eq!(l[1].text(), "[file] b.png");
}
