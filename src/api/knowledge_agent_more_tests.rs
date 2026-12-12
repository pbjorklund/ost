//! Knowledge agent primitives' errors and Teams' citation types.

use super::*;

#[test]
fn a_primitives_error_is_the_envelope_the_plans_catch_sees() {
    let e = PrimitiveError::input("bad page").envelope("sp.read", "call-1");
    assert_eq!(e["code"], "INVALID_INPUT");
    assert_eq!(e["message"], "bad page");
    assert_eq!(e["qosErrorMessage"], "INVALID_INPUT");
    assert_eq!(e["primitivePath"], "sp.read");
    assert_eq!(e["primitiveCallId"], "call-1");
    assert_eq!(e["failureOrigin"], "primitive");
    assert!(e["isExpected"].is_boolean() && e["isBadLlmInput"].is_boolean());
    assert!(e["retriable"].is_boolean());
}

#[test]
fn citations_are_typed_by_extension_as_teams_types_them() {
    for (name, want) in [
        ("a.DOCX", ("Word", 2)),
        ("a.dotx", ("Word", 2)),
        ("b.csv", ("Excel", 1)),
        ("c.ppsx", ("PowerPoint", 0)),
        ("d.pdf", ("PDF", 12)),
        ("e.onetoc2", ("OneNote", 3)),
        ("f.vsd", ("Visio", 15)),
        ("g.html", ("HTML", 14)),
        ("h.yaml", ("Txt", 20)),
        ("i.jpeg", ("Image", 16)),
        ("j.svg", ("Vector", 10)),
        ("k.mov", ("Video", 18)),
        ("l.7z", ("Zip", 10)),
        ("m.fluid", ("Fluid", 17)),
        ("n.loop", ("Loop", 23)),
        ("README", ("SharePoint", 10)),
        ("o.xyz", ("SharePoint", 10)),
    ] {
        assert_eq!(citation_type(name), want, "{name}");
    }
}
