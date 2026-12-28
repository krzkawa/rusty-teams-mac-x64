<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

A click on a notification of another organization no longer jumps to its message after the user opened New chat in the meantime. Follow-up to #1885, where the review found it.

| While the organization still connects | Before | After |
|---|---|---|
| Click the notification and wait | The chat opens, then jumps to the message | The same |
| Click it, open New chat, go back to the chat | The chat jumps to the message once connected | The chat stays where the user is |

- [x] No visible change: only a scroll that nobody asked for is gone, no screen looks different.

Affects: all

Source: the app's own rule from #1885, that a message is forgotten once the user opens another chat. New chat was left out because it keeps the last chat selected.

---

<details><summary>Problem</summary>

Click a notification of an organization that is not connected yet. Its chat opens, and the message follows once the connection is there. Open New chat before that and go back to the chat: when the organization connects, the chat suddenly jumps to the old message, although the user left it. It should stay where it is, as it already does after a visit to another chat.

</details>

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for correctness and the order of events, one for the repository's rules. No bug found in the change.

- The commit text described the old behaviour in the present tense: fixed.
- A visit to Calendar, Saved or search and back still ends in the jump: not fixed. It was so before, and the user did not leave the chat for another one.
- A chat the app does not know yet can still replace New chat once it arrives: not fixed here, it was so before and takes another path.
- No test for a click while New chat is open: not added. Both reviews followed that path in the code, and the message is kept.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- loaded_orgs shell::` (all passed). The new case "new chat and back" fails without the fix.

Not run: no real account. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
