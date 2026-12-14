---
id: TASK-0710
title: >-
  Quoted reply card as Teams 26334: quote glyph, the sender named from the MRI,
  today's time alone
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T00:58:00Z'
updated_date: '2026-12-12T06:07:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, round two, 2026-12-12. Teams desktop 26334 on testpc2 as OST Test 2, beside OST at the same 1384 x 851 content size. Chat "OST Test 3": test2 replied with a quote of its own message "OST audit r2: plain message (test accounts only)".

Teams (data-tid quoted-reply-card, 295.3 x 37 at (992.7, 669) inside the bubble):
- A 16 px quote glyph (#616161) at the card's left.
- At +20: the quoted sender's name, "OST Test 2" (12 px #616161).
- 8 after the name: the time, "4:36 PM" (12 px #616161, the time alone for today).
- Under them, the quoted text (14 px #242424, one line, quoted-reply-preview-content).
- In High contrast, a #1AEBFF bar runs down the card's left; there is no box round the card.

OST today:
- No glyph.
- The name reads "Display Name" where Teams shows "OST Test 2". Teams resolves the name from the quote's MRI; OST shows the `<strong>` text, and MessageHost already treats "Display Name" as a placeholder.
- The time reads "12/11/2026 4:36 PM" for a message from today.
- In High contrast the card is a white-bordered box.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The card shows Teams' 16 px quote glyph, then the quoted sender's name resolved from the quote's MRI (never a placeholder such as Display Name), then the time in Teams' format (the time alone for today)
- [x] #2 High contrast draws Teams' #1AEBFF bar down the card's left instead of a box
- [x] #3 Compared side by side with Teams desktop on testpc2 in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- QuoteCard gets inMessage for the card in a bubble:
  - NeutralBackground1 (#FFFFFF / #242424 / #000000) with no border or shadow;
  - the bar is #C7C7C7 / #757575 / #1AEBFF;
  - a 16 px quote glyph (fmt-quote) at 16, the name at 36 and the time 8 after it, the quoted text at 16;
  - the time in Teams' message format (theme.messageStamp);
  - the name from resolvedName (Conversation.memberName(quote.sender_mri)), else the quote's own name unless it's the "Display Name" placeholder.
  The compose box's and the report dialog's cards are unchanged. QuoteCard reads the theme through a typed th (qmllint: 18 -> 1).
- Live check (testpc2, Teams desktop 26334, the seeded test2 reply in "OST Test 3", combined build bin-batch3, 2026-12-12 05:56-06:06):
  - The glyph is 16 in, the name "OST Test 2" 36 in, and "4:36 PM" 8 after the name, all as in Teams. Before, OST showed "Display Name" and "12/11/2026 4:36 PM".
  - Card fill and text colours match in Light (#FFFFFF, #616161), Dark (#242424, #ADADAD) and High contrast (black, white, with the #1AEBFF bar 4 in).
- The card's heights (11 down, 53 tall) are #440's (TASK-0701); this branch is on main and will be rebased onto whichever of the two lands first.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The quoted reply card in a message matches Teams desktop's.

Changes:
- No border or shadow: NeutralBackground1, with the 2 px bar in #C7C7C7 / #757575 / #1AEBFF.
- Teams' 16 px quote glyph, then the sender named from the chat's members (via the quote's MRI), then the time in Teams' message format (the time alone for today).

Before, OST showed the quote's "Display Name" placeholder and a full date and time. The compose box's and the report dialog's cards are unchanged.

Tests: live side-by-side check against Teams desktop 26334 in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
