---
id: TASK-0711
title: >-
  Code blocks without Teams' CodeBlockEditor marker shown as Teams 26334 shows
  them
status: To Do
assignee: []
created_date: '2026-12-12T00:58:00Z'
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
- [ ] #1 Teams' rule for when a pre gets the code block card is read from its bundles and documented in docs/spec (with the client version)
- [ ] #2 OST draws such messages as Teams does (a plain box or the card), checked side by side on testpc2
<!-- AC:END -->
