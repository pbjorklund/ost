---
id: TASK-0710
title: >-
  Quoted reply card as Teams 26334: quote glyph, the sender named from the MRI,
  today's time alone
status: To Do
assignee: []
created_date: '2026-12-12T00:58:00Z'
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
- [ ] #1 The card shows Teams' 16 px quote glyph, then the quoted sender's name resolved from the quote's MRI (never a placeholder such as Display Name), then the time in Teams' format (the time alone for today)
- [ ] #2 High contrast draws Teams' #1AEBFF bar down the card's left instead of a box
- [ ] #3 Compared side by side with Teams desktop on testpc2 in Light, Dark and High contrast
<!-- AC:END -->
