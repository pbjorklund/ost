---
id: TASK-0711
title: >-
  Code blocks without Teams' CodeBlockEditor marker shown as Teams 26334 shows
  them
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T00:58:00Z'
updated_date: '2026-12-12T06:06:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, round two, 2026-12-12. Teams desktop 26334 on testpc2 as OST Test 2, beside OST at the same 1384 x 851 content size. Chat "OST Test 3". A message sent through the API with `<pre class="language-rust">` but without the `<p itemtype="http://schema.skype.com/CodeBlockEditor">` marker that Teams' own code blocks carry:

Teams: a plain preformatted box inside the bubble.
- The pre is 157.9 x 86 at (1138.1, 354).
- It is white, with a 1 px #D1D1D1 border and radius 0 0 8 8.
- Its padding is 8 8 0 4.
- The text is Cascadia Mono 14/24.
- There is no header and no line numbers, and the bubble keeps its width.

OST: the full code block card, as for Teams' own code blocks.
- A "Rust" header with the copy button, and line numbers.
- The bubble stretches to its maximum width.

Teams' rule for when a `<pre>` gets the code block card (its renderer, from the bundles) should decide OST's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams' rule for when a pre gets the code block card is read from its bundles and documented in docs/spec (with the client version)
- [x] #2 OST draws such messages as Teams does (a plain box or the card), checked side by side on testpc2
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams' rule (26334, read from its bundles, 2026-12-12): CodeBlockEditorDeserializer (module 613592) draws the code block header for the `<p itemtype=CodeBlockEditor>` paragraph only when its next sibling is a `<pre>` (behind enableCodeBlockHeaderExtension), and marks the message isCodeBlockMessage. A bare `<pre>` gets no header. Documented in docs/spec/message-types.md.
- messages.rs: the sanitizer marks the `<pre>` right after the marker (data-ost-header), and only that one; any other element in between cancels it. CodeBlock.header carries it. Tests cover a bare pre, and a marker followed by two pres (true, false).
- CodeCard: a header-less code part is Teams' plain box. Conversation keeps the bubble's own width for it, puts it 10 under the text and ends the bubble 19 under it. CodeCard reads the theme through a typed th, so qmllint goes 18 -> 11 unqualified findings.
- Live check (testpc2, Teams desktop 26334, seeded "OST audit r2: code block", combined build bin-batch3, 2026-12-12 05:56-06:06, under acct-ost-test2 and teams-testpc2, themes through teams_theme.sh):
  - The box is 158 x 86 (Teams 157.86 x 86), 37 under the bubble's top as in Teams, and the bubble is 189.4 x 141.7 (Teams 189.86 x 142).
  - Fill and border: #FFFFFF / #D1D1D1, Dark #292929 / #666666, High contrast black / white, as in Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A `<pre>` that didn't come from Teams' code block editor is drawn as Teams draws it: a plain box, not the code card.

Changes:
- messages.rs carries Teams' CodeBlockEditor marker to the code part (header), only for the `<pre>` right after it, with tests.
- CodeCard draws the header-less part as Teams' plain box: as wide as its longest line, NeutralBackground1 in a 1 px border, radius 0 0 8 8, padding 8 0 4, Cascadia Mono 14/24, no line numbers. The bubble keeps its own width.
- docs/spec/message-types.md records Teams' rule.

Tests: Rust unit tests in messages.rs; live side-by-side check against Teams desktop 26334 in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
