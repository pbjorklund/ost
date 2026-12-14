//! A tag's attributes when the tag name runs straight into its end, or an
//! attribute's `=` ends the text.

use super::*;

#[test]
fn a_tag_without_attributes_has_none() {
    assert_eq!(tag_attr("<br>", "br"), None);
    assert_eq!(tag_attr("<br/>", "br"), None);
    assert_eq!(tag_attr("<img/ src=x>", "src"), Some("x"));
}

#[test]
fn an_attribute_cut_after_its_equals_sign_is_empty() {
    assert_eq!(tag_attr("<a href=", "href"), Some(""));
    assert_eq!(tag_attr("<a href= ", "href"), Some(""));
}
